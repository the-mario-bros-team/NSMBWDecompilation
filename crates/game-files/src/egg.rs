//! The lighting and fog files of `Env/*.arc`: `light/*.blmap` (`LMAP`),
//! `light/*.blight` (`LGHT`), `fog/*.bfog` (`FOGM`) and `dof/*.bdof` (`PDOF`).
//! Each starts with its magic and its length. All but `PDOF` then hold a
//! header with a record count at 0x10, and records that start with a magic and
//! a length of their own.
//!
//! The layout is read off the files; no code in `src/` reads their fields, so
//! headers and records stay bytes.

use crate::{array, be16, be32, Error};

/// `LGHT`'s second table: entries after the records, counted at 0x12.
const LGHT_TAIL_SIZE: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub magic: [u8; 4],
    /// The record after its magic and length.
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvFile {
    pub magic: [u8; 4],
    /// The bytes from offset 8 to the first record (all of them in `PDOF`).
    pub header: Vec<u8>,
    pub records: Vec<Record>,
    /// `LGHT` only: the entries after the records.
    pub tail: Vec<[u8; LGHT_TAIL_SIZE]>,
    /// Bytes past the file's own length. One file of the disc,
    /// `WaterScene.blight`, is followed by a second one of the same size.
    pub rest: Vec<u8>,
}

pub fn parse(data: &[u8]) -> Result<EnvFile, Error> {
    let bad = |what: &str| Error(format!("environment file: {what}"));
    let length = data.get(4..8).map(|n| be32(n, 0) as usize);
    let Some(length) = length.filter(|&n| n >= 8 && n <= data.len()) else {
        return Err(bad("length does not fit"));
    };
    let (data, rest) = data.split_at(length);
    let rest = rest.to_vec();
    let magic: [u8; 4] = array(data, 0);
    let (header_end, record_magic) = match &magic {
        b"LMAP" => (0x20, b"LTEX"),
        b"LGHT" => (0x28, b"LOBJ"),
        b"FOGM" => (0x14, b"FOGD"),
        b"PDOF" => {
            let header = data[8..].to_vec();
            return Ok(EnvFile { magic, header, records: Vec::new(), tail: Vec::new(), rest });
        }
        _ => return Err(bad("unknown magic")),
    };
    let header = data.get(8..header_end).ok_or_else(|| bad("no header"))?.to_vec();
    let mut at = header_end;
    let mut records = Vec::new();
    for _ in 0..be16(data, 0x10) {
        let head = data.get(at..at + 8).ok_or_else(|| bad("record past the end"))?;
        let size = be32(head, 4) as usize;
        if head[..4] != record_magic[..] || size < 8 {
            return Err(bad("not a record"));
        }
        let body = data.get(at + 8..at + size).ok_or_else(|| bad("record past the end"))?;
        records.push(Record { magic: *record_magic, body: body.to_vec() });
        at += size;
    }
    let tail_count = if &magic == b"LGHT" { usize::from(be16(data, 0x12)) } else { 0 };
    if data.len() - at != tail_count * LGHT_TAIL_SIZE {
        return Err(bad("bytes left over"));
    }
    let tail = data[at..].chunks_exact(LGHT_TAIL_SIZE).map(|e| array(e, 0)).collect();
    Ok(EnvFile { magic, header, records, tail, rest })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light() -> Vec<u8> {
        let mut data = vec![0; 0x28];
        data[..4].copy_from_slice(b"LGHT");
        data[0x11] = 1; // records
        data[0x13] = 2; // tail entries
        data.extend(b"LOBJ\0\0\0\x0cabcd");
        data.extend([7; 16]);
        let n = data.len() as u32;
        data[4..8].copy_from_slice(&n.to_be_bytes());
        data
    }

    #[test]
    fn records_and_tail() {
        let file = parse(&light()).unwrap();
        assert_eq!((file.header.len(), file.records.len(), file.tail.len()), (0x20, 1, 2));
        assert_eq!(file.records[0].body, b"abcd");
        assert_eq!(parse(&[light(), vec![1, 2]].concat()).unwrap().rest, [1, 2]);
        let flat = parse(b"PDOF\0\0\0\x0a\x01\x02").unwrap();
        assert_eq!((flat.header, flat.records.len()), (vec![1, 2], 0));
    }

    #[test]
    fn rejects_bad_files() {
        let data = light();
        for end in 0..data.len() {
            assert!(parse(&data[..end]).is_err(), "cut at {end}");
        }
        for (at, byte) in [(0, b'X'), (0x11, 2), (0x13, 1), (0x28, b'X'), (0x2f, 0xff)] {
            let mut data = data.clone();
            data[at] = byte;
            assert!(parse(&data).is_err(), "byte {at}");
        }
    }
}
