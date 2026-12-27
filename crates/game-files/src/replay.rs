//! Recorded play, `Replay/{otehon,otakara,title}/*.bin`: a 0x40-byte header
//! (`d_replay_play_load_header`, `src/engine/display.rs`) and then records
//! read one per step (`d_replay_play_execute_state_play`), up to a word of all
//! ones.
//!
//! The game copies the values into its replay object without the code naming
//! them, so they are `unk_<offset>`; a record's optional values are named
//! after the object offset they are copied to.

use crate::{array, be16, be32, Error};

pub const HEADER_SIZE: usize = 0x40;
const END: u32 = 0xffff_ffff;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub unk_0: [u8; 4],
    /// Offsets 4 to 0x20.
    pub unk_4: [u32; 7],
    pub unk_20: [u8; 4],
    /// Offsets 0x24, 0x2C and 0x34.
    pub unk_24: [u64; 3],
    pub unk_3c: u32,
}

/// One record. A value is present when its bit of `flags` is set. Floats are
/// kept as their bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub flags: u32,
    /// Copied to object offset 0xA0.
    pub to_a0: u32,
    /// Copied to 0x6C.
    pub to_6c: u32,
    /// Bit 0x1000_0000, copied to 0x70.
    pub to_70: Option<u32>,
    /// Bit 0x0800_0000: three floats at 0x78.
    pub to_78: Option<[u32; 3]>,
    /// Bit 0x0400_0000: two floats at 0x84.
    pub to_84: Option<[u32; 2]>,
    /// Bit 0x0200_0000: two floats at 0x8C.
    pub to_8c: Option<[u32; 2]>,
    /// Bit 0x0100_0000: two floats at 0x94.
    pub to_94: Option<[u32; 2]>,
    /// Bit 0x0080_0000: a halfword (the file pads it to a word) at 0x9C.
    pub to_9c: Option<u16>,
    /// Bit 0x0040_0000, copied to 0xA4.
    pub to_a4: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Replay {
    pub header: Header,
    pub records: Vec<Record>,
    /// Bytes after the end word.
    pub rest: Vec<u8>,
}

/// Takes `n` bytes off the front.
fn take<'a>(data: &mut &'a [u8], n: usize) -> Result<&'a [u8], Error> {
    let (head, tail) = data
        .split_at_checked(n)
        .ok_or_else(|| Error("replay is cut short".into()))?;
    *data = tail;
    Ok(head)
}

fn word(data: &mut &[u8]) -> Result<u32, Error> {
    Ok(be32(take(data, 4)?, 0))
}

fn words<const N: usize>(data: &mut &[u8]) -> Result<[u32; N], Error> {
    let b = take(data, N * 4)?;
    Ok(std::array::from_fn(|i| be32(b, i * 4)))
}

impl Replay {
    pub fn parse(mut data: &[u8]) -> Result<Self, Error> {
        let h = take(&mut data, HEADER_SIZE)?;
        let header = Header {
            unk_0: array(h, 0),
            unk_4: std::array::from_fn(|i| be32(h, 4 + i * 4)),
            unk_20: array(h, 0x20),
            unk_24: std::array::from_fn(|i| u64::from_be_bytes(array(h, 0x24 + i * 8))),
            unk_3c: be32(h, 0x3c),
        };
        let mut records = Vec::new();
        loop {
            let flags = word(&mut data)?;
            if flags == END {
                break;
            }
            let mut r = Record {
                flags,
                to_a0: word(&mut data)?,
                to_6c: word(&mut data)?,
                ..Default::default()
            };
            if flags & 0x1000_0000 != 0 {
                r.to_70 = Some(word(&mut data)?);
            }
            if flags & 0x0800_0000 != 0 {
                r.to_78 = Some(words(&mut data)?);
            }
            if flags & 0x0400_0000 != 0 {
                r.to_84 = Some(words(&mut data)?);
            }
            if flags & 0x0200_0000 != 0 {
                r.to_8c = Some(words(&mut data)?);
            }
            if flags & 0x0100_0000 != 0 {
                r.to_94 = Some(words(&mut data)?);
            }
            if flags & 0x0080_0000 != 0 {
                r.to_9c = Some(be16(take(&mut data, 4)?, 0));
            }
            if flags & 0x0040_0000 != 0 {
                r.to_a4 = Some(word(&mut data)?);
            }
            records.push(r);
        }
        Ok(Self {
            header,
            records,
            rest: data.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> Vec<u8> {
        let mut data: Vec<u8> = (0..HEADER_SIZE as u8).collect();
        let words = [
            // Every optional value, then none.
            0x1fc0_0001,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
            0x0014_0000,
            15,
            0x20,
            1,
            2,
            END,
        ];
        words
            .iter()
            .for_each(|w: &u32| data.extend(w.to_be_bytes()));
        data
    }

    #[test]
    fn header_and_records_are_read() {
        let replay = Replay::parse(&file()).unwrap();
        assert_eq!(replay.header.unk_0, [0, 1, 2, 3]);
        assert_eq!(replay.header.unk_4[6], 0x1c1d_1e1f);
        assert_eq!(replay.header.unk_24[2], 0x3435_3637_3839_3a3b);
        assert_eq!(replay.header.unk_3c, 0x3c3d_3e3f);
        let [all, none] = replay.records[..] else {
            panic!()
        };
        assert_eq!((all.to_a0, all.to_6c, all.to_70), (2, 3, Some(4)));
        assert_eq!(
            (all.to_78, all.to_84, all.to_8c),
            (Some([5, 6, 7]), Some([8, 9]), Some([10, 11]))
        );
        assert_eq!(
            (all.to_94, all.to_9c, all.to_a4),
            (Some([12, 13]), Some(0x14), Some(15))
        );
        assert_eq!(
            none,
            Record {
                flags: 0x20,
                to_a0: 1,
                to_6c: 2,
                ..Default::default()
            }
        );
        assert!(replay.rest.is_empty());
    }

    #[test]
    fn every_cut_is_an_error() {
        let data = file();
        for end in 0..data.len() {
            assert!(Replay::parse(&data[..end]).is_err(), "cut at {end}");
        }
    }
}
