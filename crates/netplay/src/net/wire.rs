//! Protocol 3. Limit each message before allocation. Snapshot is an in-process
//! serializer; its generic collection limits are too large for untrusted counts.
use super::*;
use std::collections::BTreeSet;
use std::io::{self, ErrorKind};

pub(super) const WINDOW: u64 = 64;
const MAX_WELCOME: usize = 384 << 20;
const MAX_STATE: usize = 256 << 20;
const MAX_FILES: usize = 4096;

#[derive(Clone, Copy)]
pub(super) enum Phase {
    Hello,
    Welcome,
    FromHost,
    FromPlayer,
}

pub(super) fn receive(r: &mut impl Read, phase: Phase) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0; 5];
    r.read_exact(&mut head)?;
    let [kind, a, b, c, d] = head;
    let n = u32::from_le_bytes([a, b, c, d]) as usize;
    let valid = match (phase, kind) {
        (Phase::Hello, HELLO) => (14..=22).contains(&n),
        (Phase::Welcome, WELCOME) => (1..=MAX_WELCOME).contains(&n),
        (Phase::Welcome, 0) => n <= 512,
        (Phase::FromHost, JOINED) => n == 25,
        (Phase::FromHost, LEAVE) => n == 16,
        (Phase::FromHost, SET_DELAY | PING) | (Phase::FromPlayer, PONG) => n == 8,
        (Phase::FromHost | Phase::FromPlayer, INPUT) => n == 24,
        (Phase::FromHost | Phase::FromPlayer, HASH) => n == 16,
        (Phase::FromHost | Phase::FromPlayer, SYNC) => n == 8,
        _ => false,
    };
    if !valid {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "invalid netplay frame",
        ));
    }
    // A peer announcing a large welcome and closing should cost only the bytes sent.
    let mut body = Vec::with_capacity(n.min(8192));
    r.take(n as u64).read_to_end(&mut body)?;
    if body.len() != n {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    Ok((kind, body))
}

pub(super) fn hello(body: &[u8], expected: &[u8]) -> Option<bool> {
    match body.split_last()? {
        (&flag, shared) if flag <= 1 && shared == expected => Some(flag != 0),
        _ => None,
    }
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let (v, tail) = self
            .0
            .split_at_checked(n)
            .ok_or("truncated netplay message")?;
        self.0 = tail;
        Ok(v)
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], String> {
        self.take(N)?
            .try_into()
            .map_err(|_| "bad netplay field".into())
    }
    fn number(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.bytes()?))
    }
    fn count(&mut self, max: usize) -> Result<usize, String> {
        let n = self.number()?;
        if n > max as u64 {
            return Err("netplay count exceeds limit".into());
        }
        Ok(n as usize)
    }
    fn blob(&mut self, max: usize) -> Result<&'a [u8], String> {
        let n = self.count(max)?;
        self.take(n)
    }
    fn flag(&mut self) -> Result<bool, String> {
        match self.bytes()? {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err("invalid netplay flag".into()),
        }
    }
    fn input(&mut self) -> Result<(u64, usize, Input), String> {
        let field = self.number()?;
        let slot = self.count(REMOTES - 1)?;
        let i = Input {
            connected: self.flag()?,
            buttons: u16::from_le_bytes(self.bytes()?),
            shake: self.flag()?,
            tilt: f32::from_le_bytes(self.bytes()?),
        };
        if !(-1.0..=1.0).contains(&i.tilt) {
            return Err("invalid remote tilt".into());
        }
        Ok((field, slot, i))
    }
    fn finish(self) -> Result<(), String> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err("trailing netplay data".into())
        }
    }
}

pub(super) fn input(body: &[u8], sender: usize) -> Result<(u64, usize, Input), String> {
    let mut r = Reader(body);
    let (field, slot, value) = r.input()?;
    r.finish()?;
    if sender != 0 && slot != sender {
        return Err("input for another player's remote".into());
    }
    Ok((field, slot, value))
}

pub(super) fn paths(files: &[(String, Vec<u8>)]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (path, _) in files {
        if path.len() > 4096
            || path.split('/').any(|part| {
                let stem = part
                    .split('.')
                    .next()
                    .unwrap_or_default()
                    .trim_end()
                    .to_ascii_uppercase();
                part.is_empty()
                    || part.len() > 255
                    || part.ends_with(['.', ' '])
                    || part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                    || part.chars().any(char::is_control)
                    || matches!(
                        stem.as_str(),
                        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
                    )
                    || (stem.starts_with("COM") || stem.starts_with("LPT"))
                        && stem.len() == 4
                        && stem.as_bytes()[3].is_ascii_digit()
            })
            || !seen.insert(path.to_lowercase())
        {
            return Err("invalid or duplicate NAND path".into());
        }
    }
    for path in &seen {
        if path
            .match_indices('/')
            .any(|(i, _)| seen.contains(&path[..i]))
        {
            return Err("NAND file used as a directory".into());
        }
    }
    Ok(())
}

pub(super) fn welcome(body: &[u8]) -> Result<Welcome, String> {
    let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(body, MAX_WELCOME)
        .map_err(|_| "invalid compressed welcome")?;
    parse(&raw)
}

pub(super) fn parse(raw: &[u8]) -> Result<Welcome, String> {
    let mut r = Reader(raw);
    let mut w = Welcome {
        slot: r.count(REMOTES - 1)?,
        field: r.number()?,
        ..Welcome::default()
    };
    let end = w.field.checked_add(WINDOW).ok_or("invalid welcome field")?;
    for entry in w.active_from.iter_mut().chain(&mut w.active_until) {
        if r.flag()? {
            let f = r.number()?;
            if f > end {
                return Err("invalid activation field".into());
            }
            *entry = Some(f);
        }
    }
    if w.slot == 0
        || w.active_from[0] != Some(0)
        || w.active_until[0].is_some()
        || !w.active_from[w.slot].is_some_and(|n| n > w.field && n - w.field <= MAX_DELAY)
        || w.active_until[w.slot].is_some()
    {
        return Err("invalid welcome seat assignment".into());
    }
    for (from, until) in w.active_from.iter().zip(w.active_until) {
        if until.is_some_and(|n| n < w.field || from.is_none()) {
            return Err("invalid leave field".into());
        }
    }
    let mut seen = BTreeSet::new();
    for _ in 0..r.count(REMOTES * (WINDOW as usize + 1))? {
        let (f, s, i) = r.input()?;
        if !(w.field..=end).contains(&f)
            || s == w.slot
            || !w.active_from[s].is_some_and(|start| start <= f)
            || w.active_until[s].is_some_and(|until| f >= until)
            || !seen.insert((f, s))
        {
            return Err("invalid welcome input".into());
        }
        w.inputs.push((f, s, i));
    }
    for _ in 0..r.count(MAX_FILES)? {
        let name = std::str::from_utf8(r.blob(4096)?).map_err(|_| "invalid NAND filename")?;
        w.nand.push((name.to_owned(), r.blob(MAX_STATE)?.to_vec()));
    }
    paths(&w.nand)?;
    let state = r.blob(MAX_STATE)?;
    if !state.starts_with(b"NSMBWst") || !state.ends_with(b"END ") {
        return Err("invalid machine state envelope".into());
    }
    w.exit_course = r.flag()?;
    w.delay = r.number()?;
    if !(1..=MAX_DELAY).contains(&w.delay) {
        return Err("invalid welcome delay".into());
    }
    let mut previous = w.field;
    for _ in 0..r.count(REMOTES - 1)? {
        let at = r.number()?;
        if !(previous..=end).contains(&at) {
            return Err("invalid pending join".into());
        }
        w.saves.push((at, r.flag()?));
        previous = at;
    }
    r.finish()?;
    w.state = state.to_vec();
    Ok(w)
}
