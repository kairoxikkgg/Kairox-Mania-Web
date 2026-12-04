use crate::game::Sfx;
use std::f32::consts::TAU;

pub const RATE: i32 = 44100;

struct Voice {
    phase: f32,
    f: f32,
    target: f32,
    life: f32,
    max: f32,
    delay: f32,
    amp: f32,
    kind: u8,
}
#[derive(Default)]
pub struct Audio {
    voices: Vec<Voice>,
    index: usize,
    sample: u64,
    phases: [f32; 3],
    noise: u32,
    pub music: u8,
    pub sfx: u8,
}
const MELODY: [[i8; 16]; 8] = [
    [0, 7, 12, 14, 16, 14, 12, 7, 9, 12, 16, 19, 17, 16, 14, 12],
    [0, 7, 3, 10, 12, 10, 7, 3, 5, 12, 8, 15, 17, 15, 12, 8],
    [0, 3, 7, 10, 14, 12, 7, 10, 5, 8, 12, 15, 19, 17, 12, 15],
    [
        12, 16, 19, 21, 24, 21, 19, 16, 14, 17, 21, 24, 26, 24, 21, 17,
    ],
    [0, 7, 12, 7, 5, 12, 17, 12, 3, 10, 15, 10, 8, 15, 20, 15],
    [12, 7, 14, 9, 16, 12, 19, 14, 17, 12, 21, 14, 16, 9, 14, 7],
    [0, 12, 10, 7, 3, 7, 10, 12, 2, 14, 12, 9, 5, 9, 12, 14],
    [0, 5, 7, 12, 10, 5, 8, 12, 3, 8, 10, 15, 14, 10, 7, 2],
];

fn note(pitch: i8) -> f32 {
    440. * 2f32.powf((pitch as f32 - 69.) / 12.)
}
fn wave(phase: f32, kind: u8) -> f32 {
    match kind {
        0 => 1. - 4. * (phase - 0.5).abs(),
        1 => {
            if phase < 0.32 {
                0.8
            } else {
                -0.55
            }
        }
        2 => (phase * TAU).sin(),
        _ => (phase * TAU + (phase * TAU * 2.).sin() * 0.64).sin(),
    }
}
impl Audio {
    pub fn track(&mut self, id: usize) {
        if self.index != id {
            self.index = id;
            self.sample = 0;
            self.phases = [0.; 3];
        }
    }
    fn voice(&mut self, f: f32, target: f32, life: f32, delay: f32, amp: f32, kind: u8) {
        if self.voices.len() < 24 {
            self.voices.push(Voice {
                phase: 0.,
                f,
                target,
                life,
                max: life,
                delay,
                amp,
                kind,
            });
        }
    }
    pub fn trigger(&mut self, s: Sfx) {
        match s {
            Sfx::Select => self.voice(465., 710., 0.08, 0., 0.20, 2),
            Sfx::Jump => self.voice(246., 635., 0.18, 0., 0.29, 0),
            Sfx::Ring => {
                self.voice(1050., 1500., 0.13, 0., 0.20, 2);
                self.voice(1567., 1650., 0.19, 0.035, 0.15, 2);
            }
            Sfx::Spring => self.voice(175., 850., 0.36, 0., 0.32, 3),
            Sfx::Charge => self.voice(110., 580., 0.23, 0., 0.29, 1),
            Sfx::Dash => self.voice(410., 125., 0.27, 0., 0.37, 3),
            Sfx::Damage => {
                self.voice(490., 105., 0.48, 0., 0.38, 1);
                self.voice(160., 85., 0.34, 0., 0.21, 0);
            }
            Sfx::Lose => {
                for (i, n) in [60, 57, 53, 48].into_iter().enumerate() {
                    self.voice(note(n), note(n - 2), 0.27, i as f32 * 0.14, 0.37, 0);
                }
            }
            Sfx::Win => {
                for (i, n) in [60, 64, 67, 72, 76, 79, 84].into_iter().enumerate() {
                    self.voice(note(n), note(n), 0.63, i as f32 * 0.09, 0.24, 3);
                }
            }
            Sfx::Flag => {
                self.voice(630., 785., 0.16, 0., 0.22, 2);
                self.voice(905., 1015., 0.25, 0.11, 0.18, 3);
            }
            Sfx::Crystal => {
                for (i, n) in [72, 77, 81, 89].into_iter().enumerate() {
                    self.voice(note(n), note(n), 0.4, i as f32 * 0.07, 0.28, 2);
                }
            }
            Sfx::Boost => self.voice(130., 714., 0.24, 0., 0.29, 3),
            Sfx::Transform => {
                for (i, n) in [53, 60, 65, 69, 72, 77, 81].into_iter().enumerate() {
                    self.voice(note(n), note(n + 4), 0.56, i as f32 * 0.064, 0.19, 3);
                }
            }
            Sfx::Strike(light) => {
                self.voice(if light { 297. } else { 175. }, 60., 0.18, 0., 0.35, 3);
                self.voice(600., 122., 0.12, 0.035, 0.22, 2);
            }
            Sfx::Warning => self.voice(285., 481., 0.27, 0., 0.18, 3),
            Sfx::Hit => self.voice(215., 65., 0.25, 0., 0.38, 3),
            Sfx::Power(i) => {
                let f = [210., 340., 765., 122., 410., 83., 590., 145., 275.][i];
                let t = [520., 167., 1220., 251., 620., 42., 155., 70., 920.][i];
                let second = [720., 750., 1500., 410., 915., 310., 1670., 340., 1100.][i];
                self.voice(f, t, 0.22 + i as f32 * 0.025, 0., 0.31, (i % 4) as u8);
                self.voice(
                    second,
                    second * 0.7,
                    0.21,
                    0.045 + i as f32 * 0.005,
                    0.21,
                    ((i + 2) % 4) as u8,
                );
                if i == 5 {
                    self.voice(62., 47., 0.75, 0.1, 0.38, 1);
                }
            }
        }
    }
    pub fn render(&mut self, output: &mut [i16]) {
        let menu = self.index == 25;
        let boss = self.index == 26;
        let track = if menu { 7 } else { self.index };
        let rhythm = (RATE * 60
            / (if menu {
                106
            } else if boss {
                158
            } else {
                116 + track as i32 * 13 % 45
            })
            / 4) as u64;
        let motif = &MELODY[if boss { 4 } else { track % 8 }];
        let root = if menu {
            57
        } else if boss {
            49
        } else {
            53 + (track as i8 * 5) % 12
        };
        let music = self.music as f32 * 0.0051;
        let sfx = self.sfx as f32 * 0.006;
        let dt = 1. / RATE as f32;
        let mut step = u64::MAX;
        let mut freqs = [0.; 3];
        for out in output {
            let s = self.sample / rhythm;
            let t = (self.sample % rhythm) as f32 / rhythm as f32;
            if s != step {
                step = s;
                let trans = [0, 0, 3, 5][((s / 16) % 4) as usize];
                let chord = [0, 5, -2, 3][((s / 8) % 4) as usize];
                let pitch = root + trans + motif[((s + ((s / 64) % 2) * 4) % 16) as usize];
                freqs = [
                    note(pitch),
                    note(root - 17 + chord + if s % 8 >= 6 { 7 } else { 0 }),
                    note(root - 5 + chord + if s % 4 < 2 { 7 } else { 12 }),
                ];
            }
            let mut value = 0.;
            for (phase, f) in self.phases.iter_mut().zip(freqs) {
                *phase = (*phase + f * dt).fract();
            }
            let lead = (1. - t).powi(2) * if s % 8 == 5 { 0.04 } else { 0.18 };
            value += music
                * (wave(self.phases[0], if menu { 3 } else { 0 }) * lead
                    + wave(self.phases[1], 0) * 0.24 * (1. - t * 0.47)
                    + wave(self.phases[2], 2) * 0.12 * (1. - t));
            self.noise = self.noise.wrapping_mul(1664525).wrapping_add(1013904223);
            let drum = ((self.noise >> 16) as f32 / 32768.) - 1.;
            if !menu {
                if s % 8 == 0 || s % 8 == 3 {
                    value += music * (t * TAU * 8. - t * t * 9.).sin() * (1. - t).powi(5) * 0.25;
                }
                if s % 4 == 2 {
                    value += music * drum * (1. - t).powi(5) * 0.18;
                } else if s % 2 == 1 {
                    value += music * drum * (1. - t).powi(9) * 0.075;
                }
            }
            for v in &mut self.voices {
                if v.delay > 0. {
                    v.delay -= dt;
                    continue;
                }
                if v.life <= 0. {
                    continue;
                }
                let a = v.life / v.max;
                v.phase = (v.phase + (v.target + (v.f - v.target) * a) * dt).fract();
                value +=
                    sfx * wave(v.phase, v.kind) * a * v.amp * ((v.max - v.life) * 620.).min(1.);
                v.life -= dt;
            }
            self.sample += 1;
            *out = (value.clamp(-0.95, 0.95) * 32767.) as i16;
        }
        self.voices.retain(|v| v.life > 0.);
    }
}
