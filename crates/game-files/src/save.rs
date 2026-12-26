//! Version 14 wiimj2d.sav. See layouts/ui/dSaveMng_c.json, dMj2dHeader_c.json
//! and dMj2dGame_c.json. Each block carries its own unmodeled bytes so they
//! follow a slot even when it is copied to another position.
//!
//! World and course indices are zero based. Nine numbered worlds are playable.
//! The physical tables have a tenth row before the movie flags at 0x6fc.
//! Flag meanings and extended tables follow the dMj2dGame_c field map in
//! <https://github.com/mkwcat/nsmbw-project/blob/78473495354f75f30aeceaa8ce20a77788ef2fe2/source/wiimj2d/d_system/d_mj2d_game.h>.

use crate::{array, be16, be32, Error};

const VERSION: u8 = 14;
const HEADER: usize = 0x6a0;
const SLOT: usize = 0x980;
pub const SIZE: usize = HEADER + 6 * SLOT;

#[derive(Clone, Debug)]
pub struct Header {
    pub game_id: [u8; 4],
    pub selected_file: i8,
    /// One bit per world.
    pub multiplayer_worlds: u16,
    original: Box<[u8]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion(pub u8);

impl Completion {
    pub const EMPTY: u8 = 1;
    pub const FINAL_BOSS: u8 = 2;
    pub const ALL_GOALS: u8 = 4;
    pub const ALL_REGULAR_COINS: u8 = 8;
    pub const ALL_SPECIAL_COINS: u8 = 16;
    pub const COMPLETE: u8 = 32;
    pub const SUPER_GUIDE_TRIGGERED: u8 = 64;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldFlags(pub u8);

impl WorldFlags {
    pub fn unlocked(self) -> bool {
        self.0 & 1 != 0
    }

    pub fn set_unlocked(&mut self, open: bool) {
        self.0 = (self.0 & !1) | u8::from(open);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CourseFlags(pub u32);

impl CourseFlags {
    pub const NORMAL_EXIT: u32 = 1 << 4;
    pub const SECRET_EXIT: u32 = 1 << 5;
    pub const GUIDE_NORMAL_EXIT: u32 = 1 << 7;
    pub const GUIDE_SECRET_EXIT: u32 = 1 << 8;

    /// Bit 0 is the first Star Coin, bit 2 the third.
    pub fn star_coins(self) -> u8 {
        (self.0 & 7) as u8
    }

    pub fn set_star_coins(&mut self, mask: u8) {
        self.0 = (self.0 & !7) | u32::from(mask & 7);
    }
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub completion: Completion,
    pub world: u8,
    pub subworld: u8,
    pub node: u8,
    pub stock: [u8; 7],
    pub coins: [u8; 4],
    pub lives: [u8; 4],
    pub player_ids: [u8; 4],
    pub player_modes: [u8; 4],
    pub worlds: [WorldFlags; 10],
    pub score: u32,
    pub courses: [[CourseFlags; 42]; 10],
    pub deaths: [[u8; 42]; 10],
    original: Box<[u8]>,
}

#[derive(Clone, Debug)]
pub struct Save {
    pub header: Header,
    pub regular: [Slot; 3],
    pub quick: [Slot; 3],
}

// Reflected IEEE CRC-32, with all-ones initial state and final complement.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb8_8320 } else { 0 };
        }
    }
    !crc
}

fn check(block: &[u8], name: &str) -> Result<(), Error> {
    let end = block.len() - 4;
    if crc32(&block[..end]) != be32(block, end) {
        return Err(Error(format!("save: {name} CRC mismatch")));
    }
    if block[0] != VERSION {
        return Err(Error(format!("save: {name} version {}", block[0])));
    }
    Ok(())
}

fn seal(block: &mut [u8]) {
    let end = block.len() - 4;
    let crc = crc32(&block[..end]);
    block[end..].copy_from_slice(&crc.to_be_bytes());
}

impl Slot {
    fn read(b: &[u8]) -> Self {
        Self {
            completion: Completion(b[2]),
            world: b[3],
            subworld: b[4],
            node: b[5],
            stock: array(b, 9),
            coins: array(b, 0x1e),
            lives: array(b, 0x22),
            player_ids: array(b, 0x2a),
            player_modes: array(b, 0x2e),
            worlds: std::array::from_fn(|w| WorldFlags(b[0x32 + w])),
            score: be32(b, 0x68),
            courses: std::array::from_fn(|w| {
                std::array::from_fn(|c| CourseFlags(be32(b, 0x6c + (w * 42 + c) * 4)))
            }),
            deaths: std::array::from_fn(|w| array(b, 0x7c4 + w * 42)),
            original: b.into(),
        }
    }

    fn write(&self, b: &mut [u8]) {
        b.copy_from_slice(&self.original);
        b[2..6].copy_from_slice(&[self.completion.0, self.world, self.subworld, self.node]);
        b[9..0x10].copy_from_slice(&self.stock);
        b[0x1e..0x22].copy_from_slice(&self.coins);
        b[0x22..0x26].copy_from_slice(&self.lives);
        b[0x2a..0x2e].copy_from_slice(&self.player_ids);
        b[0x2e..0x32].copy_from_slice(&self.player_modes);
        b[0x32..0x3c].copy_from_slice(&self.worlds.map(|f| f.0));
        b[0x68..0x6c].copy_from_slice(&self.score.to_be_bytes());
        for (dst, flags) in b[0x6c..0x6fc]
            .chunks_exact_mut(4)
            .zip(self.courses.iter().flatten())
        {
            dst.copy_from_slice(&flags.0.to_be_bytes());
        }
        for (dst, row) in b[0x7c4..0x968].chunks_exact_mut(42).zip(&self.deaths) {
            dst.copy_from_slice(row);
        }
        seal(b);
    }
}

impl Save {
    /// Validate the header and all six slots before exposing any saved data.
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        if data.len() != SIZE || !data.starts_with(b"SMN") {
            return Err(Error("save: bad size or game ID".into()));
        }
        // The game ID is outside the header checksum.
        check(&data[4..HEADER], "header")?;
        let blocks = &data[HEADER..];
        for (i, block) in blocks.chunks_exact(SLOT).enumerate() {
            let kind = if i < 3 { "regular" } else { "quick" };
            check(block, &format!("{kind} slot {}", i % 3 + 1))?;
        }
        let slot = |i: usize| Slot::read(&blocks[i * SLOT..(i + 1) * SLOT]);
        Ok(Self {
            header: Header {
                game_id: array(data, 0),
                selected_file: data[6] as i8,
                multiplayer_worlds: be16(data, 0x698),
                original: data[..HEADER].into(),
            },
            regular: std::array::from_fn(slot),
            quick: std::array::from_fn(|i| slot(i + 3)),
        })
    }

    /// Serialize in disc byte order and recompute all seven CRCs.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut data = vec![0; SIZE];
        data[..HEADER].copy_from_slice(&self.header.original);
        data[..4].copy_from_slice(&self.header.game_id);
        data[6] = self.header.selected_file as u8;
        data[0x698..0x69a].copy_from_slice(&self.header.multiplayer_worlds.to_be_bytes());
        seal(&mut data[4..HEADER]);
        let blocks = data[HEADER..].chunks_exact_mut(SLOT);
        for (block, slot) in blocks.zip(self.regular.iter().chain(&self.quick)) {
            slot.write(block);
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<u8> {
        // Independent CRCs for version 14 followed by zeroes.
        let mut data = vec![0; SIZE];
        data[..5].copy_from_slice(b"SMNE\x0e");
        data[0x69c..HEADER].copy_from_slice(&0xbfb4_b64au32.to_be_bytes());
        for block in data[HEADER..].chunks_exact_mut(SLOT) {
            block[0] = 14;
            block[0x97c..].copy_from_slice(&0x58a0_e274u32.to_be_bytes());
        }
        data
    }

    #[test]
    fn checks_every_block_and_rejects_bad_envelopes() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let mut b = fixture();
        assert_eq!(Save::parse(&b).unwrap().to_bytes(), b);
        assert!(Save::parse(&b[..SIZE - 1]).is_err());
        for pos in [0, 6, HEADER - 1, SIZE - 1] {
            b[pos] ^= 1;
            assert!(Save::parse(&b).is_err());
            b[pos] ^= 1;
        }
        for i in 0..6 {
            let pos = HEADER + i * SLOT + 0x701;
            b[pos] ^= 1;
            assert!(Save::parse(&b).unwrap_err().0.contains("CRC"));
            b[pos] ^= 1;
        }
        b[4] = 15;
        seal(&mut b[4..HEADER]);
        assert!(Save::parse(&b).unwrap_err().0.contains("version"));
        b.push(0);
        assert!(Save::parse(&b).is_err());
    }

    #[test]
    fn edits_only_the_selected_quick_slot_and_keeps_unknown_bits() {
        let mut b = fixture();
        let start = HEADER + SLOT * 5;
        b[start + 0x3a] = 0x80;
        b[start + 0x6f] = 0x30;
        b[start + 0x710] = 0xa5;
        seal(&mut b[start..]);
        let mut save = Save::parse(&b).unwrap();
        let s = &mut save.quick[2];
        s.worlds[8].set_unlocked(true);
        s.courses[0][0].set_star_coins(5);
        s.courses[8][41].0 |= CourseFlags::SECRET_EXIT;
        s.completion.0 |= Completion::FINAL_BOSS;
        s.score = 123456;
        s.deaths[9][41] = 9;
        let out = save.to_bytes();
        assert_eq!(&out[..start], &b[..start]);
        assert_eq!(out[start + 0x3a], 0x81);
        assert_eq!(out[start + 0x6f], 0x35);
        assert_eq!(out[start + 0x653], 0x20);
        assert_eq!(out[start + 0x710], 0xa5);
        assert_eq!(out[start + 0x967], 9);
        let parsed = Save::parse(&out).unwrap();
        let slot = &parsed.quick[2];
        assert!(slot.worlds[8].unlocked());
        assert_eq!(slot.courses[0][0].star_coins(), 5);
        assert_eq!(slot.completion.0, 2);
        assert_eq!(slot.score, 123456);
    }

    #[test]
    fn header_edits_and_slot_copies_keep_opaque_data() {
        let mut b = fixture();
        b[HEADER + 0x701] = 23;
        seal(&mut b[HEADER..HEADER + SLOT]);
        let mut save = Save::parse(&b).unwrap();
        save.header.selected_file = -1;
        save.header.multiplayer_worlds = 0x101;
        save.quick[0] = save.regular[0].clone();
        let out = save.to_bytes();
        assert_eq!(out[6], 255);
        assert_eq!(&out[0x698..0x69a], &[1, 1]);
        assert_eq!(
            &out[HEADER + 3 * SLOT..HEADER + 4 * SLOT],
            &b[HEADER..HEADER + SLOT]
        );
        assert_eq!(Save::parse(&out).unwrap().header.selected_file, -1);
    }

    #[test]
    fn retail_save_round_trip() {
        let Some(path) = std::env::var_os("NSMBW_SAVE") else {
            return;
        };
        let data = std::fs::read(path).unwrap();
        let save = Save::parse(&data).unwrap();
        assert_eq!(save.to_bytes(), data);
    }
}
