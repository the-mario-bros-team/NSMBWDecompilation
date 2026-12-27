//! Course files. A stage archive holds up to four areas, each a
//! `course/course<n>.bin` (14 blocks of records) and up to three tile layers
//! `course/course<n>_bgdatL<l>.bin`.
//!
//! The block layout and record sizes are those of `src/game_data/cd_file.rs`
//! (`parse_course_file`, table `0x802F00F8`); the field names cite the reader.

use crate::{array, be16, be32, Error};

mod grid;
pub use grid::*;
mod metadata;
pub use metadata::*;

pub const BLOCKS: usize = 14;
const HEADER_SIZE: usize = BLOCKS * 8;
/// Record size of each block.
const RECORD: [usize; BLOCKS] = [
    0x80, 0x14, 0x18, 8, 0x18, 0x18, 0x14, 0x10, 4, 0x18, 0x0C, 0x14, 8, 0x10,
];
/// Ends the object block.
const OBJECT_END: [u8; 4] = [0xff; 4];
const TILE_END: [u8; 2] = [0xff; 2];
const TILE_SIZE: usize = 10;

macro_rules! records {
    ($($(#[$doc:meta])* $name:ident { $($(#[$fdoc:meta])* $field:ident: $ty:ident $(<$n:literal>)? @ $at:literal),+ $(,)? })+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name { $($(#[$fdoc])* pub $field: records!(@type $ty $($n)?)),+ }

        impl $name {
            fn read(b: &[u8]) -> Self {
                Self { $($field: records!(@read b, $at, $ty $($n)?)),+ }
            }
        }
    )+};
    (@type bytes $n:literal) => { [u8; $n] };
    (@type $ty:ident) => { $ty };
    (@read $b:ident, $at:literal, u8) => { $b[$at] };
    (@read $b:ident, $at:literal, u16) => { be16($b, $at) };
    (@read $b:ident, $at:literal, i32) => { be32($b, $at) as i32 };
    (@read $b:ident, $at:literal, bytes $n:literal) => { array::<$n>($b, $at) };
}

records! {
    /// Block 1, one per file.
    Settings {
        unk_0: bytes<0x10> @ 0,
        /// Entrance the area is entered by when nothing names one
        /// (`src/menus/next.rs`, `src/scenes/sc_crsin.rs`).
        start_entrance: u8 @ 0x10,
        unk_11: bytes<3> @ 0x11,
    }
    /// Block 2: camera limits, picked by id (`src/stage/bg.rs`).
    ScrollLimit {
        unk_0: i32 @ 0,
        unk_4: i32 @ 4,
        unk_8: i32 @ 8,
        unk_c: i32 @ 0xC,
        /// The game matches the low byte (`section1_entry_by_id`).
        id: u16 @ 0x10,
        unk_12: u16 @ 0x12,
        unk_14: u16 @ 0x14,
        unk_16: u16 @ 0x16,
    }
    /// Block 3, one per file.
    Block3 { unk_0: bytes<8> @ 0 }
    /// Blocks 4 and 5: the two background layers an area picks from by id
    /// (`bg_scene_camera_entry`).
    Background {
        id: u16 @ 0,
        unk_2: bytes<0x16> @ 2,
    }
    /// Block 6: where players appear and go (`src/menus/next.rs`).
    Entrance {
        x: u16 @ 0,
        y: u16 @ 2,
        unk_4: bytes<4> @ 4,
        id: u8 @ 8,
        /// Course file number (1-based) it leads to; 0 is this one.
        dest_file: u8 @ 9,
        /// Entrance there; 0xFF is that file's start entrance.
        dest_entrance: u8 @ 0xA,
        /// What the player does on appearing (`getPlayerCreateAction`).
        kind: u8 @ 0xB,
        unk_c: u8 @ 0xC,
        /// Area it lies in.
        area: u8 @ 0xD,
        unk_e: u8 @ 0xE,
        unk_f: u8 @ 0xF,
        flags: u16 @ 0x10,
        unk_12: bytes<2> @ 0x12,
    }
    /// Block 7: an enemy or other object placed in the course.
    Object {
        kind: u16 @ 0,
        x: u16 @ 2,
        y: u16 @ 4,
        unk_6: bytes<6> @ 6,
        area: u8 @ 0xC,
        unk_d: bytes<3> @ 0xD,
    }
    /// Block 8: an object kind the file uses, so its resources are loaded
    /// (`src/scenes/sc_crsin.rs`).
    ObjectKind {
        kind: u16 @ 0,
        unk_2: u16 @ 2,
    }
    /// Block 9: an area ("zone") of the course (`dCdFile_c::getArea*`).
    /// `x, y` is the top left corner, `y` growing downwards.
    Area {
        x: u16 @ 0,
        y: u16 @ 2,
        width: u16 @ 4,
        height: u16 @ 6,
        color_obj: u16 @ 8,
        unk_a: u16 @ 0xA,
        id: u8 @ 0xC,
        unk_d: u8 @ 0xD,
        zoom_type: u8 @ 0xE,
        zoom_id: u8 @ 0xF,
        zoom_change: u8 @ 0x10,
        mask_no: u8 @ 0x11,
        /// Id in block 4.
        background_a: u8 @ 0x12,
        /// Id in block 5.
        background_b: u8 @ 0x13,
        direction: u8 @ 0x14,
        unk_15: u8 @ 0x15,
        bgm: u8 @ 0x16,
        bgm_mode: u8 @ 0x17,
    }
    /// Block 10.
    Block10 {
        unk_0: u16 @ 0,
        unk_2: u16 @ 2,
        unk_4: u16 @ 4,
        unk_6: u16 @ 6,
        unk_8: u8 @ 8,
        unk_9: bytes<3> @ 9,
    }
    /// Block 11: camera scroll settings (`dCdFile_c::getScrlAreaDataP`).
    ScrollArea { unk_0: bytes<0x14> @ 0 }
    /// Block 12: a run of block 13 records.
    Run {
        unk_0: u16 @ 0,
        first: u16 @ 2,
        count: u16 @ 4,
        unk_6: u16 @ 6,
    }
    /// Block 13.
    Node {
        unk_0: u16 @ 0,
        unk_2: u16 @ 2,
        unk_4: bytes<0xC> @ 4,
    }
    /// One object of a tile layer: a tileset object stretched over a
    /// rectangle of 16-pixel cells.
    Tile {
        /// Tileset slot and object number; see [`Tile::tileset`].
        unk_0: u16 @ 0,
        x: u16 @ 2,
        y: u16 @ 4,
        width: u16 @ 6,
        height: u16 @ 8,
    }
}

impl Tile {
    /// Which of the four [`Course::tilesets`] the object is from.
    pub fn tileset(&self) -> usize {
        usize::from(self.unk_0 >> 12)
    }

    /// Object number within the tileset (`object_tile_id` keeps 10 bits).
    pub fn object(&self) -> u16 {
        self.unk_0 & 0x3ff
    }
}

/// One `course<n>.bin`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Course {
    /// Block 0: the tileset of each of the four slots, NUL-padded.
    pub tilesets: [[u8; 0x20]; 4],
    pub settings: Settings,
    pub scroll_limits: Vec<ScrollLimit>,
    pub block3: Vec<Block3>,
    pub backgrounds_a: Vec<Background>,
    pub backgrounds_b: Vec<Background>,
    pub entrances: Vec<Entrance>,
    pub objects: Vec<Object>,
    pub object_kinds: Vec<ObjectKind>,
    pub areas: Vec<Area>,
    pub block10: Vec<Block10>,
    pub scroll_areas: Vec<ScrollArea>,
    pub runs: Vec<Run>,
    pub nodes: Vec<Node>,
}

impl Course {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        if data.len() < HEADER_SIZE {
            return Err(Error("shorter than the block header".into()));
        }
        let mut blocks = [&data[..0]; BLOCKS];
        for (i, block) in blocks.iter_mut().enumerate() {
            let offset = be32(data, i * 8) as usize;
            let size = be32(data, i * 8 + 4) as usize;
            if size != 0 && offset < HEADER_SIZE {
                return Err(Error(format!("block {i} overlaps the header")));
            }
            *block = offset
                .checked_add(size)
                .and_then(|end| data.get(offset..end))
                .ok_or_else(|| Error(format!("block {i} runs past the end")))?;
        }
        blocks[7] = blocks[7].strip_suffix(&OBJECT_END).unwrap_or(blocks[7]);
        for (i, block) in blocks.iter().enumerate() {
            if block.len() % RECORD[i] != 0 {
                return Err(Error(format!(
                    "block {i}: {} bytes is not whole records",
                    block.len()
                )));
            }
        }
        if blocks[0].len() != RECORD[0] || blocks[1].len() != RECORD[1] {
            return Err(Error("blocks 0 and 1 must hold one record".into()));
        }
        fn list<T>(blocks: &[&[u8]; BLOCKS], i: usize, read: fn(&[u8]) -> T) -> Vec<T> {
            blocks[i].chunks_exact(RECORD[i]).map(read).collect()
        }
        let b = &blocks;
        Ok(Self {
            tilesets: std::array::from_fn(|i| array(b[0], i * 0x20)),
            settings: Settings::read(b[1]),
            scroll_limits: list(b, 2, ScrollLimit::read),
            block3: list(b, 3, Block3::read),
            backgrounds_a: list(b, 4, Background::read),
            backgrounds_b: list(b, 5, Background::read),
            entrances: list(b, 6, Entrance::read),
            objects: list(b, 7, Object::read),
            object_kinds: list(b, 8, ObjectKind::read),
            areas: list(b, 9, Area::read),
            block10: list(b, 10, Block10::read),
            scroll_areas: list(b, 11, ScrollArea::read),
            runs: list(b, 12, Run::read),
            nodes: list(b, 13, Node::read),
        })
    }

    /// The tileset name in a slot; empty when the slot is unused.
    pub fn tileset(&self, slot: usize) -> &[u8] {
        let name = &self.tilesets[slot];
        &name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())]
    }
}

/// A tile layer file: records up to a `FFFF` mark, which must end the file.
pub fn parse_tiles(data: &[u8]) -> Result<Vec<Tile>, Error> {
    match data.strip_suffix(&TILE_END) {
        Some(body) if body.len() % TILE_SIZE == 0 => Ok(body
            .as_chunks::<TILE_SIZE>()
            .0
            .iter()
            .map(|r| Tile::read(r))
            .collect()),
        _ => Err(Error(format!(
            "tile layer of {} bytes is not records and an end mark",
            data.len()
        ))),
    }
}

/// One area file of a stage with its layers (index = layer number).
#[derive(Clone, Debug)]
pub struct StageFile {
    /// The `<n>` of `course<n>.bin`, from 1.
    pub number: u8,
    pub course: Course,
    pub layers: [Option<Vec<Tile>>; 3],
}

/// A stage archive.
#[derive(Clone, Debug)]
pub struct Stage {
    pub files: Vec<StageFile>,
    /// Members that are none of the files above.
    pub other: Vec<String>,
}

impl Stage {
    pub fn parse(archive: Vec<u8>) -> Result<Self, Error> {
        let mut members = crate::archive_files(archive)?;
        let mut files = Vec::new();
        for number in 1..=4u8 {
            let mut take = |name: String| {
                let at = members
                    .iter()
                    .position(|(path, _)| path.trim_start_matches("./") == name)?;
                Some(members.remove(at).1)
            };
            let name = format!("course/course{number}.bin");
            let Some(data) = take(name.clone()) else {
                continue;
            };
            let course = Course::parse(&data).map_err(|e| Error(format!("{name}: {e}")))?;
            let mut layers = [None, None, None];
            for (layer, slot) in layers.iter_mut().enumerate() {
                let name = format!("course/course{number}_bgdatL{layer}.bin");
                if let Some(data) = take(name.clone()) {
                    *slot = Some(parse_tiles(&data).map_err(|e| Error(format!("{name}: {e}")))?);
                }
            }
            files.push(StageFile {
                number,
                course,
                layers,
            });
        }
        Ok(Self {
            files,
            other: members.into_iter().map(|(path, _)| path).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A course file with the given blocks, laid out after the header.
    fn course(blocks: [Vec<u8>; BLOCKS]) -> Vec<u8> {
        let mut data = vec![0; HEADER_SIZE];
        for (i, block) in blocks.iter().enumerate() {
            let at = data.len() as u32;
            data[i * 8..i * 8 + 4].copy_from_slice(&at.to_be_bytes());
            data[i * 8 + 4..i * 8 + 8].copy_from_slice(&(block.len() as u32).to_be_bytes());
            data.extend(block);
        }
        data
    }

    /// Bytes 0, 1, 2, ...: every field reads as its own offset.
    fn counting(size: usize) -> Vec<u8> {
        (0..size as u8).collect()
    }

    fn blocks() -> [Vec<u8>; BLOCKS] {
        let mut blocks: [Vec<u8>; BLOCKS] = std::array::from_fn(|i| counting(RECORD[i]));
        blocks[0] = vec![0; 0x80];
        blocks[0][0x20..0x24].copy_from_slice(b"tile");
        blocks[7].extend(OBJECT_END);
        blocks[11] = Vec::new();
        blocks
    }

    #[test]
    fn fields_are_read_at_their_offsets() {
        let file = Course::parse(&course(blocks())).unwrap();
        assert_eq!(file.tileset(0), b"");
        assert_eq!(file.tileset(1), b"tile");
        assert_eq!(file.settings.start_entrance, 0x10);
        assert_eq!(file.scroll_limits[0].id, 0x1011);
        let entrance = file.entrances[0];
        assert_eq!(
            (entrance.x, entrance.y, entrance.id, entrance.area),
            (1, 0x203, 8, 0xD)
        );
        assert_eq!(entrance.flags, 0x1011);
        assert_eq!(file.objects.len(), 1);
        assert_eq!((file.objects[0].kind, file.objects[0].area), (1, 0xC));
        let area = file.areas[0];
        assert_eq!(
            (area.width, area.id, area.background_a, area.bgm_mode),
            (0x405, 0xC, 0x12, 0x17)
        );
        assert_eq!((file.runs[0].first, file.runs[0].count), (0x203, 0x405));
        assert!(file.scroll_areas.is_empty());
    }

    #[test]
    fn rejects_part_records_and_ranges_outside() {
        let good = course(blocks());
        for end in 0..good.len() {
            assert!(Course::parse(&good[..end]).is_err(), "cut at {end}");
        }
        for (block, extra) in [(0, 0x80), (1, 1), (7, 4), (9, 3)] {
            let mut blocks = blocks();
            blocks[block].extend(vec![0; extra]);
            assert!(Course::parse(&course(blocks)).is_err(), "block {block}");
        }
    }

    #[test]
    fn tile_layers_end_with_their_mark() {
        let data = [0x20, 0x05, 0, 1, 0, 2, 0, 3, 0, 4, 0xff, 0xff];
        let tiles = parse_tiles(&data).unwrap();
        assert_eq!(tiles.len(), 1);
        assert_eq!((tiles[0].tileset(), tiles[0].object()), (2, 5));
        assert_eq!(
            (tiles[0].x, tiles[0].y, tiles[0].width, tiles[0].height),
            (1, 2, 3, 4)
        );
        assert_eq!(parse_tiles(&TILE_END).unwrap(), []);
        for end in 0..data.len() {
            assert!(parse_tiles(&data[..end]).is_err());
        }
    }
}
