use crate::{
    audio::Audio,
    game::{Outcome, POWER_TINT, Pose, Run, Sfx},
    hero::Hero,
    input::*,
    level::ZONES,
    math::{V, v},
    menu, net_sim,
    public_online::{self, Leader, Mode, Room},
    render::{
        Canvas, DARK, GOLD, INK, Large, MINT, MUTED, Medium, Small, WHITE, clock, hud, scene,
        sprite,
    },
};
use kairox_mania::{
    protocol::{Client, Code, Player, Server, Snapshot, valid_code},
    websocket::{Event, Socket, endpoint},
};
use serde_json::json;
use std::{
    collections::VecDeque,
    sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel},
    thread,
};

const ROWS: [(i32, i32, i32, i32); 11] = [
    (47, 76, 546, 27),
    (47, 107, 546, 27),
    (47, 138, 263, 27),
    (47, 169, 263, 27),
    (47, 208, 263, 29),
    (326, 208, 267, 29),
    (326, 138, 267, 27),
    (326, 169, 267, 27),
    (47, 242, 263, 29),
    (326, 242, 267, 29),
    (47, 276, 546, 29),
];
const FORM_ORDER: [usize; 11] = [0, 1, 2, 6, 3, 7, 4, 5, 8, 9, 10];
const FRAMES_PER_PACKET: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Host,
    Join,
    Match,
    Rooms,
    Leaders,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Form,
    Connect,
    Wait,
    Race,
    Result,
    Failed,
    Browse,
}

enum Notice {
    Message(Server),
    Failed(String),
}
struct Link {
    tx: SyncSender<Client>,
    rx: Receiver<Notice>,
}

impl Link {
    fn open(address: String, first: Client) -> Result<Self, String> {
        let (tx, commands) = sync_channel::<Client>(32);
        let (notices, rx) = sync_channel(96);
        thread::Builder::new()
            .name("kairox-online".into())
            .spawn(move || {
                let result = (|| -> std::io::Result<()> {
                    let mut ws = Socket::connect(&address)?;
                    ws.text(&first.to_string())?;
                    loop {
                        for _ in 0..12 {
                            match commands.try_recv() {
                                Ok(command) => ws.text(&command.to_string())?,
                                Err(TryRecvError::Empty) => break,
                                Err(TryRecvError::Disconnected) => {
                                    ws.close();
                                    return Ok(());
                                }
                            }
                        }
                        match ws.poll()? {
                            Event::Text(text) => {
                                let message = text.parse::<Server>().map_err(|_| {
                                    std::io::Error::other("Nieprawidłowa odpowiedź serwera")
                                })?;
                                if notices.try_send(Notice::Message(message)).is_err() {
                                    return Ok(());
                                }
                            }
                            Event::Closed => {
                                return Err(std::io::Error::new(
                                    std::io::ErrorKind::ConnectionAborted,
                                    "Serwer zamknął połączenie",
                                ));
                            }
                            Event::Pong | Event::Idle => {}
                        }
                    }
                })();
                if let Err(error) = result {
                    let desc = match error.kind() {
                        std::io::ErrorKind::ConnectionRefused => "Serwer nie odpowiada.".to_owned(),
                        std::io::ErrorKind::TimedOut => "Upłynął czas połączenia.".to_owned(),
                        std::io::ErrorKind::PermissionDenied => {
                            "System odmówił dostępu do sieci.".to_owned()
                        }
                        _ => format!("{error}"),
                    };
                    let _ = notices.try_send(Notice::Failed(desc));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { tx, rx })
    }
}

struct Remote {
    hero: Hero,
    frame: Option<Snapshot>,
    position: V,
    power: u8,
    animation: Option<f32>,
}
impl Remote {
    fn apply(&mut self, frame: Snapshot) {
        if self.frame.is_some_and(|old| old.seq >= frame.seq) {
            return;
        }
        let target = v(frame.x as f32, frame.y as f32);
        if self.frame.is_none() || (self.position - target).len2() > 215. * 215. {
            self.position = target;
        }
        self.frame = Some(frame);
    }

    fn tick(&mut self) {
        if let Some(frame) = self.frame {
            self.position = self.position.lerp(v(frame.x as f32, frame.y as f32), 0.31);
        }
    }
}

struct Match {
    game: Run,
    remote: Remote,
    countdown: u16,
    frames: u32,
    sent_end: bool,
    winner: Option<(u8, u32)>,
    team_result: Option<(bool, u32)>,
    public: Option<PublicRace>,
}

struct PublicRace {
    mode: Mode,
    controls: Input,
    history: Vec<u16>,
    sent: usize,
    scheduled: usize,
    playback: VecDeque<(u16, usize)>,
    partner_online: bool,
}

pub struct Online {
    address: String,
    join_code: String,
    room: String,
    seat: u8,
    course: usize,
    hero: Hero,
    focus: usize,
    editing: bool,
    phase: Phase,
    status: String,
    link: Option<Link>,
    public_link: Option<public_online::Link>,
    connected: bool,
    mode: Mode,
    visible: bool,
    browse: Action,
    rooms: Vec<Room>,
    leaders: Vec<Leader>,
    active: usize,
    pick: usize,
    race: Option<Match>,
    leave_confirm: bool,
}

fn input_char(key: u8) -> Option<char> {
    match key {
        b'0'..=b'9' | b'A'..=b'Z' => Some(key as char),
        186 => Some(':'),
        187 => Some('+'),
        189 => Some('-'),
        190 => Some('.'),
        191 => Some('/'),
        219 => Some('['),
        221 => Some(']'),
        _ => None,
    }
}
fn hit((mx, my): (i32, i32), (x, y, w, h): (i32, i32, i32, i32)) -> bool {
    mx >= x && mx < x + w && my >= y && my < y + h
}

impl Online {
    pub fn new() -> Self {
        let address = std::env::var("KAIROX_SERVER")
            .ok()
            .filter(|s| endpoint(s).is_ok())
            .unwrap_or_default();
        Self {
            address,
            join_code: String::new(),
            room: String::new(),
            seat: 0,
            course: 0,
            hero: Hero::Kairox,
            focus: 4,
            editing: false,
            phase: Phase::Form,
            status: String::new(),
            link: None,
            public_link: None,
            connected: false,
            mode: Mode::Race,
            visible: false,
            browse: Action::Rooms,
            rooms: Vec::new(),
            leaders: Vec::new(),
            active: 0,
            pick: 0,
            race: None,
            leave_confirm: false,
        }
    }

    pub fn open(&mut self, course: usize, hero: Hero) {
        self.reset();
        self.course = course;
        self.hero = hero;
        self.focus = 4;
    }

    pub fn open_entry(&mut self, course: usize, hero: Hero, entry: usize, power: usize) {
        self.open(course, hero);
        match entry {
            9 => self.focus = 3,
            10 => self.connect(Action::Rooms, power),
            11 => self.connect(Action::Leaders, power),
            _ => {}
        }
    }

    fn reset(&mut self) {
        self.phase = Phase::Form;
        self.link = None;
        self.public_link = None;
        self.connected = false;
        self.race = None;
        self.room.clear();
        self.status.clear();
        self.editing = false;
        self.leave_confirm = false;
    }

    fn fail(&mut self, message: String) {
        self.status = message;
        self.phase = Phase::Failed;
        self.link = None;
        self.public_link = None;
        self.leave_confirm = false;
    }

    fn connect(&mut self, action: Action, power: usize) {
        self.status.clear();
        if action == Action::Join && !valid_code(&self.join_code) {
            self.status = "Wpisz sześć znaków kodu pokoju.".into();
            self.focus = 3;
            return;
        }
        let address = if self.address.is_empty() {
            None
        } else {
            match endpoint(&self.address) {
                Ok(address) => Some(address),
                Err(_) => {
                    self.status = "Podaj adres WebSocket serwera.".into();
                    self.focus = 0;
                    return;
                }
            }
        };
        if address
            .as_ref()
            .is_none_or(|value| value.ends_with("/play"))
        {
            self.open_public(action, power, address);
            return;
        }
        if !matches!(action, Action::Host | Action::Join)
            || action == Action::Host && (self.visible || self.mode == Mode::Coop)
        {
            self.status = "Ta funkcja wymaga serwera publicznego. Wyczyść pole serwera.".into();
            return;
        }
        let address = address.expect("LAN always has an address");
        let player = Player {
            hero: self.hero as u8,
            power: power as u8,
        };
        let request = if action == Action::Host {
            Client::Host {
                course: self.course as u8,
                player,
            }
        } else {
            Client::Join {
                code: self.join_code.clone(),
                player,
            }
        };
        self.link = match Link::open(address, request) {
            Ok(link) => Some(link),
            Err(error) => {
                self.status = error;
                return;
            }
        };
        self.phase = Phase::Connect;
    }

    fn open_public(&mut self, action: Action, power: usize, address: Option<String>) {
        let mut request = match action {
            Action::Host => json!({ "op": "host", "public": self.visible }),
            Action::Join => json!({ "op": "join", "code": self.join_code }),
            Action::Match => json!({ "op": "match" }),
            Action::Rooms | Action::Leaders => {
                self.browse = action;
                self.pick = 0;
                json!({ "op": "list" })
            }
        };
        request["v"] = json!(3);
        request["hero"] = json!(self.hero as u8);
        request["power"] = json!(power);
        request["course"] = json!(self.course);
        request["mode"] = json!(self.mode.key());
        match public_online::Link::open(address, request) {
            Ok(link) => {
                self.public_link = Some(link);
                self.connected = false;
                self.phase = Phase::Connect;
            }
            Err(error) => self.fail(error.to_string()),
        }
    }

    fn form(&mut self, input: &Input, power: usize, audio: &mut Audio) -> bool {
        if self.editing {
            if input.cancel || input.text_key == Some(9) || input.accept {
                self.editing = false;
                return false;
            }
            let (text, limit) = if self.focus == 0 {
                (&mut self.address, 128)
            } else {
                (&mut self.join_code, 6)
            };
            match input.text_key {
                Some(8) => {
                    text.pop();
                }
                Some(46) => text.clear(),
                Some(key) if text.len() < limit => {
                    if let Some(ch) = input_char(key) {
                        if self.focus == 0 && ch != '+' {
                            text.push(ch.to_ascii_lowercase());
                        } else if self.focus == 3 && ch.is_ascii_alphanumeric() {
                            text.push(ch);
                        }
                    }
                }
                _ => {}
            }
            return false;
        }
        if input.cancel || input.press[PAUSE] {
            return true;
        }
        let up = input.press[UP] as isize;
        let down = input.press[DOWN] as isize;
        let hor = input.press[RIGHT] as isize - input.press[LEFT] as isize;
        let mut activate = input.ok();
        let previous = self.focus;
        let index = FORM_ORDER
            .iter()
            .position(|&focus| focus == self.focus)
            .unwrap_or(0);
        self.focus =
            FORM_ORDER[(index as isize + down - up).rem_euclid(FORM_ORDER.len() as isize) as usize];
        if input.click
            && let Some(i) = ROWS.iter().position(|&row| hit(input.mouse, row))
        {
            self.focus = i;
            activate = true;
        }
        if hor != 0 {
            match self.focus {
                1 => self.course = (self.course as isize + hor).rem_euclid(100) as usize,
                2 => self.hero = Hero::ALL[(self.hero as isize + hor).rem_euclid(3) as usize],
                4 | 5 => self.focus = 9 - self.focus,
                6 => self.mode = self.mode.toggle(),
                7 => self.visible = !self.visible,
                8 | 9 => self.focus = 17 - self.focus,
                _ => {}
            }
        }
        if self.focus != previous || hor != 0 || activate {
            audio.trigger(Sfx::Select);
        }
        if activate {
            match self.focus {
                0 | 3 => self.editing = true,
                1 => self.course = (self.course + 1) % 100,
                2 => self.hero = Hero::ALL[(self.hero as usize + 1) % 3],
                4 => self.connect(Action::Host, power),
                5 => self.connect(Action::Join, power),
                6 => self.mode = self.mode.toggle(),
                7 => self.visible = !self.visible,
                8 => self.connect(Action::Match, power),
                9 => self.connect(Action::Rooms, power),
                _ => self.connect(Action::Leaders, power),
            }
        }
        false
    }

    fn consume(&mut self, message: Server, audio: &mut Audio) {
        match message {
            Server::Room { code, seat } if self.phase == Phase::Connect => {
                self.room = code;
                self.seat = seat;
                self.phase = Phase::Wait;
            }
            Server::Start { course, players } if self.phase == Phase::Wait => {
                self.start_match(course, players, 180, None, audio);
            }
            Server::State(frame) => {
                if let Some(race) = &mut self.race {
                    race.remote.apply(frame);
                }
            }
            Server::Result { winner, ticks } if self.phase == Phase::Race => {
                if let Some(race) = &mut self.race {
                    race.winner = Some((winner, ticks));
                }
                self.phase = Phase::Result;
                self.link = None;
                self.leave_confirm = false;
                audio.trigger(if winner == self.seat {
                    Sfx::Win
                } else {
                    Sfx::Lose
                });
            }
            Server::Error(code) => {
                self.fail(
                    match code {
                        Code::Protocol => "Serwer odrzucił żądanie gry.",
                        Code::NoRoom => "Pokój o tym kodzie jest niedostępny.",
                        Code::Full => "Pokój jest już pełny.",
                        Code::Capacity => "Serwer jest pełny.",
                    }
                    .into(),
                );
            }
            Server::Left => self.fail("Drugi gracz opuścił pokój.".into()),
            _ => {}
        }
    }

    fn start_match(
        &mut self,
        course: u8,
        players: [Player; 2],
        countdown: u16,
        public: Option<PublicRace>,
        audio: &mut Audio,
    ) {
        if course >= 100 || players.iter().any(|p| p.hero >= 3 || p.power >= 9) {
            self.fail("Nieprawidłowe dane rozgrywki.".into());
            return;
        }
        let local = players[self.seat as usize];
        let remote = players[1 - self.seat as usize];
        let game = net_sim::online_run(course, local.hero, local.power);
        self.race = Some(Match {
            game,
            remote: Remote {
                hero: Hero::from_byte(remote.hero),
                frame: None,
                position: v(72., 254.),
                power: remote.power,
                animation: None,
            },
            countdown,
            frames: 0,
            sent_end: false,
            winner: None,
            team_result: None,
            public,
        });
        self.phase = Phase::Race;
        audio.track(course as usize / 4);
    }

    fn consume_public(&mut self, message: public_online::Message, audio: &mut Audio) {
        use public_online::Message;
        match message {
            Message::Ready {
                code,
                seat,
                ack,
                done,
                ..
            } => {
                self.room = code;
                self.seat = seat;
                self.connected = true;
                self.status.clear();
                if let Some(race) = &mut self.race {
                    if let Some(public) = &mut race.public {
                        public.sent = (ack as usize).min(public.history.len());
                    }
                    race.sent_end = done;
                } else {
                    self.phase = Phase::Wait;
                }
            }
            Message::Start {
                course,
                mode,
                countdown,
                checkpoint,
                partner_online,
                players,
            } => {
                let countdown = (u32::from(countdown) * 60).div_ceil(1000).min(180) as u16;
                if let Some(race) = &mut self.race {
                    race.countdown = race.countdown.min(countdown);
                    if let Some(public) = &mut race.public {
                        public.partner_online = partner_online;
                    }
                } else {
                    self.start_match(
                        course,
                        players,
                        countdown,
                        Some(PublicRace {
                            mode,
                            partner_online,
                            controls: Input::default(),
                            history: Vec::new(),
                            sent: 0,
                            scheduled: 0,
                            playback: VecDeque::new(),
                        }),
                        audio,
                    );
                }
                self.apply_checkpoint(checkpoint);
            }
            Message::State {
                frame,
                power,
                animation,
            } => {
                if let Some(race) = &mut self.race {
                    race.remote.power = power;
                    race.remote.animation = Some(animation as f32 / 1000.);
                    race.remote.apply(frame);
                }
            }
            Message::Checkpoint { checkpoint } => self.apply_checkpoint(checkpoint),
            Message::Ack {
                seq,
                from,
                checkpoint,
                retry,
                done,
            } => {
                if let Some(race) = &mut self.race
                    && let Some(public) = &mut race.public
                {
                    let length = (seq as usize).min(public.history.len());
                    if retry {
                        public.sent = length;
                    } else if public.mode == Mode::Coop && length > public.scheduled {
                        let first = (from.saturating_sub(1) as usize).max(public.scheduled);
                        if let Some(frames) = public.history.get(first..length) {
                            public
                                .playback
                                .extend(frames.iter().map(|&mask| (mask, checkpoint)));
                            public.scheduled = length;
                        }
                    }
                    race.sent_end |= done;
                }
            }
            Message::Partner { online } => {
                if let Some(public) = self.race.as_mut().and_then(|race| race.public.as_mut()) {
                    public.partner_online = online;
                }
            }
            Message::Result {
                winner,
                success,
                ticks,
            } => {
                if let Some(race) = &mut self.race {
                    if let Some(public) = &mut race.public {
                        while let Some((mask, checkpoint)) = public.playback.pop_front() {
                            net_sim::apply_checkpoint(&mut race.game, checkpoint);
                            net_sim::tick(&mut race.game, &mut public.controls, mask);
                        }
                    }
                    if let Some(winner) = winner {
                        race.winner = Some((winner, ticks));
                    } else {
                        race.team_result = Some((success, ticks));
                    }
                    self.phase = Phase::Result;
                    self.leave_confirm = false;
                    self.public_link = None;
                    audio.trigger(if winner.map_or(success, |seat| seat == self.seat) {
                        Sfx::Win
                    } else {
                        Sfx::Lose
                    });
                }
            }
            Message::List {
                active,
                rooms,
                leaders,
            } => {
                self.active = active;
                self.rooms = rooms;
                self.leaders = leaders;
                self.public_link = None;
                self.phase = Phase::Browse;
            }
            Message::Error { code } => self.fail(
                match code.as_str() {
                    "NO_ROOM" => "Pokój jest niedostępny.",
                    "FULL" => "Pokój jest pełny.",
                    "CAPACITY" => "Serwer jest pełny.",
                    "EXPIRED" => "Minął czas na powrót do pokoju.",
                    "SAME_PLAYER" => "Drugi gracz potrzebuje własnego profilu gry.",
                    "VERSION" => "Sprawdź, czy masz aktualną wersję gry.",
                    _ => "Serwer odrzucił polecenie.",
                }
                .into(),
            ),
            Message::Left => self.fail("Pokój został zamknięty.".into()),
            Message::Pong => {}
        }
    }

    fn apply_checkpoint(&mut self, checkpoint: usize) {
        if let Some(race) = &mut self.race {
            let target = checkpoint.min(race.game.level.flags.len());
            if target > race.game.checkpoint {
                race.game.notice = ("PUNKT DRUŻYNY", 2.);
            }
        }
    }

    fn poll(&mut self, audio: &mut Audio) {
        for _ in 0..32 {
            use public_online::Notice;
            let Some(link) = &self.public_link else {
                break;
            };
            match link.notices.try_recv() {
                Ok(Notice::Message(message)) => self.consume_public(message, audio),
                Ok(Notice::Retrying) => {
                    self.connected = false;
                    self.status = "Ponowne łączenie…".into();
                    if let Some(race) = &mut self.race {
                        race.remote.frame = None;
                    }
                }
                Ok(Notice::Failed(error)) => self.fail(error),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => self.fail("Połączenie zakończone.".into()),
            }
        }
        for _ in 0..32 {
            let Some(link) = &self.link else {
                break;
            };
            match link.rx.try_recv() {
                Ok(Notice::Message(message)) => self.consume(message, audio),
                Ok(Notice::Failed(error)) => self.fail(error),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.fail("Połączenie z serwerem zostało zakończone.".into())
                }
            }
        }
    }

    pub fn update(&mut self, input: &Input, power: usize, audio: &mut Audio) -> bool {
        self.poll(audio);
        let back = input.cancel || input.press[PAUSE];
        match self.phase {
            Phase::Form => return self.form(input, power, audio),
            Phase::Browse => self.update_browse(input, power, back),

            Phase::Connect | Phase::Wait | Phase::Result | Phase::Failed => {
                if back
                    || ((self.phase == Phase::Result || self.phase == Phase::Failed) && input.ok())
                {
                    self.reset();
                    audio.track(25);
                }
            }
            Phase::Race => {
                if self.leave_confirm {
                    if back {
                        self.leave_confirm = false;
                    } else if input.ok() {
                        self.reset();
                        audio.track(25);
                        return false;
                    }
                } else if back {
                    self.leave_confirm = true;
                }
                if self.race.as_ref().is_some_and(|race| race.public.is_some()) {
                    self.step_public(input, audio);
                } else {
                    self.step_race(input, audio);
                }
            }
        }
        false
    }

    fn step_race(&mut self, input: &Input, audio: &mut Audio) {
        let Some(race) = &mut self.race else {
            return;
        };
        let Some(link) = &self.link else {
            return;
        };
        let neutral = Input::default();
        let controls = if self.leave_confirm || !input.focused {
            &neutral
        } else {
            input
        };
        race.remote.tick();
        race.frames += 1;
        if race.countdown > 0 {
            race.countdown -= 1;
            if race.countdown % 60 == 0 {
                audio.trigger(if race.countdown == 0 {
                    Sfx::Dash
                } else {
                    Sfx::Select
                });
            }
        } else if !race.sent_end {
            if controls.press[WHEEL] {
                race.game.selected = (race.game.selected + 1) % 9;
                audio.trigger(Sfx::Select);
            }
            race.game.update(controls);
            for s in race.game.sound.drain(..) {
                audio.trigger(s);
            }
        }
        let game = &race.game;
        let ending = match game.outcome {
            Outcome::Running => None,
            Outcome::Win => Some(Client::Finish(game.dticks.max(1))),
            Outcome::GameOver => Some(Client::Out(game.dticks.max(1))),
        };
        if !race.sent_end && (race.frames % 3 == 0 || ending.is_some()) {
            let player = &game.player;
            let progress = (player.p.x / game.level.end.x).clamp(0., 1.);
            let frame = Snapshot {
                seq: race.frames,
                x: player.p.x.round().clamp(0., 16000.) as i32,
                y: player.p.y.round().clamp(-150., 620.) as i32,
                face: if player.face >= 0. { 1 } else { -1 },
                pose: net_sim::pose_number(player.pose),
                form: game.transformed(),
                progress: (progress * 1000.) as u16,
            };
            let sent = link.tx.try_send(Client::State(frame)).is_ok();
            let ended = match ending {
                Some(message) if sent => {
                    race.sent_end = link.tx.try_send(message).is_ok();
                    race.sent_end
                }
                _ => sent,
            };
            if !ended {
                self.fail("Serwer przestał odbierać dane wyścigu.".into());
            }
        }
    }

    fn update_browse(&mut self, input: &Input, power: usize, back: bool) {
        if back {
            self.reset();
            return;
        }
        if input.press[WHEEL] || (self.browse == Action::Leaders && input.ok()) {
            self.connect(self.browse, power);
            return;
        }
        if self.browse == Action::Rooms && !self.rooms.is_empty() {
            let shift = input.press[DOWN] as isize - input.press[UP] as isize;
            self.pick = (self.pick as isize + shift).rem_euclid(self.rooms.len() as isize) as usize;
            let page = self.pick / 5 * 5;
            let clicked = input
                .click
                .then(|| (0..5).find(|&row| hit(input.mouse, (56, 102 + row as i32 * 35, 528, 31))))
                .flatten();
            if let Some(index) = clicked
                && page + index < self.rooms.len()
            {
                self.pick = page + index;
            }
            if input.ok() || clicked.is_some() {
                let room = &self.rooms[self.pick];
                if room.joinable {
                    self.join_code.clone_from(&room.code);
                    self.connect(Action::Join, power);
                }
            }
        }
    }

    fn step_public(&mut self, input: &Input, audio: &mut Audio) {
        let Some(race) = &mut self.race else {
            return;
        };
        if !self.connected {
            return;
        }
        race.remote.tick();
        if race.countdown > 0 {
            race.countdown -= 1;
            if race.countdown % 60 == 0 {
                audio.trigger(if race.countdown == 0 {
                    Sfx::Dash
                } else {
                    Sfx::Select
                });
            }
            return;
        }
        let Some(public) = &mut race.public else {
            return;
        };
        let Some(link) = &self.public_link else {
            return;
        };
        if public.mode == Mode::Coop {
            let steps = if public.playback.len() > FRAMES_PER_PACKET * 2 {
                2
            } else {
                1
            };
            for _ in 0..steps {
                if let Some((mask, checkpoint)) = public.playback.pop_front() {
                    net_sim::apply_checkpoint(&mut race.game, checkpoint);
                    net_sim::tick(&mut race.game, &mut public.controls, mask);
                }
            }
        }
        for effect in race.game.sound.drain(..) {
            audio.trigger(effect);
        }
        if race.sent_end {
            return;
        }
        race.frames += 1;
        let mask = if self.leave_confirm
            || !input.focused
            || !matches!(race.game.outcome, Outcome::Running)
        {
            0
        } else {
            input
                .down
                .iter()
                .enumerate()
                .fold(0, |mask, (action, &held)| mask | ((held as u16) << action))
                & net_sim::INPUT_MASK
        };
        if public.history.len() < 72_020 {
            public.history.push(mask);
            if public.mode == Mode::Race {
                net_sim::tick(&mut race.game, &mut public.controls, mask);
            }
        }
        let end = public.sent + FRAMES_PER_PACKET;
        if race.frames % 3 == 0
            && let Some(batch) = public.history.get(public.sent..end)
            && link.input(public.sent + 1, batch)
        {
            public.sent = end;
        }
    }

    pub fn draw(&self, c: &mut Canvas, time: f32) {
        match self.phase {
            Phase::Race | Phase::Result => self.draw_race(c),
            Phase::Browse => self.draw_browse(c, time),
            _ => self.draw_lobby(c, time),
        }
    }

    fn draw_lobby(&self, c: &mut Canvas, time: f32) {
        menu::backdrop(c, time);
        c.text(47, 20, "Multiplayer online", Large, INK);
        c.text(48, 57, "KAIROX MANIA  /  MULTIPLAYER", Small, 0x244861);
        if self.phase != Phase::Form {
            c.panel(84, 98, 472, 181, DARK, 0x709cb2);
            let (title, details, action) = match self.phase {
                Phase::Wait => (
                    "Kod pokoju",
                    self.room.as_str(),
                    if self.public_link.is_some() {
                        if self.connected {
                            "Udostępnij kod drugiemu graczowi."
                        } else {
                            self.status.as_str()
                        }
                    } else {
                        "Udostępnij kod i adres serwera drugiemu graczowi."
                    },
                ),
                Phase::Connect => (
                    "Łączenie z serwerem",
                    if self.status.is_empty() {
                        ""
                    } else {
                        self.status.as_str()
                    },
                    "ESC  ANULUJ",
                ),
                _ => ("Połączenie zakończone", "", self.status.as_str()),
            };
            c.centered(320, 110, title, Large, WHITE);
            c.centered(320, 149, details, Large, MINT);
            let font = if c.measure(action, Medium) > 440 {
                Small
            } else {
                Medium
            };
            c.centered(320, 207, action, font, WHITE);
            if self.phase == Phase::Failed {
                c.centered(320, 246, "ENTER / ESC  WRÓĆ", Small, MUTED);
            } else if self.phase == Phase::Wait {
                c.centered(
                    320,
                    246,
                    "OCZEKIWANIE NA GRACZA  /  ESC  ANULUJ",
                    Small,
                    MUTED,
                );
            }
            return;
        }
        let zone = ZONES[self.course / 4].name;
        let route = format!("{zone}   A{}", self.course % 4 + 1);
        let address = if self.address.is_empty() {
            "Publiczny Vercel"
        } else {
            self.address.as_str()
        };
        let labels = [
            "Serwer",
            "Trasa",
            "Postać",
            "Kod pokoju",
            "Utwórz pokój",
            "Dołącz",
            "Tryb",
            "Widoczność",
            "Szybka gra",
            "Publiczne pokoje",
            "Ranking graczy",
        ];
        let values = [
            address,
            route.as_str(),
            self.hero.name(),
            self.join_code.as_str(),
            "",
            "",
            self.mode.label(),
            if self.visible {
                "Publiczny"
            } else {
                "Prywatny"
            },
            "",
            "",
            "",
        ];
        for (i, &(x, y, w, h)) in ROWS.iter().enumerate() {
            let value = values[i];
            c.button(x, y, w, h, labels[i], self.focus == i);
            if !value.is_empty() {
                let fg = if self.focus == i { INK } else { WHITE };
                let bound = w - c.measure(labels[i], Small) - 62;
                let mut value = value;
                while c.measure(value, Small) > bound && value.len() > 1 {
                    value = &value[value
                        .char_indices()
                        .nth(1)
                        .map_or(value.len(), |(index, _)| index)..];
                }
                c.right(x + w - 20, y + 7, value, Small, fg);
                if self.editing && self.focus == i && (time * 4.) as i32 % 2 == 0 {
                    c.rect(x + w - 16, y + 5, 2, 15, fg);
                }
            }
        }
        let status = if !self.status.is_empty() {
            self.status.as_str()
        } else if self.editing {
            "WPISZ TEKST     BACKSPACE COFNIJ    DELETE WYCZYŚĆ    ENTER GOTOWE"
        } else {
            "ENTER WYBIERZ     STRZAŁKI ZMIEŃ     ESC WRÓĆ"
        };
        c.centered(320, 326, status, Small, INK);
    }

    fn draw_browse(&self, c: &mut Canvas, time: f32) {
        menu::backdrop(c, time);
        let rooms = self.browse == Action::Rooms;
        c.text(
            47,
            21,
            if rooms {
                "Publiczne pokoje"
            } else {
                "Ranking graczy"
            },
            Large,
            INK,
        );
        c.text(
            48,
            63,
            &format!("GRACZE ONLINE  {}", self.active),
            Small,
            INK,
        );
        if rooms {
            if self.rooms.is_empty() {
                c.centered(320, 164, "Brak publicznych pokojów", Medium, INK);
            }
            for (i, room) in self
                .rooms
                .iter()
                .enumerate()
                .skip(self.pick / 5 * 5)
                .take(5)
            {
                let y = 102 + (i % 5) as i32 * 35;
                let selected = self.pick == i;
                c.button(56, y, 528, 31, &room.code, selected);
                c.right(
                    565,
                    y + 8,
                    &format!(
                        "{}    AKT {}    {}/2",
                        room.mode.label(),
                        usize::from(room.course) + 1,
                        room.players
                    ),
                    Small,
                    if selected { INK } else { WHITE },
                );
            }
        } else if self.leaders.is_empty() {
            c.centered(
                320,
                164,
                "Ranking czeka na pierwszy ukończony wyścig",
                Medium,
                INK,
            );
        } else {
            for (index, leader) in self.leaders.iter().take(10).enumerate() {
                let y = 90 + index as i32 * 21;
                c.text(
                    81,
                    y,
                    &format!("{:>2}.  {}", index + 1, leader.name),
                    Small,
                    INK,
                );
                c.right(550, y, &format!("{} WYGRANYCH", leader.wins), Small, INK);
            }
        }
        c.centered(
            320,
            326,
            if rooms {
                "ENTER DOŁĄCZ   C ODŚWIEŻ   ESC WRÓĆ"
            } else {
                "ENTER ODŚWIEŻ   ESC WRÓĆ"
            },
            Small,
            INK,
        );
    }

    fn draw_race(&self, c: &mut Canvas) {
        let Some(race) = &self.race else {
            return;
        };
        let game = &race.game;
        scene(c, game);
        if let Some(frame) = race.remote.frame {
            let shake = v((game.clock * 82.).sin(), (game.clock * 95.).cos()) * game.shake;
            let p = race.remote.position - game.camera - shake;
            if p.x > -25. && p.x < 665. && p.y > -25. && p.y < 385. {
                sprite(
                    c,
                    p.x,
                    p.y,
                    pose_from(frame.pose),
                    race.remote.animation.unwrap_or(game.clock * 8.),
                    frame.face as f32,
                    0.,
                    1,
                    true,
                    race.remote.hero.atlas(frame.form),
                    race.remote.hero == game.hero,
                );
                if (15..=23).contains(&frame.pose) {
                    c.oval(
                        p.x as i32,
                        p.y as i32 + 12,
                        26,
                        5,
                        POWER_TINT[usize::from(if race.public.is_some() {
                            race.remote.power
                        } else {
                            frame.pose - 15
                        })],
                    );
                }
                let partner = race
                    .public
                    .as_ref()
                    .is_some_and(|public| public.mode == Mode::Coop);
                c.centered(
                    p.x as i32,
                    p.y as i32 - 34,
                    if partner { "PARTNER" } else { "RYWAL" },
                    Small,
                    WHITE,
                );
            }
        }
        hud(c, game);
        c.panel(177, 282, 286, 30, INK, 0x96e1ff);
        c.centered(
            320,
            285,
            &format!("ONLINE   {}   GRACZ {}", self.room, self.seat + 1),
            Small,
            WHITE,
        );
        let local = (game.player.p.x / game.level.end.x).clamp(0., 1.);
        let remote = race
            .remote
            .frame
            .map_or(0., |snap| snap.progress as f32 / 1000.);
        c.rect(192, 301, 256, 2, 0x44576f);
        c.rect(192, 301, (256. * local) as i32, 2, MINT);
        c.rect(192, 305, 256, 2, 0x44576f);
        c.rect(192, 305, (256. * remote) as i32, 2, 0x9bdcff);
        let outcome = race
            .winner
            .map(|(winner, ticks)| {
                (
                    if winner == self.seat {
                        "Wygrywasz wyścig"
                    } else {
                        "Rywal wygrywa"
                    },
                    ticks,
                )
            })
            .or_else(|| {
                race.team_result.map(|(success, ticks)| {
                    (
                        if success {
                            "Drużyna na mecie"
                        } else {
                            "Drużyna odpadła"
                        },
                        ticks,
                    )
                })
            });
        if let Some((label, ticks)) = outcome {
            c.tint(0, 0, 640, 360, INK, 174);
            c.panel(110, 84, 420, 177, DARK, 0x79b8c9);
            c.centered(320, 101, label, Large, MINT);
            c.centered(320, 163, &clock(ticks), Medium, GOLD);
            c.centered(320, 220, "ENTER / ESC  WRÓĆ DO POKOI", Small, WHITE);
        } else if self.leave_confirm {
            c.tint(0, 0, 640, 360, INK, 133);
            c.panel(124, 99, 392, 134, DARK, 0x79b8c9);
            c.centered(320, 122, "Opuścić wyścig?", Large, WHITE);
            c.centered(
                320,
                185,
                "ENTER  WYJDŹ     ESC  WRÓĆ DO WYŚCIGU",
                Small,
                WHITE,
            );
        } else if race.public.is_some() && !self.connected {
            c.panel(170, 121, 300, 68, INK, MINT);
            c.centered(320, 137, "Ponowne łączenie", Medium, WHITE);
        } else if race.countdown > 0 {
            c.panel(276, 123, 88, 81, INK, MINT);
            c.centered(
                320,
                132,
                &race.countdown.div_ceil(60).to_string(),
                crate::render::Logo,
                MINT,
            );
        } else if race.sent_end {
            c.panel(170, 121, 300, 68, INK, MINT);
            let message = if race
                .public
                .as_ref()
                .is_some_and(|public| public.mode == Mode::Coop)
            {
                "Czekasz na partnera"
            } else {
                "Podsumowanie wyścigu"
            };
            c.centered(320, 137, message, Medium, WHITE);
        } else if race
            .public
            .as_ref()
            .is_some_and(|public| !public.partner_online)
        {
            c.centered(320, 266, "DRUGI GRACZ PONOWNIE SIĘ ŁĄCZY", Small, WHITE);
        }
    }
}

fn pose_from(code: u8) -> Pose {
    const BASIC: [Pose; 15] = [
        Pose::Idle,
        Pose::Walk,
        Pose::Run,
        Pose::Sprint,
        Pose::Jump,
        Pose::Roll,
        Pose::Charge,
        Pose::Wait,
        Pose::Crouch,
        Pose::Brake,
        Pose::Fly,
        Pose::Swim,
        Pose::Hurt,
        Pose::Dead,
        Pose::Win,
    ];
    match code {
        0..=14 => BASIC[code as usize],
        15..=23 => Pose::Cast((code - 15) as usize),
        24 => Pose::Strike,
        25 => Pose::Transform,
        _ => Pose::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lobby_applies_server_start_and_remote_result() {
        let mut online = Online::new();
        let mut audio = Audio::default();
        online.phase = Phase::Connect;
        online.consume(
            Server::Room {
                code: "ABC234".into(),
                seat: 1,
            },
            &mut audio,
        );
        assert!(online.phase == Phase::Wait);
        online.consume(
            Server::Start {
                course: 56,
                players: [Player { hero: 1, power: 3 }, Player { hero: 2, power: 8 }],
            },
            &mut audio,
        );
        let race = online.race.as_ref().unwrap();
        assert!(online.phase == Phase::Race);
        assert_eq!(
            (race.game.level.id, race.game.hero, race.game.selected),
            (56, Hero::Violetta, 8)
        );
        let frame = Snapshot {
            seq: 3,
            x: 521,
            y: 258,
            face: -1,
            pose: 24,
            form: true,
            progress: 82,
        };
        online.consume(Server::State(frame), &mut audio);
        assert_eq!(online.race.as_ref().unwrap().remote.frame, Some(frame));
        online.consume(
            Server::Result {
                winner: 0,
                ticks: 321,
            },
            &mut audio,
        );
        assert!(online.phase == Phase::Result);
        assert_eq!(online.race.as_ref().unwrap().winner, Some((0, 321)));
        online.draw(&mut Canvas::new(), 0.);
    }
    #[test]
    fn keyboard_and_pad_control_the_online_runner() {
        use crate::input::{JUMP, POWER, UP};
        let mut online = Online::new();
        let mut audio = Audio::default();
        online.phase = Phase::Connect;
        online.consume(
            Server::Room {
                code: "ABC234".into(),
                seat: 0,
            },
            &mut audio,
        );
        online.consume(
            Server::Start {
                course: 0,
                players: [Player { hero: 0, power: 0 }; 2],
            },
            &mut audio,
        );
        let (tx, sent) = sync_channel(32);
        let (_noticed, rx) = sync_channel(32);
        online.link = Some(Link { tx, rx });
        online.race.as_mut().unwrap().countdown = 0;
        let mut input = Input::default();
        let mut raw = Raw {
            focus: true,
            ..Raw::default()
        };
        input.update(raw, &DEFAULT);
        for _ in 0..20 {
            online.step_race(&input, &mut audio);
        }
        assert!(online.race.as_ref().unwrap().game.player.ground);
        raw.set(32, true);
        raw.set(b'D', true);
        input.update(raw, &DEFAULT);
        online.step_race(&input, &mut audio);
        let p = &online.race.as_ref().unwrap().game.player;
        assert!(p.v.y < -4. && p.v.x > 0.);

        raw.set(32, false);
        raw.set(b'E', true);
        raw.set(b'W', true);
        input.update(raw, &DEFAULT);
        online.step_race(&input, &mut audio);
        let battery = online.race.as_ref().unwrap().game.player.battery[0];
        assert!(battery < 100.);

        raw = Raw {
            focus: true,
            ..Raw::default()
        };
        input.update(raw, &DEFAULT);
        raw.pad[JUMP] = true;
        raw.pad[POWER] = true;
        raw.pad[UP] = true;
        input.update(raw, &DEFAULT);
        assert!(input.press[JUMP] && input.press[POWER]);
        online.step_race(&input, &mut audio);
        assert!(online.race.as_ref().unwrap().game.player.battery[0] < battery);
        assert!(
            sent.try_iter()
                .any(|message| matches!(message, Client::State(_)))
        );
    }
}
