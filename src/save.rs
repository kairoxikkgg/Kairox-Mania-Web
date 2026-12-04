use crate::{
    boss::{ENCOUNTER_COUNT, ENCOUNTERS},
    hero::Hero,
    input::{DEFAULT, N, NEXT, POWER},
};
use std::{
    fs,
    io::Write,
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

const OLD_KEYS: usize = 11;
const OLD_BASE: usize = 16 + OLD_KEYS + 400 + 100;
const HEAD: usize = 9 + N;
const PROFILE_BYTES: usize = 12 + 400 + 100 + ENCOUNTER_COUNT * 4;
pub const SLOTS: usize = 3;
pub const RES: [(i32, i32); 5] = [
    (960, 540),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
];

#[derive(Clone)]
pub struct Campaign {
    pub started: bool,
    pub hero: Hero,
    pub unlocked: usize,
    pub cursor: usize,
    pub checkpoint: usize,
    pub power: usize,
    pub complete: bool,
    pub emeralds: u8,
    pub charge: u16,
    pub form_frames: u16,
    pub best: [u32; 100],
    pub shards: [bool; 100],
    pub boss_best: [u32; ENCOUNTER_COUNT],
}

impl Default for Campaign {
    fn default() -> Self {
        Self {
            started: false,
            hero: Hero::Kairox,
            unlocked: 0,
            cursor: 0,
            checkpoint: 0,
            power: 0,
            complete: false,
            emeralds: 0,
            charge: 0,
            form_frames: 0,
            best: [0; 100],
            shards: [false; 100],
            boss_best: [0; ENCOUNTER_COUNT],
        }
    }
}

impl Campaign {
    fn decode(head: Self, body: &[u8]) -> Self {
        let mut campaign = head;
        for (n, value) in campaign.best.iter_mut().enumerate() {
            *value = u32::from_le_bytes(body[n * 4..n * 4 + 4].try_into().unwrap());
            campaign.shards[n] = body[400 + n] != 0;
        }
        for (time, bytes) in campaign
            .boss_best
            .iter_mut()
            .zip(body[500..].chunks_exact(4))
        {
            *time = u32::from_le_bytes(bytes.try_into().unwrap());
        }
        campaign
    }

    fn restore(bytes: &[u8]) -> Self {
        let unlocked = (bytes[2] as usize).min(99);
        let head = Self {
            started: bytes[0] != 0,
            hero: Hero::from_byte(bytes[1]),
            unlocked,
            cursor: (bytes[3] as usize).min(unlocked),
            checkpoint: (bytes[4] as usize).min(8),
            power: (bytes[5] as usize).min(8),
            complete: bytes[6] != 0,
            emeralds: bytes[7] & 0x7f,
            charge: u16::from_le_bytes([bytes[8], bytes[9]]).min(600),
            form_frames: u16::from_le_bytes([bytes[10], bytes[11]]).min(3600),
            ..Self::default()
        };
        Self::decode(head, &bytes[12..])
    }

    fn store(&self, out: &mut Vec<u8>) {
        out.extend([
            self.occupied() as u8,
            self.hero as u8,
            self.unlocked as u8,
            self.cursor as u8,
            self.checkpoint as u8,
            self.power as u8,
            self.complete as u8,
            self.emeralds,
        ]);
        out.extend(self.charge.to_le_bytes());
        out.extend(self.form_frames.to_le_bytes());
        for time in self.best {
            out.extend(time.to_le_bytes());
        }
        out.extend(self.shards.map(u8::from));
        for time in self.boss_best {
            out.extend(time.to_le_bytes());
        }
    }

    pub fn occupied(&self) -> bool {
        self.started
            || self.cursor > 0
            || self.checkpoint > 0
            || self.unlocked > 0
            || self.best.iter().any(|&time| time > 0)
            || self.shards.iter().any(|&x| x)
            || self.boss_best.iter().any(|&time| time > 0)
    }
}

#[derive(Clone)]
pub struct Save {
    pub full: bool,
    pub resolution: usize,
    pub music: u8,
    pub sfx: u8,
    pub keys: [u8; N],
    pub active: Option<usize>,
    last: usize,
    current: Campaign,
    slots: [Campaign; SLOTS],
    path: Option<PathBuf>,
}

impl Default for Save {
    fn default() -> Self {
        Self {
            full: false,
            resolution: 3,
            music: 55,
            sfx: 75,
            keys: DEFAULT,
            active: Some(0),
            current: Campaign::default(),
            last: 0,
            slots: std::array::from_fn(|_| Campaign::default()),
            path: None,
        }
    }
}

impl Deref for Save {
    type Target = Campaign;
    fn deref(&self) -> &Campaign {
        &self.current
    }
}
impl DerefMut for Save {
    fn deref_mut(&mut self) -> &mut Campaign {
        &mut self.current
    }
}

pub(crate) fn data_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
    } else {
        std::env::var_os("XDG_DATA_HOME").or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share").into_os_string())
        })
    };
    base.map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("KairoxMania")
}

impl Save {
    fn restore_keys(&mut self, keys: &[u8]) {
        if keys.contains(&0) {
            return;
        }
        self.keys[..keys.len()].copy_from_slice(keys);
        if (self.keys[POWER], self.keys[NEXT]) == (b'X', b'E') {
            self.keys.swap(POWER, NEXT);
        }
    }

    pub fn disk() -> Self {
        Self::open(&data_dir().join("progress.dat"))
    }

    pub fn slot(&self, index: usize) -> &Campaign {
        if Some(index) == self.active {
            &self.current
        } else {
            &self.slots[index]
        }
    }

    pub fn select(&mut self, slot: Option<usize>) {
        if let Some(i) = self.active {
            self.slots[i] = self.current.clone();
        }
        self.active = slot;
        self.current = if let Some(i) = slot {
            self.last = i;
            self.slots[i].clone()
        } else {
            Campaign::default()
        };
    }

    pub fn erase(&mut self, index: usize) {
        self.slots[index] = Campaign::default();
        if Some(index) == self.active {
            self.current = Campaign::default();
        }
    }

    pub fn open(path: &Path) -> Self {
        let mut s = Self {
            path: Some(path.to_owned()),
            ..Self::default()
        };
        let Ok(data) = fs::read(path) else { return s };
        if data.starts_with(b"KXM3") && data.len() == HEAD + SLOTS * PROFILE_BYTES {
            s.full = data[4] != 0;
            s.resolution = (data[5] as usize).min(RES.len() - 1);
            s.music = data[6].min(100);
            s.sfx = data[7].min(100);
            s.last = (data[8] as usize).min(SLOTS - 1);
            s.restore_keys(&data[9..HEAD]);
            for (slot, bytes) in s
                .slots
                .iter_mut()
                .zip(data[HEAD..].chunks_exact(PROFILE_BYTES))
            {
                *slot = Campaign::restore(bytes);
            }
            s.active = Some(s.last);
            s.current = s.slots[s.last].clone();
            return s;
        }

        let old = data.starts_with(b"KXM1") && data.len() == OLD_BASE;
        let newer = data.starts_with(b"KXM2") && data.len() == OLD_BASE + ENCOUNTER_COUNT * 4;
        if !old && !newer {
            return s;
        }
        let unlocked = (data[4] as usize).min(99);
        s.current = Campaign::decode(
            Campaign {
                unlocked,
                cursor: (data[5] as usize).min(unlocked),
                checkpoint: (data[6] as usize).min(8),
                power: (data[7] as usize).min(8),
                complete: data[8] != 0,
                ..Campaign::default()
            },
            &data[16 + OLD_KEYS..],
        );
        s.full = data[9] != 0;
        s.resolution = (data[10] as usize).min(RES.len() - 1);
        s.music = data[11].min(100);
        s.sfx = data[12].min(100);
        s.restore_keys(&data[16..16 + OLD_KEYS]);
        for (i, encounter) in ENCOUNTERS.iter().take(7).enumerate() {
            if s.current.best[encounter.act] != 0 {
                s.current.emeralds |= 1 << i;
            }
        }
        s
    }

    pub fn flush(&self) -> std::io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let mut data = Vec::with_capacity(HEAD + SLOTS * PROFILE_BYTES);
        data.extend(b"KXM3");
        data.extend([
            self.full as u8,
            self.resolution as u8,
            self.music,
            self.sfx,
            self.last as u8,
        ]);
        data.extend(self.keys);
        for i in 0..SLOTS {
            self.slot(i).store(&mut data);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        {
            let mut file = fs::File::create(&temp)?;
            file.write_all(&data)?;
            file.sync_all()?;
        }
        fs::rename(temp, path)
    }
}
