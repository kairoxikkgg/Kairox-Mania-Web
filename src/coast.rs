use crate::{
    level::{Coast, Landmark, Zone},
    math::{V, hash},
    render::{Canvas, H, INK, W, blend},
};

fn cloud(c: &mut Canvas, x: i32, y: i32, w: i32, haze: u32) {
    let point = |dx, dy| (x + dx * w / 80, y + dy);
    c.poly(
        &[
            point(0, 9),
            point(12, 5),
            point(22, 5),
            point(28, -2),
            point(39, -8),
            point(52, -8),
            point(61, -2),
            point(68, 1),
            point(71, 6),
            point(80, 8),
            point(80, 13),
            point(10, 13),
        ],
        blend(haze, 0xe1f6ff, 180),
    );
    c.poly(
        &[
            point(2, 9),
            point(15, 7),
            point(34, 7),
            point(42, 4),
            point(62, 5),
            point(76, 9),
            point(80, 12),
            point(16, 14),
        ],
        blend(haze, 0xd2f1ff, 148),
    );
    c.rect(x + w / 5, y + 16, w / 3, 1, blend(haze, 0xe1f6ff, 153));
}

fn waterfall(c: &mut Canvas, x: i32, y: i32, bottom: i32, width: i32, time: f32) {
    let h = bottom - y;
    if h < 3 {
        return;
    }
    c.poly(
        &[
            (x - 2, y),
            (x + width + 2, y),
            (x + width + 3, bottom),
            (x - 4, bottom),
        ],
        0x357f9f,
    );
    c.rect(x, y, width, h, 0x83e0ec);
    c.rect(x + 1, y, width - 3, h, 0xaaedf1);
    let tick = (time * 43.) as i32;
    for column in 1..width - 2 {
        let seed = hash(
            (column as u32)
                .wrapping_mul(3327)
                .wrapping_add((width as u32).wrapping_mul(197)),
        );
        let phase = (tick + (seed % 29) as i32).rem_euclid(19);
        for yy in (y + phase..bottom - 2).step_by(19) {
            c.rect(
                x + column,
                yy,
                1,
                3 + (seed % 5) as i32,
                if column % 3 == 0 { 0x62bfd7 } else { 0xd5f8fa },
            );
        }
    }
    for i in 0..6 {
        let dx = (tick + i * 9) % 23 - 11;
        c.rect(
            x + width / 2 + dx,
            bottom - 3 + i % 3,
            4 + i % 4,
            1,
            if i % 2 == 0 { 0xe0fbf0 } else { 0x69c6d8 },
        );
    }
}

fn island(c: &mut Canvas, x: i32, water: i32, z: &Zone, seed: u32, time: f32) {
    let (rise, width, cascades) = match z.coast {
        Coast::Headland => (48, 181, 1),
        Coast::Cascade => (77, 200, 2),
        Coast::Lagoon => (35, 162, 1),
        Coast::Grove => (46, 188, 1),
        Coast::Cliff => (68, 219, 1),
    };
    let rise = rise + (seed % 13) as i32;
    let crest = water - rise;
    let points = [
        (x, water + 1),
        (x + 16, water - 14),
        (x + 27, crest + 17),
        (x + 47, crest + 9),
        (x + 60, crest),
        (x + width - 73, crest + 2),
        (x + width - 57, crest + 10),
        (x + width - 34, crest + 12),
        (x + width - 22, crest + 33),
        (x + width, water + 1),
    ];
    let stone = blend(z.rock, z.haze, 101);
    let warm = blend(stone, 0xf0bf7b, 83);
    let moss = blend(z.grass, 0x70c69b, 94);
    c.poly(&points, stone);
    for i in 0..13 {
        let q = hash(seed.wrapping_add(i * 557));
        let xx = x + 31 + i as i32 * (width - 47) / 13;
        let y = (crest + 13 + (q % 26) as i32).min(water - 8);
        let shade = blend(stone, warm, 37 + (q % 150));
        c.poly(
            &[
                (xx, y),
                (xx + 6, y - 4),
                (xx + 13, y + 9),
                (xx + 9, water),
                (xx - 2, water),
            ],
            shade,
        );
    }
    let mut edge = points[1];
    for &point in &points[2..9] {
        for dy in [0, 1, 2, 3, 4] {
            c.line(
                edge.0,
                edge.1 + dy,
                point.0,
                point.1 + dy,
                if dy < 2 { moss } else { blend(moss, stone, 92) },
            );
        }
        edge = point;
    }
    for i in 0..cascades {
        let xx = x + width / 2 + i * 43 - (seed % 15) as i32;
        waterfall(
            c,
            xx,
            crest + 10 + i * 13,
            water,
            10 + (seed % 8) as i32,
            time + i as f32 * 0.3,
        );
    }
    c.rect(
        x + 13,
        water + 1,
        width - 30,
        2,
        blend(stone, 0x61dbe0, 137),
    );
}

pub fn backdrop(c: &mut Canvas, z: &Zone, camera: V, time: f32, title: bool) {
    for y in 0..H as i32 {
        let t = (y as u32 * 256 / 225).min(246) / 5 * 5;
        c.rect(0, y, W as i32, 1, blend(z.sky, z.haze, t));
    }
    let sun_x = if title { 472 } else { 519 } - (camera.x * 0.019) as i32 % 67;
    let sun_y = (75. - camera.y * 0.14) as i32;
    c.oval(sun_x, sun_y, 31, 31, blend(z.haze, 0xfff3b8, 61));
    c.oval(sun_x, sun_y, 25, 25, 0xfff1b6);
    for i in 0..6 {
        let half = 22 - i * 2;
        c.rect(
            sun_x - half,
            sun_y + 7 + i * 3,
            half * 2,
            1,
            blend(0xfff3bb, z.haze, 22 + i as u32 * 16),
        );
    }
    for i in 0..8u32 {
        let seed = hash(i * 883 + z.sky);
        let x =
            (i as f32 * 139. + 39. - camera.x * 0.14 - time * 3.6).rem_euclid(1112.) as i32 - 146;
        let y = 30 + (seed % 87) as i32 - (camera.y * 0.14) as i32;
        cloud(c, x, y, 88 + (seed % 53) as i32, z.haze);
    }

    // Two long, slower parallax layers behind sandstone islands.
    for layer in 0..2 {
        let shift = camera.x * (0.09 + layer as f32 * 0.09);
        let h = (176. + layer as f32 * 27. - camera.y * (0.15 + layer as f32 * 0.13)) as i32;
        let color = blend(
            z.sky,
            if layer == 0 { 0x9adeef } else { 0x65c2b0 },
            if layer == 0 { 138 } else { 176 },
        );
        let bright = blend(color, z.haze, 77);
        for x in 0..W as i32 {
            let along = (x as f32 + shift) * (0.83 + layer as f32 * 0.22);
            let a = (along * 0.014).sin();
            let b = (along * 0.032 + 1.7).cos();
            let y = h - (a * 20. + b.abs() * 9. + a.abs() * a.abs() * 14.) as i32;
            c.rect(x, y, 1, 360 - y, color);
            if x % 3 == 0 {
                c.dot(x, y, bright);
            }
        }
    }
    let water = (if title { 236. } else { 219. } - camera.y * 0.33) as i32;
    let blue = blend(z.sky, 0x4bc9da, 145);
    for y in water.max(0)..360 {
        let t = ((y - water) * 2).max(0).min(190) as u32;
        c.rect(0, y, 640, 1, blend(blue, 0x17599c, t));
    }
    c.rect(0, water, 640, 1, blend(z.haze, 0xe3f5ec, 104));
    for i in 0..335u32 {
        let seed = hash(i * 539 + 819);
        let y = water + (seed % 149) as i32;
        let x = ((seed >> 12) % 711) as f32 + time * (4. + (i % 5) as f32) - camera.x * 0.34;
        let a = 45 + (seed % 125);
        c.rect(
            x.rem_euclid(666.) as i32 - 12,
            y,
            2 + (seed % 12) as i32,
            1,
            blend(blue, 0xdafff2, a),
        );
    }

    let stride = match z.coast {
        Coast::Lagoon => 296,
        Coast::Cliff => 354,
        _ => 327,
    };
    let shift = (camera.x * 0.32) as i32;
    let first = shift.div_euclid(stride) - 1;
    for i in first..=first + 4 {
        let seed = hash((i as u32).wrapping_mul(771).wrapping_add(z.rock));
        let x = i * stride - shift + (seed % 72) as i32;
        if x > 660 || x < -242 {
            continue;
        }
        island(c, x, water + 5, z, seed, time);
    }
    let bird_x = (time * 24. - camera.x * 0.22 + 372.).rem_euclid(690.) as i32 - 19;
    let bird_y = (112. - camera.y * 0.19) as i32;
    for i in 0..3 {
        let x = bird_x + i * 13;
        let y = bird_y + (i * i) * 2;
        let wing = 2 + ((time * 5. + i as f32).sin() * 1.3) as i32;
        c.line(x - 4, y - wing, x, y, 0xe0fbf5);
        c.line(x, y, x + 4, y - wing, 0xe0fbf5);
    }
}

fn palm(c: &mut Canvas, x: i32, y: i32, scale: i32, tilt: i32, z: &Zone) {
    let h = scale * 4;
    let cx = x + tilt;
    let top = y - h;
    let trunk = blend(z.rock, 0xe4ac5e, 95);
    let dark = blend(z.rock, INK, 71);
    c.poly(
        &[
            (x - 6, y + 1),
            (x + 6, y + 1),
            (x + 5 + tilt / 2, y - h / 2),
            (cx + 3, top + 2),
            (cx - 3, top + 2),
            (x - 5 + tilt / 2, y - h / 2),
        ],
        dark,
    );
    c.poly(
        &[
            (x - 3, y),
            (x + 3, y),
            (x + 2 + tilt / 2, y - h / 2),
            (cx + 1, top + 2),
            (cx - 2, top + 2),
            (x - 3 + tilt / 2, y - h / 2),
        ],
        trunk,
    );
    for dy in (5..h).step_by(8) {
        let mid = x + tilt * dy / h;
        c.line(mid - 4, y - dy, mid + 3, y - dy - 1, blend(dark, trunk, 87));
        c.dot(mid - 1, y - dy - 2, 0xf5bf78);
    }
    let bright = blend(z.light, z.grass, 87);
    let shadow = blend(z.grass, 0x173f35, 102);
    let pt = |dx, dy| (cx + dx * scale / 17, top + dy * scale / 17);
    c.poly(
        &[
            pt(-5, 4),
            pt(-17, -13),
            pt(-35, -18),
            pt(-42, -13),
            pt(-24, -10),
            pt(-10, 2),
        ],
        z.grass,
    );
    c.poly(
        &[
            pt(-2, 3),
            pt(14, -17),
            pt(34, -20),
            pt(43, -15),
            pt(26, -13),
            pt(11, -8),
            pt(4, 5),
        ],
        z.grass,
    );
    c.poly(
        &[
            pt(-1, 2),
            pt(-27, -3),
            pt(-48, 4),
            pt(-51, 20),
            pt(-43, 13),
            pt(-29, 10),
            pt(-7, 11),
        ],
        shadow,
    );
    c.poly(
        &[
            pt(2, 1),
            pt(25, -5),
            pt(42, 3),
            pt(47, 21),
            pt(38, 13),
            pt(24, 9),
            pt(7, 10),
        ],
        shadow,
    );
    c.poly(
        &[
            pt(-3, 1),
            pt(-27, -7),
            pt(-44, 0),
            pt(-48, 10),
            pt(-29, 4),
            pt(-10, 6),
        ],
        bright,
    );
    c.poly(
        &[
            pt(1, 2),
            pt(22, -8),
            pt(43, 1),
            pt(44, 11),
            pt(24, 4),
            pt(8, 7),
        ],
        bright,
    );
    c.poly(
        &[
            pt(-1, 6),
            pt(-16, 5),
            pt(-29, 14),
            pt(-31, 26),
            pt(-19, 16),
            pt(-9, 19),
            pt(0, 10),
        ],
        z.grass,
    );
    c.poly(
        &[
            pt(2, 6),
            pt(16, 4),
            pt(30, 16),
            pt(31, 25),
            pt(18, 16),
            pt(8, 18),
            pt(0, 10),
        ],
        z.grass,
    );
    c.line(
        cx,
        top - 2,
        cx - 17 * scale / 17,
        top - 9 * scale / 17,
        z.light,
    );
    c.oval(cx - 4, top + 7, 3, 3, 0x633c30);
    c.oval(cx + 4, top + 8, 3, 3, 0x633c30);
    c.dot(cx - 5, top + 6, 0xe5a959);
    c.dot(cx + 3, top + 7, 0xe5a959);
}

fn flower(c: &mut Canvas, x: i32, y: i32, seed: u32, z: &Zone) {
    let h = 11 + (seed % 19) as i32;
    let color = [0xffa6b8, 0xffcb61, 0xc9a4f0, 0xf5edbe][(seed % 4) as usize];
    c.rect(x, y - h, 2, h, z.grass);
    c.rect(x + 1, y - h, 1, h, z.light);
    c.poly(
        &[
            (x, y - 4),
            (x - 10, y - 12),
            (x - 6, y - 13),
            (x + 1, y - 8),
        ],
        z.grass,
    );
    c.poly(
        &[
            (x, y - 4),
            (x + 4, y - 13),
            (x + 11, y - 16),
            (x + 8, y - 9),
        ],
        z.light,
    );
    let rx = 3 + (seed % 3) as i32;
    for (dx, dy) in [(-4, -2), (4, -2), (0, -5), (-3, 3), (3, 3)] {
        c.oval(x + dx, y - h + dy, rx, 3, color);
    }
    c.oval(x, y - h, 3, 3, 0x73613e);
    c.rect(x - 1, y - h - 1, 2, 2, 0xffe884);
}

pub fn landmark(c: &mut Canvas, x: i32, y: i32, kind: Landmark, z: &Zone, seed: u32) {
    match kind {
        Landmark::Palms => {
            let scale = 16 + (seed % 8) as i32 + if z.coast == Coast::Grove { 3 } else { 0 };
            let tilt = (seed % 15) as i32 - 7;
            if z.coast == Coast::Grove || seed % 4 == 0 {
                palm(c, x - 36, y + 4, scale - 6, -tilt, z);
            }
            palm(c, x, y + 3, scale, tilt, z);
        }
        Landmark::Flowers => {
            for i in 0..3 {
                let salt = hash(seed.wrapping_add(i * 1651));
                let dx = 13 * i as i32;
                flower(c, x - 19 + dx, y + 1, salt, z);
            }
            c.oval(x + 41, y + 1, 13, 5, blend(z.rock, z.haze, 71));
            c.poly(
                &[
                    (x + 32, y),
                    (x + 39, y - 6),
                    (x + 47, y - 4),
                    (x + 51, y + 1),
                ],
                blend(z.rock, 0xe1b679, 69),
            );
        }
        Landmark::LoopSign => {
            c.rect(x - 1, y - 20, 3, 21, blend(z.rock, INK, 50));
            c.poly(
                &[
                    (x - 12, y - 30),
                    (x + 8, y - 30),
                    (x + 14, y - 21),
                    (x + 8, y - 14),
                    (x - 12, y - 14),
                ],
                INK,
            );
            c.rect(x - 10, y - 28, 17, 12, z.light);
            c.line(x - 7, y - 22, x + 5, y - 22, INK);
            c.line(x + 1, y - 26, x + 6, y - 22, INK);
            c.line(x + 6, y - 22, x + 1, y - 18, INK);
        }
    }
}

pub fn ground_column(c: &mut Canvas, x: i32, y: i32, world_x: i32, z: &Zone) {
    let seed = hash((world_x.div_euclid(3) as u32).wrapping_mul(97) ^ z.rock);
    let fringe = 5 + (seed % 8) as i32;
    let turf = blend(z.grass, z.light, 75 + (seed % 80));
    let base = blend(z.rock, INK, 65);
    c.rect(x, y - 1 - (seed % 5 == 0) as i32, 1, 3, z.light);
    c.rect(x, y + 2, 1, fringe, turf);
    c.rect(x, y + fringe + 2, 1, 4 + (seed % 4) as i32, z.grass);
    c.rect(x, y + fringe + 6, 1, 360 - y - fringe - 6, base);

    // Sandstone courses follow the slope and break into irregular staggered faces.
    let mut yy = y + 12;
    let mut row = 0u32;
    while yy < 360 {
        let pos = (world_x + ((row % 3) * 13) as i32).rem_euclid(37);
        let salt = hash(
            ((world_x + ((row % 3) * 13) as i32).div_euclid(37) as u32)
                .wrapping_mul(71)
                .wrapping_add(row * 1601)
                .wrapping_add(z.rock),
        );
        let earth = blend(base, 0xe5a95d, 30 + salt % 94);
        let seam = 3 + ((salt >> 7) % 5) as i32;
        c.rect(
            x,
            yy + 1,
            1,
            16,
            if pos < seam {
                blend(earth, base, 81)
            } else {
                earth
            },
        );
        if pos >= seam {
            c.dot(x, yy + 1, blend(earth, 0xffce88, 60));
            let strata = yy + 7 + pos / 12;
            c.dot(x, strata, blend(earth, base, 98));
            if pos % 9 == 0 {
                c.dot(x, strata + 3, blend(earth, 0xeac796, 64));
            }
        }
        yy += 19;
        row += 1;
    }
}
