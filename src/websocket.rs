use base64::{Engine, engine::general_purpose::STANDARD};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned, pki_types::ServerName};
use sha1::{Digest, Sha1};
use std::{
    io::{self, ErrorKind, Read, Write},
    net::{IpAddr, TcpStream, ToSocketAddrs},
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

const PATH: &str = "/race";
const SUBPROTOCOL: &str = "kairox-race-v2";
const PLAY_PATH: &str = "/play";
const PLAY_PROTOCOL: &str = "kairox-play-v3";
const GUID: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const HANDSHAKE: Duration = Duration::from_secs(4);
const HEADER_LIMIT: usize = 4096;
const MESSAGE_LIMIT: usize = 4096;
const READ_INTERVAL: Duration = Duration::from_millis(7);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Client,
    Server,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Text(String),
    Closed,
    Pong,
    Idle,
}

pub struct Socket {
    stream: Connection,
    codec: Codec,
    closing: bool,
}

struct Codec {
    role: Role,
    bytes: Vec<u8>,
    continued: Option<(u8, Vec<u8>)>,
}

#[derive(Debug, PartialEq, Eq)]
enum Frame {
    Text(String),
    Binary,
    Ping(Vec<u8>),
    Pong,
    Close(Vec<u8>),
    More,
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message)
}

pub fn random(bytes: &mut [u8]) -> io::Result<()> {
    getrandom::fill(bytes).map_err(|e| io::Error::other(e.to_string()))
}

fn accept_key(key: &str) -> String {
    let mut sha = Sha1::new();
    sha.update(key.as_bytes());
    sha.update(GUID);
    STANDARD.encode(sha.finalize())
}

struct Headers {
    first: String,
    fields: Vec<(String, String)>,
}

impl Headers {
    fn read(mut stream: impl Read) -> io::Result<Self> {
        let deadline = Instant::now() + HANDSHAKE;
        let mut contents = Vec::with_capacity(768);
        let mut byte = [0; 1];
        while contents.len() < HEADER_LIMIT {
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    ErrorKind::TimedOut,
                    "WebSocket handshake timeout",
                ));
            }
            stream.read_exact(&mut byte)?;
            contents.push(byte[0]);
            if contents.ends_with(b"\r\n\r\n") {
                let data =
                    std::str::from_utf8(&contents).map_err(|_| invalid("Invalid HTTP encoding"))?;
                if !data.is_ascii() {
                    return Err(invalid("Invalid HTTP characters"));
                }
                let mut lines = data[..data.len() - 4].split("\r\n");
                let first = lines.next().unwrap_or_default().to_owned();
                let mut fields = Vec::new();
                for line in lines {
                    let (name, value) = line
                        .split_once(':')
                        .ok_or_else(|| invalid("Invalid HTTP header"))?;
                    if name.is_empty()
                        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    {
                        return Err(invalid("Invalid HTTP header name"));
                    }
                    fields.push((name.to_ascii_lowercase(), value.trim().to_owned()));
                }
                return Ok(Self { first, fields });
            }
        }
        Err(invalid("WebSocket header is too large"))
    }

    fn single(&self, name: &str) -> Option<&str> {
        let mut fields = self.fields.iter().filter(|(key, _)| key == name);
        let (_, value) = fields.next()?;
        if fields.next().is_some() {
            None
        } else {
            Some(value)
        }
    }

    fn exists(&self, name: &str) -> bool {
        self.fields.iter().any(|(key, _)| key == name)
    }

    fn has_token(&self, name: &str, token: &str) -> bool {
        self.fields
            .iter()
            .filter(|(key, _)| key == name)
            .flat_map(|(_, value)| value.split(','))
            .any(|part| part.trim().eq_ignore_ascii_case(token))
    }
}

fn configure(stream: &TcpStream, timeout: Duration) -> io::Result<()> {
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    stream.set_nodelay(true)
}

struct Address {
    host: String,
    authority: String,
    path: &'static str,
    secure: bool,
}

impl Address {
    fn parse(input: &str) -> io::Result<Self> {
        let (secure, value) = if let Some(value) = input.strip_prefix("wss://") {
            (true, value)
        } else {
            (false, input.strip_prefix("ws://").unwrap_or(input))
        };
        let (authority, path) = match value.split_once('/') {
            Some((host, "race")) => (host, PATH),
            Some((host, "play")) => (host, PLAY_PATH),
            Some(_) => return Err(invalid("Invalid Kairox WebSocket path")),
            None => (value, if secure { PLAY_PATH } else { PATH }),
        };
        if authority.is_empty()
            || authority.len() > 128
            || !authority
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
        {
            return Err(invalid("Invalid WebSocket address"));
        }
        let (host, bracketed, port) = if let Some(ip) = authority.strip_prefix('[') {
            let (host, suffix) = ip
                .split_once(']')
                .ok_or_else(|| invalid("Invalid IPv6 address"))?;
            host.parse::<std::net::Ipv6Addr>()
                .map_err(|_| invalid("Invalid IPv6 address"))?;
            let port = if suffix.is_empty() {
                None
            } else {
                Some(
                    suffix
                        .strip_prefix(':')
                        .ok_or_else(|| invalid("Invalid port"))?,
                )
            };
            (host, true, port)
        } else {
            let (host, port) = authority
                .split_once(':')
                .map_or((authority, None), |(host, port)| (host, Some(port)));
            if host.is_empty() || host.contains(['[', ']']) {
                return Err(invalid("Invalid hostname"));
            }
            (host, false, port)
        };
        if path == PLAY_PATH
            && !secure
            && !host.eq_ignore_ascii_case("localhost")
            && !host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
        {
            return Err(invalid("Public Kairox rooms require wss://"));
        }
        let port = match port {
            Some(value) => value
                .parse::<u16>()
                .ok()
                .filter(|&port| port > 0)
                .ok_or_else(|| invalid("Invalid port"))?,
            None if secure => 443,
            None => 8765,
        };
        let authority = if bracketed {
            format!("[{host}]:{port}")
        } else {
            format!("{host}:{port}")
        };
        Ok(Self {
            host: host.into(),
            authority,
            path,
            secure,
        })
    }

    fn connect(&self) -> io::Result<Connection> {
        let mut last_error = io::Error::new(ErrorKind::AddrNotAvailable, "No server address");
        for address in self.authority.to_socket_addrs()?.take(3) {
            match TcpStream::connect_timeout(&address, Duration::from_secs(2)) {
                Ok(stream) => {
                    configure(&stream, HANDSHAKE)?;
                    return if self.secure {
                        Connection::tls(stream, &self.host)
                    } else {
                        Ok(Connection::Plain(stream))
                    };
                }
                Err(error) => last_error = error,
            }
        }
        Err(last_error)
    }
}

pub fn endpoint(input: &str) -> io::Result<String> {
    let address = Address::parse(input)?;
    Ok(if address.secure {
        format!("wss://{}{}", address.authority, address.path)
    } else if address.path == PLAY_PATH {
        format!("ws://{}{}", address.authority, address.path)
    } else {
        address.authority
    })
}

enum Connection {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}

impl Connection {
    fn tls(stream: TcpStream, host: &str) -> io::Result<Self> {
        static TLS: OnceLock<Arc<ClientConfig>> = OnceLock::new();
        let config = TLS.get_or_init(|| {
            let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            Arc::new(
                ClientConfig::builder()
                    .with_root_certificates(roots)
                    .with_no_client_auth(),
            )
        });
        let name =
            ServerName::try_from(host.to_owned()).map_err(|_| invalid("Invalid TLS host"))?;
        let connection =
            ClientConnection::new(Arc::clone(config), name).map_err(io::Error::other)?;
        Ok(Self::Tls(Box::new(StreamOwned::new(connection, stream))))
    }

    fn tcp(&self) -> &TcpStream {
        match self {
            Self::Plain(stream) => stream,
            Self::Tls(stream) => &stream.sock,
        }
    }
}

impl Read for Connection {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(stream) => stream.read(buf),
            Self::Tls(stream) => stream.read(buf),
        }
    }
}

impl Write for Connection {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(stream) => stream.write(buf),
            Self::Tls(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(stream) => stream.flush(),
            Self::Tls(stream) => stream.flush(),
        }
    }
}

fn discovery_body(headers: &Headers, mut stream: impl Read) -> io::Result<Vec<u8>> {
    const LIMIT: usize = 512;
    if !headers.has_token("transfer-encoding", "chunked") {
        let length = headers
            .single("content-length")
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|&length| length <= LIMIT)
            .ok_or_else(|| invalid("Invalid discovery response length"))?;
        let mut body = vec![0; length];
        stream.read_exact(&mut body)?;
        return Ok(body);
    }

    let mut body = Vec::new();
    loop {
        let mut size = Vec::new();
        let mut byte = [0; 1];
        while !size.ends_with(b"\r\n") {
            if size.len() >= 32 {
                return Err(invalid("Invalid discovery response chunk"));
            }
            stream.read_exact(&mut byte)?;
            size.push(byte[0]);
        }
        let text = std::str::from_utf8(&size[..size.len() - 2])
            .map_err(|_| invalid("Invalid discovery response chunk"))?;
        let length = usize::from_str_radix(text, 16)
            .ok()
            .filter(|&size| size <= LIMIT - body.len())
            .ok_or_else(|| invalid("Invalid discovery response length"))?;
        if length == 0 {
            return Ok(body);
        }
        let start = body.len();
        body.resize(start + length, 0);
        stream.read_exact(&mut body[start..])?;
        let mut newline = [0; 2];
        stream.read_exact(&mut newline)?;
        if newline != *b"\r\n" {
            return Err(invalid("Invalid discovery response chunk"));
        }
    }
}

pub fn discover_public_server(host: &str) -> io::Result<String> {
    let address = Address::parse(&format!("wss://{host}"))?;
    let mut stream = address.connect()?;
    write!(
        stream,
        "GET /api/multiplayer?config=1 HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAccept: application/json\r\n\r\n"
    )?;
    stream.flush()?;
    let headers = Headers::read(&mut stream)?;
    if headers.first.split_ascii_whitespace().nth(1) != Some("200") {
        return Err(io::Error::other(
            "Publiczny serwer nie został skonfigurowany na Vercel.",
        ));
    }
    let body = discovery_body(&headers, stream)?;
    #[derive(serde::Deserialize)]
    struct Config {
        websocket: String,
    }
    let config: Config = serde_json::from_slice(&body).map_err(io::Error::other)?;
    let server = Address::parse(&config.websocket)?;
    if !server.secure || server.path != PLAY_PATH {
        return Err(invalid("Invalid public multiplayer endpoint"));
    }
    endpoint(&config.websocket)
}

impl Socket {
    pub fn connect(input: &str) -> io::Result<Self> {
        let address = Address::parse(input)?;
        let host = &address.authority;
        let path = address.path;
        let protocol = if path == PLAY_PATH {
            PLAY_PROTOCOL
        } else {
            SUBPROTOCOL
        };
        let mut stream = address.connect()?;
        let mut nonce = [0; 16];
        random(&mut nonce)?;
        let key = STANDARD.encode(nonce);
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Protocol: {protocol}\r\n\r\n"
        )?;
        stream.flush()?;
        let headers = Headers::read(&mut stream)?;
        let mut status = headers.first.split_whitespace();
        if status.next() != Some("HTTP/1.1")
            || status.next() != Some("101")
            || !headers.has_token("connection", "upgrade")
            || !headers.has_token("upgrade", "websocket")
            || headers.single("sec-websocket-accept") != Some(accept_key(&key).as_str())
            || headers.single("sec-websocket-protocol") != Some(protocol)
            || headers.exists("sec-websocket-extensions")
        {
            return Err(invalid("Server rejected the Kairox WebSocket handshake"));
        }
        Self::finish(stream, Role::Client)
    }

    pub fn accept(mut stream: TcpStream) -> io::Result<Self> {
        configure(&stream, HANDSHAKE)?;
        let h = Headers::read(&mut stream)?;
        let mut request = h.first.split_whitespace();
        let key = h
            .single("sec-websocket-key")
            .filter(|k| STANDARD.decode(k).is_ok_and(|data| data.len() == 16));
        let supports = h.has_token("sec-websocket-protocol", SUBPROTOCOL);
        if request.next() != Some("GET")
            || request.next() != Some(PATH)
            || request.next() != Some("HTTP/1.1")
            || request.next().is_some()
            || h.single("host").is_none_or(str::is_empty)
            || !h.has_token("connection", "upgrade")
            || !h.has_token("upgrade", "websocket")
            || h.single("sec-websocket-version") != Some("13")
            || key.is_none()
            || (h.exists("sec-websocket-protocol") && !supports)
        {
            stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\nSec-WebSocket-Version: 13\r\n\r\n")?;
            return Err(invalid("Invalid WebSocket request"));
        }
        let key = accept_key(key.unwrap());
        let protocol = if supports {
            format!("Sec-WebSocket-Protocol: {SUBPROTOCOL}\r\n")
        } else {
            String::new()
        };
        write!(
            stream,
            "HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: {key}\r\n{protocol}\r\n"
        )?;
        Self::finish(Connection::Plain(stream), Role::Server)
    }

    fn finish(stream: Connection, role: Role) -> io::Result<Self> {
        stream.tcp().set_read_timeout(Some(READ_INTERVAL))?;
        stream
            .tcp()
            .set_write_timeout(Some(Duration::from_secs(1)))?;
        Ok(Self {
            stream,
            codec: Codec::new(role),
            closing: false,
        })
    }

    pub fn text(&mut self, text: &str) -> io::Result<()> {
        self.write(1, text.as_bytes())
    }

    pub fn ping(&mut self) -> io::Result<()> {
        self.write(9, b"kairox")
    }

    pub fn close(&mut self) {
        if !self.closing {
            let _ = self.write(8, &1000u16.to_be_bytes());
            self.closing = true;
        }
    }

    fn write(&mut self, opcode: u8, data: &[u8]) -> io::Result<()> {
        if data.len() > MESSAGE_LIMIT || (opcode >= 8 && data.len() > 125) {
            return Err(invalid("WebSocket message is too large"));
        }
        let mask = if self.codec.role == Role::Client {
            let mut key = [0; 4];
            random(&mut key)?;
            Some(key)
        } else {
            None
        };
        self.stream.write_all(&encode(opcode, data, mask))?;
        self.stream.flush()
    }

    pub fn poll(&mut self) -> io::Result<Event> {
        // Process at most a bounded burst of control frames per poll.
        let mut read = false;
        for _ in 0..12 {
            let parsed = self.codec.parse();
            if parsed.is_err() && !self.closing {
                let _ = self.write(8, &1002u16.to_be_bytes());
                self.closing = true;
            }
            if let Some(frame) = parsed? {
                match frame {
                    Frame::Ping(data) => self.write(10, &data)?,
                    Frame::Pong => return Ok(Event::Pong),
                    Frame::More => {}
                    Frame::Text(text) => return Ok(Event::Text(text)),
                    Frame::Binary => {
                        self.write(8, &1003u16.to_be_bytes())?;
                        return Err(invalid("Kairox expects text WebSocket messages"));
                    }
                    Frame::Close(data) => {
                        if !self.closing {
                            self.write(8, &data)?;
                        }
                        self.closing = true;
                        return Ok(Event::Closed);
                    }
                }
            } else if !read {
                let mut buffer = [0; 1024];
                read = true;
                match self.stream.read(&mut buffer) {
                    Ok(0) => return Ok(Event::Closed),
                    Ok(n) => self.codec.bytes.extend_from_slice(&buffer[..n]),
                    Err(e)
                        if matches!(
                            e.kind(),
                            ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
                        ) =>
                    {
                        return Ok(Event::Idle);
                    }
                    Err(e) => return Err(e),
                }
            } else {
                break;
            }
        }
        Ok(Event::Idle)
    }
}

impl Codec {
    fn new(role: Role) -> Self {
        Self {
            role,
            bytes: Vec::with_capacity(1024),
            continued: None,
        }
    }

    fn parse(&mut self) -> io::Result<Option<Frame>> {
        if self.bytes.len() < 2 {
            return Ok(None);
        }
        let [a, b] = [self.bytes[0], self.bytes[1]];
        let opcode = a & 15;
        let final_frame = a & 128 != 0;
        if a & 112 != 0
            || !matches!(opcode, 0 | 1 | 2 | 8 | 9 | 10)
            || (opcode >= 8 && !final_frame)
        {
            return Err(invalid("Invalid WebSocket opcode or flags"));
        }
        let masked = b & 128 != 0;
        if masked != (self.role == Role::Server) {
            return Err(invalid("Invalid WebSocket frame masking"));
        }
        let mut offset = 2;
        let short = b & 127;
        let len = match short {
            0..=125 => u64::from(short),
            126 => {
                if self.bytes.len() < 4 {
                    return Ok(None);
                }
                offset = 4;
                let value = u64::from(u16::from_be_bytes(self.bytes[2..4].try_into().unwrap()));
                if value < 126 {
                    return Err(invalid("WebSocket length is not canonical"));
                }
                value
            }
            _ => {
                if self.bytes.len() < 10 {
                    return Ok(None);
                }
                offset = 10;
                let value = u64::from_be_bytes(self.bytes[2..10].try_into().unwrap());
                if value <= u64::from(u16::MAX) {
                    return Err(invalid("WebSocket length is not canonical"));
                }
                value
            }
        };
        if len > MESSAGE_LIMIT as u64 || (opcode >= 8 && len > 125) {
            return Err(invalid("WebSocket frame is too large"));
        }
        let start = offset + if masked { 4 } else { 0 };
        let end = start + len as usize;
        if self.bytes.len() < end {
            return Ok(None);
        }
        let mut payload = self.bytes[start..end].to_vec();
        if masked {
            for (i, b) in payload.iter_mut().enumerate() {
                *b ^= self.bytes[offset + i % 4];
            }
        }
        self.bytes.drain(..end);
        let frame = match opcode {
            8 => {
                if payload.len() == 1 {
                    return Err(invalid("Invalid WebSocket close payload"));
                }
                if payload.len() >= 2 {
                    let code = u16::from_be_bytes([payload[0], payload[1]]);
                    let standard = (1000..=1014).contains(&code) && !(1004..=1006).contains(&code);
                    if (!standard && !(3000..=4999).contains(&code))
                        || std::str::from_utf8(&payload[2..]).is_err()
                    {
                        return Err(invalid("Invalid WebSocket close payload"));
                    }
                }
                Frame::Close(payload)
            }
            9 => Frame::Ping(payload),
            10 => Frame::Pong,
            0 => {
                let (kind, accumulated) = self
                    .continued
                    .as_mut()
                    .ok_or_else(|| invalid("Unexpected WebSocket continuation"))?;
                if accumulated.len() + payload.len() > MESSAGE_LIMIT {
                    return Err(invalid("WebSocket message is too large"));
                }
                accumulated.extend(payload);
                if final_frame {
                    let opcode = *kind;
                    let (_, data) = self.continued.take().unwrap();
                    message(opcode, data)?
                } else {
                    Frame::More
                }
            }
            _ => {
                if self.continued.is_some() {
                    return Err(invalid("Overlapping WebSocket messages"));
                }
                if final_frame {
                    message(opcode, payload)?
                } else {
                    self.continued = Some((opcode, payload));
                    Frame::More
                }
            }
        };
        Ok(Some(frame))
    }
}

fn message(opcode: u8, data: Vec<u8>) -> io::Result<Frame> {
    if opcode == 1 {
        Ok(Frame::Text(
            String::from_utf8(data).map_err(|_| invalid("Invalid WebSocket UTF-8"))?,
        ))
    } else {
        Ok(Frame::Binary)
    }
}

fn encode(opcode: u8, data: &[u8], key: Option<[u8; 4]>) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(data.len() + 8);
    bytes.push(128 | opcode);
    let mask = if key.is_some() { 128 } else { 0 };
    if data.len() <= 125 {
        bytes.push(mask | data.len() as u8);
    } else {
        bytes.push(mask | 126);
        bytes.extend((data.len() as u16).to_be_bytes());
    }
    if let Some(key) = key {
        bytes.extend(key);
        bytes.extend(data.iter().enumerate().map(|(i, &v)| v ^ key[i % 4]));
    } else {
        bytes.extend(data);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_handshake() {
        assert_eq!(
            accept_key("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
        let raw=b"GET /race HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive, Upgrade\r\nUpgrade: WebSocket\r\n\r\n";
        let head = Headers::read(&raw[..]).unwrap();
        assert!(head.has_token("connection", "upgrade"));
        assert!(head.has_token("upgrade", "websocket"));
    }

    #[test]
    fn masked_and_fragmented() {
        let mut parser = Codec::new(Role::Server);
        let mask = Some([9, 8, 7, 6]);
        let mut fragment = encode(1, b"Ready ", mask);
        fragment[0] &= 127;
        parser.bytes.extend(&fragment[..3]);
        assert_eq!(parser.parse().unwrap(), None);
        parser.bytes.extend(&fragment[3..]);
        parser.bytes.extend(encode(9, b"ping", mask));
        parser.bytes.extend(encode(0, b"Kairox", mask));
        assert_eq!(parser.parse().unwrap(), Some(Frame::More));
        assert_eq!(parser.parse().unwrap(), Some(Frame::Ping(b"ping".to_vec())));
        assert_eq!(
            parser.parse().unwrap(),
            Some(Frame::Text("Ready Kairox".to_owned()))
        );
    }

    #[test]
    fn discovery_accepts_bounded_http_bodies() {
        let fixed = Headers::read(&b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\n"[..]).unwrap();
        assert_eq!(discovery_body(&fixed, &b"12345"[..]).unwrap(), b"123");
        let chunked =
            Headers::read(&b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"[..]).unwrap();
        assert_eq!(
            discovery_body(&chunked, &b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n"[..]).unwrap(),
            b"abcde"
        );
        assert!(discovery_body(&chunked, &b"201\r\n"[..]).is_err());
    }

    #[test]
    fn limits_and_addresses() {
        let mut server = Codec::new(Role::Server);
        server.bytes = encode(1, b"unmasked", None);
        assert!(server.parse().is_err());
        let mut client = Codec::new(Role::Client);
        client.bytes = encode(1, &[b'x'; MESSAGE_LIMIT + 1], None);
        assert!(client.parse().is_err());
        client.bytes = encode(1, &[b'x'; 129], None);
        assert_eq!(client.parse().unwrap(), Some(Frame::Text("x".repeat(129))));
        assert_eq!(endpoint("ws://[::1]:9876/race").unwrap(), "[::1]:9876");
        assert_eq!(endpoint("127.0.0.1").unwrap(), "127.0.0.1:8765");
        assert_eq!(
            endpoint("wss://example.com").unwrap(),
            "wss://example.com:443/play"
        );
        assert_eq!(
            endpoint("wss://example.com/race").unwrap(),
            "wss://example.com:443/race"
        );
        assert!(endpoint("wss://example.com/other").is_err());
        assert!(endpoint("ws://example.com/play").is_err());
        assert!(endpoint("ws://127.0.0.1:8787/play").is_ok());
        assert!(endpoint("localhost:0").is_err());
    }
}
