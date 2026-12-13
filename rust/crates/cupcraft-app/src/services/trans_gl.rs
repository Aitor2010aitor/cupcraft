//! Biblioteca grande de transiciones (`gl-…`): cada una es un shader propio que
//! mezcla el fotograma saliente (A) y el entrante (B) según el progreso `p`
//! (p = 0 → A intacto, p = 1 → B intacto).
//!
//! `gl_transitions.json` guarda las fichas (nombre, categoría, duración) y el
//! cuerpo GLSL de cada una; el preludio y las funciones 3D son comunes a todas.
//! Se compilan la primera vez que se usan y quedan en caché. Si no hay GPU, el
//! llamante hace un fundido cruzado en CPU: nunca se queda sin transición.

use super::gpu::GpuCtx;
use resvg::tiny_skia::{Pixmap, PixmapPaint, Transform};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Ficha de una transición de la biblioteca.
pub struct GlTransition {
    pub id: String,
    pub label: String,
    pub category: String,
    /// Duración recomendada, en segundos.
    pub duration: f64,
    glyphs: Vec<String>,
    body: String,
}

struct Library {
    prelude: String,
    space: String,
    items: Vec<GlTransition>,
    index: HashMap<String, usize>,
}

fn library() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../gl_transitions.json")).unwrap_or(Value::Null);
        let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let items: Vec<GlTransition> = v
            .get("items")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|t| GlTransition {
                        id: s(t, "id"),
                        label: s(t, "label"),
                        category: s(t, "category"),
                        duration: t.get("duration").and_then(Value::as_f64).unwrap_or(0.8),
                        glyphs: t
                            .get("glyphs")
                            .and_then(Value::as_array)
                            .map(|g| g.iter().filter_map(Value::as_str).map(str::to_string).collect())
                            .unwrap_or_default(),
                        body: s(t, "body"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let index = items.iter().enumerate().map(|(i, t)| (t.id.clone(), i)).collect();
        Library { prelude: s(&v, "prelude"), space: s(&v, "space"), items, index }
    })
}

/// Todas las transiciones de la biblioteca, en el orden del panel.
pub fn all() -> &'static [GlTransition] {
    &library().items
}

/// Ficha de `id`, o `None` si no es de la biblioteca.
pub fn find(id: &str) -> Option<&'static GlTransition> {
    if !is_gl(id) {
        return None;
    }
    let lib = library();
    lib.index.get(id).map(|&i| &lib.items[i])
}

/// ¿El tipo de transición es de la biblioteca de shaders?
pub fn is_gl(kind: &str) -> bool {
    kind.starts_with("gl-")
}

fn source(t: &GlTransition) -> String {
    let lib = library();
    format!("{}{}", lib.prelude, t.body.replace("@S@", &lib.space))
}

const VERT: &str = "
struct O { @builtin(position) pos: vec4<f32>, @location(0) v: vec2<f32> };
@vertex fn main(@builtin(vertex_index) i: u32) -> O {
    let a = vec2<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return O(vec4<f32>(a, 0.0, 1.0), vec2<f32>(a.x * 0.5 + 0.5, 0.5 - a.y * 0.5));
}";

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const CELL: u32 = 256;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    p: f32,
    asp: f32,
    r: [f32; 2],
}

/// Recursos que dependen del tamaño del lienzo.
struct Target {
    w: u32,
    h: u32,
    a: wgpu::Texture,
    b: wgpu::Texture,
    out: wgpu::Texture,
    readback: wgpu::Buffer,
}

/// Motor de transiciones: vive junto al `GpuCtx` de un compositor.
pub struct TransGl {
    layout: wgpu::BindGroupLayout,
    pl: wgpu::PipelineLayout,
    vert: wgpu::ShaderModule,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    atlas: wgpu::Texture,
    atlas_key: Option<String>,
    target: Option<Target>,
    /// `None` = el controlador rechazó el shader (no se reintenta).
    pipes: HashMap<String, Option<wgpu::RenderPipeline>>,
}

fn texture(device: &wgpu::Device, w: u32, h: u32, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("cupcraft-trans-tex"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage,
        view_formats: &[],
    })
}

fn upload(queue: &wgpu::Queue, tex: &wgpu::Texture, px: &[u8], w: u32, h: u32) {
    queue.write_texture(
        tex.as_image_copy(),
        px,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}

/// Los (hasta 4) símbolos de una transición, uno por celda, con sombra suave.
fn glyph_atlas(glyphs: &[String]) -> Option<Pixmap> {
    let mut pm = Pixmap::new(CELL * 4, CELL)?;
    for (i, g) in glyphs.iter().take(4).enumerate() {
        // Los emoji con selector de variante cuentan como un solo símbolo.
        let n = g.chars().filter(|c| *c != '\u{fe0f}').count();
        let px = if n > 2 { 96.0 } else { 190.0 };
        let Some(img) = super::raster::render_glyph(g, px, "#ffffff") else { continue };
        let mut cell = Pixmap::new(CELL, CELL)?;
        // Nunca más grande que la celda.
        let k = ((CELL as f32 - 24.0) / img.width().max(img.height()) as f32).min(1.0);
        let at = |cx: f32, cy: f32| {
            Transform::from_translate(cx, cy).pre_scale(k, k).pre_translate(-(img.width() as f32) / 2.0, -(img.height() as f32) / 2.0)
        };
        let paint = PixmapPaint { quality: resvg::tiny_skia::FilterQuality::Bilinear, ..Default::default() };
        cell.draw_pixmap(0, 0, img.as_ref(), &paint, at(128.0, 130.0), None);
        let mut shadow = cell.clone();
        super::compose::gaussian_blur(shadow.data_mut(), CELL as usize, CELL as usize, 5.0);
        for c in shadow.data_mut().chunks_exact_mut(4) {
            c[0] = 0;
            c[1] = 0;
            c[2] = 0;
            c[3] = (c[3] as f32 * 0.45) as u8;
        }
        let x = (i as u32 * CELL) as i32;
        pm.draw_pixmap(x, 0, shadow.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        pm.draw_pixmap(x, 0, cell.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    Some(pm)
}

impl TransGl {
    pub fn new(gpu: &GpuCtx) -> Self {
        let d = &gpu.device;
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cupcraft-trans-bgl"),
            entries: &[
                tex(0),
                tex(1),
                tex(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cupcraft-trans-pl"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let vert = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cupcraft-trans-vert"),
            source: wgpu::ShaderSource::Wgsl(VERT.into()),
        });
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cupcraft-trans-uni"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let atlas = texture(d, CELL * 4, CELL, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
        Self { layout, pl, vert, sampler, uniform, atlas, atlas_key: None, target: None, pipes: HashMap::new() }
    }

    #[cfg(test)]
    pub fn ready(&self, id: &str) -> bool {
        matches!(self.pipes.get(id), Some(Some(_)))
    }

    fn compile(&self, gpu: &GpuCtx, t: &GlTransition) -> Option<wgpu::RenderPipeline> {
        let d = &gpu.device;
        // Un shader rechazado no debe tumbar la app: se captura y se usa la reserva.
        let scope = d.push_error_scope(wgpu::ErrorFilter::Validation);
        let frag = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(&t.id),
            source: wgpu::ShaderSource::Glsl {
                shader: source(t).into(),
                stage: wgpu::naga::ShaderStage::Fragment,
                defines: &[],
            },
        });
        let pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&t.id),
            layout: Some(&self.pl),
            vertex: wgpu::VertexState {
                module: &self.vert,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &frag,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                targets: &[Some(FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        match pollster::block_on(scope.pop()) {
            Some(e) => {
                eprintln!("transición {}: {e}", t.id);
                None
            }
            None => Some(pipe),
        }
    }

    /// Mezcla `a` → `b` (premultiplicados, mismo tamaño) con la transición
    /// `kind` en el progreso `p`. `None` si el shader no existe o la GPU falla.
    pub fn render(&mut self, gpu: &GpuCtx, kind: &str, a: &Pixmap, b: &Pixmap, p: f32) -> Option<Pixmap> {
        let t = find(kind)?;
        let (w, h) = (a.width(), a.height());
        if (b.width(), b.height()) != (w, h) {
            return None;
        }
        if !self.pipes.contains_key(kind) {
            let pipe = self.compile(gpu, t);
            self.pipes.insert(kind.to_string(), pipe);
        }
        let (d, q) = (&gpu.device, &gpu.queue);
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        if self.target.as_ref().is_none_or(|t| (t.w, t.h) != (w, h)) {
            use wgpu::TextureUsages as U;
            self.target = Some(Target {
                w,
                h,
                a: texture(d, w, h, U::TEXTURE_BINDING | U::COPY_DST),
                b: texture(d, w, h, U::TEXTURE_BINDING | U::COPY_DST),
                out: texture(d, w, h, U::RENDER_ATTACHMENT | U::COPY_SRC),
                readback: d.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cupcraft-trans-rb"),
                    size: row as u64 * h as u64,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
            });
        }
        let key = t.glyphs.join(",");
        if self.atlas_key.as_ref() != Some(&key) {
            if !key.is_empty() || self.atlas_key.is_none() {
                if let Some(pm) = glyph_atlas(&t.glyphs) {
                    upload(q, &self.atlas, pm.data(), CELL * 4, CELL);
                }
                self.atlas_key = Some(key);
            }
        }
        let pipe = self.pipes.get(kind)?.as_ref()?;
        let tg = self.target.as_ref()?;
        upload(q, &tg.a, a.data(), w, h);
        upload(q, &tg.b, b.data(), w, h);
        let params = Params { p: p.clamp(0.0, 1.0), asp: w as f32 / h as f32, r: [w as f32, h as f32] };
        q.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));
        let view = |t: &wgpu::Texture| t.create_view(&Default::default());
        let (va, vb, vg, vo) = (view(&tg.a), view(&tg.b), view(&self.atlas), view(&tg.out));
        let bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cupcraft-trans-bg"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&va) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&vb) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&vg) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 4, resource: self.uniform.as_entire_binding() },
            ],
        });
        let mut enc = d.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cupcraft-trans"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &vo,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        enc.copy_texture_to_buffer(
            tg.out.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &tg.readback,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        q.submit([enc.finish()]);
        let mut padded = vec![0u8; row as usize * h as usize];
        if !gpu.finish_readback(&tg.readback, padded.len() as u64, &mut padded) {
            return None;
        }
        let mut out = Pixmap::new(w, h)?;
        for (dst, src) in out.data_mut().chunks_exact_mut(w as usize * 4).zip(padded.chunks_exact(row as usize)) {
            dst.copy_from_slice(&src[..w as usize * 4]);
        }
        // Premultiplicado válido: ningún canal por encima del alfa.
        for c in out.data_mut().chunks_exact_mut(4) {
            let al = c[3];
            c[0] = c[0].min(al);
            c[1] = c[1].min(al);
            c[2] = c[2].min(al);
        }
        Some(out)
    }
}

/// Fundido cruzado en CPU: la reserva cuando no hay GPU.
pub fn crossfade(a: &Pixmap, b: &Pixmap, p: f32) -> Option<Pixmap> {
    let k = (p.clamp(0.0, 1.0) * 256.0).round() as u32;
    let mut out = Pixmap::new(a.width(), a.height())?;
    for ((o, a), b) in out.data_mut().iter_mut().zip(a.data()).zip(b.data()) {
        *o = ((*a as u32 * (256 - k) + *b as u32 * k) >> 8) as u8;
    }
    Some(out)
}
