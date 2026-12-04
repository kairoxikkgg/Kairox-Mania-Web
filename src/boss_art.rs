use crate::{
    boss::{Boss, Pattern},
    render::{Canvas, GOLD, INK, blend, diamond},
};
use std::f32::consts::TAU;

pub fn machine(c: &mut Canvas, x: i32, y: i32, scale: i32, boss: &Boss, time: f32) {
    let Some(spec) = boss.encounter else { return };
    let at = |a, b| (x + a * scale, y + b * scale);
    let rect = |c: &mut Canvas, a, b, w, h, col| {
        let (x, y) = at(a, b);
        c.rect(x, y, w * scale, h * scale, col);
    };
    let oval = |c: &mut Canvas, a, b, w, h, col| {
        let (x, y) = at(a, b);
        c.oval(x, y, w * scale, h * scale, col);
    };
    let line = |c: &mut Canvas, a, b, d, e, col| {
        let (x, y) = at(a, b);
        let (xx, yy) = at(d, e);
        c.line(x, y, xx, yy, col);
    };
    let color = if boss.hit > 0. { 0xffecd1 } else { spec.accent };
    let cold = boss.freeze > 0.;
    let edge = if cold { 0xbef7ff } else { color };
    let metal = blend(0x30293d, color, 83);
    let light = blend(color, 0xffffff, 108);
    let charge = (time * 5.).sin() > 0.;

    for sign in [-1, 1] {
        match spec.pattern {
            Pattern::Curtain => {
                rect(c, sign * 19 - 5, -7, 10, 21, INK);
                rect(c, sign * 22 - 3, -7, 6, 19, color);
                rect(c, sign * 22 - 3, 9, 6, 3, light);
            }
            Pattern::Press => {
                rect(c, sign * 24 - 4, -8, 8, 23, INK);
                rect(c, sign * 24 - 2, -6, 4, 27, light);
                rect(c, sign * 24 - 9, 16, 18, 5, color);
            }
            Pattern::Hail => {
                let (xx, yy) = at(sign * 24, -2);
                diamond(c, xx, yy, 9 * scale, color);
                line(c, sign * 21, 3, sign * 20, 14, light);
            }
            Pattern::Orbit => {
                for i in 0..3 {
                    let phase = (time * 2.2 + TAU * i as f32 / 3.) * sign as f32;
                    let (xx, yy) = at((phase.cos() * 29.) as i32, (phase.sin() * 16.) as i32 + 1);
                    diamond(c, xx, yy, 3 * scale, color);
                }
            }
            Pattern::Tide => {
                oval(c, sign * 27, 4, 9, 8, INK);
                oval(c, sign * 27, 4, 7, 6, color);
                let a = time * 9. * sign as f32;
                line(
                    c,
                    sign * 27 - (a.cos() * 6.) as i32,
                    4 - (a.sin() * 4.) as i32,
                    sign * 27 + (a.cos() * 6.) as i32,
                    4 + (a.sin() * 4.) as i32,
                    INK,
                );
            }
            Pattern::Mirrors => {
                let (xx, yy) = at(sign * 29, -6);
                c.poly(
                    &[
                        at(sign * 17, 5),
                        (xx, yy),
                        at(sign * 34, -1),
                        at(sign * 20, 13),
                    ],
                    INK,
                );
                line(c, sign * 22, 7, sign * 32, -4, color);
            }
            Pattern::Laser => {
                oval(c, sign * 25, 2, 7, 8, INK);
                oval(c, sign * 25, 2, 5, 6, color);
                oval(c, sign * 25, 2, 3, 3, if charge { light } else { metal });
            }
            Pattern::Rail => {
                rect(c, sign * 21 - 7, -14, 14, 6, INK);
                rect(c, sign * 22 - 6, -13, 11, 3, color);
                rect(c, sign * 26 - 4, -3, 8, 14, color);
            }
            Pattern::Claws => {
                line(c, sign * 15, -4, sign * 31, 6, color);
                rect(c, sign * 32 - 6, 4, 12, 9, INK);
                c.poly(
                    &[
                        at(sign * 27, 9),
                        at(sign * 35, 9),
                        at(sign * 36, 21),
                        at(sign * 30, 15),
                    ],
                    color,
                );
            }
            Pattern::Furnace => {
                rect(c, sign * 23 - 4, -18, 8, 29, INK);
                rect(c, sign * 23 - 3, -18, 6, 23, metal);
                rect(c, sign * 23 - 5, -19, 10, 4, color);
                if charge {
                    oval(c, sign * 23, -22, 3, 4, color);
                }
            }
            Pattern::Vacuum => {
                oval(c, sign * 23, 7, 10, 9, INK);
                oval(c, sign * 23, 7, 8, 7, color);
                oval(c, sign * 23, 7, 5, 5, metal);
                line(c, sign * 27, 4, sign * 20, 10, light);
            }
            Pattern::Clock => {
                oval(c, sign * 24, 0, 7, 10, INK);
                oval(c, sign * 24, 0, 5, 8, color);
                let a = time * 5.;
                line(
                    c,
                    sign * 24,
                    0,
                    sign * 24 + (a.cos() * 4.) as i32,
                    (a.sin() * 6.) as i32,
                    INK,
                );
            }
            Pattern::Reactor => {
                for i in 0..3 {
                    let (xx, yy) = at(sign * (17 + i * 5), 7 - i * 7);
                    diamond(
                        c,
                        xx,
                        yy,
                        (8 - i) * scale,
                        if i < (boss.max - boss.hp) as i32 / 3 {
                            light
                        } else {
                            edge
                        },
                    );
                }
            }
        }
    }

    // The angular visor and brass faceplate identify Żarn across his machines.
    c.poly(
        &[
            at(-22, 5),
            at(-15, -12),
            at(0, -15),
            at(16, -12),
            at(22, 5),
            at(16, 16),
            at(-13, 16),
        ],
        INK,
    );
    c.poly(
        &[
            at(-19, 4),
            at(-13, -10),
            at(15, -10),
            at(19, 4),
            at(15, 13),
            at(-13, 13),
        ],
        metal,
    );
    line(c, -15, 4, -10, -7, color);
    line(c, -10, -7, 11, -7, light);
    c.poly(
        &[
            at(-8, -5),
            at(-7, -14),
            at(-2, -21),
            at(6, -21),
            at(9, -11),
            at(8, -3),
            at(2, 2),
            at(-5, 1),
        ],
        INK,
    );
    c.poly(
        &[
            at(-6, -6),
            at(-5, -14),
            at(0, -19),
            at(5, -19),
            at(7, -10),
            at(5, -4),
            at(1, -2),
            at(-4, -2),
        ],
        0xa17658,
    );
    rect(c, -5, -12, 11, 5, 0x192638);
    rect(c, -4, -11, 8, 2, if cold { light } else { 0xffcf61 });
    rect(c, -3, -4, 8, 3, 0x414454);
    rect(c, 1, -20, 3, 5, 0xcda373);
    rect(c, -13, 12, 25, 3, color);

    let (core_x, core_y) = at(0, 8);
    diamond(
        c,
        core_x,
        core_y,
        5 * scale,
        if boss.vulnerable() {
            if cold { 0xd4faff } else { GOLD }
        } else {
            0x83a7d1
        },
    );
    for side in [-1, 1] {
        let (xx, yy) = at(side * 12, 5);
        c.dot(xx, yy, light);
    }
    if cold || !boss.vulnerable() {
        c.circle(x, y, 29 * scale, if cold { edge } else { 0x9b98eb });
    }
}

pub fn danger_zone(
    c: &mut Canvas,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    armed: bool,
    color: u32,
    t: f32,
) {
    if armed {
        c.tint(x, y, w, h, color, 158);
        if w > h {
            c.rect(x, y + h / 2 - 1, w, 3, blend(color, 0xffffff, 153));
        } else {
            c.rect(x + w / 2 - 1, y, 3, h, blend(color, 0xffffff, 153));
        }
    } else {
        c.tint(
            x,
            y,
            w,
            h,
            color,
            if (t * 13.) as i32 % 2 == 0 { 68 } else { 33 },
        );
        for step in (0..w).step_by(10) {
            c.rect(x + step, y, (w - step).min(5), 1, color);
            c.rect(x + step, y + h - 1, (w - step).min(5), 1, color);
        }
        for step in (0..h).step_by(10) {
            c.rect(x, y + step, 1, (h - step).min(5), color);
            c.rect(x + w - 1, y + step, 1, (h - step).min(5), color);
        }
    }
}
