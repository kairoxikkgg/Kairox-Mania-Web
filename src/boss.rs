use crate::{
    game::Shot,
    math::{R, V, mix, r, v},
};
use std::f32::consts::{PI, TAU};

pub const DOCTOR: &str = "DOKTOR ŻARN";
pub const ENCOUNTER_COUNT: usize = 13;

#[derive(Clone, Copy)]
pub enum Pattern {
    Curtain,
    Press,
    Hail,
    Orbit,
    Tide,
    Mirrors,
    Laser,
    Rail,
    Claws,
    Furnace,
    Vacuum,
    Clock,
    Reactor,
}

pub struct Encounter {
    pub act: usize,
    pub name: &'static str,
    pub hint: &'static str,
    pub accent: u32,
    pub hp: i8,
    pub pattern: Pattern,
}

use Pattern::*;
pub static ENCOUNTERS: [Encounter; ENCOUNTER_COUNT] = [
    Encounter {
        act: 3,
        name: "Kurtyna iskier",
        hint: "Wskocz między salwy, gdy rdzeń świeci.",
        accent: 0xffaa62,
        hp: 5,
        pattern: Curtain,
    },
    Encounter {
        act: 11,
        name: "Prasa magnetyczna",
        hint: "Zejdź z wyznaczonego pola przed uderzeniem.",
        accent: 0xf5da69,
        hp: 5,
        pattern: Press,
    },
    Encounter {
        act: 19,
        name: "Grad nad wieżami",
        hint: "Obserwuj znaczniki spadającego lodu.",
        accent: 0x99e6ff,
        hp: 5,
        pattern: Hail,
    },
    Encounter {
        act: 27,
        name: "Orbita odłamków",
        hint: "Zbliż się po wystrzeleniu pierścienia pocisków.",
        accent: 0xfba4eb,
        hp: 6,
        pattern: Orbit,
    },
    Encounter {
        act: 35,
        name: "Wirnik przypływu",
        hint: "Przeskocz falę biegnącą po arenie.",
        accent: 0x7cf2d5,
        hp: 6,
        pattern: Tide,
    },
    Encounter {
        act: 43,
        name: "Szybowiec luster",
        hint: "Szukaj maszyny z jasnym rdzeniem.",
        accent: 0xbecbff,
        hp: 6,
        pattern: Mirrors,
    },
    Encounter {
        act: 51,
        name: "Sito jonowe",
        hint: "Użyj platformy, by ominąć wiązkę.",
        accent: 0xf4ee78,
        hp: 7,
        pattern: Laser,
    },
    Encounter {
        act: 59,
        name: "Szyna grawitacji",
        hint: "Przeczekaj krzyżujące się salwy.",
        accent: 0xa6ff92,
        hp: 7,
        pattern: Rail,
    },
    Encounter {
        act: 67,
        name: "Kleszcze bazaltu",
        hint: "Środek areny daje miejsce na unik.",
        accent: 0xfc9d8d,
        hp: 7,
        pattern: Claws,
    },
    Encounter {
        act: 75,
        name: "Kocioł Rdzawy",
        hint: "Omijaj nagrzewające się dysze.",
        accent: 0xffad73,
        hp: 7,
        pattern: Furnace,
    },
    Encounter {
        act: 83,
        name: "Kolektor próżni",
        hint: "Zostań na ziemi podczas wciągania.",
        accent: 0xd0a5ff,
        hp: 8,
        pattern: Vacuum,
    },
    Encounter {
        act: 91,
        name: "Paradoks zegara",
        hint: "Atakuj po skoku maszyny w czasie.",
        accent: 0x83eff7,
        hp: 8,
        pattern: Clock,
    },
    Encounter {
        act: 99,
        name: "Reaktor Zera",
        hint: "Reaktor zmienia broń wraz z utratą pancerza.",
        accent: 0xffda80,
        hp: 9,
        pattern: Reactor,
    },
];

#[derive(Clone, Copy)]
pub struct Strike {
    pub area: R,
    pub delay: f32,
    pub duration: f32,
    pub color: u32,
    pub speed: f32,
}

pub struct Boss {
    pub p: V,
    pub hp: i8,
    pub max: i8,
    pub time: f32,
    pub hit: f32,
    pub freeze: f32,
    pub engaged: bool,
    pub duel: bool,
    pub encounter: Option<&'static Encounter>,
    pub strikes: Vec<Strike>,
    pub mirage: Option<V>,
    variant: u8,
    target: f32,
}

impl Boss {
    pub fn new(id: usize, a: R) -> Self {
        let encounter = ENCOUNTERS.iter().find(|e| e.act == id);
        let hp = encounter.map_or(4 + (id / 20) as i8, |e| e.hp);
        Self {
            p: v(a.x + a.w * 0.66, 215.),
            hp,
            max: hp,
            time: 0.,
            hit: 0.,
            freeze: 0.,
            engaged: false,
            duel: false,
            encounter,
            strikes: Vec::new(),
            mirage: None,
            variant: (id / 4 % 5) as u8,
            target: a.x + a.w * 0.5,
        }
    }

    pub fn sparring(arena: R) -> Self {
        let mut rival = Self::new(3, arena);
        rival.encounter = None;
        rival.p = v(arena.x + arena.w * 0.76, 259.);
        rival.hp = 6;
        rival.max = 6;
        rival.duel = true;
        rival
    }

    pub fn vulnerable(&self) -> bool {
        if self.freeze > 0. {
            return true;
        }
        if self.duel {
            return self.time % 2.7 > 1.25;
        }
        self.time.fract() >= if self.encounter.is_some() { 0.25 } else { 0.35 }
    }

    pub fn name(&self, guardian: &'static str) -> &'static str {
        if self.duel {
            "Kairox"
        } else {
            self.encounter.map_or(guardian, |e| e.name)
        }
    }

    fn cycle(old: f32, now: f32, period: f32, phase: f32) -> bool {
        ((old + phase) / period).floor() != ((now + phase) / period).floor()
    }

    fn fan(shots: &mut Vec<Shot>, pos: V, aim: V, n: usize, spread: f32, speed: f32) {
        for j in 0..n {
            let t = (j as f32 - (n - 1) as f32 * 0.5) * spread;
            let (s, c) = t.sin_cos();
            shots.push(Shot {
                p: pos,
                vel: v(aim.x * c - aim.y * s, aim.x * s + aim.y * c) * speed,
                life: 2.35,
            });
        }
    }

    fn orb(shots: &mut Vec<Shot>, pos: V, vel: V) {
        shots.push(Shot {
            p: pos,
            vel,
            life: 2.15,
        });
    }

    fn strike(&mut self, area: R, delay: f32, duration: f32, speed: f32) {
        if self.strikes.len() < 14 {
            self.strikes.push(Strike {
                area,
                delay,
                duration,
                speed,
                color: self.encounter.map_or(0xff926b, |e| e.accent),
            });
        }
    }

    pub fn tick(&mut self, a: R, p: V, dt: f32, slow: bool, shots: &mut Vec<Shot>) -> V {
        let rate = if slow { 0.26 } else { 1. };
        self.hit = (self.hit - dt).max(0.);
        self.freeze = (self.freeze - dt).max(0.);
        for s in &mut self.strikes {
            if s.delay > 0. {
                s.delay -= dt * rate;
            } else {
                s.duration -= dt * rate;
                s.area.x += s.speed * rate;
            }
        }
        self.strikes.retain(|s| s.duration > 0.);
        if self.freeze > 0. {
            return V::default();
        }
        let old = self.time;
        self.time += dt * rate;
        self.mirage = None;
        let t = self.time;
        let center = a.x + a.w * 0.5;
        if self.duel {
            let phase = t % 2.7;
            if phase < 0.52 {
                self.target = p.x.clamp(a.x + 29., a.x + a.w - 29.);
                self.p.x = mix(self.p.x, self.target, dt * rate * 1.32);
            } else if phase > 0.87 && phase < 1.25 {
                self.p.x = mix(self.p.x, self.target, dt * rate * 9.6);
            } else if phase > 1.78 {
                let retreat = (self.p.x - p.x).signum() * 0.47 * rate;
                self.p.x = (self.p.x + retreat).clamp(a.x + 28., a.x + a.w - 28.);
            }
            self.p.y = if (1.28..1.86).contains(&phase) {
                260. - ((phase - 1.28) / 0.58 * PI).sin() * 44.
            } else {
                260.
            };
            if !slow && Self::cycle(old, t, 2.7, 2.18) {
                let left = self.p.x.min(self.target) - 12.;
                let span = (self.p.x - self.target).abs() + 24.;
                self.strike(r(left, 241., span, 29.), 0.34, 0.19, 0.);
            }
            return V::default();
        }
        let low = (t * PI).cos() * 0.5 + 0.5;
        self.p = v(center + (t * 1.85).sin() * 92., 245. - low * 44.);
        let n = (t / 2.7).floor();
        let sign = if n as i32 % 2 == 0 { 1. } else { -1. };
        let target = p.x.clamp(a.x + 38., a.x + a.w - 38.);
        let event = |period, phase| Self::cycle(old, t, period, phase) && !slow;
        let Some(spec) = self.encounter else {
            self.p.x = center
                + (t * 1.94).sin()
                    * if self.variant == 1 || self.variant == 4 {
                        110.
                    } else {
                        80.
                    };
            self.p.y -= (self.variant as f32 * 7.) * low;
            if self.variant == 3 {
                self.p.y += (t * 5.9).sin() * 15.;
            }
            if event(1.28, 0.) {
                Self::fan(
                    shots,
                    self.p,
                    (p - self.p).unit(),
                    if self.variant == 2 || self.variant == 4 {
                        3
                    } else {
                        1
                    },
                    0.24,
                    2.55,
                );
            }
            return V::default();
        };

        match spec.pattern {
            Curtain => {
                if event(1.8, 0.12) {
                    Self::fan(shots, self.p, (p - self.p).unit(), 4, 0.31, 2.15);
                }
            }
            Press => {
                let phase = (t % 2.5) / 2.5;
                if phase < 0.27 {
                    self.target = target;
                }
                self.p.x = self.target;
                self.p.y = if phase < 0.4 {
                    195.
                } else if phase < 0.57 {
                    mix(195., 245., (phase - 0.4) / 0.17)
                } else {
                    mix(245., 198., (phase - 0.57) / 0.43)
                };
                if event(2.5, 2.5 * 0.72) {
                    self.strike(r(self.target - 25., 223., 50., 47.), 0.62, 0.23, 0.);
                }
                if event(2.5, 2.5 * 0.42) {
                    for dir in [-1., 1.] {
                        Self::orb(shots, v(self.target, 255.), v(dir * 3.0, 0.));
                    }
                }
            }
            Hail => {
                self.p.y = 224. + (t * 2.9).sin() * 17.;
                if event(2.65, 0.2) {
                    for (j, dx) in [-73., 0., 73.].into_iter().enumerate() {
                        let x = (target + dx).clamp(a.x + 15., a.x + a.w - 15.);
                        self.strike(r(x - 11., 80., 22., 190.), 0.53 + j as f32 * 0.16, 0.19, 0.);
                    }
                }
            }
            Orbit => {
                self.p.x = center + (t * 1.36).cos() * 83.;
                self.p.y = 221. + (t * 2.6).sin() * 21.;
                if event(2.3, 0.27) {
                    for j in 0..9 {
                        let a = j as f32 * TAU / 9. + t * 0.75;
                        Self::orb(shots, self.p, v(a.cos(), a.sin()) * 2.45);
                    }
                }
            }
            Tide => {
                self.p.x = center + (t * 1.4).sin() * 111.;
                self.p.y = 233. - (t * 4.1).sin().abs() * 28.;
                if event(2.15, 0.22) {
                    let start = if sign > 0. {
                        a.x + 14.
                    } else {
                        a.x + a.w - 50.
                    };
                    self.strike(r(start, 242., 36., 28.), 0.54, 1.3, sign * 4.35);
                }
            }
            Mirrors => {
                let mirror = v(center * 2. - self.p.x, self.p.y + (t * 5.).sin() * 10.);
                self.mirage = Some(mirror);
                if event(2.05, 0.28) {
                    Self::fan(shots, self.p, (p - self.p).unit(), 2, 0.46, 2.65);
                    Self::fan(shots, mirror, (p - mirror).unit(), 1, 0., 2.2);
                }
            }
            Laser => {
                self.p.y = 216. + (t * 2.7).sin() * 22.;
                if event(2.7, 0.15) {
                    self.strike(
                        r(
                            a.x + 6.,
                            if sign > 0. { 246. } else { 205. },
                            a.w - 12.,
                            11.,
                        ),
                        0.72,
                        0.32,
                        0.,
                    );
                }
            }
            Rail => {
                self.p.x = center + (t * 1.7).sin() * 112.;
                self.p.y = if (t * 2.4).cos() > 0. { 219. } else { 246. };
                if event(2.0, 0.1) {
                    for y in [222., 252.] {
                        Self::orb(shots, v(a.x + 18., y), v(3.35, 0.));
                        Self::orb(shots, v(a.x + a.w - 18., y - 13.), v(-3.35, 0.));
                    }
                }
            }
            Claws => {
                self.p.x = center + sign * (44. + (t * 2.9).sin() * 37.);
                self.p.y = 222. + (t * 3.2).sin() * 20.;
                if event(2.7, 0.) {
                    self.strike(r(a.x + 16., 220., 74., 50.), 0.58, 0.58, 1.33);
                    self.strike(r(a.x + a.w - 90., 220., 74., 50.), 0.58, 0.58, -1.33);
                }
            }
            Furnace => {
                self.p.x = center + (t * 2.1).sin() * 76.;
                if event(2.25, 0.18) {
                    let offset = if sign > 0. { 28. } else { 62. };
                    for j in 0..4 {
                        self.strike(
                            r(a.x + offset + j as f32 * 67., 156., 22., 114.),
                            0.5 + j as f32 * 0.15,
                            0.27,
                            0.,
                        );
                    }
                }
            }
            Vacuum => {
                let phase = t % 3.1;
                self.p.x = center + (t * 1.9).cos() * 84.;
                self.p.y = 227. + (t * 2.).cos() * 16.;
                if event(3.1, 1.3) {
                    Self::fan(shots, self.p, (p - self.p).unit(), 5, 0.24, 2.9);
                }
                if phase > 0.72
                    && phase < 1.8
                    && !slow
                    && p.y < 248.
                    && (p - self.p).len2() < 150. * 150.
                {
                    return (self.p - p).unit() * 0.13;
                }
            }
            Clock => {
                let phase = t % 2.7;
                let from = center - sign * 94.;
                let to = center + sign * 94.;
                self.p.x = if phase < 1.04 { from } else { to };
                self.p.y = 238. - (phase * 3.2).sin().abs() * 31.;
                if phase > 0.46 && phase < 1.04 {
                    self.mirage = Some(v(to, self.p.y));
                }
                if event(2.7, 2.7 - 1.04) {
                    Self::fan(shots, self.p, (p - self.p).unit(), 3, 0.39, 3.);
                }
            }
            Reactor => {
                let phase = (self.max - self.hp) / 3;
                self.p.x = center + (t * (1.6 + phase as f32 * 0.35)).sin() * 108.;
                self.p.y = 243. - (t * 2.7).cos().abs() * (25. + phase as f32 * 7.);
                if event(2.35 - phase as f32 * 0.2, 0.15) {
                    match phase {
                        0 => Self::fan(shots, self.p, (p - self.p).unit(), 5, 0.27, 2.55),
                        1 => {
                            self.strike(r(target - 14., 98., 28., 172.), 0.61, 0.25, 0.);
                            self.strike(r(a.x + 7., 244., a.w - 14., 12.), 1.01, 0.23, 0.);
                        }
                        _ => {
                            for j in 0..10 {
                                let a = j as f32 * TAU / 10. + t * 0.45;
                                Self::orb(shots, self.p, v(a.cos(), a.sin()) * 2.8);
                            }
                            self.strike(r(target - 18., 165., 36., 105.), 0.62, 0.31, 0.);
                        }
                    }
                }
            }
        }
        V::default()
    }
}
