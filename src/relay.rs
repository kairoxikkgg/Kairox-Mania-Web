use crate::{
    protocol::{ALPHABET, Client, Code, Player, Server},
    websocket::{self, Event, Socket},
};
use std::{
    collections::HashMap,
    io,
    net::{TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

const MAX_PEERS: usize = 64;
const MAX_ROOMS: usize = MAX_PEERS / 2;
const HOST_HELLO: Duration = Duration::from_secs(8);
const HEARTBEAT: Duration = Duration::from_secs(12);
const INACTIVITY: Duration = Duration::from_secs(36);
const MIN_STATE_INTERVAL: Duration = Duration::from_millis(18);

struct Peer {
    id: u64,
    player: Player,
    out: SyncSender<Server>,
    failed: Arc<AtomicBool>,
    seq: Option<u32>,
    last_state: Option<Instant>,
}

impl Peer {
    fn send(&self, message: Server) {
        if self.out.try_send(message).is_err() {
            self.failed.store(true, Ordering::Relaxed);
        }
    }
}

struct Room {
    course: u8,
    peers: [Option<Peer>; 2],
    finished: bool,
}

#[derive(Default)]
struct Rooms {
    list: HashMap<String, Room>,
}

struct Membership {
    room: String,
    id: u64,
    seat: usize,
}

impl Rooms {
    fn host(&mut self, course: u8, peer: Peer) -> Result<Membership, Code> {
        if self.list.len() >= MAX_ROOMS {
            return Err(Code::Capacity);
        }
        let key = (0..12)
            .find_map(|_| {
                let mut random = [0; 6];
                websocket::random(&mut random).ok()?;
                let code = random
                    .iter()
                    .map(|&b| char::from(ALPHABET[usize::from(b & 31)]))
                    .collect::<String>();
                (!self.list.contains_key(&code)).then_some(code)
            })
            .ok_or(Code::Capacity)?;
        let member = Membership {
            room: key.clone(),
            id: peer.id,
            seat: 0,
        };
        peer.send(Server::Room {
            code: key.clone(),
            seat: 0,
        });
        self.list.insert(
            key,
            Room {
                course,
                peers: [Some(peer), None],
                finished: false,
            },
        );
        Ok(member)
    }

    fn join(&mut self, key: String, peer: Peer) -> Result<Membership, Code> {
        let room = self.list.get_mut(&key).ok_or(Code::NoRoom)?;
        if room.finished || room.peers[1].is_some() {
            return Err(Code::Full);
        }
        let host = room.peers[0].as_ref().ok_or(Code::NoRoom)?;
        let member = Membership {
            room: key.clone(),
            id: peer.id,
            seat: 1,
        };
        peer.send(Server::Room { code: key, seat: 1 });
        let start = Server::Start {
            course: room.course,
            players: [host.player, peer.player],
        };
        host.send(start.clone());
        peer.send(start);
        room.peers[1] = Some(peer);
        Ok(member)
    }

    fn forward(&mut self, member: &Membership, msg: Client, t: Instant) -> Result<(), Code> {
        let Some(room) = self.list.get_mut(&member.room) else {
            return Ok(());
        };
        if room.finished {
            return Ok(());
        }
        let (a, b) = room.peers.split_at_mut(1);
        let (local, remote) = if member.seat == 0 {
            (&mut a[0], &b[0])
        } else {
            (&mut b[0], &a[0])
        };
        let local = local
            .as_mut()
            .filter(|peer| peer.id == member.id)
            .ok_or(Code::Protocol)?;
        let remote = remote.as_ref().ok_or(Code::Protocol)?;
        match msg {
            Client::State(state) => {
                if local.seq.is_some_and(|seq| state.seq <= seq)
                    || local
                        .last_state
                        .is_some_and(|prev| t.duration_since(prev) < MIN_STATE_INTERVAL)
                {
                    return Ok(());
                }
                local.seq = Some(state.seq);
                local.last_state = Some(t);
                remote.send(Server::State(state));
            }
            Client::Finish(ticks) | Client::Out(ticks) => {
                if local.seq.is_none() {
                    return Err(Code::Protocol);
                }
                let winner = if matches!(msg, Client::Finish(_)) {
                    member.seat
                } else {
                    1 - member.seat
                };
                room.finished = true;
                let result = Server::Result {
                    winner: winner as u8,
                    ticks,
                };
                local.send(result.clone());
                remote.send(result);
            }
            _ => return Err(Code::Protocol),
        }
        Ok(())
    }

    fn leave(&mut self, member: &Membership) {
        let present = self.list.get(&member.room).is_some_and(|room| {
            room.peers[member.seat]
                .as_ref()
                .is_some_and(|peer| peer.id == member.id)
        });
        if present && let Some(room) = self.list.remove(&member.room) {
            if !room.finished
                && let Some(other) = &room.peers[1 - member.seat]
            {
                other.send(Server::Left);
            }
        }
    }
}

struct Shared {
    rooms: Mutex<Rooms>,
    count: AtomicUsize,
    next: AtomicU64,
}

struct Session {
    shared: Arc<Shared>,
    member: Option<Membership>,
}
impl Drop for Session {
    fn drop(&mut self) {
        if let Some(member) = &self.member
            && let Ok(mut rooms) = self.shared.rooms.lock()
        {
            rooms.leave(member);
        }
        self.shared.count.fetch_sub(1, Ordering::Relaxed);
    }
}

pub fn serve(listener: TcpListener) -> io::Result<()> {
    let shared = Arc::new(Shared {
        rooms: Mutex::new(Rooms::default()),
        count: AtomicUsize::new(0),
        next: AtomicU64::new(1),
    });
    for client in listener.incoming() {
        let stream = match client {
            Ok(stream) => stream,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if shared.count.load(Ordering::Relaxed) >= MAX_PEERS {
            continue;
        }
        shared.count.fetch_add(1, Ordering::Relaxed);
        let id = shared.next.fetch_add(1, Ordering::Relaxed);
        let session = Session {
            shared: Arc::clone(&shared),
            member: None,
        };
        let result = thread::Builder::new()
            .name("kairox-peer".into())
            .spawn(move || {
                let _ = peer_session(stream, id, session);
            });
        if let Err(e) = result {
            eprintln!("Kairox WebSocket: {e}");
        }
    }
    Ok(())
}

fn transmit(socket: &mut Socket, messages: &Receiver<Server>) -> io::Result<()> {
    for message in messages.try_iter().take(8) {
        socket.text(&message.to_string())?;
    }
    Ok(())
}

fn peer_session(stream: TcpStream, id: u64, mut session: Session) -> io::Result<()> {
    let mut socket = Socket::accept(stream)?;
    let (out, events) = sync_channel(48);
    let failed = Arc::new(AtomicBool::new(false));
    let mut last_seen = Instant::now();
    let mut last_ping = last_seen;
    loop {
        if failed.load(Ordering::Relaxed) {
            break;
        }
        transmit(&mut socket, &events)?;
        let timeout = if session.member.is_none() {
            HOST_HELLO
        } else {
            INACTIVITY
        };
        if last_seen.elapsed() > timeout {
            break;
        }
        if last_ping.elapsed() > HEARTBEAT {
            socket.ping()?;
            last_ping = Instant::now();
        }
        match socket.poll()? {
            Event::Closed => return Ok(()),
            Event::Idle => continue,
            Event::Pong => {
                if session.member.is_some() {
                    last_seen = Instant::now();
                }
                continue;
            }
            Event::Text(text) => {
                let message = match text.parse::<Client>() {
                    Ok(message) => message,
                    Err(code) => {
                        socket.text(&Server::Error(code).to_string())?;
                        break;
                    }
                };
                last_seen = Instant::now();
                let result = {
                    let mut rooms = session
                        .shared
                        .rooms
                        .lock()
                        .map_err(|_| io::Error::other("Room state unavailable"))?;
                    if let Some(member) = &session.member {
                        rooms.forward(member, message, last_seen)
                    } else {
                        let make_peer = |player| Peer {
                            id,
                            player,
                            out: out.clone(),
                            failed: Arc::clone(&failed),
                            seq: None,
                            last_state: None,
                        };
                        let new = match message {
                            Client::Host { course, player } => {
                                rooms.host(course, make_peer(player))
                            }
                            Client::Join { code, player } => rooms.join(code, make_peer(player)),
                            _ => Err(Code::Protocol),
                        };
                        new.map(|member| session.member = Some(member))
                    }
                };
                if let Err(code) = result {
                    socket.text(&Server::Error(code).to_string())?;
                    break;
                }
            }
        }
    }
    socket.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Snapshot;

    fn add_peer(id: u64) -> (Peer, Receiver<Server>) {
        let (out, messages) = sync_channel(32);
        (
            Peer {
                id,
                player: Player {
                    hero: (id % 3) as u8,
                    power: 2,
                },
                out,
                failed: Arc::new(AtomicBool::new(false)),
                seq: None,
                last_state: None,
            },
            messages,
        )
    }

    #[test]
    fn race_relays_state_and_decides_the_first_finish() {
        let mut rooms = Rooms::default();
        let (host_p, host_rx) = add_peer(1);
        let host = rooms.host(64, host_p).unwrap();
        let (guest_p, guest_rx) = add_peer(2);
        let guest = rooms.join(host.room.clone(), guest_p).unwrap();
        assert!(matches!(
            host_rx.try_recv().unwrap(),
            Server::Room { seat: 0, .. }
        ));
        assert!(matches!(
            guest_rx.try_recv().unwrap(),
            Server::Room { seat: 1, .. }
        ));
        let start = host_rx.try_recv().unwrap();
        assert_eq!(guest_rx.try_recv().unwrap(), start);
        assert_eq!(
            start,
            Server::Start {
                course: 64,
                players: [Player { hero: 1, power: 2 }, Player { hero: 2, power: 2 }]
            }
        );
        let (third, _) = add_peer(3);
        assert!(matches!(
            rooms.join(host.room.clone(), third),
            Err(Code::Full)
        ));
        let s = Snapshot {
            seq: 0,
            x: 72,
            y: 260,
            face: -1,
            pose: 1,
            form: false,
            progress: 0,
        };
        let t = Instant::now();
        rooms.forward(&guest, Client::State(s), t).unwrap();
        assert_eq!(host_rx.try_recv().unwrap(), Server::State(s));
        rooms.forward(&guest, Client::Finish(100), t).unwrap();
        rooms.forward(&host, Client::Finish(101), t).unwrap();
        assert_eq!(
            host_rx.try_recv().unwrap(),
            Server::Result {
                winner: 1,
                ticks: 100
            }
        );
        assert_eq!(
            guest_rx.try_recv().unwrap(),
            Server::Result {
                winner: 1,
                ticks: 100
            }
        );
        rooms.leave(&host);
        assert!(rooms.list.is_empty());
        assert!(guest_rx.try_recv().is_err());
    }

    #[test]
    fn leaving_an_active_room_notifies_the_other_player() {
        let mut rooms = Rooms::default();
        let (host_p, _host_rx) = add_peer(4);
        let host = rooms.host(0, host_p).unwrap();
        let (guest_p, guest_rx) = add_peer(6);
        let guest = rooms.join(host.room.clone(), guest_p).unwrap();
        guest_rx.try_recv().unwrap();
        guest_rx.try_recv().unwrap();
        rooms.leave(&host);
        assert_eq!(guest_rx.try_recv().unwrap(), Server::Left);
        rooms.leave(&guest);
    }
}
