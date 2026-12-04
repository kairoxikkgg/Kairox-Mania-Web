use crate::{
    game::{Outcome, POWER_NAMES, POWER_TINT, Run, Sfx},
    hero::Hero,
    input::*,
    render::{
        Canvas, DARK, H, INK, Large, MINT, MUTED, Medium, Small, W, WHITE, clock, power_icon, scene,
    },
};

const COUNTDOWN: u16 = 180;
const COLORS: [u32; 2] = [MINT, 0x83e6ff];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Winner(usize),
    Draw,
    NoFinish,
}

pub struct Race {
    pub runners: [Run; 2],
    pub result: Option<Finish>,
    pub sound: Vec<Sfx>,
    pub course: usize,
    time: u32,
    countdown: u16,
    picks: [Option<usize>; 2],
    view: Canvas,
}

impl Race {
    pub fn new(course: usize, selected: usize) -> Self {
        let mut player_two = Run::new(course, 0, selected, false);
        player_two.player_two = true;
        Self {
            runners: [Run::new(course, 0, selected, false), player_two],
            result: None,
            sound: Vec::new(),
            course,
            time: 0,
            countdown: COUNTDOWN,
            picks: [None; 2],
            view: Canvas::new(),
        }
    }

    pub fn with_roster(mut self, heroes: [Hero; 2]) -> Self {
        for (run, hero) in self.runners.iter_mut().zip(heroes) {
            run.set_hero(hero, 0, 0, 0);
        }
        self.runners[1].player_two = heroes[0] == heroes[1];
        self
    }

    pub fn tick(&mut self, input: &[Input; 2]) {
        if self.result.is_some() {
            return;
        }
        if self.countdown > 0 {
            self.countdown -= 1;
            if self.countdown % 60 == 0 {
                self.sound.push(if self.countdown == 0 {
                    Sfx::Dash
                } else {
                    Sfx::Select
                });
            }
            return;
        }
        let selecting = self.picks.iter().any(Option::is_some);
        for (i, controls) in input.iter().enumerate() {
            if let Some(cursor) = self.picks[i] {
                let dx = controls.press[RIGHT] as isize - controls.press[LEFT] as isize;
                let dy = controls.press[DOWN] as isize - controls.press[UP] as isize;
                let next = (cursor as isize + dx + dy * 3).rem_euclid(9) as usize;
                if controls.press[WHEEL] || controls.cancel {
                    self.picks[i] = None;
                } else if controls.ok() {
                    self.runners[i].selected = next;
                    self.picks[i] = None;
                    self.sound.push(Sfx::Select);
                } else {
                    self.picks[i] = Some(next);
                }
            } else if controls.press[WHEEL] && matches!(self.runners[i].outcome, Outcome::Running) {
                self.picks[i] = Some(self.runners[i].selected);
                self.sound.push(Sfx::Select);
            }
        }
        if selecting || self.picks.iter().any(Option::is_some) {
            return;
        }

        self.time += 1;
        for (g, controls) in self.runners.iter_mut().zip(input) {
            g.update(controls);
            self.sound.append(&mut g.sound);
        }
        self.result = match [&self.runners[0].outcome, &self.runners[1].outcome] {
            [Outcome::Win, Outcome::Win] => Some(Finish::Draw),
            [Outcome::Win, _] => Some(Finish::Winner(0)),
            [_, Outcome::Win] => Some(Finish::Winner(1)),
            [Outcome::GameOver, Outcome::GameOver] => Some(Finish::NoFinish),
            [Outcome::Running, Outcome::GameOver] => Some(Finish::Winner(0)),
            [Outcome::GameOver, Outcome::Running] => Some(Finish::Winner(1)),
            _ => None,
        };
    }

    fn view_runner(&mut self, c: &mut Canvas, i: usize) {
        const VIEW_HEIGHT: usize = 178;
        let out_y = i * 182;
        let g = &self.runners[i];
        scene(&mut self.view, g);
        let y =
            ((g.player.p.y - g.camera.y) as i32 - 108).clamp(0, (H - VIEW_HEIGHT) as i32) as usize;
        let from = y * W;
        let to = out_y * W;
        c.pixels[to..to + VIEW_HEIGHT * W]
            .copy_from_slice(&self.view.pixels[from..from + VIEW_HEIGHT * W]);
        let y = out_y as i32;
        let color = COLORS[i];
        c.panel(12, y + 9, 219, 24, INK, color);
        c.text(
            22,
            y + 10,
            &format!("G{}  {}", i + 1, g.hero.name()),
            Medium,
            color,
        );
        c.text(98, y + 15, &format!("{:02} PIERŚC.", g.rings), Small, WHITE);
        c.panel(484, y + 9, 143, 24, INK, color);
        power_icon(c, 497, y + 20, g.selected, POWER_TINT[g.selected]);
        c.text(509, y + 10, POWER_NAMES[g.selected], Small, WHITE);
        c.rect(510, y + 25, 103, 2, 0x46546b);
        c.rect(
            510,
            y + 25,
            (103. * g.player.battery[g.selected] / 100.) as i32,
            2,
            color,
        );
        c.rect(12, y + 169, 616, 4, INK);
        let progress =
            ((g.player.p.x - g.level.start.x) / (g.level.end.x - g.level.start.x)).clamp(0., 1.);
        c.rect(13, y + 170, (614. * progress) as i32, 2, color);
        if matches!(g.outcome, Outcome::GameOver) {
            c.panel(188, y + 65, 264, 52, DARK, color);
            c.centered(320, y + 75, "Próba zakończona", Large, WHITE);
        }
        if let Some(pick) = self.picks[i] {
            c.panel(177, y + 37, 286, 124, DARK, color);
            c.centered(320, y + 41, POWER_NAMES[pick], Small, WHITE);
            for j in 0..9 {
                let x = 280 + (j % 3) as i32 * 40;
                let yy = y + 67 + (j / 3) as i32 * 27;
                c.rect(
                    x - 15,
                    yy - 11,
                    30,
                    22,
                    if pick == j { 0x465f74 } else { 0x23354f },
                );
                power_icon(c, x, yy, j, POWER_TINT[j]);
            }
            c.centered(417, y + 138, "A / SKOK", Small, MUTED);
        }
    }

    pub fn draw(&mut self, c: &mut Canvas) {
        for i in 0..2 {
            self.view_runner(c, i);
        }
        c.rect(0, 178, W as i32, 4, INK);
        c.panel(270, 168, 100, 24, INK, 0x737c9f);
        c.centered(320, 170, &clock(self.time), Medium, WHITE);
        let count = self.countdown.div_ceil(60);
        if count > 0 {
            c.panel(279, 137, 82, 81, INK, MINT);
            c.centered(320, 142, &count.to_string(), crate::render::Logo, MINT);
        } else if self.time < 50 && self.picks.iter().all(Option::is_none) {
            c.panel(257, 135, 126, 86, INK, MINT);
            c.centered(320, 155, "START", Large, MINT);
        }
    }
}
