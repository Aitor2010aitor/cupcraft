//! Música integrada libre de derechos: cada pista se compone y sintetiza aquí
//! mismo (acordes, arpegios, bajo, batería y reverb), así que es música
//! original de CupCraft y se puede usar en YouTube o redes sin reclamaciones.
//! Se genera una vez en segundo plano y se guarda como WAV en
//! `<carpeta de datos>/music/`.

use std::collections::BTreeSet;
use std::f32::consts::TAU;
use std::path::PathBuf;
use std::sync::Mutex;

pub const SR: u32 = 44_100;

#[derive(Clone, Copy, PartialEq)]
pub enum Wave {
    Sine,
    Saw,
    Square,
    Tri,
}

const MAJ: &[i32] = &[0, 4, 7];
const MIN: &[i32] = &[0, 3, 7];
const MAJ7: &[i32] = &[0, 4, 7, 11];
const MIN7: &[i32] = &[0, 3, 7, 10];
const DOM7: &[i32] = &[0, 4, 7, 10];
const SUS2: &[i32] = &[0, 2, 7];
const DIM: &[i32] = &[0, 3, 6];

pub struct Track {
    pub id: &'static str,
    pub name: &'static str,
    pub mood: &'static str,
    bpm: f32,
    /// Nota MIDI de la tónica (en la octava del acompañamiento).
    key: i32,
    /// Un acorde por compás: (grados en semitonos desde la tónica, intervalos).
    prog: &'static [(i32, &'static [i32])],
    swing: f32,
    pad: f32,
    pad_wave: Wave,
    keys: f32,
    keys_pat: &'static str,
    arp: f32,
    /// Pasos de semicorchea por nota del arpegio (1 = semicorcheas, 2 = corcheas…).
    arp_div: usize,
    arp_wave: Wave,
    lead: f32,
    lead_wave: Wave,
    bass: f32,
    bass_wave: Wave,
    bass_pat: &'static str,
    kick: &'static str,
    snare: &'static str,
    hat: &'static str,
    drums: f32,
    /// Corte del filtro paso bajo general (Hz); 0 = sin filtro.
    lowpass: f32,
    crackle: f32,
    reverb: f32,
    seed: u64,
}

pub const TRACKS: &[Track] = &[
    Track {
        id: "lofi",
        name: "Tarde tranquila",
        mood: "Lo-fi",
        bpm: 80.0,
        key: 57,
        prog: &[(5, MAJ7), (4, DOM7), (0, MIN7), (0, MIN7)],
        swing: 0.22,
        pad: 0.10,
        pad_wave: Wave::Tri,
        keys: 0.34,
        keys_pat: "x.....x...x.....",
        arp: 0.0,
        arp_div: 2,
        arp_wave: Wave::Sine,
        lead: 0.10,
        lead_wave: Wave::Sine,
        bass: 0.42,
        bass_wave: Wave::Sine,
        bass_pat: "x.......x.x.....",
        kick: "x.......x.x.....",
        snare: "....x.......x...",
        hat: "x.x.x.x.x.x.x.x.",
        drums: 0.8,
        lowpass: 2600.0,
        crackle: 0.5,
        reverb: 0.25,
        seed: 11,
    },
    Track {
        id: "pop",
        name: "Días de sol",
        mood: "Pop",
        bpm: 112.0,
        key: 60,
        prog: &[(0, MAJ), (7, MAJ), (9, MIN), (5, MAJ)],
        swing: 0.0,
        pad: 0.12,
        pad_wave: Wave::Saw,
        keys: 0.0,
        keys_pat: "",
        arp: 0.20,
        arp_div: 2,
        arp_wave: Wave::Square,
        lead: 0.16,
        lead_wave: Wave::Tri,
        bass: 0.40,
        bass_wave: Wave::Saw,
        bass_pat: "x...x...x...x.x.",
        kick: "x...x...x...x...",
        snare: "....x.......x...",
        hat: "..x...x...x...x.",
        drums: 0.85,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.22,
        seed: 22,
    },
    Track {
        id: "ambient",
        name: "Horizonte",
        mood: "Ambiente",
        bpm: 70.0,
        key: 62,
        prog: &[(0, SUS2), (5, MAJ7), (9, MIN7), (7, SUS2)],
        swing: 0.0,
        pad: 0.30,
        pad_wave: Wave::Saw,
        keys: 0.0,
        keys_pat: "",
        arp: 0.14,
        arp_div: 4,
        arp_wave: Wave::Sine,
        lead: 0.0,
        lead_wave: Wave::Sine,
        bass: 0.22,
        bass_wave: Wave::Sine,
        bass_pat: "x...............",
        kick: "",
        snare: "",
        hat: "",
        drums: 0.0,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.55,
        seed: 33,
    },
    Track {
        id: "epic",
        name: "Leyenda",
        mood: "Cine épico",
        bpm: 90.0,
        key: 50,
        prog: &[(0, MIN), (8, MAJ), (3, MAJ), (10, MAJ)],
        swing: 0.0,
        pad: 0.28,
        pad_wave: Wave::Saw,
        keys: 0.0,
        keys_pat: "",
        arp: 0.20,
        arp_div: 2,
        arp_wave: Wave::Saw,
        lead: 0.18,
        lead_wave: Wave::Saw,
        bass: 0.45,
        bass_wave: Wave::Saw,
        bass_pat: "x.x.x.x.x.x.x.x.",
        kick: "x.....x...x.....",
        snare: "........x.......",
        hat: "",
        drums: 1.0,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.45,
        seed: 44,
    },
    Track {
        id: "electro",
        name: "Neón",
        mood: "Electrónica",
        bpm: 124.0,
        key: 57,
        prog: &[(0, MIN), (8, MAJ), (3, MAJ), (10, MAJ)],
        swing: 0.0,
        pad: 0.10,
        pad_wave: Wave::Saw,
        keys: 0.0,
        keys_pat: "",
        arp: 0.20,
        arp_div: 1,
        arp_wave: Wave::Saw,
        lead: 0.12,
        lead_wave: Wave::Square,
        bass: 0.42,
        bass_wave: Wave::Saw,
        bass_pat: "..x...x...x...x.",
        kick: "x...x...x...x...",
        snare: "....x.......x...",
        hat: "..x...x...x...x.",
        drums: 0.95,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.2,
        seed: 55,
    },
    Track {
        id: "chiptune",
        name: "Píxel",
        mood: "Chiptune",
        bpm: 140.0,
        key: 60,
        prog: &[(0, MAJ), (9, MIN), (5, MAJ), (7, MAJ)],
        swing: 0.0,
        pad: 0.0,
        pad_wave: Wave::Square,
        keys: 0.0,
        keys_pat: "",
        arp: 0.13,
        arp_div: 1,
        arp_wave: Wave::Square,
        lead: 0.15,
        lead_wave: Wave::Square,
        bass: 0.36,
        bass_wave: Wave::Tri,
        bass_pat: "x.x.x.x.x.x.x.x.",
        kick: "x.......x.......",
        snare: "....x.......x...",
        hat: "x.x.x.x.x.x.x.x.",
        drums: 0.7,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.0,
        seed: 66,
    },
    Track {
        id: "corporate",
        name: "Impulso",
        mood: "Corporativo",
        bpm: 105.0,
        key: 62,
        prog: &[(0, MAJ), (9, MIN), (5, MAJ), (7, SUS2)],
        swing: 0.0,
        pad: 0.14,
        pad_wave: Wave::Saw,
        keys: 0.20,
        keys_pat: "x.x.x.x.x.x.x.x.",
        arp: 0.10,
        arp_div: 2,
        arp_wave: Wave::Tri,
        lead: 0.0,
        lead_wave: Wave::Sine,
        bass: 0.38,
        bass_wave: Wave::Sine,
        bass_pat: "x.x.x.x.x.x.x.x.",
        kick: "x.......x.......",
        snare: "....x.......x...",
        hat: "x.x.x.x.x.x.x.x.",
        drums: 0.75,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.25,
        seed: 77,
    },
    Track {
        id: "hiphop",
        name: "Calle",
        mood: "Hip hop",
        bpm: 90.0,
        key: 53,
        prog: &[(0, MIN7), (0, MIN7), (8, MAJ7), (7, DOM7)],
        swing: 0.14,
        pad: 0.08,
        pad_wave: Wave::Tri,
        keys: 0.30,
        keys_pat: "x.......x.....x.",
        arp: 0.0,
        arp_div: 2,
        arp_wave: Wave::Sine,
        lead: 0.10,
        lead_wave: Wave::Tri,
        bass: 0.50,
        bass_wave: Wave::Sine,
        bass_pat: "x.....x.x.......",
        kick: "x.....x.x.......",
        snare: "....x.......x...",
        hat: "xxxxxxxxxxxxxxxx",
        drums: 0.95,
        lowpass: 5000.0,
        crackle: 0.15,
        reverb: 0.18,
        seed: 88,
    },
    Track {
        id: "romantic",
        name: "Contigo",
        mood: "Romántico",
        bpm: 72.0,
        key: 60,
        prog: &[(0, MAJ7), (9, MIN7), (2, MIN7), (7, DOM7)],
        swing: 0.0,
        pad: 0.14,
        pad_wave: Wave::Tri,
        keys: 0.0,
        keys_pat: "",
        arp: 0.26,
        arp_div: 2,
        arp_wave: Wave::Sine,
        lead: 0.14,
        lead_wave: Wave::Sine,
        bass: 0.30,
        bass_wave: Wave::Sine,
        bass_pat: "x.......x.......",
        kick: "",
        snare: "",
        hat: "",
        drums: 0.0,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.4,
        seed: 99,
    },
    Track {
        id: "suspense",
        name: "Sombras",
        mood: "Suspense",
        bpm: 64.0,
        key: 52,
        prog: &[(0, MIN), (1, MAJ), (0, MIN), (6, DIM)],
        swing: 0.0,
        pad: 0.26,
        pad_wave: Wave::Saw,
        keys: 0.0,
        keys_pat: "",
        arp: 0.09,
        arp_div: 4,
        arp_wave: Wave::Tri,
        lead: 0.0,
        lead_wave: Wave::Sine,
        bass: 0.40,
        bass_wave: Wave::Sine,
        bass_pat: "x.x.x.x.x.x.x.x.",
        kick: "x..x............",
        snare: "",
        hat: "",
        drums: 0.8,
        lowpass: 0.0,
        crackle: 0.0,
        reverb: 0.5,
        seed: 111,
    },
];

// ----------------------------------------------------------------------
// Síntesis
// ----------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// Ruido blanco en [-1, 1].
    fn noise(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn midi(n: i32) -> f32 {
    440.0 * 2f32.powf((n - 69) as f32 / 12.0)
}

fn osc(w: Wave, ph: f32) -> f32 {
    let p = ph.fract();
    match w {
        Wave::Sine => (TAU * p).sin(),
        Wave::Saw => 2.0 * p - 1.0,
        Wave::Square => {
            if p < 0.5 {
                0.8
            } else {
                -0.8
            }
        }
        Wave::Tri => 4.0 * (p - 0.5).abs() - 1.0,
    }
}

fn steps(pat: &str) -> Vec<bool> {
    let mut v: Vec<bool> = pat.chars().map(|c| c == 'x').collect();
    v.resize(16, false);
    v
}

/// Coeficiente de un filtro paso bajo de un polo.
fn lp_coef(cut: f32) -> f32 {
    1.0 - (-TAU * cut / SR as f32).exp()
}

#[derive(Clone, Copy)]
enum Inst {
    Pad(Wave),
    Keys,
    Pluck(Wave),
    Lead(Wave),
    Bass(Wave),
    Kick,
    Snare,
    Hat,
}

struct Mix {
    l: Vec<f32>,
    r: Vec<f32>,
    rng: Rng,
}

impl Mix {
    /// Suma una nota (o golpe de batería) al buffer.
    fn note(&mut self, inst: Inst, start: f32, dur: f32, freq: f32, vel: f32, pan: f32) {
        let tail = match inst {
            Inst::Pad(_) => 1.4,
            Inst::Keys => 0.6,
            Inst::Pluck(_) => 0.4,
            Inst::Lead(_) => 0.25,
            Inst::Bass(_) => 0.08,
            Inst::Kick => 0.45,
            Inst::Snare => 0.3,
            Inst::Hat => 0.09,
        };
        let s0 = (start * SR as f32) as usize;
        let drum = matches!(inst, Inst::Kick | Inst::Snare | Inst::Hat);
        let total = if drum { tail } else { dur + tail };
        let n = (total * SR as f32) as usize;
        let (gl, gr) = ((1.0 - pan).sqrt() * vel, (1.0 + pan).sqrt() * vel);
        let dt = 1.0 / SR as f32;
        let mut ph = [0.0f32; 3];
        let mut lp1 = 0.0f32;
        let mut lp2 = 0.0f32;
        let mut hp = 0.0f32;
        for i in 0..n {
            let idx = s0 + i;
            if idx >= self.l.len() {
                break;
            }
            let t = i as f32 * dt;
            // Envolvente de sostenido + relajación para instrumentos con nota.
            let rel = |a: f32, r: f32| -> f32 {
                let att = (t / a).min(1.0);
                let off = if t > dur { (1.0 - (t - dur) / r).max(0.0) } else { 1.0 };
                att * off
            };
            let v = match inst {
                Inst::Pad(w) => {
                    let det = [0.996, 1.0, 1.004];
                    let mut s = 0.0;
                    for k in 0..3 {
                        ph[k] += freq * det[k] * dt;
                        s += osc(w, ph[k]);
                    }
                    let c = lp_coef(1400.0);
                    lp1 += c * (s / 3.0 - lp1);
                    lp2 += c * (lp1 - lp2);
                    lp2 * rel(0.7, 1.4)
                }
                Inst::Keys => {
                    ph[0] += freq * dt;
                    let idx = 1.3 * (-t * 5.0).exp();
                    let m = (TAU * ph[0]).sin();
                    let s = (TAU * ph[0] + idx * m).sin() + 0.25 * (TAU * 2.0 * ph[0]).sin() * (-t * 7.0).exp();
                    s * (-t * 1.6).exp() * rel(0.004, 0.5)
                }
                Inst::Pluck(w) => {
                    ph[0] += freq * dt;
                    let c = lp_coef(600.0 + 4200.0 * (-t * 12.0).exp());
                    lp1 += c * (osc(w, ph[0]) - lp1);
                    lp1 * (-t * 7.0).exp() * rel(0.003, 0.3)
                }
                Inst::Lead(w) => {
                    let vib = 1.0 + 0.004 * (TAU * 5.0 * t).sin() * (t * 2.0).min(1.0);
                    ph[0] += freq * vib * dt;
                    let c = lp_coef(3200.0);
                    lp1 += c * (osc(w, ph[0]) - lp1);
                    lp1 * rel(0.02, 0.22) * (0.8 + 0.2 * (-t * 3.0).exp())
                }
                Inst::Bass(w) => {
                    ph[0] += freq * dt;
                    let c = lp_coef(700.0);
                    lp1 += c * (osc(w, ph[0]) - lp1);
                    let body = if w == Wave::Sine { osc(Wave::Sine, ph[0]) } else { lp1 * 1.4 };
                    body * rel(0.006, 0.07)
                }
                Inst::Kick => {
                    let f = 46.0 + 120.0 * (-t * 32.0).exp();
                    ph[0] += f * dt;
                    (TAU * ph[0]).sin() * (-t * 7.5).exp() + self.rng.noise() * 0.15 * (-t * 300.0).exp()
                }
                Inst::Snare => {
                    ph[0] += 185.0 * dt;
                    let nz = self.rng.noise();
                    hp += 0.35 * (nz - hp);
                    (nz - hp) * 0.8 * (-t * 17.0).exp() + (TAU * ph[0]).sin() * 0.5 * (-t * 28.0).exp()
                }
                Inst::Hat => {
                    let nz = self.rng.noise();
                    hp += 0.6 * (nz - hp);
                    (nz - hp) * (-t * 55.0).exp()
                }
            };
            self.l[idx] += v * gl;
            self.r[idx] += v * gr;
        }
    }
}

/// Reverb de Schroeder (4 filtros peine + 2 pasa todo) sobre un canal.
fn reverb(x: &[f32], offset: usize) -> Vec<f32> {
    let combs = [1557 + offset, 1617 + offset, 1491 + offset, 1422 + offset];
    let mut out = vec![0.0f32; x.len()];
    for &d in &combs {
        let mut buf = vec![0.0f32; d];
        let mut pos = 0;
        let mut damp = 0.0f32;
        for (i, &s) in x.iter().enumerate() {
            let y = buf[pos];
            damp += 0.3 * (y - damp);
            buf[pos] = s + damp * 0.82;
            pos = (pos + 1) % d;
            out[i] += y * 0.25;
        }
    }
    for &d in &[556 + offset / 3, 225 + offset / 5] {
        let mut buf = vec![0.0f32; d];
        let mut pos = 0;
        for s in out.iter_mut() {
            let b = buf[pos];
            let y = -0.5 * *s + b;
            buf[pos] = *s + 0.5 * y;
            pos = (pos + 1) % d;
            *s = y;
        }
    }
    out
}

/// Compone y sintetiza la pista completa (estéreo, `SR` Hz).
pub fn render(t: &Track) -> (Vec<f32>, Vec<f32>) {
    let beat = 60.0 / t.bpm;
    let bar = beat * 4.0;
    let step = beat / 4.0;
    // ~50 s redondeado a múltiplos de 4 compases.
    let bars = (((50.0 / bar) / 4.0).round().max(3.0) as usize) * 4;
    let len = bars as f32 * bar + 2.5;
    let n = (len * SR as f32) as usize;
    let mut mx = Mix { l: vec![0.0; n], r: vec![0.0; n], rng: Rng(t.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1) };
    let mut rng = Rng(t.seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);

    // Motivo melódico de 4 compases: grados del acorde y ritmo (en semicorcheas).
    let motif: Vec<(usize, usize, usize)> = {
        let mut v = Vec::new();
        for b in 0..4 {
            let mut s = 0;
            while s < 16 {
                let len = [2, 2, 4, 4, 6, 8][rng.below(6)].min(16 - s);
                if rng.below(5) > 0 {
                    v.push((b * 16 + s, len, rng.below(5)));
                }
                s += len;
            }
        }
        v
    };

    let (kick, snare, hat) = (steps(t.kick), steps(t.snare), steps(t.hat));
    let (bass_p, keys_p) = (steps(t.bass_pat), steps(t.keys_pat));
    let brk = bars / 2; // descanso: dos compases sin batería a mitad de pista
    for b in 0..bars {
        let (deg, iv) = t.prog[b % t.prog.len()];
        let root = t.key + deg;
        let last = b == bars - 1;
        let bt = b as f32 * bar;
        let drums_on = b >= 2 && !(brk..brk + 2).contains(&b) && !last;
        let bass_on = b >= 1 && !last;
        let lead_on = b >= brk + 2 && !last;
        let chord: Vec<i32> = iv.iter().map(|i| root + i).collect();

        if t.pad > 0.0 {
            let d = if last { bar * 1.5 } else { bar };
            for (k, &m) in chord.iter().enumerate() {
                let pan = [-0.5, 0.5, -0.2, 0.2][k % 4];
                mx.note(Inst::Pad(t.pad_wave), bt, d, midi(m), t.pad / chord.len() as f32 * 1.6, pan);
            }
        }
        if last {
            mx.note(Inst::Bass(Wave::Sine), bt, bar * 1.2, midi(root - 12), t.bass.max(0.25), 0.0);
            if t.keys > 0.0 || t.arp > 0.0 {
                for &m in &chord {
                    mx.note(Inst::Keys, bt, bar, midi(m), 0.18, 0.0);
                }
            }
            continue;
        }
        for s in 0..16 {
            let sw = if s % 2 == 1 { t.swing * step } else { 0.0 };
            let st = bt + s as f32 * step + sw;
            if t.keys > 0.0 && keys_p[s] {
                for (k, &m) in chord.iter().enumerate() {
                    mx.note(Inst::Keys, st + k as f32 * 0.012, step * 3.0, midi(m), t.keys / chord.len() as f32 * 1.5, 0.0);
                }
            }
            if t.arp > 0.0 && s % t.arp_div == 0 {
                let i = s / t.arp_div;
                let up = [0, 1, 2, 3, 2, 1];
                let k = up[i % up.len()] % (chord.len() + 1);
                let m = if k == chord.len() { chord[0] + 12 } else { chord[k] } + 12;
                let pan = if i % 2 == 0 { -0.35 } else { 0.35 };
                mx.note(Inst::Pluck(t.arp_wave), st, step * t.arp_div as f32 * 0.9, midi(m), t.arp, pan);
            }
            if t.bass > 0.0 && bass_on && bass_p[s] {
                let m = if s >= 12 && s % 2 == 0 && t.bpm > 100.0 { root - 12 + 7 } else { root - 12 };
                let m = if m < t.key - 12 - 5 { m + 12 } else { m };
                mx.note(Inst::Bass(t.bass_wave), st, step * 1.8, midi(m), t.bass, 0.0);
            }
            if drums_on && t.drums > 0.0 {
                if kick[s] {
                    mx.note(Inst::Kick, st, 0.0, 0.0, 0.9 * t.drums, 0.0);
                }
                if snare[s] {
                    mx.note(Inst::Snare, st, 0.0, 0.0, 0.45 * t.drums, 0.05);
                }
                if hat[s] {
                    let acc = if s % 4 == 2 { 1.0 } else { 0.6 };
                    mx.note(Inst::Hat, st, 0.0, 0.0, 0.16 * t.drums * acc, 0.25);
                }
            }
        }
        if t.lead > 0.0 && lead_on {
            let base = (b % 4) * 16;
            for &(pos, len, deg) in motif.iter().filter(|(p, _, _)| *p >= base && *p < base + 16) {
                let m = chord[deg % chord.len()] + 12 + if deg >= chord.len() { 12 } else { 0 };
                let st = bt + (pos - base) as f32 * step;
                mx.note(Inst::Lead(t.lead_wave), st, len as f32 * step * 0.92, midi(m), t.lead, 0.1);
            }
        }
    }

    // Reverb, filtro general, crujido de vinilo, saturación suave y fundidos.
    let Mix { mut l, mut r, mut rng } = mx;
    if t.reverb > 0.0 {
        let (wl, wr) = (reverb(&l, 0), reverb(&r, 23));
        for i in 0..n {
            l[i] += wl[i] * t.reverb;
            r[i] += wr[i] * t.reverb;
        }
    }
    if t.lowpass > 0.0 {
        let c = lp_coef(t.lowpass);
        let (mut a, mut b) = (0.0f32, 0.0f32);
        for i in 0..n {
            a += c * (l[i] - a);
            b += c * (r[i] - b);
            l[i] = a;
            r[i] = b;
        }
    }
    if t.crackle > 0.0 {
        let mut hum = 0.0f32;
        for i in 0..n {
            let nz = rng.noise();
            hum += 0.02 * (nz - hum);
            let pop = if rng.below(9000) == 0 { rng.noise() * 0.5 } else { 0.0 };
            let v = (hum * 0.08 + pop) * t.crackle * 0.12;
            l[i] += v;
            r[i] += v;
        }
    }
    let peak = l.iter().chain(r.iter()).fold(0.0f32, |m, v| m.max(v.abs())).max(1e-6);
    let gain = 1.6 / peak;
    let fade_in = (0.03 * SR as f32) as usize;
    let fade_out = (3.0 * SR as f32) as usize;
    for i in 0..n {
        let mut g = gain;
        if i < fade_in {
            g *= i as f32 / fade_in as f32;
        }
        if i + fade_out > n {
            g *= (n - i) as f32 / fade_out as f32;
        }
        l[i] = (l[i] * g).tanh() * 0.89;
        r[i] = (r[i] * g).tanh() * 0.89;
    }
    (l, r)
}

/// WAV PCM 16 bits estéreo.
pub fn wav_bytes(l: &[f32], r: &[f32]) -> Vec<u8> {
    let frames = l.len().min(r.len());
    let data = (frames * 4) as u32;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&SR.to_le_bytes());
    b.extend_from_slice(&(SR * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for i in 0..frames {
        for v in [l[i], r[i]] {
            b.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    b
}

// ----------------------------------------------------------------------
// Archivos y generación en segundo plano
// ----------------------------------------------------------------------

pub fn dir() -> PathBuf {
    crate::app::app_dir().join("music")
}

pub fn path_for(t: &Track) -> PathBuf {
    dir().join(format!("{}.wav", t.name))
}

pub fn by_id(id: &str) -> Option<&'static Track> {
    TRACKS.iter().find(|t| t.id == id)
}

pub fn is_ready(t: &Track) -> bool {
    path_for(t).is_file()
}

/// Pistas generándose ahora mismo.
static PENDING: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
/// Pistas terminadas que la interfaz aún no ha recogido: (id, ruta o error).
static DONE: Mutex<Vec<(&'static str, Result<PathBuf, String>)>> = Mutex::new(Vec::new());

pub fn is_pending(id: &str) -> bool {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).contains(id)
}

pub fn any_pending() -> bool {
    !PENDING.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

fn generate(t: &Track) -> Result<PathBuf, String> {
    let (l, r) = render(t);
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let dest = path_for(t);
    let tmp = d.join(format!("{}.tmp", t.id));
    std::fs::write(&tmp, wav_bytes(&l, &r)).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

/// Genera la pista en segundo plano (si no se está generando ya).
pub fn request(t: &'static Track) {
    if !PENDING.lock().unwrap_or_else(|e| e.into_inner()).insert(t.id) {
        return;
    }
    std::thread::spawn(move || {
        let res = generate(t);
        PENDING.lock().unwrap_or_else(|e| e.into_inner()).remove(t.id);
        DONE.lock().unwrap_or_else(|e| e.into_inner()).push((t.id, res));
    });
}

pub fn take_finished() -> Vec<(&'static str, Result<PathBuf, String>)> {
    std::mem::take(&mut *DONE.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_track_renders_clean_audio() {
        let mut ids = BTreeSet::new();
        for t in TRACKS {
            assert!(ids.insert(t.id), "id repetido: {}", t.id);
            let (l, r) = render(t);
            let secs = l.len() as f32 / SR as f32;
            assert!((40.0..70.0).contains(&secs), "{}: {secs} s", t.id);
            assert!(l.iter().chain(r.iter()).all(|v| v.is_finite() && v.abs() <= 1.0), "{}", t.id);
            let rms = (l.iter().map(|v| v * v).sum::<f32>() / l.len() as f32).sqrt();
            assert!(rms > 0.05, "{}: demasiado bajo ({rms})", t.id);
        }
        let w = wav_bytes(&[0.0, 1.0], &[0.0, -1.0]);
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(&w[..4], b"RIFF");
    }
}
