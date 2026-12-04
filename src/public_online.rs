use kairox_mania::{
    protocol::{Player, Snapshot},
    websocket::{Event, Socket, discover_public_server, random},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TryRecvError, sync_channel},
    thread,
    time::{Duration, Instant},
};

const WEBSITE: &str = "kairox-mania-web.vercel.app";

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Race,
    Coop,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Race => "race",
            Self::Coop => "coop",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Race => "Wyścig",
            Self::Coop => "Kooperacja",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Race => Self::Coop,
            Self::Coop => Self::Race,
        }
    }
}

#[derive(Deserialize)]
pub struct Room {
    pub code: String,
    pub course: u8,
    pub mode: Mode,
    pub players: u8,
    pub joinable: bool,
}

#[derive(Deserialize)]
pub struct Leader {
    pub name: String,
    pub wins: u32,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", rename_all_fields = "camelCase")]
pub enum Message {
    Ready {
        code: String,
        seat: u8,
        secret: String,
        ack: u32,
        done: bool,
    },
    Start {
        course: u8,
        mode: Mode,
        countdown: u16,
        checkpoint: usize,
        partner_online: bool,
        players: [Player; 2],
    },
    State {
        #[serde(flatten)]
        frame: Snapshot,
        power: u8,
        #[serde(default)]
        animation: u32,
    },
    Result {
        winner: Option<u8>,
        success: bool,
        ticks: u32,
    },
    Checkpoint {
        checkpoint: usize,
    },
    Ack {
        seq: u32,
        #[serde(default)]
        from: u32,
        #[serde(default)]
        checkpoint: usize,
        #[serde(default)]
        retry: bool,
        #[serde(default)]
        done: bool,
    },
    Partner {
        online: bool,
    },
    List {
        active: usize,
        rooms: Vec<Room>,
        leaders: Vec<Leader>,
    },
    Error {
        code: String,
    },
    Left,
    Pong,
}

pub enum Notice {
    Message(Message),
    Retrying,
    Failed(String),
}

pub struct Link {
    commands: SyncSender<Value>,
    pub notices: Receiver<Notice>,
}

fn profile(address: &str) -> io::Result<String> {
    let directory = crate::save::data_dir();
    let key = Sha1::digest(address.as_bytes());
    let path = directory.join(format!("online-{key:x}"));
    let load = || -> io::Result<String> {
        let identity = fs::read_to_string(&path)?;
        if identity.len() == 32
            && identity
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            Ok(identity)
        } else {
            Err(io::Error::other("Nieprawidłowy zapis profilu multiplayer."))
        }
    };
    match load() {
        Ok(identity) => return Ok(identity),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::create_dir_all(directory)?;
    let mut bytes = [0; 16];
    random(&mut bytes)?;
    let identity = bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(path.clone()) {
        Ok(mut file) => {
            if let Err(error) = file.write_all(identity.as_bytes()) {
                let _ = fs::remove_file(path);
                return Err(error);
            }
            Ok(identity)
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            thread::sleep(Duration::from_millis(30));
            load()
        }
        Err(error) => Err(error),
    }
}

impl Link {
    pub fn open(address: Option<String>, mut first: Value) -> io::Result<Self> {
        let (commands, outgoing) = sync_channel::<Value>(32);
        let (incoming, notices) = sync_channel(96);
        thread::Builder::new()
            .name("kairox-public".into())
            .spawn(move || {
                let result = (|| {
                    let address = match address {
                        Some(address) => address,
                        None => discover_public_server(WEBSITE)?,
                    };
                    if first["op"] != "list" {
                        first["profile"] = json!(profile(&address)?);
                    }
                    session(&address, first, &outgoing, &incoming)
                })();
                if let Err(error) = result {
                    let _ = incoming.try_send(Notice::Failed(error.to_string()));
                }
            })?;
        Ok(Self { commands, notices })
    }

    pub fn input(&self, from: usize, frames: &[u16]) -> bool {
        let encoded = frames
            .iter()
            .map(|frame| format!("{frame:04x}"))
            .collect::<String>();
        self.commands
            .try_send(json!({ "op": "input", "from": from, "frames": encoded }))
            .is_ok()
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        let _ = self.commands.try_send(json!({ "op": "leave" }));
    }
}

fn session(
    address: &str,
    first: Value,
    outgoing: &Receiver<Value>,
    incoming: &SyncSender<Notice>,
) -> io::Result<()> {
    let mut resume = None;
    let mut attempt = 0;
    loop {
        let result = (|| {
            let mut socket = Socket::connect(address)?;
            socket.text(&resume.as_ref().unwrap_or(&first).to_string())?;
            let mut seen = Instant::now();
            let mut pulse = seen;
            loop {
                for _ in 0..8 {
                    match outgoing.try_recv() {
                        Ok(request) => {
                            socket.text(&request.to_string())?;
                            if request["op"] == "leave" {
                                socket.close();
                                return Ok(());
                            }
                        }
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            socket.close();
                            return Ok(());
                        }
                    }
                }
                if seen.elapsed() > Duration::from_secs(18) {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Serwer przestał odpowiadać.",
                    ));
                }
                if pulse.elapsed() >= Duration::from_secs(6) {
                    socket.text(r#"{"op":"pulse"}"#)?;
                    pulse = Instant::now();
                }
                match socket.poll()? {
                    Event::Text(text) => {
                        seen = Instant::now();
                        let message: Message =
                            serde_json::from_str(&text).map_err(io::Error::other)?;
                        let done = matches!(
                            &message,
                            Message::List { .. } | Message::Error { .. } | Message::Left
                        );
                        match &message {
                            Message::Ready {
                                code, secret, seat, ..
                            } => {
                                if *seat > 1
                                    || !kairox_mania::protocol::valid_code(code)
                                    || secret.len() != 32
                                {
                                    return Err(io::Error::other("Nieprawidłowe dane pokoju"));
                                }
                                resume = Some(
                                    json!({ "op": "resume", "v": 3, "code": code, "secret": secret }),
                                );
                                attempt = 0;
                            }
                            Message::Pong => continue,
                            Message::State { frame, power, .. } => {
                                if frame.pose > 25
                                    || *power > 8
                                    || !matches!(frame.face, -1 | 1)
                                    || frame.progress > 1000
                                {
                                    return Err(io::Error::other("Nieprawidłowy stan gry"));
                                }
                            }
                            _ => {}
                        }
                        if incoming.try_send(Notice::Message(message)).is_err() || done {
                            return Ok(());
                        }
                    }
                    Event::Closed => return Err(io::Error::other("Zamknięto połączenie.")),
                    Event::Pong => seen = Instant::now(),
                    Event::Idle => {}
                }
            }
        })();
        match result {
            Ok(()) => return Ok(()),
            Err(error) if attempt >= 7 || first["op"] == "list" => return Err(error),
            Err(_) => {}
        }
        if incoming.try_send(Notice::Retrying).is_err() {
            return Ok(());
        }
        let deadline = Instant::now() + Duration::from_millis(400 << attempt.min(3));
        attempt += 1;
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            match outgoing.recv_timeout(remaining) {
                Ok(request) if request["op"] == "leave" => return Ok(()),
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
                Err(RecvTimeoutError::Timeout) => break,
            }
        }
    }
}
