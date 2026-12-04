use std::{fmt, str::FromStr};

pub const ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
pub const VERSION: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Player {
    pub hero: u8,
    pub power: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Snapshot {
    pub seq: u32,
    pub x: i32,
    pub y: i32,
    pub face: i8,
    pub pose: u8,
    pub form: bool,
    pub progress: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Client {
    Host { course: u8, player: Player },
    Join { code: String, player: Player },
    State(Snapshot),
    Finish(u32),
    Out(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Server {
    Room { code: String, seat: u8 },
    Start { course: u8, players: [Player; 2] },
    State(Snapshot),
    Result { winner: u8, ticks: u32 },
    Left,
    Error(Code),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Protocol,
    NoRoom,
    Full,
    Capacity,
}

pub fn valid_code(code: &str) -> bool {
    code.len() == 6 && code.bytes().all(|b| ALPHABET.contains(&b))
}

fn read<T: FromStr>(words: &mut impl Iterator<Item = impl AsRef<str>>) -> Result<T, Code> {
    words
        .next()
        .ok_or(Code::Protocol)?
        .as_ref()
        .parse()
        .map_err(|_| Code::Protocol)
}

fn read_player(words: &mut impl Iterator<Item = impl AsRef<str>>) -> Result<Player, Code> {
    let hero = read(words)?;
    let power = read(words)?;
    if hero >= 3 || power >= 9 {
        return Err(Code::Protocol);
    }
    Ok(Player { hero, power })
}

fn read_state(words: &mut impl Iterator<Item = impl AsRef<str>>) -> Result<Snapshot, Code> {
    let seq = read(words)?;
    let x = read(words)?;
    let y = read(words)?;
    let face = read(words)?;
    let pose = read(words)?;
    let form = read::<u8>(words)?;
    let progress = read(words)?;
    if !(0..=16_000).contains(&x)
        || !(-150..=620).contains(&y)
        || !matches!(face, -1 | 1)
        || pose >= 26
        || form > 1
        || progress > 1000
    {
        return Err(Code::Protocol);
    }
    Ok(Snapshot {
        seq,
        x,
        y,
        face,
        pose,
        form: form != 0,
        progress,
    })
}

fn write_player(f: &mut fmt::Formatter<'_>, p: Player) -> fmt::Result {
    write!(f, "{} {}", p.hero, p.power)
}
fn write_state(f: &mut fmt::Formatter<'_>, s: Snapshot) -> fmt::Result {
    write!(
        f,
        "STATE {} {} {} {} {} {} {}",
        s.seq,
        s.x,
        s.y,
        s.face,
        s.pose,
        u8::from(s.form),
        s.progress
    )
}
fn read_ticks(words: &mut impl Iterator<Item = impl AsRef<str>>) -> Result<u32, Code> {
    let ticks = read(words)?;
    if ticks == 0 {
        return Err(Code::Protocol);
    }
    Ok(ticks)
}

impl FromStr for Client {
    type Err = Code;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut words = text.split_ascii_whitespace();
        let msg = match words.next() {
            Some("HOST") => {
                let version = read::<u8>(&mut words)?;
                let course = read::<u8>(&mut words)?;
                if version != VERSION || course >= 100 {
                    return Err(Code::Protocol);
                }
                Self::Host {
                    course,
                    player: read_player(&mut words)?,
                }
            }
            Some("JOIN") => {
                let version = read::<u8>(&mut words)?;
                let code = words.next().ok_or(Code::Protocol)?;
                if version != VERSION || !valid_code(code) {
                    return Err(Code::Protocol);
                }
                Self::Join {
                    code: code.into(),
                    player: read_player(&mut words)?,
                }
            }
            Some("STATE") => Self::State(read_state(&mut words)?),
            Some("FINISH") => Self::Finish(read_ticks(&mut words)?),
            Some("OUT") => Self::Out(read_ticks(&mut words)?),
            _ => return Err(Code::Protocol),
        };
        if words.next().is_some() {
            Err(Code::Protocol)
        } else {
            Ok(msg)
        }
    }
}

impl fmt::Display for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Host { course, player } => {
                write!(f, "HOST {VERSION} {course} ")?;
                write_player(f, player)
            }
            Self::Join { ref code, player } => {
                write!(f, "JOIN {VERSION} {code} ")?;
                write_player(f, player)
            }
            Self::State(s) => write_state(f, s),
            Self::Finish(ticks) => write!(f, "FINISH {ticks}"),
            Self::Out(ticks) => write!(f, "OUT {ticks}"),
        }
    }
}

impl FromStr for Server {
    type Err = Code;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut words = text.split_ascii_whitespace();
        let message = match words.next() {
            Some("ROOM") => {
                let code = words.next().ok_or(Code::Protocol)?;
                let seat = read::<u8>(&mut words)?;
                if !valid_code(code) || seat > 1 {
                    return Err(Code::Protocol);
                }
                Self::Room {
                    code: code.into(),
                    seat,
                }
            }
            Some("START") => {
                let course = read::<u8>(&mut words)?;
                if course >= 100 {
                    return Err(Code::Protocol);
                }
                Self::Start {
                    course,
                    players: [read_player(&mut words)?, read_player(&mut words)?],
                }
            }
            Some("STATE") => Self::State(read_state(&mut words)?),
            Some("RESULT") => {
                let winner = read::<u8>(&mut words)?;
                if winner > 1 {
                    return Err(Code::Protocol);
                }
                Self::Result {
                    winner,
                    ticks: read_ticks(&mut words)?,
                }
            }
            Some("LEFT") => Self::Left,
            Some("ERROR") => Self::Error(match words.next() {
                Some("PROTOCOL") => Code::Protocol,
                Some("NO_ROOM") => Code::NoRoom,
                Some("FULL") => Code::Full,
                Some("CAPACITY") => Code::Capacity,
                _ => return Err(Code::Protocol),
            }),
            _ => return Err(Code::Protocol),
        };
        if words.next().is_some() {
            Err(Code::Protocol)
        } else {
            Ok(message)
        }
    }
}

impl fmt::Display for Server {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Room { ref code, seat } => write!(f, "ROOM {code} {seat}"),
            Self::Start { course, players } => {
                write!(f, "START {course} ")?;
                write_player(f, players[0])?;
                write!(f, " ")?;
                write_player(f, players[1])
            }
            Self::State(s) => write_state(f, s),
            Self::Result { winner, ticks } => write!(f, "RESULT {winner} {ticks}"),
            Self::Left => write!(f, "LEFT"),
            Self::Error(code) => write!(
                f,
                "ERROR {}",
                match code {
                    Code::Protocol => "PROTOCOL",
                    Code::NoRoom => "NO_ROOM",
                    Code::Full => "FULL",
                    Code::Capacity => "CAPACITY",
                }
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol_limits_and_round_trip() {
        let player = Player { hero: 2, power: 8 };
        for m in [
            Client::Host { course: 99, player },
            Client::Join {
                code: "27KFZ3".into(),
                player,
            },
            Client::Finish(850),
        ] {
            assert_eq!(m.to_string().parse(), Ok(m));
        }
        let s = Snapshot {
            seq: 2,
            x: 190,
            y: 240,
            face: -1,
            pose: 25,
            form: true,
            progress: 15,
        };
        for m in [
            Server::Room {
                code: "27KFZ3".into(),
                seat: 1,
            },
            Server::Start {
                course: 33,
                players: [player; 2],
            },
            Server::State(s),
            Server::Result {
                winner: 0,
                ticks: 12,
            },
            Server::Left,
            Server::Error(Code::Full),
        ] {
            assert_eq!(m.to_string().parse(), Ok(m));
        }
        assert!("HOST 2 100 0 0".parse::<Client>().is_err());
        assert!("JOIN 1 27KFZ3 0 0".parse::<Client>().is_err());
        assert!("STATE 0 1 2 1 26 0 3".parse::<Client>().is_err());
        assert!("RESULT 2 0".parse::<Server>().is_err());
    }
}
