use crate::boss::Boss;
use crate::hero::Hero;
use crate::{input::*, level::*, math::*};
use std::f32::consts::{PI, TAU};

pub const POWER_NAMES: [&str; 9] = [
    "LATANIE",
    "TELEKINEZA",
    "KRIOKINEZA",
    "GRAWITACJA",
    "PRZENIKANIE",
    "ADMIN CHAOSU",
    "TELEPORTACJA",
    "SUPER SILA",
    "SUPER SZYBKOSC",
];
pub const POWER_DESC: [&str; 9] = [
    "Przytrzymaj moc i steruj w powietrzu.",
    "Przyciaga pierscienie i odrzuca wrogow.",
    "Zamraza wode, wrogow i pulsujace bramy.",
    "Wskaz kierunek i uzyj mocy.",
    "Przechodzi przez fioletowe przegrody.",
    "Impuls rani wrogow i wstrzymuje pulapki.",
    "Skok przestrzenny w wybranym kierunku.",
    "Kruszy pancerz, skaly i lod.",
    "Przyspiesza bieg i atakuje impetem.",
];
pub const POWER_TINT: [u32; 9] = [
    0x8dfff2, 0xfd8cff, 0x8ddcfe, 0xffcd6f, 0xb09fff, 0xffdc69, 0xff9fdd, 0xff9c76, 0x9afb74,
];

const BODY: f32 = 10.;
const DURATION: [f32; 9] = [0.14, 0.38, 0.67, 4.5, 2.4, 2.8, 0.4, 3.6, 3.1];
const COST: [f32; 9] = [4., 18., 35., 28., 36., 62., 30., 29., 35.];

#[derive(Clone, Copy)]
pub enum Sfx {
    Select,
    Jump,
    Ring,
    Spring,
    Charge,
    Dash,
    Damage,
    Lose,
    Win,
    Flag,
    Crystal,
    Hit,
    Power(usize),
    Warning,
    Boost,
    Transform,
    Strike(bool),
}

pub struct Particle {
    pub p: V,
    pub vel: V,
    pub life: f32,
    pub max: f32,
    pub color: u32,
    pub size: i32,
}
pub struct Ripple {
    pub p: V,
    pub life: f32,
    pub max: f32,
    pub radius: f32,
    pub color: u32,
}
pub struct Shot {
    pub p: V,
    pub vel: V,
    pub life: f32,
}
pub struct Spill {
    pub p: V,
    pub vel: V,
    pub life: f32,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Idle,
    Wait,
    Walk,
    Run,
    Sprint,
    Jump,
    Roll,
    Charge,
    Crouch,
    Brake,
    Fly,
    Swim,
    Hurt,
    Dead,
    Win,
    Cast(usize),
    Strike,
    Transform,
}

pub struct Player {
    pub p: V,
    pub v: V,
    pub normal: V,
    pub gravity: V,
    pub ground: bool,
    pub face: f32,
    pub roll: bool,
    pub charging: bool,
    pub charge: f32,
    pub drop: bool,
    pub jump_ready: bool,
    pub inv: f32,
    pub hurt: f32,
    pub dead: f32,
    pub idle: f32,
    pub anim: f32,
    pub wet: bool,
    pub pose: Pose,
    pub cast: f32,
    pub skill_pose: f32,
    pub aura: [f32; 9],
    pub battery: [f32; 9],
    track: Option<(usize, f32, f32)>,
    detach: f32,
    platform: Option<usize>,
    coyote: f32,
    jump_buffer: f32,
}
impl Player {
    pub fn on_loop(&self) -> bool {
        self.track.is_some()
    }

    fn new(p: V) -> Self {
        Self {
            p,
            v: v(0., 0.),
            normal: v(0., -1.),
            gravity: v(0., 1.),
            ground: false,
            face: 1.,
            roll: false,
            charging: false,
            charge: 0.,
            drop: false,
            jump_ready: false,
            inv: 0.,
            hurt: 0.,
            dead: 0.,
            idle: 0.,
            anim: 0.,
            wet: false,
            pose: Pose::Idle,
            cast: 0.,
            skill_pose: 0.,
            aura: [0.; 9],
            battery: [100.; 9],
            track: None,
            detach: 0.,
            platform: None,
            coyote: 0.,
            jump_buffer: 0.,
        }
    }
    pub fn speed(&self) -> f32 {
        self.v.len()
    }
}
pub enum Outcome {
    Running,
    Win,
    GameOver,
}

pub struct Run {
    pub level: Level,
    pub player: Player,
    pub camera: V,
    pub dticks: u32,
    pub clock: f32,
    pub rings: u32,
    pub collected: u32,
    pub score: u32,
    pub lives: u8,
    pub checkpoint: usize,
    pub crystal: bool,
    pub selected: usize,
    pub checkpoint_changed: bool,
    pub shard_changed: bool,
    pub outcome: Outcome,
    pub particles: Vec<Particle>,
    pub ripples: Vec<Ripple>,
    pub shots: Vec<Shot>,
    pub spill: Vec<Spill>,
    pub boss: Option<Boss>,
    pub sound: Vec<Sfx>,
    pub shake: f32,
    pub notice: (&'static str, f32),
    random: u32,
    pub boss_over: bool,
    pub practice: bool,
    pub player_two: bool,
    pub hero: Hero,
    pub ring_charge: u16,
    pub emeralds: u8,
    pub form_left: f32,
    pub form_flash: f32,
    pub chaos_meter: f32,
    skill_cooldown: f32,
    pub form_skill_cooldown: f32,
    super_flight_latch: bool,
}

fn timer(n: &mut f32, dt: f32) {
    *n = (*n - dt).max(0.);
}

impl Run {
    pub fn new(id: usize, check: usize, selected: usize, crystal: bool) -> Self {
        let level = Level::make(id);
        let checkpoint = check.min(level.flags.len());
        let start = if checkpoint > 0 {
            level.flags[checkpoint - 1] - v(0., 1.)
        } else {
            level.start
        };
        let boss = level.arena.map(|arena| Boss::new(id, arena));
        Self {
            level,
            player: Player::new(start),
            camera: v((start.x - 175.).max(0.), -8.),
            dticks: 0,
            clock: 0.,
            rings: 0,
            collected: 0,
            score: 0,
            lives: 3,
            checkpoint,
            crystal,
            selected,
            checkpoint_changed: false,
            shard_changed: false,
            outcome: Outcome::Running,
            particles: Vec::new(),
            ripples: Vec::new(),
            shots: Vec::new(),
            spill: Vec::new(),
            boss,
            sound: Vec::new(),
            shake: 0.,
            notice: ("", 0.),
            random: (id + 129) as u32,
            boss_over: false,
            practice: false,
            player_two: false,
            hero: Hero::Kairox,
            ring_charge: 0,
            emeralds: 0,
            form_left: 0.,
            form_flash: 0.,
            chaos_meter: 100.,
            skill_cooldown: 0.,
            form_skill_cooldown: 0.,
            super_flight_latch: false,
        }
    }

    pub fn practice(id: usize, selected: usize) -> Self {
        let mut run = Self::new(id, 0, selected, false);
        let arena = run
            .level
            .arena
            .expect("boss practice requires a boss arena");
        run.practice = true;
        run.checkpoint = run.level.flags.len();
        run.player = Player::new(v(arena.x + 53., 258.));
        run.camera = v((arena.x - 146.).max(0.), 20.);
        run.rings = 10;
        run
    }

    pub fn sparring(selected: usize, emeralds: u8) -> Self {
        let mut run = Self::practice(3, selected);
        run.boss = Some(Boss::sparring(run.level.arena.unwrap()));
        run.set_hero(Hero::Zyrox, 0, 0, emeralds);
        run
    }

    pub fn is_duel(&self) -> bool {
        self.boss.as_ref().is_some_and(|boss| boss.duel)
    }

    pub fn queue_jump(&mut self) {
        self.player.jump_buffer = 0.18;
    }

    pub fn set_hero(&mut self, hero: Hero, charge: u16, form_frames: u16, emeralds: u8) {
        self.hero = hero;
        self.ring_charge = charge.min(hero.ring_threshold());
        self.form_left = form_frames as f32 / 60.;
        self.emeralds = emeralds & 0x7f;
        if hero == Hero::Zyrox && self.form_left > 0. {
            self.chaos_meter = 0.;
        }
    }

    pub fn form_frames(&self) -> u16 {
        (self.form_left * 60.).ceil() as u16
    }

    pub fn transformed(&self) -> bool {
        self.form_left > 0.
    }

    pub fn pose_time(&self) -> f32 {
        let player = &self.player;
        match player.pose {
            Pose::Win => self.clock * 4.,
            Pose::Dead => (1.05 - player.dead) * 10.,
            Pose::Strike => 0.24 - player.skill_pose,
            Pose::Transform => 0.63 - self.form_flash,
            _ => player.anim,
        }
    }

    fn activate_form(&mut self, seconds: f32) {
        self.form_left = seconds;
        self.form_flash = 0.63;
        self.notice = (self.hero.form_name(), 2.2);
        self.player.inv = self.player.inv.max(0.68);
        let p = self.player.p;
        let color = self.hero.color();
        self.burst(p, color, 48, 4.3, 1.1);
        self.wave(p, color, 88., 0.58);
        self.shake = 5.5;
        self.sound.push(Sfx::Transform);
    }

    pub fn charge_rings(&mut self, amount: u32) {
        let threshold = self.hero.ring_threshold();
        if threshold == 0 {
            return;
        }
        self.ring_charge = (self.ring_charge as u32 + amount).min(threshold as u32) as u16;
        if self.ring_charge == threshold && !self.transformed() {
            self.ring_charge = 0;
            self.activate_form(if self.hero == Hero::Kairox { 30. } else { 25. });
        }
    }

    fn warp_destination(&self, origin: V, direction: V, steps: u8) -> V {
        let mut end = origin;
        for i in 1..=steps {
            let p = origin + direction * (i as f32 * 7.);
            if p.x < 12.
                || p.x > self.level.length - 12.
                || p.y < 44.
                || p.y > 369.
                || self.obstacle(p, 10., false)
                || self.level.surface(p.x).is_some_and(|(y, _)| p.y > y - 10.)
            {
                break;
            }
            end = p;
        }
        end
    }

    fn warp(&mut self, start: V, end: V, direction: V, color: u32) {
        for step in 0..12 {
            self.burst(start.lerp(end, step as f32 / 12.), color, 2, 1.2, 0.5);
        }
        self.player.p = end;
        self.player.v = direction * 3.;
        self.player.ground = false;
        self.player.platform = None;
        self.player.track = None;
        self.player.inv = self.player.inv.max(0.43);
        self.wave(end, color, 52., 0.3);
    }

    fn hero_controls(&mut self, input: &Input, dt: f32) {
        timer(&mut self.skill_cooldown, dt);
        timer(&mut self.form_skill_cooldown, dt);
        if self.hero == Hero::Zyrox && !self.transformed() {
            self.chaos_meter = (self.chaos_meter + dt * 9.).min(100.);
        }
        if self.player.hurt > 0. {
            return;
        }
        if input.x() != 0. {
            self.player.face = input.x().signum();
        }
        let origin = self.player.p;
        let face = self.player.face;
        let color = self.hero.color();
        let upgraded = self.transformed();

        if input.press[FORM] {
            match self.hero {
                Hero::Zyrox if !upgraded && self.chaos_meter >= 100. => {
                    self.chaos_meter = 0.;
                    self.activate_form(18. + self.emeralds.count_ones() as f32 * 2.);
                }
                Hero::Zyrox if upgraded && self.form_skill_cooldown <= 0. => {
                    let crystals = self.emeralds.count_ones() as f32;
                    let radius = 126. + crystals * 12.;
                    self.form_skill_cooldown = 4.8 - crystals * 0.24;
                    self.player.aura[5] = 1.7 + crystals * 0.16;
                    self.player.cast = 0.35;
                    self.shake = 6.;
                    self.wave(origin, color, radius, 0.63);
                    self.burst(origin, color, 35, 4., 0.92);
                    self.shots
                        .retain(|s| (s.p - origin).len2() > radius * radius);
                    for e in &mut self.level.enemies {
                        if e.hp > 0 && (e.p - origin).len2() < radius * radius {
                            e.hp -= 2;
                            e.ice = 2.4;
                            e.vel = (e.p - origin).unit() * 5.;
                        }
                    }
                    if self
                        .boss
                        .as_ref()
                        .is_some_and(|b| b.engaged && (b.p - origin).len2() < radius * radius)
                    {
                        self.boss_hit(if crystals >= 5. { 3 } else { 2 }, true);
                    }
                    self.sound.push(Sfx::Power(5));
                }
                Hero::Violetta if upgraded && self.form_skill_cooldown <= 0. => {
                    let input_dir = v(input.x(), input.y());
                    let direction = if input_dir.len2() > 0. {
                        input_dir.unit()
                    } else {
                        v(face, 0.)
                    };
                    let end = self.warp_destination(origin, direction, 26);
                    if (end - origin).len2() > 40. {
                        self.form_skill_cooldown = 1.12;
                        self.warp(origin, end, direction, color);
                        self.player.cast = 0.27;
                        self.sound.push(Sfx::Power(6));
                    }
                }
                _ => {}
            }
        }

        self.super_flight_latch = self.hero == Hero::Zyrox
            && self.transformed()
            && input.down[SKILL]
            && (input.down[UP] || self.super_flight_latch);
        if self.super_flying(input) {
            self.player.track = None;
            self.player.charging = false;
            self.player.detach = 0.15;
        }

        if input.press[SKILL]
            && self.skill_cooldown <= 0.
            && self.hero != Hero::Kairox
            && !self.super_flying(input)
        {
            let violet = self.hero == Hero::Violetta;
            let reach = if violet {
                if upgraded { 54. } else { 39. }
            } else if upgraded {
                46.
            } else {
                33.
            };
            let power = if upgraded { 3 } else { 2 };
            self.skill_cooldown = if violet { 0.44 } else { 0.37 };
            self.player.skill_pose = 0.24;
            self.player.v.x += face * if violet { 4.7 } else { 1.7 };
            let area = |p: V| {
                (p.y - origin.y).abs() < 27.
                    && (p.x - origin.x) * face >= -9.
                    && (p.x - origin.x) * face <= reach
            };
            for e in &mut self.level.enemies {
                if e.hp > 0 && area(e.p) {
                    e.hp -= power;
                    e.hit = 0.4;
                    e.vel = v(face * (reach * 0.14), -2.4);
                    self.score += if e.hp <= 0 { 150 } else { 30 };
                }
            }
            for b in &mut self.level.blocks {
                let p = v(b.area.x + b.area.w * 0.5, b.area.y + b.area.h * 0.5);
                if area(p) && (b.kind == BlockKind::Break || (upgraded && b.kind == BlockKind::Ice))
                {
                    b.gone = true;
                }
            }
            if self
                .boss
                .as_ref()
                .is_some_and(|b| b.engaged && (area(b.p) || (b.p - origin).len2() < 31. * 31.))
            {
                self.boss_hit(power, upgraded);
            }
            let hit = origin + v(face * reach * 0.55, 0.);
            self.burst(
                hit,
                color,
                if upgraded { 22 } else { 10 },
                reach * 0.061,
                0.44,
            );
            self.wave(hit, color, reach * 0.68, 0.28);
            self.sound.push(Sfx::Strike(violet));
            self.shake = if upgraded { 4.1 } else { 2.0 };
        }
    }

    fn super_flying(&self, input: &Input) -> bool {
        self.transformed()
            && input.down[SKILL]
            && match self.hero {
                Hero::Kairox => true,
                Hero::Zyrox => input.down[UP] || self.super_flight_latch,
                Hero::Violetta => false,
            }
    }

    fn random(&mut self) -> f32 {
        self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.random >> 8) as f32) / 16777216.
    }
    pub fn burst(&mut self, p: V, color: u32, n: usize, speed: f32, life: f32) {
        for _ in 0..n {
            if self.particles.len() >= 300 {
                break;
            }
            let angle = self.random() * TAU;
            let speed = speed * (0.25 + self.random() * 0.75);
            let max = life * (0.5 + self.random() * 0.5);
            self.particles.push(Particle {
                p,
                vel: v(angle.cos(), angle.sin()) * speed,
                life: max,
                max,
                color,
                size: 1 + (speed / 1.4) as i32,
            });
        }
    }
    fn wave(&mut self, p: V, color: u32, radius: f32, life: f32) {
        self.ripples.push(Ripple {
            p,
            life,
            max: life,
            radius,
            color,
        });
    }
    fn attack(&self) -> i8 {
        let p = &self.player;
        if p.aura[7] > 0. || (p.skill_pose > 0.08 && self.transformed()) {
            3
        } else if p.skill_pose > 0.08 || (p.aura[8] > 0. && p.speed() > 4.) {
            2
        } else if p.roll || p.track.is_some() {
            1
        } else {
            0
        }
    }
    fn sand(&mut self) {
        let p = &self.player;
        self.burst(
            p.p - p.normal * 9. - v(p.face * 6., 0.),
            self.level.zone.light,
            3,
            1.2,
            0.25,
        );
    }
    fn obstacle(&self, p: V, radius: f32, phase: bool) -> bool {
        self.level
            .blocks
            .iter()
            .any(|b| !b.gone && !(b.kind == BlockKind::Phase && phase) && b.area.near(p, radius))
            || self.level.arena.is_some_and(|a| {
                self.boss.as_ref().is_some_and(|b| b.engaged && b.hp > 0)
                    && (r(a.x - 5., 53., 5., 217.).near(p, radius)
                        || r(a.x + a.w, 53., 5., 217.).near(p, radius))
            })
    }

    fn power(&mut self, input: &Input) {
        let id = self.selected;
        let p = &self.player;
        let flight = id == 0 && input.down[POWER] && p.battery[0] >= COST[0] && p.aura[0] < 0.1;
        if (!input.press[POWER] && !flight)
            || p.battery[id] < COST[id]
            || (id != 0 && p.cast > 0.15)
        {
            return;
        }
        let origin = p.p;
        let face = p.face;
        let control = v(input.x(), input.y());
        let direction = if control.len2() > 0. {
            control.unit()
        } else {
            v(face, 0.)
        };
        let mut destination = origin;
        if id == 6 {
            destination = self.warp_destination(origin, direction, 19);
            if (destination - origin).len2() < 40. {
                self.sound.push(Sfx::Select);
                return;
            }
        }
        let p = &mut self.player;
        let announce = id != 0 || p.aura[0] <= 0.;
        p.battery[id] -= COST[id];
        p.aura[id] = DURATION[id];
        p.cast = if id == 0 { 0.15 } else { 0.32 };
        let color = POWER_TINT[id];
        if announce {
            self.sound.push(Sfx::Power(id));
            self.burst(origin, color, if id == 5 { 36 } else { 14 }, 2.6, 0.6);
            self.wave(
                origin,
                color,
                [44., 140., 125., 70., 61., 200., 42., 86., 76.][id],
                0.48,
            );
        }
        match id {
            0 => {
                self.player.ground = false;
                self.player.platform = None;
                self.player.track = None;
                self.player.detach = 0.12;
            }
            1 => {
                for ring in self
                    .level
                    .rings
                    .iter_mut()
                    .filter(|r| !r.got && (r.p - origin).len2() < 155. * 155.)
                {
                    ring.p = ring.p.lerp(origin, 0.72);
                }
                for e in &mut self.level.enemies {
                    let diff = e.p - origin;
                    if e.hp > 0 && diff.len2() < 138. * 138. {
                        e.vel = if diff.len2() > 1. {
                            diff.unit() * 5.2
                        } else {
                            v(face * 5.2, -1.)
                        };
                        e.hit = 0.4;
                        e.hp -= 1;
                        self.score += if e.hp <= 0 { 150 } else { 30 };
                    }
                }
                for s in &mut self.shots {
                    let d = s.p - origin;
                    if d.len2() < 152. * 152. {
                        s.vel = d.unit() * 5.5;
                    }
                }
            }
            2 => {
                for e in &mut self.level.enemies {
                    if (e.p - origin).len2() < 147. * 147. {
                        e.ice = 6.;
                    }
                }
                for b in &mut self.level.blocks {
                    if b.kind == BlockKind::Ice && b.area.near(origin, 143.) {
                        b.frozen = 6.;
                    }
                }
                for water in &mut self.level.pools {
                    if water.area.near(origin, 135.) {
                        water.ice = 7.;
                    }
                }
                self.shots.retain(|s| (s.p - origin).len2() > 134. * 134.);
                if let Some(boss) = &mut self.boss {
                    if boss.engaged && (boss.p - origin).len2() < 142. * 142. {
                        boss.freeze = 0.95;
                    }
                }
            }
            3 => {
                let p = &mut self.player;
                let d = if control.x.abs() > control.y.abs() {
                    v(control.x.signum(), 0.)
                } else if control.y != 0. {
                    v(0., control.y.signum())
                } else {
                    v(-p.gravity.y, p.gravity.x)
                };
                p.gravity = d;
                p.normal = -d;
                p.v = p.v * 0.45 + d * 2.3;
                p.ground = false;
                p.platform = None;
                p.track = None;
            }
            4 => {}
            5 => {
                self.shake = 7.;
                self.shots.clear();
                for e in &mut self.level.enemies {
                    if e.hp > 0 && (e.p - origin).len2() < 210. * 210. {
                        e.hp = 0;
                        self.score += 150;
                    }
                }
                for b in &mut self.level.blocks {
                    if matches!(b.kind, BlockKind::Break | BlockKind::Ice)
                        && b.area.near(origin, 200.)
                    {
                        b.gone = true;
                    }
                }
                if self
                    .boss
                    .as_ref()
                    .is_some_and(|b| b.engaged && (b.p - origin).len2() < 194. * 194.)
                {
                    self.boss_hit(2, true);
                }
            }
            6 => self.warp(origin, destination, direction, color),
            7 => self.shake = 3.,
            _ => {
                self.player.v.x = face * self.player.v.x.abs().max(9.);
                self.player.roll = false;
            }
        }
    }

    fn move_body(&mut self) {
        let attack = self.attack();
        let is_phase = self.player.aura[4] > 0.;
        let p = &mut self.player;
        let dir = p.gravity;
        let radius = BODY;
        let arena = self
            .level
            .arena
            .filter(|_| self.boss.as_ref().is_some_and(|b| b.engaged && b.hp > 0));
        let steps = (p.v.len() / 4.).ceil().max(1.) as i32;
        let bias = if p.ground && p.gravity.y > 0. && p.detach == 0. {
            5.
        } else {
            0.
        };
        let mut broken = Vec::new();
        let mut ground = false;
        let mut platform = None;
        for _ in 0..steps {
            let old = p.p;
            let mut pos = old + p.v * (1. / steps as f32);
            pos.x = pos.x.clamp(radius, self.level.length - radius);
            if let Some(a) = arena {
                let clipped = pos.x.clamp(a.x + radius, a.x + a.w - radius);
                if clipped != pos.x {
                    p.v.x = 0.;
                    pos.x = clipped;
                }
            }
            let old_p = old;
            if pos.y < 44. + radius {
                pos.y = 44. + radius;
                p.v.y = p.v.y.max(0.);
                if dir.y < 0. {
                    ground = true;
                    p.normal = v(0., 1.);
                }
            }
            if dir.x != 0. && (pos.x <= radius || pos.x >= self.level.length - radius) {
                if (dir.x < 0. && pos.x <= radius)
                    || (dir.x > 0. && pos.x >= self.level.length - radius)
                {
                    p.v.x = 0.;
                    ground = true;
                    p.normal = -dir;
                }
            }
            for b in &mut self.level.blocks {
                if b.gone
                    || (b.kind == BlockKind::Phase && (is_phase || b.area.point(old)))
                    || (b.kind == BlockKind::Ice && b.frozen == 0. && p.aura[5] > 0.)
                    || !b.area.near(pos, radius)
                {
                    continue;
                }
                if (b.kind == BlockKind::Break && attack > 0)
                    || (b.kind == BlockKind::Ice && (b.frozen > 0. || attack >= 3))
                {
                    b.gone = true;
                    broken.push(v(b.area.x + b.area.w * 0.5, b.area.y + b.area.h * 0.5));
                    continue;
                }
                let l = b.area.x - radius;
                let rr = b.area.x + b.area.w + radius;
                let t = b.area.y - radius;
                let bb = b.area.y + b.area.h + radius;
                let (normal, depth) = if old_p.x <= l {
                    (v(-1., 0.), pos.x - l)
                } else if old_p.x >= rr {
                    (v(1., 0.), rr - pos.x)
                } else if old_p.y <= t {
                    (v(0., -1.), pos.y - t)
                } else if old_p.y >= bb {
                    (v(0., 1.), bb - pos.y)
                } else {
                    [
                        (v(-1., 0.), pos.x - l),
                        (v(1., 0.), rr - pos.x),
                        (v(0., -1.), pos.y - t),
                        (v(0., 1.), bb - pos.y),
                    ]
                    .into_iter()
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap()
                };
                pos += normal * depth;
                p.v -= normal * p.v.dot(normal).min(0.);
                if normal.dot(-dir) > 0.75 {
                    ground = true;
                    p.normal = normal;
                }
            }
            if let Some((y, i)) = self.level.surface(pos.x) {
                let line = self.level.floor[i];
                let top = y - radius;
                let feet = pos.y - top;
                let ceiling = dir.y < 0.;
                if !ceiling && feet >= -bias && old.y <= top + 12. && (p.v.y >= -0.1 || p.ground) {
                    pos.y = top;
                    ground = dir.y > 0.;
                    p.normal = line.normal;
                    let tangent = v(-line.normal.y, line.normal.x);
                    let vx = p.v.x;
                    let speed = tangent.dot(p.v);
                    p.v = if p.ground && dir.y > 0. {
                        tangent * (vx / tangent.x.max(0.5))
                    } else if dir.y > 0. {
                        tangent * (speed * 0.93)
                    } else {
                        v(vx, p.v.y.min(0.))
                    };
                } else if feet > 0. && old.y <= top + 16. {
                    pos.y = top;
                    p.v.y = p.v.y.min(0.);
                }
            }
            if dir.y > 0. && p.v.y >= -0.1 {
                for line in &self.level.lines {
                    if pos.x < line.a.x || pos.x > line.b.x {
                        continue;
                    }
                    let top = line.y(pos.x) - radius;
                    if old.y <= top + 5. && pos.y >= top - bias.min(2.) {
                        pos.y = top;
                        p.v.y = 0.;
                        p.normal = line.normal;
                        ground = true;
                    }
                }
                for (i, m) in self.level.movers.iter().enumerate() {
                    let top = m.p.y - radius;
                    if (pos.x - m.p.x).abs() <= m.width * 0.5 + 3.
                        && old.y <= top + 6.
                        && pos.y >= top - 1.
                    {
                        pos.y = top;
                        p.v.y = 0.;
                        p.normal = v(0., -1.);
                        ground = true;
                        platform = Some(i);
                    }
                }
                for w in &self.level.pools {
                    let top = w.area.y - radius;
                    if w.ice > 0.
                        && pos.x >= w.area.x
                        && pos.x <= w.area.x + w.area.w
                        && old.y <= top + 5.
                        && pos.y >= top - 1.
                    {
                        pos.y = top;
                        p.v.y = 0.;
                        p.normal = v(0., -1.);
                        ground = true;
                    }
                }
            }
            p.p = pos;
        }
        p.platform = platform;
        p.ground = ground;
        for pos in broken {
            self.score += 75;
            self.burst(pos, 0xccb4ad, 11, 2.6, 0.65);
            self.sound.push(Sfx::Hit);
        }
    }

    fn motion(&mut self, input: &Input) {
        if let Some((i, t, speed)) = self.player.track {
            let l = &mut self.level.loops[i];
            let p = &mut self.player;
            let tangent = l.tangent(t).unit();
            let speed = (speed + tangent.y * 0.16 + 0.09).clamp(5.2, 14.);
            let t = t + speed / l.tangent(t).len().max(36.);
            if t >= 1. {
                p.track = None;
                p.p = l.point(1.) - v(0., BODY);
                p.v = v(speed, 0.);
                p.normal = v(0., -1.);
                p.ground = true;
                if !l.done {
                    self.score += 200;
                    l.done = true;
                    self.sound.push(Sfx::Dash);
                }
            } else {
                let dir = l.tangent(t).unit();
                p.track = Some((i, t, speed));
                p.normal = v(dir.y, -dir.x);
                p.p = l.point(t) + p.normal * BODY;
                p.v = dir * speed;
                p.ground = true;
                if input.press[JUMP] && t > 0.12 {
                    p.v += p.normal * 4.8;
                    p.track = None;
                    p.ground = false;
                    p.detach = 0.19;
                    p.roll = true;
                }
            }
            return;
        }
        let super_flying = self.super_flying(input);
        let formed = self.transformed();
        let run_limit = match (self.hero, formed) {
            (Hero::Kairox, false) => 7.0,
            (Hero::Zyrox, false) => 7.35,
            (Hero::Violetta, false) => 8.15,
            (Hero::Kairox, true) => 12.2,
            (Hero::Zyrox, true) => 10.8,
            (Hero::Violetta, true) => 11.5,
        };
        let jump = if self.hero == Hero::Violetta {
            if formed { 8.65 } else { 6.6 }
        } else {
            6.15
        };
        let p = &mut self.player;
        if let Some(i) = p.platform {
            let m = &self.level.movers[i];
            p.p += m.p - m.old;
        }
        p.wet = self
            .level
            .pools
            .iter()
            .any(|w| w.area.point(p.p + v(0., 2.)) && w.ice == 0.);
        let intent = input.x();
        let vertical = input.y();
        let dir = p.gravity;
        let across = if dir.x != 0. { v(0., 1.) } else { v(1., 0.) };
        let input_ax = if dir.x != 0. { vertical } else { intent };
        let boost = p.aura[8] > 0.;
        let flying = super_flying || (p.aura[0] > 0. && input.down[POWER] && self.selected == 0);
        let can_drive = p.hurt <= 0.;
        if intent != 0. {
            p.face = intent.signum();
        }
        if input.press[JUMP] {
            p.jump_buffer = p.jump_buffer.max(0.18);
        }
        if p.ground {
            p.coyote = 0.10;
        }
        if input.release[JUMP] && p.v.dot(dir) < -3.5 && p.jump_ready {
            p.v += dir * (-3.5 - p.v.dot(dir));
            p.jump_ready = false;
        }
        if p.ground
            && dir.y > 0.
            && !p.wet
            && !flying
            && vertical > 0.
            && p.v.x.abs() < 1.3
            && input.press[JUMP]
        {
            p.charging = true;
            p.charge = (p.charge + 0.26).min(1.);
            p.v = v(0., 0.);
            p.jump_buffer = 0.;
            self.sound.push(Sfx::Charge);
        }
        if p.charging {
            p.charge = (p.charge + 0.014).min(1.);
            if vertical <= 0. {
                p.v = v(p.face * (6.4 + p.charge * 4.5), 0.);
                p.roll = true;
                p.charging = false;
                p.charge = 0.;
                self.sound.push(Sfx::Dash);
                self.shake = 2.;
            } else {
                p.v = v(0., 0.);
            }
        } else if can_drive && !flying && p.jump_buffer > 0. && p.coyote > 0. {
            p.v += p.normal * if p.wet { 4.1 } else { jump };
            p.detach = 0.13;
            p.coyote = 0.;
            p.jump_buffer = 0.;
            p.ground = false;
            p.platform = None;
            p.roll = true;
            p.jump_ready = true;
            p.drop = false;
            self.sound.push(Sfx::Jump);
        } else if can_drive && !p.ground && input.press[JUMP] && !p.jump_ready && !flying && !p.wet
        {
            p.drop = true;
        }
        if can_drive
            && p.ground
            && !p.charging
            && (input.press[ROLL] || (vertical > 0. && dir.y > 0. && p.v.x.abs() > 2.8))
        {
            p.roll = true;
        }
        let brake = p.ground && !p.roll && input_ax * p.v.dot(across) < -2.4;
        if can_drive && !p.charging && !flying {
            let current = p.v.dot(across);
            let limit = if boost {
                13.3
            } else if p.wet {
                3.7
            } else {
                run_limit
            };
            let mut next = current;
            if input_ax != 0. {
                let acc = if p.roll {
                    0.055
                } else if !p.ground {
                    0.22
                } else if brake {
                    0.52
                } else {
                    0.29
                };
                if current * input_ax < limit {
                    next = current + input_ax * acc;
                }
            } else if p.ground {
                next = toward(current, 0., if p.roll { 0.026 } else { 0.20 });
            }
            if current.abs() > limit && !p.roll {
                next = toward(next, input_ax * limit, 0.09);
            }
            let slope = if p.ground && dir.y > 0. {
                p.normal.x * if p.roll { 0.43 } else { 0.27 }
            } else {
                0.
            };
            next = (next + slope).clamp(-15., 15.);
            p.v += across * (next - current);
            if p.ground && dir.y > 0. {
                p.v.y = p.v.x * p.normal.x / (-p.normal.y).max(0.3);
            }
        }
        if flying {
            p.roll = false;
            p.ground = false;
            p.platform = None;
            p.v = v(
                toward(p.v.x, intent * if super_flying { 8.0 } else { 5.8 }, 0.53),
                toward(p.v.y, vertical * if super_flying { 6.3 } else { 5.1 }, 0.52),
            );
        } else if p.ground && dir.y > 0. && p.detach == 0. {
            p.v.y += 0.14;
        } else {
            let force = if p.wet { 0.085 } else { 0.255 };
            p.v += dir * force;
            let max = if p.wet { 3.1 } else { 11.9 };
            let axial = p.v.dot(dir);
            p.v -= dir * (axial - max).max(0.);
            if p.wet && input.down[JUMP] && dir.y > 0. {
                p.v.y = toward(p.v.y, -3.3, 0.28);
            }
        }
        let old = p.p;
        let was_ground = p.ground;
        self.move_body();
        let p = &mut self.player;
        if !was_ground && p.ground {
            p.jump_ready = false;
            if p.drop {
                p.v.x = p.face * p.v.x.abs().max(8.4);
                p.roll = true;
                p.drop = false;
                self.sound.push(Sfx::Dash);
            } else if !input.down[DOWN] && !input.down[ROLL] {
                p.roll = false;
            }
        }
        if p.ground && p.v.x.abs() < 1.25 && !p.charging {
            p.roll = false;
        }
        if p.ground && p.gravity.y > 0. && p.v.x > 0.4 {
            for strip in &mut self.level.boosters {
                if strip.ready == 0.
                    && (p.p.x - strip.p.x).abs() < 14.
                    && (p.p.y - strip.p.y + BODY).abs() < 15.
                {
                    p.v.x = p.v.x.max(8.7);
                    p.roll = true;
                    p.charging = false;
                    strip.ready = 0.56;
                    self.sound.push(Sfx::Boost);
                    break;
                }
            }
        }
        if p.ground && p.gravity.y > 0. && p.v.x >= 4.35 {
            for (i, track) in self.level.loops.iter().enumerate() {
                if old.x < track.x && p.p.x >= track.x && (p.p.y + BODY - track.y).abs() < 11. {
                    p.track = Some((i, 0., p.v.x.max(5.6)));
                    p.roll = true;
                    self.sound.push(Sfx::Dash);
                    break;
                }
            }
        }
        for spring in &mut self.level.springs {
            if spring.timer == 0.
                && (spring.p.x - p.p.x).abs() < 14.
                && (spring.p.y - p.p.y - 8.).abs() < 12.
            {
                p.v = spring.kick;
                p.ground = false;
                p.detach = 0.19;
                p.platform = None;
                p.roll = true;
                spring.timer = 0.38;
                self.sound.push(Sfx::Spring);
            }
        }
        let speed = p.speed();
        if brake && self.dticks % 3 == 0 {
            self.sand();
        }
        let p = &mut self.player;
        if speed < 0.16 && p.ground && !p.charging && !input.down[DOWN] {
            p.idle += 1. / 60.;
        } else {
            p.idle = 0.;
        }
        p.anim += if p.ground {
            (speed * 0.14).max(0.11)
        } else {
            0.29
        };
        p.pose = if p.hurt > 0. {
            Pose::Hurt
        } else if self.form_flash > 0.2 {
            Pose::Transform
        } else if p.skill_pose > 0. {
            Pose::Strike
        } else if p.cast > 0. && self.selected != 0 {
            Pose::Cast(self.selected)
        } else if flying {
            Pose::Fly
        } else if p.wet {
            Pose::Swim
        } else if p.charging {
            Pose::Charge
        } else if !p.ground {
            Pose::Jump
        } else if p.roll || p.track.is_some() {
            Pose::Roll
        } else if brake {
            Pose::Brake
        } else if input.down[DOWN] && speed < 0.7 {
            Pose::Crouch
        } else if speed > 8.0 {
            Pose::Sprint
        } else if speed > 4.0 {
            Pose::Run
        } else if speed > 0.18 {
            Pose::Walk
        } else if p.idle > 4.8 {
            Pose::Wait
        } else {
            Pose::Idle
        };
    }

    fn boss_hit(&mut self, damage: i8, force: bool) -> bool {
        let Some(b) = &mut self.boss else {
            return false;
        };
        if b.hp <= 0 || b.hit > 0. || (!force && !b.vulnerable()) {
            return false;
        }
        b.hp = (b.hp - damage).max(0);
        b.hit = 0.7;
        let p = b.p;
        let dead = b.hp == 0;
        if dead {
            b.strikes.clear();
        }
        self.shake = if dead { 11. } else { 4. };
        self.score += if dead { 3000 } else { 300 };
        self.sound.push(if dead { Sfx::Crystal } else { Sfx::Hit });
        self.burst(
            p,
            if dead { 0xffd86a } else { 0xff9cd4 },
            if dead { 55 } else { 18 },
            4.5,
            1.,
        );
        self.wave(p, 0xffd86a, if dead { 105. } else { 55. }, 0.55);
        if dead {
            if !self.practice {
                if let Some(i) = crate::boss::ENCOUNTERS
                    .iter()
                    .take(7)
                    .position(|spec| spec.act == self.level.id)
                {
                    self.emeralds |= 1 << i;
                }
            }
            self.boss_over = true;
            self.shots.clear();
            self.notice = ("STRAZNIK POKONANY", 3.);
        }
        true
    }

    fn hazards(&mut self, dt: f32) {
        let p = self.player.p;
        let attack = self.attack();
        let slow = self.player.aura[5] > 0.;
        let rate = if slow { 0.26 } else { 1. };
        let mut danger = self
            .level
            .spikes
            .iter()
            .any(|spike| !slow && spike.near(p, 7.));
        let mut hit = Vec::new();
        let mut bounce = false;
        for e in &mut self.level.enemies {
            timer(&mut e.ice, dt);
            timer(&mut e.hit, dt);
            if e.hp <= 0 {
                continue;
            }
            if e.ice <= 0. {
                e.clock += dt * rate;
                e.p += e.vel * rate;
                e.vel = e.vel * 0.93;
                let px = e.home.x
                    + (e.clock * if e.kind == 2 { 1.4 } else { 2.1 }).sin()
                        * (if e.kind == 1 { 37. } else { 26. });
                e.p.x = mix(e.p.x, px, 0.065 * rate);
                let y = if e.kind == 1 {
                    e.home.y - 13. + (e.clock * 2.3).sin() * 15.
                } else {
                    terrain_surface(&self.level.floor, e.p.x).map_or(e.home.y, |(y, _)| y - 10.)
                };
                e.p.y = mix(e.p.y, y, 0.15 * rate);
                if e.kind == 2
                    && (e.p - p).len2() < 245. * 245.
                    && (e.clock * 0.5).fract() < 0.01
                    && self.dticks % 3 == 0
                    && self.shots.len() < 50
                {
                    self.shots.push(Shot {
                        p: e.p,
                        vel: (p - e.p).unit() * 2.5,
                        life: 2.6,
                    });
                }
            }
            if (e.p - p).len2() < 19. * 19. {
                if ((attack > 0 || e.ice > 0.) && e.hit == 0.)
                    || (p.y < e.p.y - 4. && self.player.v.y > 1.5 && e.hit == 0.)
                {
                    e.hp -= attack.max(1);
                    e.hit = 0.28;
                    hit.push(e.p);
                    bounce = true;
                    self.score += if e.hp <= 0 { 150 } else { 30 };
                } else if attack == 0 && e.ice <= 0. && e.hit == 0. {
                    danger = true;
                }
            }
        }
        for position in hit {
            self.burst(position, 0xf9bc65, 12, 2.4, 0.5);
            self.sound.push(Sfx::Hit);
        }

        if let (Some(b), Some(a)) = (&mut self.boss, self.level.arena) {
            if !b.engaged && p.x > a.x + 20. && p.x < a.x + a.w - 18. && p.y > 54. {
                b.engaged = true;
                self.notice = (b.name(self.level.zone.acts[3]), 2.2);
                self.sound.push(Sfx::Flag);
            }
            if b.engaged && b.hp > 0 {
                let before = b.strikes.len();
                self.player.v += b.tick(a, p, dt, slow, &mut self.shots);
                if b.strikes.len() > before {
                    self.sound.push(Sfx::Warning);
                }
                danger |= !slow
                    && b.strikes
                        .iter()
                        .any(|s| s.delay <= 0. && s.area.near(p, 5.));
                let touching = (b.p - p).len2() < 29. * 29.;
                if touching {
                    let exposed = b.vulnerable();
                    let stomp = p.y < b.p.y - 8. && self.player.v.y > 1.5;
                    if (attack > 0 || stomp)
                        && (exposed || attack >= 3)
                        && self.boss_hit(attack.max(1), attack >= 3)
                    {
                        self.player.inv = self.player.inv.max(0.3);
                        bounce = true;
                    } else if attack == 0 || !exposed {
                        danger = true;
                    }
                }
            }
        }
        if bounce && self.player.gravity.y > 0. {
            self.player.v.y = -4.8;
            self.player.ground = false;
            self.player.detach = 0.13;
        }
        for shot in &mut self.shots {
            shot.p += shot.vel * rate;
            timer(&mut shot.life, dt);
            if (shot.p - p).len2() < 12. * 12. && self.player.inv == 0. {
                danger = true;
                shot.life = 0.;
            }
        }
        self.shots.retain(|s| s.life > 0.);
        if danger && self.player.inv == 0. {
            self.damage();
        }
    }

    fn damage(&mut self) {
        if self.player.dead > 0. || (self.hero == Hero::Kairox && self.transformed()) {
            return;
        }
        let p = self.player.p;
        if self.rings == 0 {
            self.die();
            return;
        }
        for i in 0..self.rings.min(20) {
            let angle = -PI * (0.08 + 0.84 * i as f32 / 19.);
            self.spill.push(Spill {
                p,
                vel: v(angle.cos(), angle.sin()) * (3.0 + (i % 3) as f32 * 0.57),
                life: 3.2,
            });
        }
        self.rings = 0;
        self.player.inv = 2.0;
        self.player.hurt = 0.36;
        self.player.v = v(-self.player.face * 3.8, -4.2);
        self.player.ground = false;
        self.player.track = None;
        self.player.roll = false;
        self.player.charging = false;
        self.player.detach = 0.18;
        self.sound.push(Sfx::Damage);
        self.shake = 7.;
        self.burst(p, 0xffc26f, 20, 3.1, 0.6);
    }

    fn die(&mut self) {
        if self.player.dead > 0. {
            return;
        }
        self.player.dead = 1.05;
        self.player.v = v(0., -4.6);
        self.player.pose = Pose::Dead;
        self.lives = self.lives.saturating_sub(1);
        self.sound.push(Sfx::Lose);
        self.shake = 8.;
        self.wave(self.player.p, 0xff8ba2, 67., 0.65);
    }

    pub fn retry(&mut self) {
        let (hero, charge, frames, emeralds) = (
            self.hero,
            self.ring_charge,
            self.form_frames(),
            self.emeralds,
        );
        if self.practice {
            *self = if self.is_duel() {
                Self::sparring(self.selected, emeralds)
            } else {
                Self::practice(self.level.id, self.selected)
            };
            self.set_hero(hero, charge, frames, emeralds);
            return;
        }
        let player_two = self.player_two;
        let rings = self.collected;
        let score = self.score;
        let time = self.dticks;
        *self = Self::new(self.level.id, self.checkpoint, self.selected, self.crystal);
        self.set_hero(hero, charge, frames, emeralds);
        self.player_two = player_two;
        self.collected = rings;
        self.score = score;
        self.dticks = time;
    }
    pub fn update(&mut self, input: &Input) {
        let dt = 1. / 60.;
        self.clock += dt;
        self.shake *= 0.82;
        timer(&mut self.notice.1, dt);
        self.fx(dt);
        if !matches!(self.outcome, Outcome::Running) {
            return;
        }
        self.dticks += 1;
        timer(&mut self.form_left, dt);
        timer(&mut self.form_flash, dt);
        if self.player.dead > 0. {
            self.player.p += self.player.v;
            self.player.v.y += 0.22;
            timer(&mut self.player.dead, dt);
            if self.player.dead == 0. {
                if self.lives == 0 {
                    self.outcome = Outcome::GameOver;
                } else {
                    let start = if self.practice {
                        v(self.level.arena.unwrap().x + 53., 258.)
                    } else if self.checkpoint > 0 {
                        self.level.flags[self.checkpoint - 1] - v(0., 1.)
                    } else {
                        self.level.start
                    };
                    self.player = Player::new(start);
                    self.player.inv = 2.0;
                    self.camera.x = (start.x - 175.).max(0.);
                    self.rings = if self.practice { 10 } else { 0 };
                    self.spill.clear();
                    self.shots.clear();
                    if let Some(b) = &mut self.boss {
                        b.engaged = false;
                        b.strikes.clear();
                    }
                }
            }
            return;
        }
        {
            let p = &mut self.player;
            timer(&mut p.inv, dt);
            timer(&mut p.hurt, dt);
            timer(&mut p.cast, dt);
            timer(&mut p.skill_pose, dt);
            timer(&mut p.detach, dt);
            timer(&mut p.coyote, dt);
            timer(&mut p.jump_buffer, dt);
            for i in 0..9 {
                timer(&mut p.aura[i], dt);
                if p.aura[i] <= 0. {
                    p.battery[i] = (p.battery[i] + if i == 0 { 0.79 } else { 0.205 }).min(100.);
                }
            }
            if p.aura[3] == 0. && p.gravity != v(0., 1.) {
                p.gravity = v(0., 1.);
                p.ground = false;
                p.platform = None;
            }
        }
        if input.press[NEXT] || input.press[PREV] {
            self.selected = (self.selected + if input.press[NEXT] { 1 } else { 8 }) % 9;
            self.sound.push(Sfx::Select);
        }
        self.power(input);
        self.hero_controls(input, dt);
        for pl in &mut self.level.movers {
            pl.old = pl.p;
            pl.p = pl.home
                + v(
                    (self.clock * 1.8 + pl.phase).sin() * pl.span.x,
                    (self.clock * 1.5 + pl.phase).cos() * pl.span.y,
                );
        }
        for pool in &mut self.level.pools {
            timer(&mut pool.ice, dt);
        }
        for b in &mut self.level.blocks {
            timer(&mut b.frozen, dt);
        }
        for spring in &mut self.level.springs {
            timer(&mut spring.timer, dt);
        }
        for strip in &mut self.level.boosters {
            timer(&mut strip.ready, dt);
        }
        self.motion(input);
        let p = self.player.p;
        if p.y > 468. {
            self.die();
            return;
        }
        self.hazards(dt);
        if self.player.dead > 0. {
            return;
        }
        let mut got = 0;
        let mut spark = Vec::new();
        for ring in &mut self.level.rings {
            if ring.got {
                continue;
            }
            if self.player.aura[1] > 0. && (ring.p - p).len2() < 145. * 145. {
                ring.p = ring.p.lerp(p, 0.21);
            }
            if (ring.p - p).len2() < 16. * 16. {
                ring.got = true;
                got += 1;
                spark.push(ring.p);
            }
        }
        self.collected += got;
        self.charge_rings(got);
        self.score += got * 20;
        if self.collected / 100 > (self.collected - got) / 100 {
            self.lives = (self.lives + 1).min(9);
        }
        for ring in &mut self.spill {
            ring.p += ring.vel;
            ring.vel.y += 0.15;
            if let Some((y, _)) = self.level.surface(ring.p.x) {
                if ring.p.y > y - 3. && ring.vel.y > 0. {
                    ring.p.y = y - 3.;
                    ring.vel.y *= -0.58;
                }
            }
            timer(&mut ring.life, dt);
            if ring.life > 0. && ring.life < 2.7 && (ring.p - p).len2() < 15. * 15. {
                ring.life = 0.;
                got += 1;
            }
        }
        self.spill.retain(|r| r.life > 0.);
        if got > 0 {
            self.rings += got;
            self.sound.push(Sfx::Ring);
        }
        for position in spark {
            self.burst(position, 0xffde78, 5, 1.55, 0.44);
        }
        if !self.crystal && (self.level.crystal - p).len2() < 21. * 21. {
            self.crystal = true;
            self.shard_changed = true;
            self.score += 1000;
            self.notice = ("ODLAMEK CHAOSU", 2.6);
            self.sound.push(Sfx::Crystal);
            self.burst(self.level.crystal, 0xf694ff, 25, 2.8, 0.8);
        }
        for (i, flag) in self.level.flags.iter().enumerate() {
            if i + 1 > self.checkpoint
                && (p.x - flag.x).abs() < 16.
                && p.y > flag.y - 115.
                && p.y < flag.y + 47.
            {
                self.checkpoint = i + 1;
                self.checkpoint_changed = true;
                self.notice = ("PUNKT KONTROLNY", 2.);
                self.sound.push(Sfx::Flag);
            }
        }
        if (self.practice && self.boss_over)
            || (p.x >= self.level.end.x - 13. && (self.boss.is_none() || self.boss_over))
        {
            self.outcome = Outcome::Win;
            self.player.pose = Pose::Win;
            self.sound.push(Sfx::Win);
            self.burst(
                if self.practice { p } else { self.level.end },
                0x9effb9,
                43,
                3.1,
                1.2,
            );
        }
        if self.player.aura[self.selected] > 0. && self.dticks % 4 == 0 {
            self.burst(
                p,
                POWER_TINT[self.selected],
                if self.selected == 8 { 4 } else { 2 },
                2.1,
                0.45,
            );
        }
        if self.transformed() && self.dticks % 3 == 0 {
            let p = self.player.p - v(self.player.face * 8., 1.);
            self.burst(p, self.hero.color(), 3, 2.35, 0.58);
        }
        let look = (self.player.v.x * 10.).clamp(-65., 88.);
        let target = v(
            (p.x - 245. + look).clamp(0., (self.level.length - 640.).max(0.)),
            (p.y - 211.).clamp(-62., 95.),
        );
        self.camera = self.camera.lerp(target, 0.085);
    }

    fn fx(&mut self, dt: f32) {
        for particle in &mut self.particles {
            particle.p += particle.vel;
            particle.vel.y += 0.033;
            timer(&mut particle.life, dt);
        }
        self.particles.retain(|p| p.life > 0.);
        for wave in &mut self.ripples {
            timer(&mut wave.life, dt);
        }
        self.ripples.retain(|p| p.life > 0.);
    }
}
