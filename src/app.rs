use crate::{
    audio::Audio,
    boss::{ENCOUNTER_COUNT, ENCOUNTERS},
    game::{Outcome, Run, Sfx},
    hero::Hero,
    input::*,
    level::{WORLD, ZONES},
    menu::{self, Preview},
    online::Online,
    race::{Finish, Race},
    render::*,
    save::{RES, SLOTS, Save},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Menu,
    Stage,
    Pause,
    Wheel,
    Results,
    Over,
    Ending,
    Levels,
    Settings,
    Controls,
    Guide,
    BossCatalog,
    Course,
    Race,
    RacePause,
    RaceResult,
    Saves,
    EraseSave,
    Roster,
    ActIntro,
    Online,
}
#[derive(Clone, Copy)]
enum RosterFor {
    Campaign(Option<usize>),
    Boss,
    Race(usize),
}

pub struct App {
    pub save: Save,
    pub screen: Screen,
    pub game: Option<Run>,
    pub canvas: Canvas,
    pub audio: Audio,
    pub quit: bool,
    pub display_changed: bool,
    tick: u64,
    entry: u64,
    pick: usize,
    zone: usize,
    act: Option<usize>,
    choice: usize,
    back: Screen,
    capture: Option<usize>,
    save_error: bool,
    mode: usize,
    boss_pick: usize,
    course: usize,
    preview: Preview,
    race: Option<Race>,
    online: Online,
    race_input: [Input; 2],
    save_pick: usize,
    roster_for: RosterFor,
    selected_hero: Hero,
    look_form: bool,
    racers: [Hero; 2],
}

impl App {
    pub fn new(save: Save) -> Self {
        let mut audio = Audio::default();
        audio.track(25);
        audio.music = save.music;
        audio.sfx = save.sfx;
        Self {
            save,
            screen: Screen::Title,
            game: None,
            canvas: Canvas::new(),
            audio,
            quit: false,
            display_changed: false,
            tick: 0,
            entry: 0,
            pick: 0,
            zone: 0,
            act: None,
            choice: 0,
            back: Screen::Menu,
            capture: None,
            save_error: false,
            mode: 0,
            boss_pick: 0,
            course: 0,
            preview: Preview::new(),
            race: None,
            online: Online::new(),
            race_input: [Input::default(), Input::default()],
            save_pick: 0,
            roster_for: RosterFor::Campaign(Some(0)),
            selected_hero: Hero::Kairox,
            look_form: false,
            racers: [Hero::Kairox, Hero::Violetta],
        }
    }
    fn show(&mut self, s: Screen) {
        self.screen = s;
        self.entry = self.tick;
        self.pick = 0;
        self.capture = None;
    }
    fn click(&mut self) {
        self.audio.trigger(Sfx::Select);
    }
    fn persist(&mut self) {
        self.save_error = self.save.flush().is_err();
    }
    pub fn start(&mut self, id: usize, resume: bool) {
        let check = if resume && self.save.cursor == id {
            self.save.checkpoint
        } else {
            0
        };
        self.save.started = true;
        self.save.cursor = id;
        self.save.checkpoint = check;
        let mut run = Run::new(id, check, self.save.power, self.save.shards[id]);
        run.set_hero(
            self.save.hero,
            self.save.charge,
            self.save.form_frames,
            self.save.emeralds,
        );
        self.game = Some(run);
        self.audio.track(id / 4);
        self.show(Screen::ActIntro);
        self.persist();
    }

    pub fn start_boss(&mut self, encounter: usize) {
        self.boss_pick = encounter;
        let mut run = Run::practice(ENCOUNTERS[encounter].act, self.save.power);
        run.set_hero(self.selected_hero, 0, 0, self.save.emeralds);
        self.game = Some(run);
        self.audio.track(26);
        self.show(Screen::Stage);
    }

    pub fn start_duel(&mut self) {
        self.game = Some(Run::sparring(self.save.power, self.save.emeralds));
        self.audio.track(26);
        self.show(Screen::Stage);
    }

    pub fn start_race(&mut self) {
        self.race = Some(Race::new(self.course, self.save.power).with_roster(self.racers));
        self.audio.track(self.course / 4);
        self.show(Screen::Race);
    }

    fn choose_hero(&mut self, roster: RosterFor, initial: Hero) {
        self.roster_for = roster;
        self.selected_hero = initial;
        self.look_form = false;
        self.show(Screen::Roster);
    }

    pub fn shutdown(&mut self) {
        if matches!(
            self.screen,
            Screen::Stage
                | Screen::ActIntro
                | Screen::Pause
                | Screen::Wheel
                | Screen::Results
                | Screen::Over
                | Screen::Ending
        ) && let Some(run) = &self.game
            && !run.practice
        {
            self.save.charge = run.ring_charge;
            self.save.emeralds = run.emeralds;
            self.save.form_frames = run.form_frames();
            self.persist();
        }
    }

    pub fn advance_frame(&mut self, raw: Raw, input: &mut Input) {
        input.update(raw, &self.save.keys);
        if matches!(
            self.screen,
            Screen::Course | Screen::Race | Screen::RacePause | Screen::RaceResult
        ) {
            for (index, local) in self.race_input.iter_mut().enumerate() {
                local.update_local(raw, index);
            }
        }
        self.advance(input);
    }

    fn click_rect(input: &Input, rect: (i32, i32, i32, i32)) -> bool {
        input.click && Self::hit(input, rect.0, rect.1, rect.2, rect.3)
    }

    fn menu(&mut self) {
        self.audio.track(25);
        self.show(Screen::Menu);
    }
    fn hit(input: &Input, x: i32, y: i32, w: i32, h: i32) -> bool {
        let (mx, my) = input.mouse;
        mx >= x && mx < x + w && my >= y && my < y + h
    }
    fn list(
        &mut self,
        input: &Input,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        step: i32,
        count: usize,
    ) -> bool {
        let prev = self.pick;
        if input.press[UP] {
            self.pick = (self.pick + count - 1) % count;
        }
        if input.press[DOWN] {
            self.pick = (self.pick + 1) % count;
        }
        let mut clicked = false;
        if input.click {
            if let Some(i) = (0..count).find(|&i| Self::hit(input, x, y + i as i32 * step, w, h)) {
                self.pick = i;
                clicked = true;
            }
        }
        if self.pick != prev {
            self.click();
        }
        clicked || input.ok()
    }
    fn horizontal(input: &Input) -> isize {
        input.press[RIGHT] as isize - input.press[LEFT] as isize
    }
    pub fn advance(&mut self, input: &Input) {
        self.tick += 1;
        if input.full && self.capture.is_none() {
            self.save.full = !self.save.full;
            self.display_changed = true;
            self.persist();
        }
        let back = input.cancel
            || input.press[PAUSE]
            || (input.pad_press[ROLL]
                && !matches!(self.screen, Screen::Stage | Screen::Race | Screen::ActIntro));
        match self.screen {
            Screen::Title => {
                if input.ok() || input.click || input.press[PAUSE] {
                    self.click();
                    self.menu();
                }
            }
            Screen::Menu => {
                if back || Self::click_rect(input, menu::BACK) {
                    self.show(Screen::Title);
                    return;
                }
                let mut shift =
                    Self::horizontal(input) + input.press[DOWN] as isize - input.press[UP] as isize;
                if Self::click_rect(input, menu::PREVIOUS) {
                    shift = -1;
                }
                if Self::click_rect(input, menu::NEXT) {
                    shift = 1;
                }
                if shift != 0 {
                    self.mode =
                        (self.mode as isize + shift).rem_euclid(menu::MODES as isize) as usize;
                    self.click();
                }
                if input.ok() || Self::click_rect(input, menu::SELECT) {
                    self.click();
                    match self.mode {
                        0 => {
                            self.save_pick = self.save.active.unwrap_or(0);
                            self.show(Screen::Saves);
                        }

                        1 => self.show(Screen::Course),
                        2 => self.show(Screen::BossCatalog),
                        3 => {
                            self.zone = self.save.cursor / 4;
                            self.act = None;
                            self.show(Screen::Levels);
                        }
                        4 => {
                            self.choice = self.save.power;
                            self.show(Screen::Guide);
                        }
                        5 => {
                            self.back = Screen::Menu;
                            self.show(Screen::Settings);
                        }
                        6 => self.start_duel(),
                        7..=11 => {
                            self.online.open_entry(
                                self.save.cursor,
                                self.save.hero,
                                self.mode,
                                self.save.power,
                            );
                            self.show(Screen::Online);
                        }

                        _ => self.quit = true,
                    }
                }
            }
            Screen::Saves => {
                if back {
                    self.menu();
                    return;
                }
                let shift =
                    Self::horizontal(input) + input.press[DOWN] as isize - input.press[UP] as isize;
                if shift != 0 {
                    self.save_pick =
                        (self.save_pick as isize + shift).rem_euclid((SLOTS + 1) as isize) as usize;
                    self.click();
                }
                let (x, y, w, h) = menu::SAVE_CARD;
                let clicked = input
                    .click
                    .then(|| {
                        (0..SLOTS)
                            .find(|&i| Self::hit(input, x + i as i32 * menu::SAVE_STEP, y, w, h))
                    })
                    .flatten();
                if let Some(index) = clicked {
                    self.save_pick = index;
                }
                let guest = Self::click_rect(input, menu::GUEST_CARD);
                if guest {
                    self.save_pick = SLOTS;
                }
                if self.save_pick < SLOTS
                    && self.save.slot(self.save_pick).occupied()
                    && (matches!(input.key, Some(46 | b'X'))
                        || input.pad_press[POWER]
                        || Self::click_rect(input, menu::ERASE_BUTTON))
                {
                    self.show(Screen::EraseSave);
                    return;
                }
                if input.ok() || guest || clicked.is_some() {
                    let slot = (self.save_pick < SLOTS).then_some(self.save_pick);
                    if let Some(index) = slot
                        && self.save.slot(index).occupied()
                    {
                        self.save.select(slot);
                        self.start(self.save.cursor, true);
                    } else {
                        self.choose_hero(RosterFor::Campaign(slot), Hero::Kairox);
                    }
                }
            }
            Screen::EraseSave => {
                let choice = Self::horizontal(input);
                if choice != 0 {
                    self.pick = 1 - self.pick;
                }
                let no = Self::click_rect(input, (145, 196, 164, 35));
                let yes = Self::click_rect(input, (331, 196, 164, 35));
                if back || no {
                    self.show(Screen::Saves);
                } else if input.ok() || yes {
                    if self.pick == 1 || yes {
                        self.save.erase(self.save_pick);
                        self.persist();
                    }
                    self.show(Screen::Saves);
                }
            }
            Screen::Roster => {
                if back {
                    self.show(match self.roster_for {
                        RosterFor::Campaign(_) => Screen::Saves,
                        RosterFor::Boss => Screen::BossCatalog,
                        RosterFor::Race(_) => Screen::Course,
                    });
                    return;
                }
                let direction = Self::horizontal(input);
                if direction != 0 {
                    self.selected_hero =
                        Hero::ALL[(self.selected_hero as isize + direction).rem_euclid(3) as usize];
                    self.look_form = false;
                    self.click();
                }
                if input.press[FORM] {
                    self.look_form = !self.look_form;
                    self.click();
                }
                let click = input
                    .click
                    .then(|| (0..3).find(|&i| Self::hit(input, 39 + i as i32 * 191, 85, 176, 174)))
                    .flatten();
                if let Some(i) = click {
                    self.selected_hero = Hero::ALL[i];
                }
                if input.ok() || click.is_some() {
                    let hero = self.selected_hero;
                    match self.roster_for {
                        RosterFor::Campaign(slot) => {
                            self.save.select(slot);
                            self.save.hero = hero;
                            self.start(0, false);
                        }
                        RosterFor::Boss => self.start_boss(self.boss_pick),
                        RosterFor::Race(0) => {
                            self.racers[0] = hero;
                            self.choose_hero(RosterFor::Race(1), self.racers[1]);
                        }
                        RosterFor::Race(_) => {
                            self.racers[1] = hero;
                            self.start_race();
                        }
                    }
                }
            }
            Screen::ActIntro => {
                if back {
                    self.show(Screen::Pause);
                } else if input.ok() || self.tick - self.entry >= 104 {
                    if input.press[JUMP] {
                        self.game.as_mut().unwrap().queue_jump();
                    }
                    self.show(Screen::Stage);
                }
            }
            Screen::BossCatalog => {
                if back {
                    self.menu();
                    return;
                }
                let horizontal = Self::horizontal(input);
                let vertical = input.press[DOWN] as isize - input.press[UP] as isize;
                let old = self.boss_pick;
                self.boss_pick = (old as isize + horizontal * 7 + vertical)
                    .rem_euclid(ENCOUNTER_COUNT as isize) as usize;
                let clicked = input
                    .click
                    .then(|| {
                        (0..ENCOUNTER_COUNT).find(|&i| {
                            Self::hit(
                                input,
                                35 + (i / 7) as i32 * 290,
                                87 + (i % 7) as i32 * 26,
                                279,
                                23,
                            )
                        })
                    })
                    .flatten();
                if let Some(i) = clicked {
                    self.boss_pick = i;
                }
                if self.boss_pick != old {
                    self.click();
                }
                if input.ok() || clicked.is_some() {
                    self.choose_hero(RosterFor::Boss, self.save.hero);
                }
            }
            Screen::Online => {
                if self.online.update(input, self.save.power, &mut self.audio) {
                    self.menu();
                }
            }
            Screen::Course => {
                if back {
                    self.menu();
                    return;
                }
                let zone = (self.course as isize / 4 + input.press[DOWN] as isize
                    - input.press[UP] as isize)
                    .rem_euclid(25) as usize;
                let act =
                    (self.course as isize % 4 + Self::horizontal(input)).rem_euclid(4) as usize;
                if self.course != zone * 4 + act {
                    self.course = zone * 4 + act;
                    self.click();
                }
                if input.ok() || Self::click_rect(input, (33, 89, 574, 160)) {
                    self.choose_hero(RosterFor::Race(0), self.racers[0]);
                }
            }
            Screen::Race => {
                if back || self.race_input[1].press[PAUSE] || !input.focused {
                    self.show(Screen::RacePause);
                    return;
                }
                let race = self.race.as_mut().unwrap();
                race.tick(&self.race_input);
                for s in race.sound.drain(..) {
                    self.audio.trigger(s);
                }
                if race.result.is_some() {
                    self.show(Screen::RaceResult);
                }
            }
            Screen::RacePause | Screen::RaceResult => {
                let paused = self.screen == Screen::RacePause;
                if back || (paused && self.race_input[1].press[PAUSE]) {
                    if paused {
                        self.show(Screen::Race);
                    } else {
                        self.show(Screen::Course);
                    }
                    return;
                }
                if self.tick - self.entry < 18 && !paused {
                    return;
                }
                let count = if paused { 4 } else { 3 };
                if self.list(input, 204, 145, 232, 30, 35, count) {
                    self.click();
                    match (paused, self.pick) {
                        (true, 0) => self.show(Screen::Race),
                        (true, 1) | (false, 0) => self.start_race(),
                        (true, 2) | (false, 1) => self.show(Screen::Course),
                        _ => self.menu(),
                    }
                }
            }
            Screen::Stage => {
                if back || !input.focused {
                    self.click();
                    self.show(Screen::Pause);
                    return;
                }
                if input.press[WHEEL] {
                    self.choice = self.game.as_ref().unwrap().selected;
                    self.click();
                    self.show(Screen::Wheel);
                    return;
                }
                let g = self.game.as_mut().unwrap();
                g.update(input);
                let mut save = false;
                if !g.practice {
                    if self.save.charge != g.ring_charge || self.save.emeralds != g.emeralds {
                        self.save.charge = g.ring_charge;
                        self.save.emeralds = g.emeralds;
                        save = true;
                    }
                    let remaining = g.form_frames();
                    if (remaining == 0 && self.save.form_frames != 0)
                        || (remaining != 0 && (self.save.form_frames == 0 || g.dticks % 60 == 0))
                    {
                        self.save.form_frames = remaining;
                        save = true;
                    }
                }

                if g.checkpoint_changed && !g.practice {
                    self.save.checkpoint = g.checkpoint;
                    g.checkpoint_changed = false;
                    save = true;
                }
                if g.shard_changed && !g.practice {
                    self.save.shards[g.level.id] = true;
                    g.shard_changed = false;
                    save = true;
                }
                if g.selected != self.save.power {
                    self.save.power = g.selected;
                    save = true;
                }
                for s in g.sound.drain(..) {
                    self.audio.trigger(s);
                }
                if !g.practice
                    && g.boss
                        .as_ref()
                        .is_some_and(|b| b.engaged && b.hp > 0 && b.encounter.is_some())
                {
                    self.audio.track(26);
                }
                let next = match g.outcome {
                    Outcome::Running => None,
                    Outcome::GameOver => Some(Screen::Over),
                    Outcome::Win if g.is_duel() => Some(Screen::Results),
                    Outcome::Win if g.practice => {
                        let record = &mut self.save.boss_best[self.boss_pick];
                        if *record == 0 || g.dticks < *record {
                            *record = g.dticks;
                            save = true;
                        }
                        Some(Screen::Results)
                    }
                    Outcome::Win => {
                        let id = g.level.id;
                        if self.save.best[id] == 0 || self.save.best[id] > g.dticks {
                            self.save.best[id] = g.dticks;
                        }
                        self.save.unlocked = self.save.unlocked.max((id + 1).min(99));
                        self.save.cursor = (id + 1).min(99);
                        self.save.checkpoint = 0;
                        if id == 99 {
                            self.save.complete = true;
                        }
                        save = true;
                        Some(Screen::Results)
                    }
                };
                if save {
                    if !g.practice {
                        self.save.form_frames = g.form_frames();
                    }
                    self.persist();
                }
                if let Some(s) = next {
                    self.show(s);
                }
            }
            Screen::Pause => {
                if back {
                    self.show(Screen::Stage);
                    return;
                }
                if self.list(input, 210, 115, 220, 29, 34, 5) {
                    self.click();
                    match self.pick {
                        0 => self.show(Screen::Stage),
                        1 => {
                            self.choice = self.game.as_ref().unwrap().selected;
                            self.show(Screen::Wheel);
                        }
                        2 => {
                            self.game.as_mut().unwrap().retry();
                            self.show(Screen::Stage);
                        }
                        3 => {
                            self.back = Screen::Pause;
                            self.show(Screen::Settings);
                        }
                        _ if self.game.as_ref().is_some_and(Run::is_duel) => self.menu(),
                        _ if self.game.as_ref().is_some_and(|g| g.practice) => {
                            self.audio.track(25);
                            self.show(Screen::BossCatalog);
                        }
                        _ => self.menu(),
                    }
                }
            }
            Screen::Wheel | Screen::Guide => {
                let prev = self.choice;
                let dx = Self::horizontal(input);
                let dy = input.press[DOWN] as isize - input.press[UP] as isize;
                self.choice = ((self.choice as isize + dx + dy * 3).rem_euclid(9)) as usize;
                let clicked = if input.click {
                    (0..9).find(|&i| {
                        Self::hit(
                            input,
                            95 + (i % 3) as i32 * 152,
                            94 + (i / 3) as i32 * 55,
                            145,
                            49,
                        )
                    })
                } else {
                    None
                };
                if let Some(i) = clicked {
                    self.choice = i;
                }
                if self.choice != prev {
                    self.click();
                }
                if back || input.press[WHEEL] {
                    if self.screen == Screen::Guide {
                        self.menu();
                    } else {
                        self.show(Screen::Stage);
                    }
                } else if input.ok() || clicked.is_some() {
                    self.save.power = self.choice;
                    self.persist();
                    self.click();
                    if self.screen == Screen::Wheel {
                        self.game.as_mut().unwrap().selected = self.choice;
                        self.show(Screen::Stage);
                    } else {
                        self.menu();
                    }
                }
            }
            Screen::Levels => {
                if back {
                    if self.act.is_some() {
                        self.act = None;
                    } else {
                        self.menu();
                    }
                    return;
                }
                let dx = Self::horizontal(input);
                let dy = input.press[DOWN] as isize - input.press[UP] as isize;
                if let Some(act) = self.act {
                    let mut chosen = ((act as isize + dx + dy).rem_euclid(4)) as usize;
                    let clicked = if input.click {
                        (0..4).find(|&i| Self::hit(input, 92, 108 + i as i32 * 48, 454, 40))
                    } else {
                        None
                    };
                    if let Some(i) = clicked {
                        chosen = i;
                    }
                    if chosen != act {
                        self.click();
                    }
                    self.act = Some(chosen);
                    let id = self.zone * 4 + chosen;
                    if (input.ok() || clicked.is_some()) && id <= self.save.unlocked {
                        self.start(id, id == self.save.cursor);
                    }
                } else {
                    let next = ((self.zone as isize + dx + dy * 5).rem_euclid(25)) as usize;
                    if next != self.zone {
                        self.click();
                        self.zone = next;
                    }
                    let clicked = if input.click {
                        (0..25).find(|&i| {
                            Self::hit(
                                input,
                                35 + (i % 5) as i32 * 115,
                                91 + (i / 5) as i32 * 37,
                                106,
                                31,
                            )
                        })
                    } else {
                        None
                    };
                    if let Some(i) = clicked {
                        self.zone = i;
                    }
                    if (input.ok() || clicked.is_some()) && self.zone * 4 <= self.save.unlocked {
                        self.click();
                        self.act = Some(if self.zone == self.save.cursor / 4 {
                            self.save.cursor % 4
                        } else {
                            0
                        });
                    }
                }
            }
            Screen::Settings => {
                if back {
                    self.show(self.back);
                    return;
                }
                let ok = self.list(input, 58, 87, 524, 31, 37, 6);
                let mut d = Self::horizontal(input);
                if ok && d == 0 {
                    d = 1;
                }
                if d != 0 {
                    match self.pick {
                        0 => {
                            self.save.full = !self.save.full;
                            self.display_changed = true;
                        }
                        1 => {
                            self.save.resolution = (self.save.resolution as isize + d)
                                .rem_euclid(RES.len() as isize)
                                as usize;
                            self.display_changed = true;
                        }
                        2 => {
                            self.save.music =
                                (self.save.music as isize + d * 5).clamp(0, 100) as u8;
                            self.audio.music = self.save.music;
                        }
                        3 => {
                            self.save.sfx = (self.save.sfx as isize + d * 5).clamp(0, 100) as u8;
                            self.audio.sfx = self.save.sfx;
                        }
                        4 if ok => self.show(Screen::Controls),
                        5 if ok => self.show(self.back),
                        _ => {}
                    }
                    self.click();
                    self.persist();
                }
            }
            Screen::Controls => {
                if let Some(a) = self.capture {
                    if back {
                        self.capture = None;
                        return;
                    }
                    if let Some(k) = input.key.filter(|&k| {
                        k != 122
                            && k != 13
                            && standard_action(k).is_none_or(|reserved| reserved == a)
                    }) {
                        let old = self.save.keys[a];
                        if let Some(i) = self.save.keys.iter().position(|&key| key == k) {
                            self.save.keys[i] = old;
                        }
                        self.save.keys[a] = k;
                        self.capture = None;
                        self.click();
                        self.persist();
                    }
                    return;
                }
                if back {
                    self.show(Screen::Settings);
                    return;
                }
                if self.list(input, 70, 68, 500, 15, 17, N + 1) {
                    if self.pick == N {
                        self.save.keys = DEFAULT;
                        self.persist();
                        self.click();
                    } else {
                        self.capture = Some(self.pick);
                    }
                }
            }
            Screen::Results | Screen::Over | Screen::Ending => {
                if let Some(run) = &mut self.game {
                    run.update(input);
                }
                if self.tick - self.entry < 24 {
                    return;
                }
                let practice = self.game.as_ref().is_some_and(|g| g.practice);
                let duel = self.game.as_ref().is_some_and(Run::is_duel);
                if back {
                    if duel {
                        self.menu();
                    } else if practice {
                        self.audio.track(25);
                        self.show(Screen::BossCatalog);
                    } else {
                        self.menu();
                    }
                    return;
                }
                if input.ok() || input.click {
                    self.click();
                    match self.screen {
                        Screen::Results if duel => self.menu(),
                        Screen::Results if practice => {
                            self.audio.track(25);
                            self.show(Screen::BossCatalog);
                        }
                        Screen::Results => {
                            let id = self.game.as_ref().unwrap().level.id;
                            if id == 99 {
                                self.show(Screen::Ending);
                            } else {
                                self.start(id + 1, false);
                            }
                        }
                        Screen::Over => {
                            self.game.as_mut().unwrap().retry();
                            self.show(Screen::Stage);
                        }
                        _ => self.menu(),
                    }
                }
            }
        }
    }

    pub fn draw(&mut self) {
        let t = self.tick as f32 / 60.;
        let c = &mut self.canvas;
        let caption = |c: &mut Canvas, text| c.text(44, 30, text, Large, WHITE);
        match self.screen {
            Screen::Title => title(c, t),
            Screen::Menu => {
                let progress = self.save.best.iter().filter(|&&t| t > 0).count();
                menu::main_screen(c, &mut self.preview, self.mode, t, progress);
            }
            Screen::Saves => menu::saves(c, &self.save, self.save_pick, None, t),
            Screen::EraseSave => {
                menu::saves(c, &self.save, self.save_pick, Some(self.pick == 1), t)
            }
            Screen::Roster => menu::roster(
                c,
                self.selected_hero,
                self.look_form,
                match self.roster_for {
                    RosterFor::Campaign(Some(_)) => "TRYB MANIA",
                    RosterFor::Campaign(None) => "TRYB MANIA / BEZ ZAPISU",
                    RosterFor::Boss => "STARCIA Z ŻARNEM",
                    RosterFor::Race(0) => "MULTIPLAYER / GRACZ 1",
                    RosterFor::Race(_) => "MULTIPLAYER / GRACZ 2",
                },
                t,
            ),
            Screen::ActIntro => act_intro(c, self.game.as_ref().unwrap(), self.tick - self.entry),
            Screen::BossCatalog => menu::boss_catalog(c, self.boss_pick, t, &self.save.boss_best),
            Screen::Online => self.online.draw(c, t),
            Screen::Course => menu::course(c, &mut self.preview, self.course, t),
            Screen::Race => self.race.as_mut().unwrap().draw(c),
            Screen::RacePause | Screen::RaceResult => {
                let race = self.race.as_mut().unwrap();
                race.draw(c);
                c.tint(0, 0, 640, 360, INK, 170);
                c.panel(178, 47, 284, 256, DARK, 0x83d9ed);
                let label = match race.result {
                    Some(Finish::Winner(0)) => "Wygrywa gracz 1",
                    Some(Finish::Winner(_)) => "Wygrywa gracz 2",
                    Some(Finish::Draw) => "Remis",
                    Some(Finish::NoFinish) => "Koniec wyścigu",
                    None => "Pauza",
                };
                c.centered(320, 67, label, Large, MINT);
                c.centered(320, 106, ZONES[race.course / 4].name, Small, WHITE);
                let buttons: &[&str] = if self.screen == Screen::RacePause {
                    &["Wznów", "Rewanż", "Wybierz trasę", "Menu główne"]
                } else {
                    &["Rewanż", "Wybierz trasę", "Menu główne"]
                };
                for (i, name) in buttons.iter().enumerate() {
                    c.button(204, 145 + i as i32 * 35, 232, 30, name, self.pick == i);
                }
            }
            Screen::Stage => {
                let g = self.game.as_ref().unwrap();
                stage(c, g);
                if g.practice && g.dticks < 180 && !g.boss_over {
                    let spec = &ENCOUNTERS[self.boss_pick];
                    let prompt = if g.is_duel() {
                        "B / RT  CIOS   TAB / LT  FORMA CHAOSU"
                    } else {
                        spec.hint
                    };
                    c.panel(
                        168,
                        320,
                        413,
                        27,
                        INK,
                        if g.is_duel() {
                            g.hero.color()
                        } else {
                            spec.accent
                        },
                    );
                    c.centered(374, 327, prompt, Small, WHITE);
                }
                if g.level.id == 0 && g.player.p.x < 330. && g.checkpoint == 0 {
                    c.panel(170, 315, 405, 32, 0x13233b, 0x527086);
                    let s = format!(
                        "A / D  RUCH   S  KUCNIJ   SPACJA  SKOK   E  MOC   {}  WYBÓR",
                        key_name(configured_key(&self.save.keys, WHEEL))
                    );
                    c.centered(372, 320, &s, Small, WHITE);
                    c.centered(
                        372,
                        333,
                        "PAD   DRĄŻEK RUCH   A SKOK   X MOC   Y WYBÓR",
                        Small,
                        WHITE,
                    );
                } else if g.level.id == 0 && (330.0..=550.).contains(&g.player.p.x) {
                    c.panel(170, 321, 405, 26, 0x13233b, 0x527086);
                    c.centered(
                        372,
                        328,
                        "SPIN DASH   DÓŁ + SKOK.   PUŚĆ DÓŁ, ABY RUSZYĆ.",
                        Small,
                        WHITE,
                    );
                }
            }
            Screen::Pause => {
                stage(c, self.game.as_ref().unwrap());
                c.tint(0, 0, 640, 360, INK, 181);
                c.panel(183, 49, 274, 256, 0x162940, 0x819dac);
                c.centered(320, 65, "Pauza", Large, WHITE);
                for (i, name) in [
                    "Wznów",
                    "Wybierz moc",
                    "Wróć do punktu zapisu",
                    "Ustawienia",
                    "Menu główne",
                ]
                .iter()
                .enumerate()
                {
                    c.button(210, 115 + i as i32 * 34, 220, 29, name, self.pick == i);
                }
            }
            Screen::Guide => {
                menu_background(c, t);
                power_menu(c, self.choice, &[100.; 9]);
            }
            Screen::Wheel => {
                let g = self.game.as_ref().unwrap();
                stage(c, g);
                power_menu(c, self.choice, &g.player.battery);
            }
            Screen::Levels => {
                menu_background(c, t);
                if let Some(a) = self.act {
                    let zone = &ZONES[self.zone];
                    caption(c, zone.name);
                    c.text(
                        45,
                        65,
                        &format!("STREFA {:02} / 25", self.zone + 1),
                        Small,
                        MINT,
                    );
                    for (i, name) in zone.acts.iter().enumerate() {
                        let id = self.zone * 4 + i;
                        let y = 108 + i as i32 * 48;
                        let locked = id > self.save.unlocked;
                        let cleared = self.save.best[id] > 0;
                        c.panel(
                            92,
                            y,
                            454,
                            40,
                            if i == a { 0x365571 } else { 0x203752 },
                            if i == a { zone.light } else { 0x567185 },
                        );
                        c.text(107, y + 11, &format!("AKT {}", i + 1), Small, zone.light);
                        c.text(158, y + 8, name, Medium, if locked { MUTED } else { WHITE });
                        let stat = if cleared {
                            clock(self.save.best[id])
                        } else if locked {
                            "ZABLOKOWANY".into()
                        } else {
                            "OTWARTY".into()
                        };
                        c.right(534, y + 16, &stat, Small, MUTED);
                    }
                } else {
                    caption(c, "Wybór strefy");
                    c.text(44, 64, WORLD, Small, MINT);
                    for (i, zone) in ZONES.iter().enumerate() {
                        let x = 35 + (i % 5) as i32 * 115;
                        let y = 91 + (i / 5) as i32 * 37;
                        let open = i * 4 <= self.save.unlocked;
                        let focus = i == self.zone;
                        c.panel(
                            x,
                            y,
                            106,
                            31,
                            if focus { 0x45647b } else { 0x23364d },
                            if focus { zone.light } else { 0x50677e },
                        );
                        c.rect(x + 8, y + 9, 20, 12, blend(zone.sky, zone.haze, 150));
                        c.rect(x + 8, y + 17, 20, 4, zone.grass);
                        c.text(
                            x + 34,
                            y + 4,
                            &format!("STREFA {:02}", i + 1),
                            Small,
                            if open { WHITE } else { MUTED },
                        );
                        let clears = (0..4).filter(|&a| self.save.best[i * 4 + a] > 0).count();
                        for p in 0..4 {
                            c.rect(
                                x + 36 + p * 14,
                                y + 21,
                                10,
                                3,
                                if (p as usize) < clears {
                                    zone.light
                                } else {
                                    0x637085
                                },
                            );
                        }
                    }
                    c.centered(320, 283, ZONES[self.zone].name, Medium, WHITE);
                }
                c.centered(
                    320,
                    327,
                    "ENTER / A  WYBIERZ      ESC / BACK  WRÓĆ",
                    Small,
                    MUTED,
                );
            }
            Screen::Settings => {
                menu_background(c, t);
                caption(c, "Ustawienia");
                let res = RES[self.save.resolution];
                let labels = [
                    "Tryb ekranu",
                    "Rozdzielczość okna",
                    "Muzyka",
                    "Efekty dźwiękowe",
                    "Przypisania klawiszy",
                    "Wróć",
                ];
                let values = [
                    if self.save.full {
                        "Pełny ekran"
                    } else {
                        "Okno"
                    }
                    .to_owned(),
                    format!("{} × {}", res.0, res.1).replace('×', "x"),
                    format!("{}%", self.save.music),
                    format!("{}%", self.save.sfx),
                    String::new(),
                    String::new(),
                ];
                for i in 0..6 {
                    let y = 87 + i as i32 * 37;
                    c.button(58, y, 524, 31, labels[i], i == self.pick);
                    c.right(
                        544,
                        y + 6,
                        &values[i],
                        Medium,
                        if i == self.pick { INK } else { MUTED },
                    );
                }
                c.centered(
                    320,
                    327,
                    "LEWO / PRAWO  ZMIEŃ      F11  PEŁNY EKRAN",
                    Small,
                    WHITE,
                );
            }
            Screen::Controls => {
                menu_background(c, t);
                caption(c, "Sterowanie");
                for (i, label) in LABELS.iter().enumerate() {
                    let y = 68 + i as i32 * 17;
                    c.rect(
                        70,
                        y,
                        500,
                        15,
                        if self.pick == i { 0xb9ec8c } else { 0x233951 },
                    );
                    let fg = if self.pick == i { INK } else { WHITE };
                    c.text(80, y + 2, label, Small, fg);
                    c.right(
                        559,
                        y + 2,
                        &key_name(configured_key(&self.save.keys, i)),
                        Small,
                        fg,
                    );
                }
                c.rect(
                    70,
                    289,
                    500,
                    17,
                    if self.pick == N { 0xb9ec8c } else { 0x233951 },
                );
                c.text(
                    80,
                    291,
                    "PRZYWRÓĆ DOMYŚLNE",
                    Small,
                    if self.pick == N { INK } else { WHITE },
                );
                c.centered(
                    320,
                    306,
                    if self.capture.is_some() {
                        "NACIŚNIJ NOWY KLAWISZ     ESC ANULUJE"
                    } else {
                        "WASD I SPACJA DZIAŁAJĄ TAKŻE PO ZMIANIE KLAWISZY"
                    },
                    Small,
                    WHITE,
                );
                c.centered(320, 328, "ENTER  EDYTUJ      ESC  WRÓĆ", Small, MUTED);
            }
            Screen::Results | Screen::Over | Screen::Ending => {
                let g = self.game.as_ref().unwrap();
                stage(c, g);
                c.tint(0, 0, 640, 360, INK, 182);
                c.panel(117, 52, 406, 256, 0x172b43, 0x8ca5b4);
                let title = match self.screen {
                    Screen::Results if g.is_duel() => "POJEDYNEK WYGRANY",
                    Screen::Results if g.practice => "ŻARN POKONANY",
                    Screen::Results => "AKT UKOŃCZONY",
                    Screen::Over => "KONIEC PRÓBY",
                    _ => "JĄDRO OCALONE",
                };
                c.centered(320, 65, title, Large, MINT);
                c.centered(
                    320,
                    103,
                    if g.is_duel() {
                        "Zyrox kontra Kairox"
                    } else if g.practice {
                        ENCOUNTERS[self.boss_pick].name
                    } else {
                        g.level.zone.name
                    },
                    Medium,
                    WHITE,
                );
                if self.screen == Screen::Results {
                    for (i, (label, value)) in [
                        ("CZAS", clock(g.dticks)),
                        ("PIERŚCIENIE", format!("{}", g.rings)),
                        ("PUNKTY", format!("{}", g.score)),
                        (
                            "ODŁAMEK",
                            if g.crystal {
                                "ZDOBYTY".into()
                            } else {
                                "-".into()
                            },
                        ),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let y = 137 + i as i32 * 23;
                        c.text(154, y, label, Small, MUTED);
                        c.right(481, y - 2, value, Medium, WHITE);
                        c.rect(154, y + 18, 330, 1, 0x456077);
                    }
                } else if self.screen == Screen::Over {
                    c.centered(
                        320,
                        161,
                        "Wróć do ostatniego punktu kontrolnego.",
                        Medium,
                        WHITE,
                    );
                } else {
                    c.centered(
                        320,
                        149,
                        "Kairox przywrócił równowagę 25 stref.",
                        Medium,
                        WHITE,
                    );
                    let shards = self.save.shards.iter().filter(|&&b| b).count();
                    c.centered(
                        320,
                        186,
                        &format!("ODŁAMKI CHAOSU  {shards} / 100"),
                        Small,
                        GOLD,
                    );
                }
                c.button(
                    192,
                    255,
                    256,
                    32,
                    match self.screen {
                        Screen::Results if g.is_duel() => "Menu główne",
                        Screen::Results if g.practice => "Wróć do listy starć",
                        Screen::Results if g.level.id < 99 => "Następny akt",
                        Screen::Results => "Zakończenie",
                        Screen::Over => "Spróbuj ponownie",
                        _ => "Menu główne",
                    },
                    true,
                );
            }
        }
        if self.save_error {
            c.panel(116, 5, 408, 22, 0x673849, 0xffa5ad);
            c.centered(
                320,
                9,
                "BŁĄD ZAPISU POSTĘPU. SPRAWDŹ DOSTĘP DO FOLDERU DANYCH.",
                Small,
                WHITE,
            );
        }
    }
}
