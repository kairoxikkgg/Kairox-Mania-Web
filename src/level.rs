use crate::math::{R, V, hash, mix, r, v};
use std::f32::consts::TAU;

pub const WORLD: &str = "SZMARAGDOWE WYBRZEŻE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coast {
    Headland,
    Cascade,
    Lagoon,
    Grove,
    Cliff,
}

pub struct Zone {
    pub name: &'static str,
    pub acts: [&'static str; 4],
    pub coast: Coast,
    pub sky: u32,
    pub haze: u32,
    pub rock: u32,
    pub grass: u32,
    pub light: u32,
    pub order: [u8; 8],
}

use Coast::*;

impl Zone {
    const fn new(
        name: &'static str,
        acts: [&'static str; 4],
        coast: Coast,
        order: [u8; 8],
    ) -> Self {
        let (sky, haze, rock, grass, light) = match coast {
            Headland => (0x175bb8, 0x77dbed, 0x865133, 0x47952a, 0xd0f45c),
            Cascade => (0x1c62ba, 0x92dfec, 0x79553e, 0x369346, 0xbbf582),
            Lagoon => (0x176cad, 0x6ddeea, 0x936140, 0x3b9d53, 0xbef58e),
            Grove => (0x2264b1, 0x80dbdc, 0x784935, 0x478e34, 0xd0f171),
            Cliff => (0x255eaf, 0x8bd3e9, 0x965b3e, 0x588e30, 0xe1f07c),
        };
        Self {
            name,
            acts,
            coast,
            sky,
            haze,
            rock,
            grass,
            light,
            order,
        }
    }
}

// Route modules are numbered independently of the coastal scenery.
pub static ZONES: [Zone; 25] = [
    Zone::new(
        "SZMARAGDOWY BRZEG",
        [
            "PIERWSZY IMPULS",
            "NAD WODOSPADEM",
            "ZIELONE SERPENTYNY",
            "STRAŻNIK UJŚCIA",
        ],
        Headland,
        [0, 1, 4, 6, 3, 2, 7, 5],
    ),
    Zone::new(
        "PALMOWE UROCZYSKO",
        ["CIEŃ PALM", "TROPEM CYKAD", "POD SKARPĄ", "WROTA ZAGAJNIKA"],
        Grove,
        [5, 4, 6, 0, 1, 7, 2, 3],
    ),
    Zone::new(
        "TURKUSOWA LAGUNA",
        [
            "BŁĘKITNY PRĄD",
            "PŁYTKIE WODY",
            "SŁONE PRZEJŚCIE",
            "WIR LAGUNY",
        ],
        Lagoon,
        [3, 0, 2, 5, 1, 7, 4, 6],
    ),
    Zone::new(
        "MCHOWE JARY",
        [
            "KORZENIE",
            "ZIELONA SKARPA",
            "GROBLA W GŁĘBI",
            "SERCE PNĄCZY",
        ],
        Grove,
        [4, 5, 3, 1, 0, 6, 2, 7],
    ),
    Zone::new(
        "WIETRZNE URWISKO",
        ["IGLICE", "POWIEW OD MORZA", "STROME PÓŁKI", "OKO CYKLONU"],
        Cliff,
        [2, 4, 1, 6, 0, 7, 5, 3],
    ),
    Zone::new(
        "LOTOSOWY POTOK",
        ["MOKRE RYNNY", "RADA LILII", "KROPLA ROSY", "WIRNIK DELTY"],
        Cascade,
        [3, 3, 7, 6, 1, 4, 5, 2],
    ),
    Zone::new(
        "MIEDZIANE ZBOCZA",
        [
            "MIEDZIANY TRAKT",
            "RUDY PRZESMYK",
            "MOST NAD ŻLEBEM",
            "WALCOWNIK",
        ],
        Cliff,
        [5, 7, 1, 2, 6, 4, 0, 3],
    ),
    Zone::new(
        "SREBRNE KASKADY",
        [
            "BIEL WODOSPADU",
            "LUSTRO JEZIORA",
            "POD BIAŁĄ PIANKĄ",
            "STRAŻNIK KASKAD",
        ],
        Cascade,
        [3, 6, 4, 0, 1, 2, 5, 7],
    ),
    Zone::new(
        "KWIATOWE TARASY",
        [
            "ALEJA PŁATKÓW",
            "KWIATY NA MOŚCIE",
            "WIATR W OGRODZIE",
            "KWIAT ISKIER",
        ],
        Grove,
        [0, 4, 5, 2, 6, 1, 7, 3],
    ),
    Zone::new(
        "ZIELONE ZAKRĘTY",
        [
            "ZIELONE ŚWIATŁO",
            "DŁUGIE POCHYŁOŚCI",
            "OSTATNI ZAKRĘT",
            "MASZYNA TEMPA",
        ],
        Headland,
        [6, 1, 1, 2, 0, 7, 5, 4],
    ),
    Zone::new(
        "KAMIENNE ŁUKI",
        [
            "SZEPTY KAMIENI",
            "PRZELOT POD ŁUKIEM",
            "TRZY PÓŁKI",
            "KORONA SKAŁY",
        ],
        Cliff,
        [5, 2, 3, 4, 7, 1, 0, 6],
    ),
    Zone::new(
        "ZATOKA MEW",
        [
            "STARY FALOCHRON",
            "MOSTKI NAD ZATOKĄ",
            "PO PRZYPŁYWIE",
            "HYDROKUTER",
        ],
        Lagoon,
        [7, 3, 5, 2, 0, 1, 6, 4],
    ),
    Zone::new(
        "SŁONECZNE WYDMY",
        [
            "SZUM PIASKU",
            "OSTRA WYDMA",
            "LŚNIĄCA NIECKA",
            "STRAŻNIK MIERZEI",
        ],
        Headland,
        [6, 6, 5, 1, 2, 3, 7, 4],
    ),
    Zone::new(
        "WYSOKIE POŁONINY",
        [
            "ZIELONA GRAŃ",
            "SKARPAMI W GÓRĘ",
            "POŁUDNIE",
            "STRAŻNIK GRANI",
        ],
        Cliff,
        [4, 2, 7, 5, 1, 3, 6, 0],
    ),
    Zone::new(
        "LIMONKOWY ZAGAJNIK",
        [
            "MOKRE LIŚCIE",
            "KORA I SKAŁA",
            "NA WIERZCHOŁKU",
            "RÓJ ZARODNIKÓW",
        ],
        Grove,
        [0, 5, 4, 1, 3, 2, 7, 6],
    ),
    Zone::new(
        "RUMIANE KLIFY",
        ["KRAWĘDŹ", "OKNO W SKALE", "MAŁA DOLINA", "STRAŻNIK KLIFÓW"],
        Cliff,
        [2, 6, 4, 7, 0, 1, 5, 3],
    ),
    Zone::new(
        "WYSPA WODNYCH KÓŁ",
        [
            "KOŁO MŁYŃSKIE",
            "MŁYŃSKIE MOSTY",
            "WĄSKIE UJŚCIE",
            "WIELKIE KOŁO",
        ],
        Cascade,
        [7, 5, 7, 4, 1, 0, 3, 6],
    ),
    Zone::new(
        "BŁĘKITNE ROZLEWISKO",
        [
            "PŁYTKA SADZAWKA",
            "POD GROBLĄ",
            "KRAWĘDŹ ROZLEWISKA",
            "WIROWISKO",
        ],
        Lagoon,
        [3, 4, 6, 2, 5, 7, 0, 1],
    ),
    Zone::new(
        "RÓŻANE WZGÓRZA",
        ["NA PŁATKU", "PORANNE ROSY", "TRAWIASTA PĘTLA", "MEGAWIRNIK"],
        Headland,
        [6, 2, 7, 5, 4, 1, 0, 3],
    ),
    Zone::new(
        "OMSZAŁE RUINY",
        [
            "WIELKI PORTYK",
            "ZIELONY KRĄG",
            "ŚCIEŻKA W MURACH",
            "KORONA Z BLUSZCZU",
        ],
        Grove,
        [5, 4, 2, 1, 3, 0, 6, 7],
    ),
    Zone::new(
        "PAPROCIOWA DOLINA",
        ["MŁODE RUNO", "POD PAPROCIĄ", "ŹRÓDŁO POTOKU", "ECHO DOLINY"],
        Grove,
        [3, 7, 0, 5, 4, 2, 6, 1],
    ),
    Zone::new(
        "KRYSZTAŁOWY STRUMIEŃ",
        [
            "ŁAGODNY NURT",
            "WODNY MOST",
            "POD KASKADĄ",
            "STRAŻNIK ŹRÓDŁA",
        ],
        Cascade,
        [7, 1, 2, 5, 3, 6, 4, 0],
    ),
    Zone::new(
        "BURSZTYNOWY CYPEL",
        [
            "GRANICA PRZYPŁYWU",
            "KŁADKA NAD MORZEM",
            "MIĘDZY PALMAMI",
            "STRAŻNIK CYPLA",
        ],
        Lagoon,
        [5, 7, 4, 6, 1, 2, 0, 3],
    ),
    Zone::new(
        "WYSPIARSKIE URWISKA",
        [
            "Z WYSOKA",
            "ZA SKALNYM OKNEM",
            "PRZELOT NAD MORZEM",
            "WĘZEŁ PRZYPŁYWU",
        ],
        Cliff,
        [2, 1, 7, 5, 3, 6, 4, 0],
    ),
    Zone::new(
        "SERCE WYBRZEŻA",
        [
            "KRĄG WZGÓRZ",
            "ZAWRÓCONA FALA",
            "OSTATNIE UJŚCIE",
            "SYGNATURA ZERA",
        ],
        Headland,
        [5, 6, 3, 7, 2, 4, 1, 0],
    ),
];

#[derive(Clone, Copy)]
pub struct Segment {
    pub a: V,
    pub b: V,
    pub normal: V,
}
impl Segment {
    pub fn new(a: V, b: V) -> Self {
        let d = (b - a).unit();
        Self {
            a,
            b,
            normal: v(d.y, -d.x),
        }
    }
    pub fn y(self, x: f32) -> f32 {
        mix(self.a.y, self.b.y, (x - self.a.x) / (self.b.x - self.a.x))
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Phase,
    Break,
    Ice,
    Stone,
}
pub struct Block {
    pub area: R,
    pub kind: BlockKind,
    pub gone: bool,
    pub frozen: f32,
}

pub struct Pool {
    pub area: R,
    pub ice: f32,
}
pub struct Ring {
    pub p: V,
    pub got: bool,
}
pub struct Enemy {
    pub home: V,
    pub p: V,
    pub vel: V,
    pub kind: u8,
    pub hp: i8,
    pub clock: f32,
    pub ice: f32,
    pub hit: f32,
}
pub struct Spring {
    pub p: V,
    pub kick: V,
    pub timer: f32,
}
pub struct Booster {
    pub p: V,
    pub ready: f32,
}
pub struct Platform {
    pub home: V,
    pub p: V,
    pub old: V,
    pub span: V,
    pub phase: f32,
    pub width: f32,
}
pub struct Loop {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub run: f32,
    pub done: bool,
}
impl Loop {
    pub fn point(&self, t: f32) -> V {
        let (s, c) = (t * TAU).sin_cos();
        v(
            self.x + self.run * t + self.radius * s,
            self.y - self.radius * (1. - c),
        )
    }
    pub fn tangent(&self, t: f32) -> V {
        let (s, c) = (t * TAU).sin_cos();
        v(self.run + TAU * self.radius * c, -TAU * self.radius * s)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landmark {
    Palms,
    Flowers,
    LoopSign,
}

pub struct Level {
    pub id: usize,
    pub zone: &'static Zone,
    pub start: V,
    pub end: V,
    pub length: f32,
    pub floor: Vec<Segment>,
    pub lines: Vec<Segment>,
    pub blocks: Vec<Block>,
    pub pools: Vec<Pool>,
    pub rings: Vec<Ring>,
    pub enemies: Vec<Enemy>,
    pub springs: Vec<Spring>,
    pub boosters: Vec<Booster>,
    pub movers: Vec<Platform>,
    pub loops: Vec<Loop>,
    pub spikes: Vec<R>,
    pub flags: Vec<V>,
    pub crystal: V,
    pub landmarks: Vec<(V, Landmark)>,
    pub arena: Option<R>,
}
pub fn terrain_surface(floor: &[Segment], x: f32) -> Option<(f32, usize)> {
    let i = floor.partition_point(|s| s.b.x < x);
    floor.get(i).filter(|s| s.a.x <= x).map(|s| (s.y(x), i))
}
impl Level {
    fn ground(&mut self, x: f32, y: f32, points: &[(f32, f32)]) {
        for p in points.windows(2) {
            self.floor.push(Segment::new(
                v(x + p[0].0, y + p[0].1),
                v(x + p[1].0, y + p[1].1),
            ));
        }
    }
    fn ledge(&mut self, x: f32, y: f32, w: f32, dy: f32) {
        self.lines.push(Segment::new(v(x, y), v(x + w, y + dy)));
    }
    fn block(&mut self, x: f32, y: f32, w: f32, h: f32, kind: BlockKind) {
        self.blocks.push(Block {
            area: r(x, y, w, h),
            kind,
            gone: false,
            frozen: 0.,
        });
    }
    fn rings(&mut self, x: f32, y: f32, n: usize, step: f32, arc: f32) {
        for i in 0..n {
            let t = i as f32 / (n - 1).max(1) as f32;
            self.rings.push(Ring {
                p: v(
                    x + i as f32 * step,
                    y - (t * std::f32::consts::PI).sin() * arc,
                ),
                got: false,
            });
        }
    }
    fn enemy(&mut self, x: f32, y: f32, kind: u8, seed: f32) {
        let p = v(x, y);
        self.enemies.push(Enemy {
            home: p,
            p,
            vel: V::default(),
            kind,
            hp: if kind == 2 { 2 } else { 1 },
            clock: seed,
            ice: 0.,
            hit: 0.,
        });
    }
    fn spring(&mut self, x: f32, y: f32, kick: V) {
        self.springs.push(Spring {
            p: v(x, y),
            kick,
            timer: 0.,
        });
    }
    fn spike_bed(&mut self, x: f32, ground: f32, width: f32) {
        self.spikes.push(r(x, ground - 10., width, 10.));
    }
    fn mover(&mut self, x: f32, y: f32, span: V, phase: f32) {
        let p = v(x, y);
        self.movers.push(Platform {
            home: p,
            p,
            old: p,
            span,
            phase,
            width: 54.,
        });
    }
    pub fn surface(&self, x: f32) -> Option<(f32, usize)> {
        terrain_surface(&self.floor, x)
    }

    fn landscape_marker(&mut self, x: f32, kind: Landmark) {
        if let Some((y, _)) = self.surface(x) {
            self.landmarks.push((v(x, y), kind));
        }
    }

    pub fn make(id: usize) -> Self {
        let zone = &ZONES[id / 4];
        let act = id % 4;
        let tier = id / 25;
        let bed = 16. + 8. * ((tier + act) / 2) as f32;
        let steps = if id == 0 { 6 } else { 6 + act + (id / 4) % 2 };
        let mut l = Self {
            id,
            zone,
            start: v(72., 254.),
            end: v(0., 0.),
            length: 0.,
            floor: Vec::new(),
            lines: Vec::new(),
            blocks: Vec::new(),
            pools: Vec::new(),
            rings: Vec::new(),
            enemies: Vec::new(),
            springs: Vec::new(),
            boosters: Vec::new(),
            movers: Vec::new(),
            loops: Vec::new(),
            spikes: Vec::new(),
            flags: Vec::new(),
            crystal: v(0., 0.),
            landmarks: Vec::new(),
            arena: None,
        };
        let y = 270.;
        l.ground(0., y, &[(0., 0.), (330., 0.)]);
        l.rings(166., y - 21., 8, 17., 0.);
        l.landscape_marker(123., Landmark::Palms);
        l.landscape_marker(240., Landmark::Flowers);
        let seed = hash(id as u32 + 19891);
        let secret = 2 + (seed as usize % (steps - 3));
        let mut x = 330.;
        for i in 0..steps {
            let h = hash(seed.wrapping_add(i as u32 * 977));
            let k = if id == 0 {
                [0, 1, 4, 3, 5, 7][i]
            } else {
                zone.order[(i + 2 * act + (id / 4) % 3) % 8]
            };
            let rel = (h % 13) as f32 - 6.;
            let w = if id == 0 {
                550.
            } else {
                536. + (h % 57) as f32
            };
            let easy = id < 3;
            match k {
                0 => {
                    l.ground(
                        x,
                        y,
                        &[
                            (0., 0.),
                            (56., 0.),
                            (95., 8.),
                            (142., 25.),
                            (172., 30.),
                            (217., 24.),
                            (276., -10.),
                            (317., -27. + rel),
                            (376., -26.),
                            (428., -9.),
                            (468., 0.),
                            (w, 0.),
                        ],
                    );
                    l.rings(x + 112., y + 4., 6, 15., 0.);
                    l.rings(x + 285., y - 47., 7, 17., 13.);
                    l.ledge(x + 120., y - 76., 164., -20.);
                    l.spike_bed(x + 337., y - 26., bed);
                    if tier >= 2 {
                        l.enemy(x + 209., y + 14., 0, rel);
                    }
                    if !easy || i > 0 {
                        l.enemy(x + 415., y - 21., 0, rel);
                    }
                }
                1 => {
                    l.ground(
                        x,
                        y,
                        &[
                            (0., 0.),
                            (70., 0.),
                            (117., -22.),
                            (153., -24.),
                            (188., -14.),
                            (225., 0.),
                            (w, 0.),
                        ],
                    );
                    let radius = 49. + ((h >> 6) % 10) as f32;
                    let track = Loop {
                        x: x + 246.,
                        y,
                        radius,
                        run: 55. + rel,
                        done: false,
                    };
                    for n in 1..=9 {
                        let t = n as f32 / 10.;
                        let dir = track.tangent(t).unit();
                        l.rings.push(Ring {
                            p: track.point(t) + v(dir.y, -dir.x) * 10.,
                            got: false,
                        });
                    }
                    l.loops.push(track);
                    l.boosters.push(Booster {
                        p: v(x + 230., y),
                        ready: 0.,
                    });
                    l.rings(x + 78., y - 41., 6, 16., 4.);
                    l.rings(x + 378., y - 23., 7, 18., 0.);
                    l.spike_bed(x + 440., y, bed);
                    l.landscape_marker(x + 226., Landmark::LoopSign);
                }
                2 => {
                    let gap = if easy { 100. } else { 114. + (h % 34) as f32 } + 7. * tier as f32;
                    let edge = 230.;
                    l.ground(
                        x,
                        y,
                        &[(0., 0.), (80., 4.), (137., 6.), (175., -7.), (edge, -19.)],
                    );
                    l.ground(
                        x,
                        y,
                        &[
                            (edge + gap, -20.),
                            (edge + gap + 43., -15.),
                            (w - 80., 0.),
                            (w, 0.),
                        ],
                    );
                    l.spring(x + edge - 42., y - 11., v(5.4, -6.8));
                    l.mover(x + edge + gap * 0.5, y + 8., v(26., 19.), rel);
                    l.rings(x + edge - 32., y - 46., 10, 16., 29.);
                    l.ledge(x + 121., y - 109., 125., -5.);
                    l.rings(x + 132., y - 127., 6, 16., 8.);
                    l.spikes.push(r(x + edge + 16., y + 99., gap - 28., 12.));
                }
                3 => {
                    l.ground(
                        x,
                        y,
                        &[
                            (0., 0.),
                            (86., 0.),
                            (133., 12.),
                            (178., 60.),
                            (367., 60.),
                            (415., 25.),
                            (467., 0.),
                            (w, 0.),
                        ],
                    );
                    l.pools.push(Pool {
                        area: r(x + 145., y + 23., 280., 65.),
                        ice: 0.,
                    });
                    l.ledge(x + 194., y - 42., 73., 0.);
                    l.mover(x + 326., y - 31., v(31., 18.), rel);
                    l.rings(x + 186., y + 45., 10, 19., 7.);
                    l.rings(x + 198., y - 59., 5, 14., 4.);
                    l.spring(x + 370., y + 55., v(3.5, -5.5));
                    l.spike_bed(x + 242., y + 60., bed + 8.);
                }
                4 => {
                    l.ground(
                        x,
                        y,
                        &[
                            (0., 0.),
                            (67., 0.),
                            (122., 45.),
                            (210., 45.),
                            (261., 7.),
                            (300., 0.),
                            (w, 0.),
                        ],
                    );
                    l.ledge(x + 62., y - 56., 101., -8.);
                    l.mover(x + 224., y - 68., v(29., 17.), rel);
                    l.ledge(x + 285., y - 104., 150., 8.);
                    l.ledge(x + 428., y - 48., 75., 0.);
                    l.rings(x + 80., y - 78., 4, 17., 5.);
                    l.rings(x + 298., y - 119., 7, 17., 0.);
                    l.rings(x + 139., y + 19., 6, 16., 0.);
                    l.enemy(x + 380., y - 26., 1, rel);
                    l.spring(x + 46., y - 3., v(2.4, -7.5));
                    l.spike_bed(x + 161., y + 45., bed);
                }
                5 => {
                    l.ground(x, y, &[(0., 0.), (w, 0.)]);
                    l.block(x + 230., y - 46., 19., 46., BlockKind::Phase);
                    l.block(x + 336., y - 27., 27., 27., BlockKind::Break);
                    l.block(x + 150., y - 95., 103., 14., BlockKind::Stone);
                    l.block(x + 150., y - 81., 12., 39., BlockKind::Stone);
                    l.ledge(x + 353., y - 75., 133., -12.);
                    l.rings(x + 178., y - 19., 8, 17., 8.);
                    l.rings(x + 371., y - 96., 6, 16., 0.);
                    l.spike_bed(x + 101., y, bed);
                    if !easy {
                        l.enemy(x + 420., y - 14., 2, rel);
                    }
                }
                6 => {
                    l.ground(
                        x,
                        y,
                        &[
                            (0., 0.),
                            (76., -7.),
                            (127., -30.),
                            (177., -60.),
                            (221., -73. + rel),
                            (268., -68.),
                            (307., -48.),
                            (363., -12.),
                            (411., 3.),
                            (459., 3.),
                            (w, 0.),
                        ],
                    );
                    l.ledge(x + 292., y - 109., 143., 7.);
                    if (i + act) % 2 == 0 {
                        l.boosters.push(Booster {
                            p: v(x + 47., y - 4.),
                            ready: 0.,
                        });
                    }
                    l.rings(x + 183., y - 91., 7, 18., 3.);
                    l.rings(x + 319., y - 122., 6, 16., 0.);
                    l.spike_bed(x + 414., y + 3., bed + 8.);
                    l.enemy(x + 475., y - 18., 0, rel);
                }
                _ => {
                    l.ground(
                        x,
                        y,
                        &[
                            (0., 0.),
                            (134., 0.),
                            (181., 18.),
                            (286., 18.),
                            (331., 0.),
                            (w, 0.),
                        ],
                    );
                    l.spring(x + 102., y - 3., v(3.6, -7.6));
                    l.mover(x + 191., y - 87., v(33., 15.), rel);
                    l.ledge(x + 271., y - 78., 99., -7.);
                    l.ledge(x + 390., y - 54., 81., 0.);
                    l.block(x + 398., y - 137., 16., 83., BlockKind::Ice);
                    l.rings(x + 129., y - 66., 9, 19., 31.);
                    l.rings(x + 363., y - 23., 6, 17., 0.);
                    l.enemy(x + 257., y - 11., if easy { 0 } else { 1 }, rel);
                    l.spikes.push(r(x + 295., y - 2., 24., 11.));
                    l.spike_bed(x + 405., y, bed);
                }
            }
            if i == 1 || i == steps / 2 + 1 {
                l.flags.push(v(x + w - 33., y - 11.));
            }
            if i == secret {
                l.ledge(x + 69., y - 146., 112., -8.);
                l.ledge(x + 213., y - 135., 169., 0.);
                l.crystal = v(x + 340. + rel, y - 155.);
                l.spring(x + 80., y - 142., v(3.6, -5.5));
                l.spring(x + 37., y - 3., v(1.8, -9.7));
                l.block(x + 303., y - 166., 14., 31., BlockKind::Phase);
                l.rings(x + 219., y - 152., 5, 17., 0.);
            }
            l.landscape_marker(x + 75. + (h % 43) as f32, Landmark::Palms);
            l.landscape_marker(x + w - 79., Landmark::Flowers);
            if matches!(zone.coast, Grove | Lagoon) {
                l.landscape_marker(x + w - 158., Landmark::Palms);
            }
            x += w;
        }
        let boss = act == 3;
        let tail = if boss { 720. } else { 278. };
        l.ground(x, y, &[(0., 0.), (tail, 0.)]);
        l.rings(x + 24., y - 21., 8, 17., 0.);
        if boss {
            l.flags.push(v(x + 151., y - 11.));
            l.arena = Some(r(x + 242., y - 196., 336., 196.));
            l.ledge(x + 352., y - 67., 70., 0.);
            l.ledge(x + 470., y - 67., 70., 0.);
        }
        l.end = v(x + tail - 66., y - 14.);
        l.length = x + tail;
        l
    }
}
