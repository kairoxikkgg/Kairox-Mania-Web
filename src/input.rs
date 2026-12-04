pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const UP: usize = 2;
pub const DOWN: usize = 3;
pub const JUMP: usize = 4;
pub const POWER: usize = 5;
pub const WHEEL: usize = 6;
pub const PAUSE: usize = 7;
pub const ROLL: usize = 8;
pub const NEXT: usize = 9;
pub const PREV: usize = 10;
pub const SKILL: usize = 11;
pub const FORM: usize = 12;
pub const N: usize = 13;
pub const PLAYER_TWO: [u8; N] = [37, 39, 38, 40, 70, 71, 84, 80, 72, 82, 86, 74, 85];
pub const DEFAULT: [u8; N] = [
    b'A', b'D', b'W', b'S', 32, b'E', b'C', 27, 16, b'X', b'Q', b'B', 9,
];
const LEGACY_MOVEMENT: [u8; JUMP + 1] = [37, 39, 38, 40, b'Z'];

pub fn standard_action(key: u8) -> Option<usize> {
    DEFAULT[..=POWER].iter().position(|&default| default == key)
}

pub fn configured_key(map: &[u8; N], action: usize) -> u8 {
    let key = map[action];
    if standard_action(key).is_some_and(|reserved| reserved != action) {
        DEFAULT[action]
    } else {
        key
    }
}
pub const LABELS: [&str; N] = [
    "LEWO",
    "PRAWO",
    "GORA",
    "DOL",
    "SKOK",
    "MOC",
    "WYBOR MOCY",
    "PAUZA",
    "KULKA",
    "NASTEPNA MOC",
    "POPRZEDNIA MOC",
    "TECHNIKA POSTACI",
    "FORMA / CHAOS",
];

#[derive(Clone, Copy, Default)]
pub struct Raw {
    pub keys: [u64; 4],
    pub pad: [bool; N],
    pub second_pad: [bool; N],
    pub accept: bool,
    pub cancel: bool,
    pub full: bool,
    pub click: bool,
    pub mouse: (i32, i32),
    pub focus: bool,
}
impl Raw {
    pub fn key(&self, k: u8) -> bool {
        self.keys[k as usize / 64] & (1u64 << (k % 64)) != 0
    }
    pub fn set(&mut self, k: u8, on: bool) {
        let cell = &mut self.keys[k as usize / 64];
        let bit = 1u64 << (k % 64);
        if on {
            *cell |= bit;
        } else {
            *cell &= !bit;
        }
    }
}

#[derive(Default)]
pub struct Input {
    pub down: [bool; N],
    pub press: [bool; N],
    pub pad_press: [bool; N],
    pub release: [bool; N],
    pub accept: bool,
    pub cancel: bool,
    pub full: bool,
    pub click: bool,
    pub mouse: (i32, i32),
    pub key: Option<u8>,
    pub text_key: Option<u8>,
    pub focused: bool,
    previous: Raw,
}
impl Input {
    pub fn update(&mut self, raw: Raw, map: &[u8; N]) {
        self.update_actions(raw, map, true);
    }

    pub fn update_local(&mut self, mut raw: Raw, index: usize) {
        if index == 1 {
            raw.pad = raw.second_pad;
            raw.accept = raw.pad[JUMP];
            raw.cancel = false;
            raw.click = false;
        } else if raw.key(b'Z') {
            raw.set(32, true);
        }
        let map = if index == 0 { &DEFAULT } else { &PLAYER_TWO };
        self.update_actions(raw, map, false);
    }

    fn update_actions(&mut self, raw: Raw, map: &[u8; N], aliases: bool) {
        let key_down = |k| raw.key(k) && !self.previous.key(k);
        self.key = (1..=254).find(|&key| key_down(key));
        self.text_key = (1..=254).find(|&key| {
            matches!(key, 8|9|46|48..=57|65..=90|186|187|189..=191|219|221) && key_down(key)
        });
        for a in 0..N {
            let primary = if aliases {
                configured_key(map, a)
            } else {
                map[a]
            };
            let standard = aliases && a <= POWER && raw.key(DEFAULT[a]);
            let legacy = aliases
                && LEGACY_MOVEMENT
                    .get(a)
                    .is_some_and(|&key| !map.contains(&key) && raw.key(key));
            let now = raw.key(primary) || raw.pad[a] || standard || legacy;
            self.press[a] = now && !self.down[a];
            self.pad_press[a] = raw.pad[a] && !self.previous.pad[a];
            self.release[a] = !now && self.down[a];
            self.down[a] = now;
        }
        self.accept = raw.accept && !self.previous.accept;
        self.cancel = raw.cancel && !self.previous.cancel;
        self.full = raw.full && !self.previous.full;
        self.click = raw.click && !self.previous.click;
        self.mouse = raw.mouse;
        self.focused = raw.focus;
        self.previous = raw;
    }
    pub fn x(&self) -> f32 {
        self.down[RIGHT] as u8 as f32 - self.down[LEFT] as u8 as f32
    }
    pub fn y(&self) -> f32 {
        self.down[DOWN] as u8 as f32 - self.down[UP] as u8 as f32
    }
    pub fn ok(&self) -> bool {
        self.accept || self.press[JUMP]
    }
}

pub fn key_name(k: u8) -> String {
    match k {
        8 => "BACKSPACE".into(),
        9 => "TAB".into(),
        13 => "ENTER".into(),
        16 => "SHIFT".into(),
        17 => "CTRL".into(),
        27 => "ESC".into(),
        32 => "SPACJA".into(),
        37 => "LEWO".into(),
        38 => "GORA".into(),
        39 => "PRAWO".into(),
        40 => "DOL".into(),
        46 => "DELETE".into(),
        48..=57 | 65..=90 => (k as char).to_string(),
        112..=123 => format!("F{}", k - 111),
        _ => format!("KEY {k}"),
    }
}
