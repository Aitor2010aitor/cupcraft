//! cupcraft — escritorio.
//!
//! Interfaz nativa (egui/eframe) sobre el núcleo `cupcraft-core` y el
//! almacén `cupcraft-persist`. El nombre visible es *cupcraft*; `openCUP`
//! solo aparece como nombre técnico interno.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod color_picker;
mod design;
mod dialogs;
mod editor;
mod format;
mod mcp;
mod fx_3d;
mod fx_engine;
mod fx_extra;
mod fx_more;
mod fx_motion;
mod filter_preview;
mod grade;
mod fx_text;
mod trans_preview;
mod fx_library;
mod combo_fx;
mod fx_style;
mod fx_table;
mod home;
mod i18n;
mod i18n_extra;
mod i18n_panels;
mod i18n_catalog;
mod i18n_ui1;
mod i18n_ui2;
mod icon_data;
mod icons;
mod karaoke;
mod inspector;
mod inspector_clip;
mod inspector_text;
mod anim_catalog;
mod clip_anim;
mod voice_filters;
mod panels;
mod paint;
mod services;
mod sticker_data;
mod sticker_lib;
mod sfx_lib;
mod library;
mod music_gen;
mod shapes;
mod sysfonts;
mod text_preview;
mod text_styles;
mod theme;
mod timeline;
#[cfg(test)]
mod ui_shot;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1120.0, 720.0])
            .with_title("cupcraft")
            .with_decorations(false)
            .with_transparent(true)
            .with_icon(icons::window_icon().unwrap_or_default()),
        ..Default::default()
    };
    eframe::run_native(
        "cupcraft",
        options,
        Box::new(|cc| Ok(Box::new(app::CupApp::new(cc)))),
    )
}
