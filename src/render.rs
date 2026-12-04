use crate::hero::{EMERALD_COLORS, Hero};
use crate::{
    boss::DOCTOR,
    boss_art::{danger_zone, machine},
};
use crate::{
    game::{POWER_DESC, POWER_NAMES, POWER_TINT, Pose, Run},
    level::{BlockKind, WORLD, ZONES, Zone},
    math::{hash, v},
};
use std::f32::consts::PI;

pub const W: usize = 640;
pub const H: usize = 360;
pub const INK: u32 = 0x10182c;
pub const WHITE: u32 = 0xf3f4e9;
pub const MINT: u32 = 0xc9ff9a;
pub const GOLD: u32 = 0xffdc79;
pub const MUTED: u32 = 0xa8bfd5;
pub const DARK: u32 = 0x14233d;

#[derive(Clone, Copy)]
pub enum Font {
    Small,
    Medium,
    Large,
    Logo,
}
const CHARS: &str = "ĄĆĘŁŃÓŚŹŻąćęłńóśźż→←";
impl Font {
    fn atlas(self) -> (&'static [u8], &'static [u8], usize) {
        match self {
            Self::Small => (
                include_bytes!("../assets/small.bin"),
                include_bytes!("../assets/small_width.bin"),
                15,
            ),
            Self::Medium => (
                include_bytes!("../assets/medium.bin"),
                include_bytes!("../assets/medium_width.bin"),
                21,
            ),
            Self::Large => (
                include_bytes!("../assets/large.bin"),
                include_bytes!("../assets/large_width.bin"),
                30,
            ),
            Self::Logo => (
                include_bytes!("../assets/logo.bin"),
                include_bytes!("../assets/logo_width.bin"),
                54,
            ),
        }
    }
}
pub use Font::{Large, Logo, Medium, Small};

pub fn blend(a: u32, b: u32, t: u32) -> u32 {
    let rb = (((a & 0xff00ff) * (256 - t) + (b & 0xff00ff) * t) >> 8) & 0xff00ff;
    let g = (((a & 0x00ff00) * (256 - t) + (b & 0x00ff00) * t) >> 8) & 0x00ff00;
    rb | g
}
fn glyph_index(ch: char) -> usize {
    if (' '..='~').contains(&ch) {
        ch as usize - 32
    } else {
        CHARS.chars().position(|c| c == ch).map_or(31, |i| i + 95)
    }
}

pub struct Canvas {
    pub pixels: Vec<u32>,
}
impl Canvas {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; W * H],
        }
    }
    pub fn dot(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
            self.pixels[y as usize * W + x as usize] = c;
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (left, right) = (
            x.clamp(0, W as i32) as usize,
            (x + w).clamp(0, W as i32) as usize,
        );
        let (top, bottom) = (
            y.clamp(0, H as i32) as usize,
            (y + h).clamp(0, H as i32) as usize,
        );
        if left >= right {
            return;
        }
        for yy in top..bottom {
            self.pixels[yy * W + left..yy * W + right].fill(c);
        }
    }
    pub fn tint(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
        let (left, right) = (
            x.clamp(0, W as i32) as usize,
            (x + w).clamp(0, W as i32) as usize,
        );
        let (top, bottom) = (
            y.clamp(0, H as i32) as usize,
            (y + h).clamp(0, H as i32) as usize,
        );
        if left >= right {
            return;
        }
        for yy in top..bottom {
            for p in &mut self.pixels[yy * W + left..yy * W + right] {
                *p = blend(*p, c, a);
            }
        }
    }
    pub fn line(&mut self, mut x: i32, mut y: i32, xx: i32, yy: i32, color: u32) {
        let dx = (xx - x).abs();
        let sx = if x < xx { 1 } else { -1 };
        let dy = -(yy - y).abs();
        let sy = if y < yy { 1 } else { -1 };
        let mut e = dx + dy;
        loop {
            self.dot(x, y, color);
            if x == xx && y == yy {
                break;
            }
            let error = e * 2;
            if error >= dy {
                e += dy;
                x += sx;
            }
            if error <= dx {
                e += dx;
                y += sy;
            }
        }
    }
    pub fn triangle(&mut self, points: [(i32, i32); 3], c: u32) {
        self.poly(&points, c);
    }
    pub fn poly(&mut self, points: &[(i32, i32)], c: u32) {
        let y0 = points.iter().map(|p| p.1).min().unwrap_or(0).max(0);
        let y1 = points
            .iter()
            .map(|p| p.1)
            .max()
            .unwrap_or(0)
            .min(H as i32 - 1);
        let mut hits = [0i32; 24];
        for y in y0..=y1 {
            let mut n = 0;
            for i in 0..points.len() {
                let (x0, y0) = points[i];
                let (x1, y1) = points[(i + 1) % points.len()];
                if n < hits.len() && ((y0 <= y && y1 > y) || (y1 <= y && y0 > y)) {
                    hits[n] = x0 + (x1 - x0) * (y - y0) / (y1 - y0);
                    n += 1;
                }
            }
            hits[..n].sort_unstable();
            for pair in hits[..n].chunks_exact(2) {
                self.rect(pair[0], y, pair[1] - pair[0] + 1, 1, c);
            }
        }
    }
    pub fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, c: u32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for j in -ry..=ry {
            let px = (rx as f32 * (1. - (j as f32 / ry as f32).powi(2)).sqrt()) as i32;
            self.rect(x - px, y + j, px * 2 + 1, 1, c);
        }
    }
    pub fn circle(&mut self, x: i32, y: i32, rad: i32, color: u32) {
        if rad < 1 {
            return;
        }
        let (mut dx, mut dy, mut e) = (rad, 0, 1 - rad);
        while dx >= dy {
            for (a, b) in [(dx, dy), (dy, dx)] {
                self.dot(x + a, y + b, color);
                self.dot(x + a, y - b, color);
                self.dot(x - a, y + b, color);
                self.dot(x - a, y - b, color);
            }
            dy += 1;
            if e < 0 {
                e += 2 * dy + 1;
            } else {
                dx -= 1;
                e += 2 * (dy - dx) + 1;
            }
        }
    }
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, edge: u32) {
        self.rect(x + 6, y, w - 12, 1, edge);
        self.rect(x + 2, y + 1, w - 4, h - 2, c);
        self.rect(x, y + 5, w, h - 10, c);
        self.rect(x + 6, y + h - 1, w - 12, 1, blend(c, edge, 96));
        self.line(x + 2, y + 3, x + 6, y, edge);
        self.line(x + w - 6, y, x + w - 2, y + 3, edge);
    }
    pub fn measure(&self, s: &str, f: Font) -> i32 {
        let (_, widths, _) = f.atlas();
        s.chars().map(|ch| widths[glyph_index(ch)] as i32).sum()
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, font: Font, color: u32) {
        self.type_fill(x, y, s, font, |_| color);
    }
    fn type_fill(&mut self, mut x: i32, y: i32, s: &str, font: Font, paint: impl Fn(usize) -> u32) {
        let (atlas, widths, dim) = font.atlas();
        for ch in s.chars() {
            let g = glyph_index(ch);
            let base = g * dim * dim;
            for yy in 0..dim {
                let dy = y + yy as i32;
                if !(0..H as i32).contains(&dy) {
                    continue;
                }
                let color = paint(yy);
                for xx in 0..dim {
                    let dx = x + xx as i32;
                    if !(0..W as i32).contains(&dx) {
                        continue;
                    }
                    let alpha = atlas[base + yy * dim + xx] as u32;
                    if alpha > 5 {
                        let p = &mut self.pixels[dy as usize * W + dx as usize];
                        *p = if alpha > 246 {
                            color
                        } else {
                            blend(*p, color, alpha)
                        };
                    }
                }
            }
            x += widths[g] as i32;
        }
    }
    pub fn centered(&mut self, x: i32, y: i32, s: &str, font: Font, color: u32) {
        self.text(x - self.measure(s, font) / 2, y, s, font, color);
    }
    pub fn right(&mut self, x: i32, y: i32, s: &str, font: Font, color: u32) {
        self.text(x - self.measure(s, font), y, s, font, color);
    }
    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, focus: bool) {
        let bg = if focus { 0xd2fc91 } else { 0x1b3353 };
        let fg = if focus { 0x192632 } else { WHITE };
        self.panel(x, y, w, h, bg, if focus { 0xf0ffd2 } else { 0x3b5575 });
        self.text(x + 13, y + (h - 21) / 2, label, Medium, fg);
        if focus {
            self.triangle(
                [
                    (x + w - 20, y + h / 2 - 4),
                    (x + w - 13, y + h / 2),
                    (x + w - 20, y + h / 2 + 4),
                ],
                fg,
            );
        }
    }
    pub fn dump(&self, path: &str) -> std::io::Result<()> {
        use std::io::Write;
        let mut out = std::fs::File::create(path)?;
        writeln!(out, "P6\n{W} {H}\n255")?;
        let bytes: Vec<_> = self
            .pixels
            .iter()
            .flat_map(|&c| [(c >> 16) as u8, (c >> 8) as u8, c as u8])
            .collect();
        out.write_all(&bytes)
    }
}

const FRAMES: [usize; 26] = [
    4, 6, 8, 8, 6, 6, 8, 6, 2, 4, 8, 6, 4, 6, 6, 4, 4, 4, 4, 4, 4, 4, 4, 4, 6, 6,
];
const SHEET_BYTES: usize = include_bytes!("../assets/heroes.bin").len() / 6;

pub fn sprite(
    c: &mut Canvas,
    x: f32,
    y: f32,
    pose: Pose,
    t: f32,
    face: f32,
    angle: f32,
    s: i32,
    ghost: bool,
    look: usize,
    second: bool,
) {
    let (p, rate) = match pose {
        Pose::Idle => (0, 0.65),
        Pose::Walk => (1, 2.5),
        Pose::Run => (2, 3.4),
        Pose::Sprint => (3, 4.),
        Pose::Jump => (4, 3.3),
        Pose::Roll => (5, 4.6),
        Pose::Charge => (6, 6.),
        Pose::Wait => (7, 1.8),
        Pose::Crouch => (8, 1.2),
        Pose::Brake => (9, 3.),
        Pose::Fly => (10, 3.4),
        Pose::Swim => (11, 2.8),
        Pose::Hurt => (12, 2.),
        Pose::Dead => (13, 3.0),
        Pose::Win => (14, 1.2),
        Pose::Cast(i) => (15 + i, 2.1),
        Pose::Strike => (24, 25.),
        Pose::Transform => (25, 11.),
    };
    let stride = 42 * 44;
    let n = FRAMES[..p].iter().sum::<usize>() + (t * rate) as usize % FRAMES[p];
    let offset = look * SHEET_BYTES + n * stride;
    let data = &include_bytes!("../assets/heroes.bin")[offset..offset + stride];
    let palette = |i: u8| {
        let k = look * 69 + (i as usize - 1) * 3;
        let p = include_bytes!("../assets/hero_palettes.bin");
        u32::from_be_bytes([0, p[k], p[k + 1], p[k + 2]])
    };
    let color = |i: u8| {
        if second && (2..=7).contains(&i) {
            [0x233251, 0x314d78, 0x3c70be, 0x58afe4, 0x95e7ef, 0xddfffa][i as usize - 2]
        } else {
            palette(i)
        }
    };
    let (sn, cs) = angle.sin_cos();
    let pivot_y = if matches!(pose, Pose::Jump | Pose::Roll) {
        28.
    } else {
        31.
    };
    if angle.abs() < 0.012 {
        for (i, &col) in data.iter().enumerate() {
            if col > 0 && (!ghost || (i + (t * 10.) as usize).is_multiple_of(3)) {
                let dx = (i % 42) as i32 - 21;
                let dy = (i / 42) as i32 - pivot_y as i32;
                c.rect(
                    x as i32 + dx * s * face as i32,
                    y as i32 + dy * s,
                    s,
                    s,
                    if ghost {
                        blend(color(col), 0xb6a9ff, 125)
                    } else {
                        color(col)
                    },
                );
            }
        }
    } else {
        // Inverse mapping keeps rotated poses free of sampling holes.
        for py in -40i32..=40 {
            for px in -40..=40 {
                let sx = ((px as f32 * cs + py as f32 * sn) * face + 21.).round() as usize;
                let sy = (-px as f32 * sn + py as f32 * cs + pivot_y).round() as usize;
                if sx >= 42
                    || sy >= 44
                    || ((px as f32 * cs + py as f32 * sn) * face + 21.) < 0.
                    || (-px as f32 * sn + py as f32 * cs + pivot_y) < 0.
                {
                    continue;
                }
                let col = data[sy * 42 + sx];
                if col > 0 && (!ghost || (px + py).rem_euclid(3) == 0) {
                    c.rect(x as i32 + px * s, y as i32 + py * s, s, s, color(col));
                }
            }
        }
    }
}

pub fn hero_art(c: &mut Canvas, hero: Hero, transformed: bool, x: i32, y: i32, height: i32) {
    const CW: usize = 112;
    const CH: usize = 136;
    let index = hero.atlas(transformed) * CW * CH * 4;
    let data = include_bytes!("../assets/hero_cards.bin");
    let w = height * CW as i32 / CH as i32;
    for dy in 0..height {
        let yy = y + dy;
        if !(0..H as i32).contains(&yy) {
            continue;
        }
        let row = index + (dy * CH as i32 / height) as usize * CW * 4;
        for dx in 0..w {
            let xx = x + dx;
            if !(0..W as i32).contains(&xx) {
                continue;
            }
            let i = row + (dx * CW as i32 / w) as usize * 4;
            let opacity = data[i + 3] as u32;
            if opacity > 28 {
                let color = u32::from_be_bytes([0, data[i], data[i + 1], data[i + 2]]);
                let pixel = &mut c.pixels[yy as usize * W + xx as usize];
                *pixel = if opacity > 242 {
                    color
                } else {
                    blend(*pixel, color, opacity)
                };
            }
        }
    }
}

fn crest(c: &mut Canvas, x: i32, y: i32, detail: bool) {
    let navy = 0x102443;
    for d in [-1, 1] {
        let point = |dx, dy| (x + d * dx, y + dy);
        c.poly(
            &[
                point(58, -45),
                point(190, -71),
                point(167, -44),
                point(177, -42),
                point(146, -10),
                point(151, -10),
                point(119, 24),
                point(61, 42),
            ],
            navy,
        );
        c.poly(
            &[
                point(65, -42),
                point(181, -65),
                point(155, -40),
                point(125, -25),
                point(164, -37),
                point(136, -11),
                point(107, 2),
                point(140, -4),
                point(113, 20),
                point(65, 35),
            ],
            0xc2e4ec,
        );
        c.poly(
            &[
                point(72, -42),
                point(180, -65),
                point(153, -47),
                point(104, -31),
                point(152, -48),
                point(135, -31),
                point(82, -4),
            ],
            0xf1fbf5,
        );
        c.poly(
            &[point(70, 0), point(136, -9), point(115, 9), point(73, 33)],
            0x7ba8cf,
        );
        c.line(x + d * 125, y + 1, x + d * 78, y + 13, 0xecf8ef);
    }
    let shape = [
        (x, y - 96),
        (x + 86, y - 53),
        (x + 101, y + 34),
        (x + 56, y + 81),
        (x, y + 96),
        (x - 56, y + 81),
        (x - 101, y + 34),
        (x - 86, y - 53),
    ];
    c.poly(&shape, navy);
    c.poly(
        &[
            (x, y - 91),
            (x + 80, y - 50),
            (x + 95, y + 32),
            (x + 51, y + 76),
            (x, y + 90),
            (x - 51, y + 76),
            (x - 95, y + 32),
            (x - 80, y - 50),
        ],
        0xeab45c,
    );
    c.poly(
        &[
            (x, y - 86),
            (x + 75, y - 47),
            (x + 89, y + 30),
            (x + 47, y + 71),
            (x, y + 83),
            (x - 47, y + 71),
            (x - 89, y + 30),
            (x - 75, y - 47),
        ],
        0x37598a,
    );
    c.poly(
        &[
            (x, y - 77),
            (x + 68, y - 39),
            (x + 79, y + 28),
            (x + 43, y + 65),
            (x, y + 78),
            (x - 43, y + 65),
            (x - 79, y + 28),
            (x - 68, y - 39),
        ],
        0x0c2341,
    );
    c.line(x - 78, y - 50, x, y - 88, 0xffffc8);
    c.line(x, y - 88, x + 78, y - 50, 0xffdb84);
    if detail {
        for d in [-1, 1] {
            for (dx, dy) in [(64, -31), (72, -8), (76, 19), (53, 42)] {
                let xx = x + d * dx;
                let yy = y + dy;
                c.triangle([(xx - 4, yy), (xx, yy - 5), (xx + 4, yy)], 0xffd984);
                c.triangle([(xx - 4, yy), (xx, yy + 5), (xx + 4, yy)], 0xb18545);
            }
        }
    }
    hero_art(c, Hero::Kairox, false, x - 73, y - 89, 176);
}
pub fn title(c: &mut Canvas, t: f32) {
    let mut z = Zone {
        sky: 0x183b9d,
        haze: 0x75cce7,
        rock: 0x35436c,
        grass: 0x569f52,
        light: 0xe6ffb1,
        ..ZONES[0]
    };
    z.sky = blend(z.sky, 0x1435a0, 44);
    crate::coast::backdrop(c, &z, v(t * 8., 5.), t, true);
    crest(c, 320, 126, true);
    c.poly(
        &[
            (206, 209),
            (434, 209),
            (493, 225),
            (481, 244),
            (502, 266),
            (423, 255),
            (217, 255),
            (139, 266),
            (159, 244),
            (147, 225),
        ],
        0x101d38,
    );
    c.poly(
        &[
            (197, 213),
            (443, 213),
            (487, 228),
            (475, 245),
            (492, 259),
            (425, 247),
            (216, 247),
            (147, 259),
            (165, 245),
            (153, 228),
        ],
        0x9a324a,
    );
    c.poly(
        &[
            (199, 206),
            (221, 197),
            (420, 197),
            (441, 206),
            (432, 246),
            (208, 246),
        ],
        0x66213a,
    );
    c.poly(
        &[
            (204, 207),
            (223, 199),
            (417, 199),
            (436, 207),
            (429, 242),
            (211, 242),
        ],
        0xc1454b,
    );
    c.rect(219, 204, 202, 2, 0xfdd78a);
    let name = "KAIROX";
    let x = 320 - c.measure(name, Logo) / 2;
    for (a, b) in [(-2, 0), (2, 0), (0, -2), (0, 3), (-1, 4), (1, 4)] {
        c.text(x + a, 164 + b, name, Logo, 0x11192c);
    }
    c.type_fill(x, 164, name, Logo, |row| {
        if row < 32 {
            blend(0xf1ffff, 0x99deea, (row as u32 * 5).min(200))
        } else {
            blend(0xffe795, 0xd88d36, ((row - 32) as u32 * 13).min(255))
        }
    });
    c.centered(320, 216, "T H E   H E D G E H O G", Medium, WHITE);
    c.centered(320, 252, "M A N I A", Large, 0x152647);
    c.centered(320, 250, "M A N I A", Large, GOLD);
    for i in 0..10 {
        let h = hash(i * 831 + 811);
        let a = (t * 3. + (h % 32) as f32).sin();
        let x = 125 + (h % 390) as i32;
        let y = 44 + ((h >> 7) % 123) as i32;
        if a > 0.42 {
            c.rect(x - 2, y, 5, 1, 0xdef6eb);
            c.rect(x, y - 2, 1, 5, 0xffffff);
        }
    }
    c.panel(
        226,
        300,
        188,
        30,
        0x102643,
        if (t * 3.).sin() > 0. {
            0xcffa94
        } else {
            0xa6d9df
        },
    );
    c.centered(320, 306, "NACIŚNIJ START", Medium, WHITE);
    c.centered(320, 338, "ENTER / A", Small, 0xddeff9);
}

pub fn menu_background(c: &mut Canvas, time: f32) {
    crate::menu::backdrop(c, time);
    c.poly(&[(0, 0), (416, 0), (492, 360), (0, 360)], DARK);
    c.poly(&[(416, 0), (483, 0), (559, 360), (492, 360)], 0x253d77);
    c.line(416, 0, 492, 359, 0x667fc0);
    c.line(483, 0, 558, 359, 0xabb5ed);
    c.tint(0, 29, 640, 299, INK, 75);
}

fn ring(c: &mut Canvas, x: i32, y: i32, t: f32, seed: f32) {
    let w = 2 + ((t * 7. + seed).cos().abs() * 4.) as i32;
    c.oval(x, y, w + 1, 8, 0x713d25);
    c.oval(x, y, w, 7, 0xffbc40);
    if w > 2 {
        c.oval(x + 1, y, (w - 2).max(1), 4, 0x95501e);
        c.line(x - w + 1, y - 4, x - w + 1, y + 2, 0xfff2a4);
    } else {
        c.rect(x - 1, y - 5, 1, 9, 0xfff6b8);
    }
    c.rect(x - 1, y - 6, 3, 1, 0xffedab);
    c.dot(x + w - 1, y + 4, 0xffdc70);
}
pub fn diamond(c: &mut Canvas, x: i32, y: i32, n: i32, color: u32) {
    c.poly(
        &[
            (x, y - n - 1),
            (x + n + 1, y),
            (x, y + n + 1),
            (x - n - 1, y),
        ],
        INK,
    );
    c.triangle([(x - n, y), (x, y - n), (x + n, y)], color);
    c.triangle(
        [(x - n, y), (x, y + n), (x + n, y)],
        blend(0x453069, color, 120),
    );
    c.line(x, y - n + 1, x, y + n - 1, blend(color, 0xffffff, 105));
}
pub fn power_icon(c: &mut Canvas, x: i32, y: i32, i: usize, col: u32) {
    let l = |c: &mut Canvas, a, b, j, k| c.line(x + a, y + b, x + j, y + k, col);
    match i {
        0 => {
            l(c, -8, 4, 0, -6);
            l(c, 0, -6, 8, 4);
            l(c, -5, 1, -1, 1);
            l(c, 2, 1, 5, 1);
            l(c, -2, 5, 2, 5);
        }
        1 => {
            c.circle(x, y, 7, col);
            c.oval(x, y, 2, 2, col);
            l(c, -8, 0, -4, 0);
            l(c, 4, 0, 8, 0);
        }
        2 => {
            l(c, 0, -8, 0, 8);
            l(c, -7, -4, 7, 4);
            l(c, -7, 4, 7, -4);
            l(c, 0, -5, -3, -7);
            l(c, 0, 5, 3, 7);
        }
        3 => {
            l(c, 0, -8, 0, 8);
            l(c, -4, -4, 0, -8);
            l(c, 0, -8, 4, -4);
            l(c, -4, 4, 0, 8);
            l(c, 0, 8, 4, 4);
        }
        4 => {
            l(c, -2, -8, -2, 8);
            l(c, 2, -8, 2, 8);
            l(c, -7, 0, 8, 0);
            l(c, 8, 0, 5, -3);
            l(c, 8, 0, 5, 3);
        }
        5 => diamond(c, x, y, 8, col),
        6 => {
            c.circle(x - 4, y, 4, col);
            c.circle(x + 5, y, 4, col);
            l(c, -1, -5, 5, -5);
            l(c, -5, 5, 1, 5);
        }
        7 => {
            c.poly(
                &[
                    (x - 7, y - 2),
                    (x - 3, y - 7),
                    (x + 5, y - 7),
                    (x + 7, y - 2),
                    (x + 5, y + 5),
                    (x - 4, y + 7),
                ],
                col,
            );
            l(c, -4, 5, 5, 3);
        }
        _ => {
            c.poly(
                &[
                    (x - 6, y - 8),
                    (x + 4, y - 8),
                    (x, y - 1),
                    (x + 7, y - 1),
                    (x - 4, y + 9),
                    (x - 1, y + 1),
                    (x - 8, y + 1),
                ],
                col,
            );
        }
    }
}

fn robot(c: &mut Canvas, x: i32, y: i32, kind: u8, t: f32, frozen: bool, hit: bool) {
    let a = if frozen {
        0x80d9ee
    } else if hit {
        0xffeea3
    } else {
        [0xce6f66, 0x998ccc, 0xbb835c][kind as usize]
    };
    c.oval(x, y + 5, 12, 7, INK);
    c.oval(x, y + 3, 11, 6, a);
    c.rect(x - 7, y + 8, 14, 3, 0x273246);
    c.rect(x - 7, y - 2, 15, 5, 0x22324b);
    c.rect(x - 8, y - 5, 17, 3, blend(a, 0xffffff, 74));
    c.rect(x - 5, y, 11, 1, if frozen { 0xe4faff } else { 0xffdc83 });
    if kind == 1 {
        let lift = 2 + (t * 11.).sin().round() as i32;
        c.line(x - 6, y - 5, x - 14, y - 9 - lift, a);
        c.line(x + 7, y - 5, x + 15, y - 9 - lift, a);
        c.rect(x - 15, y - 10 - lift, 7, 2, 0xbef7ee);
        c.rect(x + 9, y - 10 - lift, 7, 2, 0xbef7ee);
    } else {
        let step = (t * 13.).sin() as i32;
        c.rect(x - 9, y + 8 + step, 4, 4, 0x3b4b62);
        c.rect(x + 5, y + 8 - step, 4, 4, 0x3b4b62);
        if kind == 2 {
            c.rect(x - 5, y - 10, 10, 5, a);
            c.rect(x - 9, y - 9, 6, 2, INK);
        }
    }
    if frozen {
        c.polygon_ice(x, y);
    }
}
impl Canvas {
    fn polygon_ice(&mut self, x: i32, y: i32) {
        let points = [
            (x - 14, y + 9),
            (x - 12, y - 7),
            (x - 6, y - 12),
            (x + 10, y - 9),
            (x + 14, y + 7),
            (x + 8, y + 13),
            (x - 7, y + 13),
        ];
        for i in 0..points.len() {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            self.line(a.0, a.1, b.0, b.1, 0xbcfaff);
        }
    }
}

pub fn clock(ticks: u32) -> String {
    format!(
        "{:02}:{:02}.{:02}",
        ticks / 3600,
        ticks / 60 % 60,
        ticks % 60 * 100 / 60
    )
}
pub fn stage(c: &mut Canvas, g: &Run) {
    scene(c, g);
    hud(c, g);
}

pub fn scene(c: &mut Canvas, g: &Run) {
    let level = &g.level;
    let z = level.zone;
    let shake = v((g.clock * 82.).sin(), (g.clock * 95.).cos()) * g.shake;
    let cam = g.camera + shake;
    let sx = |x: f32| (x - cam.x).round() as i32;
    let sy = |y: f32| (y - cam.y).round() as i32;
    let visible = |x: f32| x > cam.x - 112. && x < cam.x + 752.;
    crate::coast::backdrop(c, z, cam, g.clock, false);

    if g.player.gravity.y < 0. || g.player.p.y < 115. {
        let yy = sy(43.);
        c.rect(0, yy - 22, 640, 22, blend(z.rock, INK, 80));
        c.rect(0, yy - 2, 640, 2, z.grass);
        for i in 0..25 {
            let x = i * 30 - (cam.x as i32).rem_euclid(30);
            c.rect(x, yy - 9, 20, 2, z.grass);
        }
    }
    for &(p, kind) in &level.landmarks {
        if visible(p.x) {
            let seed = hash((p.x as u32).wrapping_add((level.id as u32) * 1909));
            crate::coast::landmark(c, sx(p.x), sy(p.y), kind, z, seed);
        }
    }
    for l in &level.loops {
        if !visible(l.x) {
            continue;
        }
        let mut a = l.point(0.);
        for i in 1..=100 {
            let b = l.point(i as f32 / 100.);
            let (x0, y0, x1, y1) = (sx(a.x), sy(a.y), sx(b.x), sy(b.y));
            for dy in 0..8 {
                c.line(
                    x0,
                    y0 + dy,
                    x1,
                    y1 + dy,
                    if dy == 0 {
                        z.light
                    } else if dy <= 3 {
                        z.grass
                    } else {
                        z.rock
                    },
                );
            }
            a = b;
        }
    }
    for screen_x in 0..640 {
        let wx = (cam.x + screen_x as f32).round();
        if let Some((y, _)) = level.surface(wx) {
            crate::coast::ground_column(c, screen_x, sy(y), wx as i32, z);
        }
    }
    for l in &level.lines {
        if !visible(l.a.x) && !visible(l.b.x) {
            continue;
        }
        let (a, b, d, e) = (sx(l.a.x), sy(l.a.y), sx(l.b.x), sy(l.b.y));
        for dy in 0..13 {
            c.line(
                a,
                b + dy,
                d,
                e + dy,
                if dy < 2 {
                    z.light
                } else if dy < 5 {
                    z.grass
                } else {
                    z.rock
                },
            );
        }
        for j in (a + 6..d).step_by(13) {
            let y = b + (e - b) * (j - a) / (d - a).max(1);
            c.rect(j, y + 6, 2, 3, z.grass);
        }
    }
    for m in &level.movers {
        if !visible(m.p.x) {
            continue;
        }
        let (x, y) = (sx(m.p.x - m.width / 2.), sy(m.p.y));
        c.panel(x, y, m.width as i32, 12, 0x274a61, 0x9aeef4);
        for i in 0..3 {
            c.rect(x + 7 + i * 16, y + 4, 7, 2, 0x91e2de);
        }
    }
    for b in &level.blocks {
        if b.gone || !visible(b.area.x) {
            continue;
        }
        let (x, y, w, h) = (sx(b.area.x), sy(b.area.y), b.area.w as i32, b.area.h as i32);
        let (base, line) = match b.kind {
            BlockKind::Phase => (0x4c377c, 0xd6a8f5),
            BlockKind::Break => (0x764457, 0xfcaa7f),
            BlockKind::Ice if b.frozen > 0. => (0x4782ac, 0xbdf5ff),
            BlockKind::Ice => (0x394c71, 0x89cdff),
            BlockKind::Stone => (z.rock, z.grass),
        };
        c.rect(x, y, w, h, INK);
        c.rect(x + 2, y + 2, w - 4, h - 4, base);
        c.rect(x + 1, y + 1, w - 2, 2, line);
        c.rect(x + 1, y + 2, 2, h - 3, line);
        for i in (6..h - 3).step_by(9) {
            c.line(x + 4, y + i, x + w - 3, y + i - 4, line);
        }
        c.rect(x + w - 2, y + 2, 1, h - 4, blend(base, line, 75));
        if w > 15 && h > 16 {
            c.oval(x + w / 2, y + h / 2, 6, 6, base);
            power_icon(
                c,
                x + w / 2,
                y + h / 2,
                match b.kind {
                    BlockKind::Phase => 4,
                    BlockKind::Ice => 2,
                    _ => 7,
                },
                line,
            );
        }
    }
    for spike in &level.spikes {
        if !visible(spike.x) {
            continue;
        }
        let (x, y) = (sx(spike.x), sy(spike.y));
        c.rect(x, y + spike.h as i32 - 3, spike.w as i32, 4, 0x533d59);
        for j in (0..spike.w as i32).step_by(8) {
            c.triangle(
                [
                    (x + j, y + spike.h as i32 - 2),
                    (x + j + 4, y),
                    (x + j + 8, y + spike.h as i32 - 2),
                ],
                0x9f7188,
            );
            c.line(
                x + j + 4,
                y + 1,
                x + j + 1,
                y + spike.h as i32 - 2,
                0xffc9c3,
            );
        }
    }
    for strip in &level.boosters {
        if !visible(strip.p.x) {
            continue;
        }
        let x = sx(strip.p.x);
        let y = sy(strip.p.y);
        c.poly(
            &[
                (x - 17, y + 1),
                (x - 13, y - 5),
                (x + 15, y - 5),
                (x + 19, y + 1),
                (x + 16, y + 4),
                (x - 18, y + 4),
            ],
            INK,
        );
        let trim = if strip.ready > 0. { GOLD } else { 0x95f6ea };
        for i in 0..3 {
            let x = x - 12 + i * 9;
            c.poly(
                &[
                    (x, y - 4),
                    (x + 5, y - 4),
                    (x + 9, y - 1),
                    (x + 5, y + 2),
                    (x, y + 2),
                    (x + 4, y - 1),
                ],
                trim,
            );
        }
    }
    for sp in &level.springs {
        if !visible(sp.p.x) {
            continue;
        }
        let (x, y) = (sx(sp.p.x), sy(sp.p.y) + if sp.timer > 0.21 { 3 } else { 0 });
        c.rect(x - 9, y, 18, 6, INK);
        c.rect(x - 5, y - 2, 10, 5, 0xc5c8bc);
        c.panel(x - 10, y - 5, 20, 5, 0xc04f61, 0xffcf80);
    }
    for (i, p) in level.flags.iter().enumerate() {
        if !visible(p.x) {
            continue;
        }
        let (x, y) = (sx(p.x), sy(p.y));
        let on = i < g.checkpoint;
        c.rect(x - 2, y - 31, 4, 41, 0x263247);
        c.rect(x, y - 31, 1, 39, 0xd1dddb);
        diamond(c, x, y - 31, 4, if on { MINT } else { 0xffa7b6 });
        c.poly(
            &[
                (x + 2, y - 25),
                (x + 19, y - 26),
                (x + 15, y - 20),
                (x + 18, y - 14),
                (x + 2, y - 13),
            ],
            if on { 0x73d794 } else { 0xc36b92 },
        );
        c.rect(x + 5, y - 21, 6, 2, WHITE);
    }
    if let Some(a) = level.arena {
        if visible(a.x) || visible(a.x + a.w) {
            for p in [a.x, a.x + a.w] {
                let x = sx(p);
                let y = sy(270.);
                c.rect(x - 4, y - 215, 9, 215, z.rock);
                for j in (0..195).step_by(13) {
                    c.rect(x - 3, y - 212 + j, 7, 2, blend(z.light, z.rock, 135));
                }
                if g.boss.as_ref().is_some_and(|b| b.engaged && b.hp > 0) {
                    c.rect(x - 1, y - 216, 2, 214, 0xe09ec6);
                }
            }
        }
    }
    if visible(level.end.x) {
        let (x, y) = (sx(level.end.x), sy(level.end.y));
        c.oval(x, y - 18, 20, 28, 0x242340);
        c.oval(x, y - 18, 16, 24, blend(INK, z.grass, 96));
        c.oval(
            x,
            y - 18,
            10,
            17,
            if g.boss.is_none() || g.boss_over {
                0x6fdcab
            } else {
                0xae6184
            },
        );
        for i in 0..4 {
            let j = (i as f32 * 1.5 + g.clock * 2.3).sin() * 9.;
            c.rect(x + j as i32, y - 31 + i * 8, 5, 2, z.light);
        }
        c.rect(x - 24, y + 9, 48, 4, z.rock);
    }
    for w in &level.pools {
        if !visible(w.area.x) && !visible(w.area.x + w.area.w) {
            continue;
        }
        let (x, y, ww, hh) = (sx(w.area.x), sy(w.area.y), w.area.w as i32, w.area.h as i32);
        let color = if w.ice > 0. { 0xb8efff } else { 0x316fab };
        c.tint(x, y, ww, hh, color, if w.ice > 0. { 180 } else { 120 });
        c.rect(x, y, ww, 2, if w.ice > 0. { 0xe1faff } else { 0x75d6df });
        for i in 0..48 {
            let h = hash(i * 539 + 230);
            let dx = ((h % ww as u32) as f32 + g.clock * 14.).rem_euclid(ww as f32 - 9.);
            c.rect(
                x + dx as i32,
                y + 4 + (h >> 9) as i32 % (hh - 5),
                3 + (h % 7) as i32,
                1,
                blend(color, 0xdbfaff, 110),
            );
        }
    }
    for q in &level.rings {
        if q.got || !visible(q.p.x) {
            continue;
        }
        ring(c, sx(q.p.x), sy(q.p.y), g.clock, q.p.x * 0.017);
    }
    for q in &g.spill {
        if q.life > 0.7 || (g.clock * 17.) as i32 % 2 == 0 {
            ring(c, sx(q.p.x), sy(q.p.y), g.clock, q.p.x * 0.04);
        }
    }
    if !g.crystal && visible(level.crystal.x) {
        let x = sx(level.crystal.x);
        let y = sy(level.crystal.y + (g.clock * 4.).sin() * 4.);
        c.circle(x, y, 13, 0xdf98ea);
        diamond(c, x, y, 8, 0xffa9f9);
    }
    for e in &level.enemies {
        if e.hp > 0 && visible(e.p.x) {
            robot(
                c,
                sx(e.p.x),
                sy(e.p.y),
                e.kind,
                e.clock,
                e.ice > 0.,
                e.hit > 0.,
            );
        }
    }
    for s in &g.shots {
        let (x, y) = (sx(s.p.x), sy(s.p.y));
        c.oval(x, y, 5, 5, 0xa94576);
        c.oval(x, y, 3, 3, 0xff9a93);
        c.dot(x, y, 0xffe4a9);
        c.line(
            x,
            y,
            x - (s.vel.x * 3.) as i32,
            y - (s.vel.y * 3.) as i32,
            0xfa97b1,
        );
    }
    if let Some(b) = &g.boss {
        if b.hp > 0 && visible(b.p.x) {
            let (x, y) = (sx(b.p.x), sy(b.p.y));
            if b.duel {
                let phase = b.time % 2.7;
                let pose = if b.hit > 0. {
                    Pose::Hurt
                } else if (0.87..1.25).contains(&phase) {
                    Pose::Roll
                } else if (1.28..1.86).contains(&phase) {
                    Pose::Jump
                } else {
                    Pose::Run
                };
                let face = if g.player.p.x >= b.p.x { 1. } else { -1. };
                sprite(
                    c,
                    x as f32,
                    y as f32,
                    pose,
                    g.clock * 5.,
                    face,
                    0.,
                    1,
                    false,
                    0,
                    false,
                );
                for strike in &b.strikes {
                    let a = strike.area;
                    danger_zone(
                        c,
                        sx(a.x),
                        sy(a.y),
                        a.w as i32,
                        a.h as i32,
                        strike.delay <= 0.,
                        strike.color,
                        g.clock,
                    );
                }
            } else if let Some(spec) = b.encounter {
                if let Some(p) = b.mirage {
                    let x = sx(p.x);
                    let y = sy(p.y);
                    c.circle(x, y, 22, blend(z.sky, spec.accent, 150));
                    c.line(x - 15, y, x + 15, y, spec.accent);
                    for i in 0..6 {
                        c.rect(x - 16, y - 12 + i * 5, 32, 1, blend(z.sky, spec.accent, 54));
                    }
                }
                machine(c, x, y, 1, b, g.clock);
                for strike in &b.strikes {
                    let a = strike.area;
                    danger_zone(
                        c,
                        sx(a.x),
                        sy(a.y),
                        a.w as i32,
                        a.h as i32,
                        strike.delay <= 0.,
                        strike.color,
                        g.clock,
                    );
                }
            } else {
                let shield = b.time.fract() < 0.35;
                let tint = if b.hit > 0. {
                    0xffd797
                } else {
                    blend(z.grass, 0xf9a89c, 155)
                };
                c.oval(x, y, 25, 20, 0x242540);
                c.oval(x, y - 2, 22, 15, tint);
                c.oval(x, y - 6, 14, 10, blend(tint, 0xd4e5f8, 111));
                c.rect(x - 19, y + 6, 38, 11, 0x4a405a);
                c.rect(x - 17, y + 8, 34, 2, 0xae808b);
                diamond(c, x, y + 1, 8, if shield { 0x7dadd4 } else { GOLD });
                for j in 0..2 {
                    let sign = j * 2 - 1;
                    c.oval(x + sign * 23, y + 4, 7, 7, 0x393c5e);
                    c.oval(
                        x + sign * 23,
                        y + 10 + (g.clock * 7.).sin() as i32,
                        3,
                        5,
                        0xfd91a8,
                    );
                }
                if shield {
                    c.circle(x, y, 27, 0x9b98eb);
                    c.circle(x, y, 29, 0x5b70b1);
                }
            }
        }
    }
    for p in &g.particles {
        let (x, y) = (sx(p.p.x), sy(p.p.y));
        c.rect(
            x,
            y,
            p.size,
            p.size,
            blend(z.rock, p.color, ((p.life / p.max) * 198.) as u32 + 58),
        );
    }
    for m in &g.ripples {
        let radius = ((1. - m.life / m.max) * m.radius) as i32;
        c.circle(
            sx(m.p.x),
            sy(m.p.y),
            radius,
            blend(z.grass, m.color, (m.life / m.max * 220.) as u32),
        );
    }
    let p = &g.player;
    let (x, y) = (sx(p.p.x), sy(p.p.y));
    let aura = p.aura[g.selected];
    if aura > 0. {
        let col = POWER_TINT[g.selected];
        let rad = 15 + (5. * (g.clock * 11.).sin()) as i32;
        for i in 0..(if g.selected == 5 { 9 } else { 5 }) {
            let angle = g.clock * 5. + i as f32 * 1.3;
            let xx = x + (angle.sin() * rad as f32) as i32;
            let yy = y + (angle.cos() * rad as f32) as i32;
            c.rect(xx, yy, 2, 2, col);
        }
    }
    if g.transformed() {
        for i in 0..6 {
            let angle = g.clock * 4. + (i as f32 * 1.0472);
            let xx = x + (angle.cos() * 18.) as i32;
            let yy = y + (angle.sin() * 13.) as i32;
            if g.hero == Hero::Kairox {
                let h = 6 + ((g.clock * 18. + i as f32 * 2.).sin().abs() * 9.) as i32;
                c.poly(
                    &[
                        (xx - 3, yy + 6),
                        (xx - 5, yy),
                        (xx - 1, yy - 4),
                        (xx - 2, yy - h),
                        (xx + 3, yy - 7),
                        (xx + 5, yy - 3),
                        (xx + 3, yy + 4),
                    ],
                    0x4add27,
                );
                c.line(xx, yy + 4, xx + 1, yy - (h / 2), 0xdfff79);
            } else if g.hero == Hero::Zyrox {
                if g.emeralds & (1 << i) != 0 {
                    diamond(c, xx, yy, 4, EMERALD_COLORS[i]);
                } else {
                    c.rect(xx, yy, 2, 2, g.hero.color());
                }
            } else {
                c.line(xx - 3, yy, xx + 3, yy, g.hero.color());
            }
        }
        if g.hero == Hero::Zyrox && g.emeralds & 0x40 != 0 {
            diamond(
                c,
                x + (g.clock * 5.).cos().mul_add(22., 0.) as i32,
                y - 19,
                3,
                EMERALD_COLORS[6],
            );
        }
    }
    if p.pose == Pose::Sprint && p.v.x.abs() >= 8.2 {
        let trail = if g.player_two {
            0x85d9ff
        } else {
            level.zone.light
        };
        for i in 0..4 {
            let distance = 14 + (g.dticks as i32 * (i + 2) % 17) + i * 5;
            let x = x - p.face as i32 * distance;
            c.rect(
                x,
                y - 9 + i * 5,
                4 + i * 2,
                1,
                blend(level.zone.grass, trail, 174 - i as u32 * 19),
            );
        }
    }
    if p.inv == 0. || p.dead > 0. || (g.clock * 24.) as i32 % 3 != 0 {
        let angle = if p.ground && p.gravity.y < 0. {
            PI
        } else if p.ground {
            (p.normal.x as f64).atan2(-p.normal.y as f64) as f32
        } else if p.gravity.x != 0. {
            -p.gravity.x * PI / 2.
        } else if p.pose == Pose::Dead {
            (1.05 - p.dead) * 3.
        } else if p.pose == Pose::Swim {
            p.v.y * 0.12
        } else {
            0.
        };
        sprite(
            c,
            x as f32,
            y as f32,
            p.pose,
            g.pose_time(),
            p.face,
            angle,
            1,
            p.aura[4] > 0.,
            g.hero.atlas(g.transformed()),
            g.player_two,
        );
    }
}

pub fn hud(c: &mut Canvas, g: &Run) {
    c.panel(11, 10, 265, 41, 0x13233b, 0x527086);
    ring(c, 24, 30, 0.3, 0.);
    c.text(
        34,
        13,
        &format!("{:03}", g.rings),
        Large,
        if g.rings == 0 { 0xffa1a6 } else { GOLD },
    );
    c.rect(94, 19, 1, 22, 0x4b6076);
    c.text(103, 15, "CZAS", Small, MUTED);
    c.text(102, 26, &clock(g.dticks), Medium, WHITE);
    c.rect(192, 19, 1, 22, 0x4b6076);
    c.text(202, 15, "PUNKTY", Small, MUTED);
    c.text(201, 26, &format!("{:06}", g.score), Medium, WHITE);
    c.panel(285, 10, 158, 41, 0x13233b, g.hero.color());
    if g.transformed() {
        c.centered(364, 15, g.hero.form_name(), Small, g.hero.color());
        c.centered(
            364,
            27,
            &format!("{:.0} s", g.form_left.ceil()),
            Medium,
            WHITE,
        );
    } else {
        c.centered(364, 13, g.hero.name(), Medium, WHITE);
        let line = if g.hero == Hero::Zyrox {
            format!(
                "CHAOS {:03}%  SZM. {}/7",
                g.chaos_meter as u8,
                g.emeralds.count_ones()
            )
        } else {
            format!("FORMA  {} / {}", g.ring_charge, g.hero.ring_threshold())
        };
        c.centered(364, 35, &line, Small, g.hero.color());
    }
    c.panel(452, 10, 177, 41, 0x13233b, 0x527086);
    let color = POWER_TINT[g.selected];
    power_icon(c, 468, 29, g.selected, color);
    c.text(483, 14, POWER_NAMES[g.selected], Small, WHITE);
    c.rect(484, 30, 132, 6, 0x40516c);
    c.rect(
        484,
        30,
        (132. * g.player.battery[g.selected] / 100.) as i32,
        6,
        color,
    );
    if g.player.aura[g.selected] > 0. {
        c.rect(484, 39, 132, 1, color);
    }
    c.panel(11, 320, 150, 29, 0x13233b, 0x527086);
    sprite(
        c,
        28.,
        338.,
        Pose::Idle,
        0.,
        1.,
        0.,
        1,
        false,
        g.hero.atlas(g.transformed()),
        g.player_two,
    );
    c.text(
        43,
        329,
        &format!("×{}    AKT {:02}/100", g.lives, g.level.id + 1).replace('×', "x"),
        Small,
        WHITE,
    );
    c.panel(595, 320, 34, 29, 0x13233b, 0x527086);
    diamond(c, 612, 334, 7, if g.crystal { 0xf9a4f2 } else { 0x65728b });
    if g.notice.1 > 0. {
        c.panel(173, 323, 289, 21, 0x13233b, 0x55768b);
        c.centered(318, 327, g.notice.0, Small, MINT);
    }
    if !g.practice {
        c.rect(174, 350, 288, 4, INK);
        let fill = (284. * (g.player.p.x / g.level.end.x).clamp(0., 1.)) as i32;
        c.rect(176, 351, fill, 2, g.level.zone.light);
        for (n, flag) in g.level.flags.iter().enumerate() {
            let x = 176 + (284. * flag.x / g.level.end.x) as i32;
            c.rect(x, 349, 2, 6, if n < g.checkpoint { MINT } else { 0xa3b8d1 });
        }
    }
    if let Some(b) = &g.boss {
        if b.engaged && b.hp > 0 {
            c.panel(206, 56, 228, 43, 0x22253d, 0x8c6484);
            c.centered(320, 58, b.name(g.level.zone.acts[3]), Medium, WHITE);
            c.centered(
                320,
                78,
                if b.duel {
                    "SPARING"
                } else if b.encounter.is_some() {
                    DOCTOR
                } else {
                    "STRAŻNIK STREFY"
                },
                Small,
                MUTED,
            );
            for i in 0..b.max as i32 {
                let w = 185 / b.max as i32;
                c.rect(
                    228 + i * w,
                    90,
                    w - 2,
                    4,
                    if i < b.hp as i32 { 0xf692af } else { 0x494056 },
                );
            }
        }
    }
}

pub fn power_menu(c: &mut Canvas, chosen: usize, battery: &[f32; 9]) {
    c.tint(0, 0, 640, 360, 0x101b34, 192);
    c.panel(74, 42, 492, 277, 0x152840, 0x829cac);
    c.text(95, 52, "Moce Kairoxa", Large, WHITE);
    for i in 0..9 {
        let x = 95 + (i % 3) as i32 * 152;
        let y = 94 + (i / 3) as i32 * 55;
        let col = POWER_TINT[i];
        c.panel(
            x,
            y,
            145,
            49,
            if i == chosen { 0x36526b } else { 0x233953 },
            if i == chosen { col } else { 0x47617a },
        );
        power_icon(c, x + 16, y + 17, i, col);
        c.text(x + 30, y + 11, POWER_NAMES[i], Small, WHITE);
        c.rect(x + 12, y + 33, 121, 4, 0x536880);
        c.rect(x + 12, y + 33, (121. * battery[i] / 100.) as i32, 4, col);
    }
    c.centered(320, 264, POWER_DESC[chosen], Medium, WHITE);
    c.centered(
        320,
        294,
        "ENTER / A  WYBIERZ      ESC / Y  WRÓĆ",
        Small,
        MUTED,
    );
}

pub fn act_intro(c: &mut Canvas, run: &Run, frames: u64) {
    let z = run.level.zone;
    let zone = run.level.id / 4;
    let act = run.level.id % 4;
    let t = frames as f32;
    if frames < 70 {
        c.rect(0, 0, 640, 360, 0x141e37);
    } else {
        stage(c, run);
    }
    let entrance = (1. - (t / 16.).clamp(0., 1.)).powi(3);
    let exit = ((t - 70.) / 32.).clamp(0., 1.).powi(2);
    let x = (entrance * 640. - exit * 750.) as i32;
    let accent = z.light;
    for i in 0..8 {
        let xx = x + (i * 70) - 130;
        let col = if i == 4 {
            z.grass
        } else {
            blend(0x1b3555, z.haze, 64 + i as u32 * 10)
        };
        c.poly(
            &[(xx, 0), (xx + 45, 0), (xx + 288, 360), (xx + 240, 360)],
            col,
        );
    }
    c.poly(
        &[(x - 4, 157), (x + 607, 101), (x + 602, 240), (x - 4, 274)],
        0x17263d,
    );
    c.poly(
        &[(x - 2, 220), (x + 610, 185), (x + 602, 229), (x - 2, 269)],
        blend(DARK, z.grass, 99),
    );
    c.text(
        x + 40,
        91,
        &format!("{WORLD}   /   {:02}", zone + 1),
        Small,
        accent,
    );
    c.rect(x + 41, 116, 53, 4, accent);
    let title_y = 125;
    let font = if c.measure(z.name, Logo) <= 415 {
        Logo
    } else {
        Large
    };
    c.text(x + 39, title_y + 2, z.name, font, INK);
    c.text(x + 39, title_y, z.name, font, WHITE);
    c.text(
        x + 43,
        if matches!(font, Font::Logo) { 185 } else { 169 },
        z.acts[act],
        Medium,
        accent,
    );
    c.poly(
        &[
            (x + 532, 113),
            (x + 593, 131),
            (x + 604, 187),
            (x + 565, 225),
            (x + 512, 206),
            (x + 500, 153),
        ],
        accent,
    );
    c.poly(
        &[
            (x + 532, 119),
            (x + 588, 136),
            (x + 596, 185),
            (x + 562, 217),
            (x + 519, 202),
            (x + 508, 154),
        ],
        0x1b2f4b,
    );
    c.centered(x + 552, 135, "AKT", Small, accent);
    c.centered(x + 553, 153, &(act + 1).to_string(), Logo, WHITE);
    if x.abs() < 12 {
        c.text(42, 294, run.hero.name(), Medium, WHITE);
        c.right(594, 322, "ENTER / A  POMIŃ", Small, WHITE);
    }
}
