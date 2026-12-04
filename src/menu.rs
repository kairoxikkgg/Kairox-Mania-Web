use crate::{
    boss::{DOCTOR, ENCOUNTER_COUNT, ENCOUNTERS},
    boss_art::machine,
    game::{Pose, Run},
    level::ZONES,
    math::v,
    render::{
        Canvas, DARK, GOLD, INK, Large, Logo, MINT, MUTED, Medium, Small, W, WHITE, blend, scene,
        sprite,
    },
};

pub const MODES: usize = 13;
pub const SELECT: (i32, i32, i32, i32) = (88, 94, 464, 209);
pub const PREVIOUS: (i32, i32, i32, i32) = (33, 165, 45, 48);
pub const NEXT: (i32, i32, i32, i32) = (562, 165, 45, 48);
pub const BACK: (i32, i32, i32, i32) = (533, 325, 80, 22);
const LEMON: u32 = 0xffdf50;
const BLUE: u32 = 0x243f8d;
const PAPER: u32 = 0xfaf6db;
const THEME: [u32; MODES] = [
    0xb9f29b, 0x91e6ee, 0xfcb48e, 0xffd875, 0xe0b1ff, 0x9dc8f8, 0xc5f598, 0x99f8e4, 0x99f8e4,
    0x99f8e4, 0x99f8e4, 0x99f8e4, 0xffb1ad,
];
const MODE_NAMES: [&str; MODES] = [
    "Singleplayer",
    "Local Multiplayer",
    "Starcia z Żarnem",
    "Wybór aktu",
    "Moce Kairoxa",
    "Ustawienia",
    "Pojedynek",
    "Online Multiplayer",
    "Create Room",
    "Join Room",
    "Public Rooms",
    "Leaderboards",
    "Zakończ",
];

pub struct Preview {
    scene: Canvas,
    sample: Run,
    key: usize,
}
impl Preview {
    pub fn new() -> Self {
        Self {
            scene: Canvas::new(),
            sample: Run::new(0, 0, 0, false),
            key: 0,
        }
    }

    fn load(&mut self, key: usize) {
        if key != self.key {
            self.sample = if key == 2 {
                Run::practice(27, 0)
            } else {
                let act = match key {
                    1 => 32,
                    3 => 8,
                    4 => 40,
                    5 => 52,
                    6 => 0,
                    7..=11 => 8,
                    12 => 88,
                    100..=199 => key - 100,
                    _ => 0,
                };
                Run::new(act, 0, 0, false)
            };
            self.key = key;
        }
    }

    fn paint(&mut self, key: usize, t: f32) {
        self.load(key);
        let g = &mut self.sample;
        g.clock = t;
        if key == 2 {
            let a = g.level.arena.unwrap();
            g.camera = v(a.x - 149., 25.);
            let b = g.boss.as_mut().unwrap();
            b.time = t;
            b.p = v(a.x + 220., 207.);
        } else {
            let x = 117. + (t * 0.73).sin().mul_add(0.5, 0.5) * 300.;
            let y = g.level.surface(x).map_or(249., |(y, _)| y - 10.);
            g.camera = v((x - 310.).max(0.), 30.);
            g.player.p = v(x, y);
            g.player.face = if (t * 0.73).cos() >= 0. { 1. } else { -1. };
            g.player.anim = t * 9.;
            g.player.pose = Pose::Run;
            g.player.aura[0] = 0.;
        }
        scene(&mut self.scene, g);

        match key {
            0 => {
                self.scene.oval(474, 247, 59, 7, 0x233d4f);
                let y = 214. + (t * 8.).sin() * 4.;
                sprite(
                    &mut self.scene,
                    475.,
                    y,
                    Pose::Run,
                    t * 9.,
                    1.,
                    0.,
                    3,
                    false,
                    0,
                    false,
                );
                for j in 0..4 {
                    let x = 367 + ((t * 38.) as i32 + j * 22) % 77;
                    self.scene.rect(x, 219 + j * 6, 12 + j * 2, 1, 0xcbf4c6);
                }
            }
            1 => {
                sprite(
                    &mut self.scene,
                    421.,
                    223.,
                    Pose::Sprint,
                    t * 8.,
                    1.,
                    0.,
                    3,
                    false,
                    0,
                    false,
                );
                sprite(
                    &mut self.scene,
                    491.,
                    225.,
                    Pose::Run,
                    t * 9.,
                    1.,
                    0.,
                    3,
                    false,
                    4,
                    false,
                );
            }
            2 => {
                let b = g.boss.as_ref().unwrap();
                for i in 0..9 {
                    let dx = (t * 8. + i as f32 * 43.) as i32 % 300;
                    self.scene.rect(317 + dx, 125 + i * 12, 28, 1, 0xa97a87);
                }
                machine(&mut self.scene, 470, 193, 3, b, t);
            }
            3 => {
                for i in 0..3 {
                    let x = 391 + i * 52;
                    let z = &ZONES[[0, 2, 10][i as usize]];
                    self.scene
                        .panel(x, 137 + (i % 2) * 20, 43, 76, 0x183655, z.light);
                    self.scene.rect(x + 5, 153 + (i % 2) * 20, 33, 31, z.haze);
                    self.scene.poly(
                        &[
                            (x + 5, 185 + (i % 2) * 20),
                            (x + 16, 164 + (i % 2) * 20),
                            (x + 29, 172 + (i % 2) * 20),
                            (x + 38, 167 + (i % 2) * 20),
                            (x + 38, 190 + (i % 2) * 20),
                            (x + 5, 190 + (i % 2) * 20),
                        ],
                        z.grass,
                    );
                }
            }
            4 => {
                for i in 0..9 {
                    let a = t * 0.5 + i as f32 * 0.698;
                    let x = 475 + (a.cos() * 70.) as i32;
                    let y = 185 + (a.sin() * 46.) as i32;
                    let color = crate::game::POWER_TINT[i];
                    self.scene.oval(x, y, 13, 13, 0x172c48);
                    crate::render::power_icon(&mut self.scene, x, y, i, color);
                }
                sprite(
                    &mut self.scene,
                    467.,
                    202.,
                    Pose::Cast((t as usize) % 9),
                    t * 3.,
                    1.,
                    0.,
                    2,
                    false,
                    0,
                    false,
                );
            }
            6 => {
                crate::render::hero_art(
                    &mut self.scene,
                    crate::hero::Hero::Kairox,
                    false,
                    496,
                    107,
                    147,
                );
                crate::render::hero_art(
                    &mut self.scene,
                    crate::hero::Hero::Zyrox,
                    false,
                    371,
                    104,
                    156,
                );
            }
            7 => {
                self.scene.panel(380, 136, 195, 94, INK, 0x93efed);
                self.scene
                    .centered(477, 144, "POKÓJ ONLINE", Small, 0x93efed);
                self.scene.centered(477, 161, "G1   +   G2", Large, WHITE);
                for x in [431, 521] {
                    self.scene.oval(x, 211, 5, 5, 0x8bf5af);
                }
                self.scene.line(439, 211, 513, 211, 0x628399);
            }
            5 => {
                for i in 0..3 {
                    let y = 137 + i * 35;
                    self.scene.panel(380, y, 183, 25, INK, 0x96c1e7);
                    self.scene.rect(390, y + 12, 161, 3, 0x405a7b);
                    self.scene.rect(390, y + 12, 47 + i * 43, 3, 0x99d2fb);
                    self.scene.oval(437 + i * 43, y + 13, 5, 5, PAPER);
                }
            }
            _ => {}
        }
    }

    fn blit(
        &self,
        canvas: &mut Canvas,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        from_y: i32,
        sample_height: i32,
    ) {
        for j in 0..h {
            let dest = ((y + j) as usize) * W + x as usize;
            let src = (from_y + j * sample_height / h) as usize * W;
            for i in 0..w {
                canvas.pixels[dest + i as usize] =
                    self.scene.pixels[src + (i * W as i32 / w) as usize];
            }
        }
    }
}

pub fn backdrop(c: &mut Canvas, t: f32) {
    c.rect(0, 0, 640, 360, 0xffdf50);
    c.poly(&[(418, 0), (640, 0), (640, 360), (317, 360)], 0xf6bc45);
    c.poly(&[(560, 0), (640, 0), (640, 360), (484, 360)], 0xf5a957);
    c.poly(
        &[(0, 274), (391, 356), (640, 312), (640, 360), (0, 360)],
        0xffed92,
    );
    for row in 0..22 {
        for column in 0..42 {
            let x = 15 * column + 6;
            let y = 16 * row + 4;
            if x + y > 472 {
                c.rect(
                    x,
                    y,
                    2,
                    2,
                    blend(0xe2a742, 0xffe696, (row + column) as u32 * 3),
                );
            }
        }
    }
    c.poly(&[(0, 0), (28, 0), (0, 69)], INK);
    c.poly(&[(593, 360), (640, 273), (640, 360)], BLUE);
    c.line(615, 359, 639, 315, 0x9adffe);
    c.line(606, 359, 639, 297, 0x8fbcf8);
    let offset = (t * 40.) as i32 % 41;
    for i in 0..4 {
        let x = 472 + i * 41 + offset;
        c.line(x, 4, x - 21, 44, 0xffe892);
    }
}

fn arrow(c: &mut Canvas, x: i32, y: i32, direction: i32) {
    c.poly(
        &[
            (x - 20, y - 21),
            (x + 15, y - 21),
            (x + 20, y - 12),
            (x + 20, y + 21),
            (x - 15, y + 21),
            (x - 20, y + 12),
        ],
        INK,
    );
    c.poly(
        &[
            (x - 17, y - 18),
            (x + 14, y - 18),
            (x + 17, y - 11),
            (x + 17, y + 18),
            (x - 14, y + 18),
            (x - 17, y + 11),
        ],
        PAPER,
    );
    c.poly(
        &[
            (x - 10 * direction, y - 2),
            (x + 3 * direction, y - 2),
            (x + 3 * direction, y - 9),
            (x + 13 * direction, y),
            (x + 3 * direction, y + 9),
            (x + 3 * direction, y + 2),
            (x - 10 * direction, y + 2),
        ],
        INK,
    );
}

pub fn main_screen(c: &mut Canvas, preview: &mut Preview, pick: usize, t: f32, progress: usize) {
    backdrop(c, t);
    c.text(35, 21, "MENU GŁÓWNE", Logo, INK);
    c.rect(37, 74, 335, 4, BLUE);
    c.text(465, 27, "KAIROX MANIA", Medium, INK);
    c.text(469, 48, "THE HEDGEHOG", Small, INK);
    c.rect(88, 94, 472, 210, 0xaa7832);
    c.rect(84, 90, 472, 210, INK);
    preview.paint(pick, t);
    preview.blit(c, 88, 94, 464, 203, 92, 214);
    c.tint(88, 94, 464, 203, INK, 23);
    c.poly(&[(88, 94), (346, 94), (276, 259), (88, 259)], 0x172748);
    c.poly(&[(89, 95), (329, 95), (282, 207), (89, 248)], 0x1c3361);
    c.rect(104, 119, 43, 4, THEME[pick]);
    c.text(104, 131, MODE_NAMES[pick], Large, WHITE);
    let progress_label = format!("SINGLE PLAYER  /  {progress} Z 100 AKTÓW");
    let label = match pick {
        0 => progress_label.as_str(),
        1 => "LOKALNY WYŚCIG DLA 2 GRACZY",
        2 => "13 WALK Z DOKTOREM ŻARNEM",
        3 => "25 STREF KAMPANII",
        4 => "9 MOCY I ICH ZASTOSOWANIA",
        5 => "OBRAZ, DŹWIĘK I STEROWANIE",
        6 => "ZYROX KONTRA KAIROX",
        7 => "WYŚCIGI I KOOPERACJA",
        8 => "POKÓJ PUBLICZNY LUB NA KOD",
        9 => "DOŁĄCZ PRZEZ KOD POKOJU",
        10 => "PRZEGLĄDAJ OTWARTE POKOJE",
        11 => "WYGRANE W WYŚCIGACH",
        _ => "WRÓĆ NA PULPIT",
    };
    c.text(105, 168, label, Small, THEME[pick]);
    c.rect(88, 252, 464, 45, INK);
    let action = match pick {
        0 => "Wybierz zapis",
        1 => "Wybierz trasę",
        2 => "Wybierz pojedynek",
        3 => "Otwórz mapę",
        4 => "Otwórz moce",
        5 => "Otwórz ustawienia",
        6 => "Rozpocznij sparing",
        7 => "Otwórz lobby",
        8 => "Ustaw pokój",
        9 => "Wpisz kod",
        10 => "Pokaż pokoje",
        11 => "Otwórz ranking",
        _ => "Zamknij grę",
    };
    c.rect(104, 263, 28, 23, LEMON);
    c.centered(118, 266, "A", Medium, INK);
    c.text(140, 263, action, Medium, WHITE);
    c.right(542, 269, "ENTER / A", Small, MUTED);
    arrow(c, 56, 189, -1);
    arrow(c, 584, 189, 1);
    for i in 0..MODES {
        let x = 320 - MODES as i32 * 17 / 2 + i as i32 * 17;
        c.rect(
            x,
            314,
            if i == pick { 12 } else { 9 },
            5,
            if i == pick { BLUE } else { 0xba8a39 },
        );
    }
    c.text(34, 330, "← / →  ZMIEŃ TRYB", Small, INK);
    c.rect(533, 325, 78, 22, INK);
    c.centered(572, 330, "ESC  WRÓĆ", Small, PAPER);
}

pub fn boss_catalog(c: &mut Canvas, pick: usize, t: f32, records: &[u32; ENCOUNTER_COUNT]) {
    backdrop(c, t);
    c.text(35, 26, "Starcia z Żarnem", Large, INK);
    c.text(36, 61, DOCTOR, Small, BLUE);
    for (i, spec) in ENCOUNTERS.iter().enumerate() {
        let x = 35 + (i / 7) as i32 * 290;
        let y = 87 + (i % 7) as i32 * 26;
        let active = i == pick;
        c.rect(x, y, 279, 23, if active { INK } else { PAPER });
        c.rect(x, y, 4, 23, spec.accent);
        c.text(
            x + 12,
            y + 4,
            &format!("{:02}", i + 1),
            Small,
            if active { spec.accent } else { BLUE },
        );
        c.text(
            x + 34,
            y + 2,
            spec.name,
            Medium,
            if active { WHITE } else { INK },
        );
        if records[i] > 0 {
            c.text(
                x + 214,
                y + 5,
                &crate::render::clock(records[i]),
                Small,
                if active { MINT } else { INK },
            );
        }
    }
    let chosen = &ENCOUNTERS[pick];
    c.panel(35, 278, 569, 43, DARK, chosen.accent);
    c.text(48, 287, chosen.hint, Medium, WHITE);
    c.right(604, 330, "ENTER / A  WALCZ     ESC  WRÓĆ", Small, INK);
}

pub fn course(c: &mut Canvas, preview: &mut Preview, id: usize, t: f32) {
    backdrop(c, t);
    let zone = &ZONES[id / 4];
    c.text(35, 27, "Multiplayer", Large, INK);
    c.text(36, 62, "LOKALNY WYŚCIG", Small, BLUE);
    preview.paint(100 + id, t);
    c.rect(33, 89, 574, 160, INK);
    preview.blit(c, 37, 93, 566, 152, 90, 185);
    c.poly(&[(37, 93), (400, 93), (364, 147), (37, 147)], INK);
    c.text(50, 96, zone.name, Medium, WHITE);
    c.text(
        50,
        120,
        &format!("STREFA {:02}/25    AKT {}", id / 4 + 1, id % 4 + 1),
        Small,
        zone.light,
    );
    c.rect(33, 248, 574, 22, INK);
    c.centered(
        320,
        253,
        "GÓRA / DÓŁ  STREFA       LEWO / PRAWO  AKT",
        Small,
        WHITE,
    );
    c.text(
        35,
        284,
        "G1   WASD       SPACJA SKOK   E MOC   C WYBÓR",
        Small,
        INK,
    );
    c.text(
        35,
        300,
        "G2   STRZAŁKI   F SKOK        G MOC   T WYBÓR",
        Small,
        INK,
    );
    c.text(35, 316, "PADY   A SKOK   X MOC   Y WYBÓR", Small, INK);
    c.right(605, 331, "ENTER / A  START    ESC  WRÓĆ", Small, INK);
}

pub const SAVE_CARD: (i32, i32, i32, i32) = (38, 89, 172, 177);
pub const SAVE_STEP: i32 = 195;
pub const GUEST_CARD: (i32, i32, i32, i32) = (38, 285, 275, 39);
pub const ERASE_BUTTON: (i32, i32, i32, i32) = (469, 285, 130, 39);

pub fn saves(
    c: &mut Canvas,
    save: &crate::save::Save,
    pick: usize,
    confirm_erase: Option<bool>,
    t: f32,
) {
    use crate::hero::{EMERALD_COLORS, Hero};
    use crate::render::{diamond, hero_art};
    c.rect(0, 0, 640, 360, 0x16405c);
    c.poly(
        &[(0, 215), (315, 69), (640, 27), (640, 360), (0, 360)],
        0x1f6075,
    );
    c.poly(&[(340, 0), (513, 0), (640, 143), (640, 237)], 0x348f8e);
    for i in 0..12 {
        let x = 11 + i * 52;
        let offset = (t * 21.) as i32 % 39;
        c.line(x, 4 + offset, x + 47, 51 + offset, 0x377284);
    }
    c.text(38, 20, "TRYB MANIA", Logo, WHITE);
    c.text(40, 67, "WYBIERZ ZAPIS KAMPANII", Small, 0x9be9df);
    for i in 0..crate::save::SLOTS {
        let (left, y, w, h) = SAVE_CARD;
        let x = left + i as i32 * SAVE_STEP;
        let slot = save.slot(i);
        let selected = i == pick;
        let color = if slot.occupied() {
            slot.hero.color()
        } else {
            0x82d9dc
        };
        c.rect(x + 4, y + 4, w, h, 0x122b48);
        c.rect(x, y, w, h, if selected { GOLD } else { 0x5aa2a7 });
        c.rect(x + 3, y + 3, w - 6, h - 6, 0x183951);
        c.rect(
            x + 4,
            y + 4,
            w - 8,
            27,
            if selected { 0x315f73 } else { 0x28485c },
        );
        c.text(x + 12, y + 6, &format!("ZAPIS {}", i + 1), Medium, WHITE);
        if slot.occupied() {
            c.poly(
                &[
                    (x + 9, y + 112),
                    (x + 95, y + 37),
                    (x + w - 9, y + 37),
                    (x + w - 9, y + 136),
                    (x + 9, y + 136),
                ],
                0x244a61,
            );
            hero_art(c, slot.hero, false, x + 48, y + 31, 105);
            c.text(x + 12, y + 124, slot.hero.name(), Medium, color);
            let clears = slot.best.iter().filter(|&&v| v != 0).count();
            c.text(
                x + 12,
                y + 149,
                &format!("AKT {:03}  {clears}/100", slot.cursor + 1),
                Small,
                WHITE,
            );
            if slot.hero == Hero::Zyrox {
                for (gem, &accent) in EMERALD_COLORS.iter().enumerate() {
                    diamond(
                        c,
                        x + 95 + gem as i32 * 9,
                        y + 140,
                        3,
                        if slot.emeralds & (1 << gem) != 0 {
                            accent
                        } else {
                            0x526d86
                        },
                    );
                }
            }
            c.rect(x + 13, y + 166, w - 27, 3, 0x426474);
            c.rect(x + 13, y + 166, (w - 27) * clears as i32 / 100, 3, color);
        } else {
            let cx = x + w / 2;
            c.circle(cx, y + 83, 23, 0x6091a0);
            c.rect(cx - 9, y + 82, 19, 3, color);
            c.rect(cx - 1, y + 74, 3, 19, color);
            c.centered(cx, y + 120, "Nowa gra", Medium, WHITE);
        }
    }
    let (x, y, w, h) = GUEST_CARD;
    c.button(x, y, w, h, "Bez zapisu", pick == crate::save::SLOTS);
    let (x, y, w, h) = ERASE_BUTTON;
    let can_erase = pick < crate::save::SLOTS && save.slot(pick).occupied();
    c.panel(
        x,
        y,
        w,
        h,
        if can_erase { 0x533348 } else { 0x24485b },
        if can_erase { 0xfbacaa } else { 0x5b8292 },
    );
    c.centered(
        x + w / 2,
        y + 8,
        "Usuń zapis",
        Medium,
        if can_erase { WHITE } else { MUTED },
    );
    c.text(
        38,
        337,
        "ENTER / A  WYBIERZ     DELETE / X  USUŃ     ESC  WRÓĆ",
        Small,
        WHITE,
    );
    if let Some(confirm) = confirm_erase {
        c.tint(0, 0, 640, 360, INK, 178);
        c.panel(117, 104, 406, 154, DARK, 0xfbacaa);
        c.centered(
            320,
            117,
            &format!("Usunąć zapis {}?", pick + 1),
            Large,
            WHITE,
        );
        c.button(145, 196, 164, 35, "Anuluj", !confirm);
        c.button(331, 196, 164, 35, "Usuń zapis", confirm);
    }
}

pub fn roster(c: &mut Canvas, hero: crate::hero::Hero, form: bool, context: &str, t: f32) {
    use crate::hero::Hero;
    use crate::render::hero_art;
    backdrop(c, t);
    c.text(37, 22, "Wybierz postać", Large, INK);
    c.text(39, 58, context, Small, BLUE);
    for (i, style) in Hero::ALL.into_iter().enumerate() {
        let x = 39 + i as i32 * 191;
        let active = style == hero;
        c.rect(x + 4, 89, 176, 174, 0xb27b35);
        c.rect(x, 85, 176, 174, if active { INK } else { 0xab7d3b });
        c.rect(
            x + 3,
            88,
            170,
            168,
            if active { 0x234c6d } else { 0x294054 },
        );
        c.poly(
            &[
                (x + 3, 182),
                (x + 113, 88),
                (x + 173, 88),
                (x + 173, 237),
                (x + 3, 237),
            ],
            blend(0x1b3552, style.color(), if active { 70 } else { 25 }),
        );
        hero_art(c, style, active && form, x + 22, 92, 132);
        c.rect(x + 3, 224, 170, 32, 0x162744);
        c.centered(
            x + 88,
            229,
            style.name(),
            Medium,
            if active { style.color() } else { WHITE },
        );
    }
    let description = match (hero, form) {
        (Hero::Kairox, false) => "Dziewięć mocy. Superforma po zebraniu 600 pierścieni.",
        (Hero::Kairox, true) => "Zielony ogień, lot, większa prędkość i odporność na obrażenia.",
        (Hero::Zyrox, false) => "Ciosy z bliska. Tab aktywuje formę po naładowaniu Chaosu.",
        (Hero::Zyrox, true) => "Lot i impuls Chaosu wzmacniany zdobytymi szmaragdami.",
        (Hero::Violetta, false) => "Szybszy bieg i kopnięcie. Superforma za 200 pierścieni.",
        (Hero::Violetta, true) => "Wyższy skok, teleportacja i mocniejsze kopnięcie.",
    };
    c.panel(39, 277, 558, 46, INK, hero.color());
    c.text(
        52,
        281,
        if form {
            hero.form_name()
        } else {
            "FORMA PODSTAWOWA"
        },
        Small,
        hero.color(),
    );
    c.text(51, 295, description, Medium, WHITE);
    c.text(
        38,
        337,
        "TAB / LT  PODGLĄD FORMY     ENTER / A  WYBIERZ     ESC  WRÓĆ",
        Small,
        INK,
    );
}
