use std::{fmt::Write, io::{Read, Write as IoWrite}, net::TcpStream, num::ParseFloatError};


const SEPARATOR: char = '|';
const SPACE: char = ' ';


#[derive(Default, Copy, Clone, Debug)]
pub enum Mode {
    #[default] Major,
    Minor,
}

impl From<Mode> for char {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Major => 'J',
            Mode::Minor => 'N',
        }
    }
}

impl TryFrom<&str> for Mode {
    type Error = ();

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "J" | "Major" => Ok(Mode::Major),
            "N" | "Minor" => Ok(Mode::Minor),
            _ => Err(()),
        }
    }
}

impl TryFrom<char> for Mode {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'J' => Ok(Mode::Major),
            'N' => Ok(Mode::Minor),
            _ => Err(()),
        }
    }
}

pub fn is_mode(c: char) -> bool {
    Mode::try_from(c).is_ok()
}


#[derive(Default, Copy, Clone)]
pub enum RspKind {
    #[default] Text,
    VecFloat,
}

impl From<RspKind> for char {
    fn from(kind: RspKind) -> Self {
        match kind {
            RspKind::Text => 'T',
            RspKind::VecFloat => 'F',
        }
    }
}

impl TryFrom<char> for RspKind {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'T' => Ok(RspKind::Text),
            'F' => Ok(RspKind::VecFloat),
            _ => Err(()),
        }
    }
}

pub fn is_kind(c: char) -> bool {
    RspKind::try_from(c).is_ok()
}

#[derive(Default)]
pub struct Message {
    kind: RspKind,
    body_len: usize,
    pub body: String,
    pub mode: Mode,
    pub root: u8,
    pub bpm: u8,
    pub alpha: f32,
    pub seed: u64,
    pub length: usize,
}


fn parse_single_char<T: TryFrom<char>>(s: &str) -> Option<T> {
    let mut chars = s.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    T::try_from(ch).ok()
}

impl Message {
    pub fn kind(&self) -> RspKind {
        self.kind
    }

    pub fn build(&self) -> String {
        format!("{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
                char::from(self.kind),
                SEPARATOR,
                char::from(self.mode),
                SEPARATOR,
                self.root,
                SEPARATOR,
                self.bpm,
                SEPARATOR,
                self.alpha,
                SEPARATOR,
                self.seed,
                SEPARATOR,
                self.length,
                SEPARATOR,
                self.body_len,
                SEPARATOR,
                self.body)
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let mut parts = raw.splitn(9, SEPARATOR);
        let kind = parse_single_char(parts.next()?)?;
        let mode = parse_single_char(parts.next()?)?;
        let root = parts.next()?.parse::<u8>().ok()?;
        let bpm = parts.next()?.parse::<u8>().ok()?;
        let alpha = parts.next()?.parse::<f32>().ok()?;
        let seed = parts.next()?.parse::<u64>().ok()?;
        let length = parts.next()?.parse::<usize>().ok()?;
        let body_len = parts.next()?.parse::<usize>().ok()?;
        let body = parts.next()?;
        let expected = match kind {
            RspKind::Text => body.len(),
            RspKind::VecFloat => body.split(SPACE).filter(|t| !t.is_empty()).count(),
        };
        (body_len == expected).then(|| Self {
            kind,
            body_len,
            body: body.to_string(),
            mode,
            root,
            bpm,
            alpha,
            seed,
            length
        })
    }

    pub fn with_text(t: impl Into<String>, args: Vec<impl Into<String>>) -> Self {
        let body = t.into();

        let mut iter = args.into_iter().map(Into::into);

        let mode: char = iter
            .next()
            .and_then(|s| s.chars().next())
            .unwrap_or(' ');

        let root: u8 = iter
            .next()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);

        let bpm: u8 = iter
            .next()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);

        let alpha: f32 = iter
            .next()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0.0);

        let seed: u64 = iter
            .next()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);

        let length: usize = iter
            .next()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(10);

        Self {
            kind: RspKind::Text,
            body_len: body.len(),
            body: body,
            mode: Mode::try_from(mode).unwrap_or(Mode::Major),
            root: root,
            bpm: bpm,
            alpha: alpha,
            seed: seed,
            length: length,
        }
    }

    pub fn with_vec(vector: &[f32]) -> Self {
        let mut s = String::with_capacity(vector.len() * 12);
        for (i, x) in vector.iter().enumerate() {
            if i != 0 {
                s.push(SPACE);
            }
            let _ = write!(s, "{}", x);
        }
        Self {
            kind: RspKind::VecFloat,
            body_len: vector.len(),
            body: s,
            mode: Mode::Major,
            root: 0,
            bpm: 0,
            alpha: 0f32,
            seed: 0,
            length: 0
        }
    }

    pub fn as_vec(&self) -> Result<Vec<f32>, ParseFloatError> {
        let mut res = Vec::with_capacity(self.body_len);
        for token in self.body.split(SPACE) {
            if !token.is_empty() {
                res.push(token.parse::<f32>()?);
            }
        }
        Ok(res)
    }
}

fn send_ueof(stream: &mut TcpStream, buffer: &[u8]) -> Result<(), String> {
    stream.write_all(buffer).map_err(|x| x.to_string())
}

pub fn send_msg(stream: &mut TcpStream, m: &Message) -> bool {
    let packet = m.build();
    let Ok(len) = u32::try_from(packet.len()) else {
        return false;
    };
    send_ueof(stream, &len.to_be_bytes()).is_ok()
        && send_ueof(stream, packet.as_bytes()).is_ok()
}

fn recv_ueof(stream: &mut TcpStream, buf: &mut [u8]) -> Result<(), String> {
    stream.read_exact(buf).map_err(|x| x.to_string())
}

pub fn recv_msg(stream: &mut TcpStream, msg: &mut Message) -> bool {
    let mut len_bytes = [0u8; 4];
    if recv_ueof(stream, &mut len_bytes).is_err() {
        return false;
    }
    let len = u32::from_be_bytes(len_bytes) as usize;

    let mut buf = vec![0u8; len];
    if recv_ueof(stream, &mut buf).is_err() {
        return false;
    }

    let Ok(result) = String::from_utf8(buf) else {
        return false;
    };

    if let Some(parsed) = Message::parse(&result) {
        *msg = parsed;
        true
    } else {
        false
    }
}
