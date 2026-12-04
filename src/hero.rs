#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Hero {
    #[default]
    Kairox,
    Zyrox,
    Violetta,
}

impl Hero {
    pub const ALL: [Self; 3] = [Self::Kairox, Self::Zyrox, Self::Violetta];

    pub fn from_byte(raw: u8) -> Self {
        Self::ALL.get(raw as usize).copied().unwrap_or_default()
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Kairox => "Kairox",
            Self::Zyrox => "Zyrox",
            Self::Violetta => "Violetta",
        }
    }

    pub fn form_name(self) -> &'static str {
        match self {
            Self::Kairox => "SUPER KAIROX",
            Self::Zyrox => "ZYROX CHAOSU",
            Self::Violetta => "SUPER VIOLETTA",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Kairox => 0xa6f66e,
            Self::Zyrox => 0xc7ff53,
            Self::Violetta => 0xfba1ef,
        }
    }

    pub fn ring_threshold(self) -> u16 {
        match self {
            Self::Kairox => 600,
            Self::Zyrox => 0,
            Self::Violetta => 200,
        }
    }

    pub fn atlas(self, form: bool) -> usize {
        self as usize * 2 + usize::from(form)
    }
}

pub const EMERALD_COLORS: [u32; 7] = [
    0xff8da4, 0xffe47f, 0x8df287, 0x82e9fa, 0x87a2ff, 0xe9a0ff, 0xf6f6ff,
];
