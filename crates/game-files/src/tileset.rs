//! Tileset archives, `Stage/Texture/<name>.arc`. A course file names up to four
//! of them, one per slot; each holds 256 tiles of one slot:
//!
//! * `BG_chk/d_bgchk_<name>.bin`: the collision record of each tile
//!   (`d_bg_create_bg_check_buffer`, `src/stage/bg.rs`).
//! * `BG_unt/<name>.bin` and `<name>_hd.bin`: the objects that course tile
//!   layers place (`load_bg_units`, `src/stage/bg_global.rs`).
//! * `BG_tex/<name>_tex.bin.LZ`: the tile images (`src/stage/bg_tex_mng.rs`).
//! * `BG_tex/*_anime.bin`: frames of animated tiles.
//!
//! The disc has no file for tile randomisation or for how long an animation
//! frame stays: the game's code picks random tiles by tileset name
//! (`bg_unit_model_resolve_names`, `src/stage/bg_unit.rs`) and takes frame
//! times from tables in `main.dol` (`stage_tex_manager_init`).

use crate::{array, be16, be32, Error};

pub const TILES: usize = 256;
const COLLISION_SIZE: usize = 8;
const HEADER_SIZE: usize = 4;
const OBJECT_END: u8 = 0xff;
const ROW_END: u8 = 0xfe;

/// The image of all tiles: 1024x256 pixels of the GX format RGB5A3. Tile `n`
/// is the 32x32 cell at column `n % 32`, row `n / 32`; the middle 24x24 is the
/// tile, inside a 4-pixel border (`bg_unit_tile_blit`).
pub const TEXTURE_SIZE: usize = 1024 * 256 * 2;
/// One animation frame: one 32x32 cell of the same format (`0x8010AD00`
/// advances `frame * 0x800` bytes).
pub const FRAME_SIZE: usize = 32 * 32 * 2;
/// Size in pixels of [`Tileset::rgba`].
pub const IMAGE_WIDTH: usize = 1024;
pub const IMAGE_HEIGHT: usize = 256;
/// A tile and its cell in the image, in pixels each way.
pub const TILE_PIXELS: usize = 24;
pub const CELL_PIXELS: usize = 32;
const BORDER: usize = (CELL_PIXELS - TILE_PIXELS) / 2;

/// Bits of [`Collision::flags`] that the game code in `src/` gives a meaning.
/// Each names the function that tests it (most in `src/stage/bc.rs`). Every
/// other bit is unknown, including ones tested with no evident meaning
/// (0x1, 0x8, 0x200, 0x800, 0x2000, 0x8000, 0x80000, 0x100000). The game
/// tests the value after `0x80081960`, which in some game modes replaces the
/// stored one.
pub mod flag {
    /// Question block: `d_bc_set_hatena_block_hit`, `0x8006D8A0`.
    pub const QUESTION_BLOCK: u32 = 0x4;
    /// Breakable block: `d_bc_set_break_block_hit`, `0x8006D9B0`.
    pub const BREAKABLE_BLOCK: u32 = 0x10;
    /// Floor slope, shape from the table at `0x802EF3F0`:
    /// `d_bc_check_ground_angle`, `0x80075820`.
    pub const FLOOR_SLOPE: u32 = 0x20;
    /// Ceiling slope, shape from the table at `0x802EF488`:
    /// `d_bc_check_roof_player`, `0x800728C0`.
    pub const CEILING_SLOPE: u32 = 0x40;
    /// Climbable: `d_bc_check_vine`, `0x80071DC0`.
    pub const CLIMBABLE: u32 = 0x400;
    /// Hurts: `d_bc_set_bg_damage_flag`, `0x8006D460`.
    pub const DAMAGE: u32 = 0x1000;
    /// Pipe: `d_bc_check_dokan_down`, `0x800714D0` (also `_up` and `_lr`).
    pub const PIPE: u32 = 0x1_0000;
    /// Any of these stops a player moving sideways:
    /// `d_bc_check_wall_player`, `0x80072440`.
    pub const WALL_MASK: u32 = 0x819;
    /// The solid test of the movement resolver at `0x8006DFC0`.
    pub const SOLID_MASK: u32 = 0x8899;
}

/// The collision record of one tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Collision {
    /// See [`flag`].
    pub flags: u32,
    /// The last byte is what `0x80081960` calls the kind.
    pub unk_4: [u8; 4],
}

/// One tile of an object: the three bytes of the object data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectTile {
    /// Below 0x80. Bits 0 and 1 are the repeat bits; see the methods.
    pub control: u8,
    /// Tile number within its tileset.
    pub tile: u8,
    /// Low two bits: the tileset slot (`bg_unit_tile_command` reads this byte
    /// and `tile` as one tile id). The rest is unexplained.
    pub unk_2: u8,
}

impl ObjectTile {
    /// Part of the run repeated to fill the object's width (`0x80083FC0`).
    pub fn repeats_x(&self) -> bool {
        self.control & 1 != 0
    }

    /// Set on the first tile of a row repeated to fill the object's height
    /// (`bg_tile_run_fill`).
    pub fn repeats_y(&self) -> bool {
        self.control & 2 != 0
    }

    pub fn slot(&self) -> u8 {
        self.unk_2 & 3
    }

    /// Tile id across the four slots: `slot * 256 + tile`.
    pub fn id(&self) -> u16 {
        u16::from(self.slot()) << 8 | u16::from(self.tile)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// A byte of 0x80 or more before the row. The first row's `0x80..=0x83` or
    /// `0x90..=0x93` makes the object a slope and picks its direction; `0x84`
    /// and `0x85` start the second and third section (`bg_tile_run_fill_wide`).
    pub marker: Option<u8>,
    pub tiles: Vec<ObjectTile>,
}

/// A tileset object: what one course tile record stretches over its rectangle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    /// Bytes 2 and 3 of the header record.
    pub width: u8,
    pub height: u8,
    pub rows: Vec<Row>,
}

impl Object {
    pub fn is_slope(&self) -> bool {
        self.rows.first().is_some_and(|r| r.marker.is_some())
    }
}

/// An animated tile's image sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Animation {
    /// Member name without `BG_tex/` and `.bin`.
    pub name: String,
    /// Frames of [`FRAME_SIZE`] bytes, back to back.
    pub frames: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Tileset {
    /// One per tile, [`TILES`] long.
    pub collision: Vec<Collision>,
    /// Indexed by the object number of a course tile record.
    pub objects: Vec<Object>,
    /// Decompressed, [`TEXTURE_SIZE`] bytes.
    pub texture: Vec<u8>,
    pub animations: Vec<Animation>,
    /// Members that are none of the above.
    pub other: Vec<String>,
}

pub fn parse_collision(data: &[u8]) -> Result<Vec<Collision>, Error> {
    if data.len() != TILES * COLLISION_SIZE {
        return Err(Error(format!("collision file of {} bytes", data.len())));
    }
    Ok(data
        .as_chunks::<COLLISION_SIZE>()
        .0
        .iter()
        .map(|r| Collision {
            flags: be32(r, 0),
            unk_4: array(r, 4),
        })
        .collect())
}

/// Objects from the header file (4 bytes each: offset into the data, width,
/// height) and the data file.
pub fn parse_objects(header: &[u8], data: &[u8]) -> Result<Vec<Object>, Error> {
    if !header.len().is_multiple_of(HEADER_SIZE) {
        return Err(Error(format!("object header of {} bytes", header.len())));
    }
    header
        .as_chunks::<HEADER_SIZE>()
        .0
        .iter()
        .enumerate()
        .map(|(i, record)| {
            let rows = parse_rows(data, usize::from(be16(record, 0)))
                .ok_or_else(|| Error(format!("object {i}: bad data")))?;
            Ok(Object {
                width: record[2],
                height: record[3],
                rows,
            })
        })
        .collect()
}

/// Rows of tiles, each ended by [`ROW_END`], up to [`OBJECT_END`].
fn parse_rows(data: &[u8], mut at: usize) -> Option<Vec<Row>> {
    let mut rows = Vec::new();
    let mut row = Row {
        marker: None,
        tiles: Vec::new(),
    };
    loop {
        match *data.get(at)? {
            OBJECT_END => {
                return (row.marker.is_none() && row.tiles.is_empty()).then_some(rows);
            }
            ROW_END => {
                rows.push(std::mem::replace(
                    &mut row,
                    Row {
                        marker: None,
                        tiles: Vec::new(),
                    },
                ));
                at += 1;
            }
            byte if byte >= 0x80 => {
                if row.marker.is_some() || !row.tiles.is_empty() {
                    return None;
                }
                row.marker = Some(byte);
                at += 1;
            }
            control => {
                let &[_, tile, unk_2] = data.get(at..at + 3)? else {
                    return None;
                };
                row.tiles.push(ObjectTile {
                    control,
                    tile,
                    unk_2,
                });
                at += 3;
            }
        }
    }
}

impl Animation {
    /// Borrow the original tiled RGB5A3 cell, without decoding to RGBA.
    pub fn frame(&self, index: usize) -> Option<&[u8; FRAME_SIZE]> {
        self.frames.as_chunks::<FRAME_SIZE>().0.get(index)
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len() / FRAME_SIZE
    }

    /// One frame as a 32x32 RGBA8 image, border included.
    pub fn frame_rgba(&self, frame: usize) -> Option<Vec<u8>> {
        let data = self.frame(frame)?;
        Some(decode(CELL_PIXELS, CELL_PIXELS, data))
    }
}

fn decode(width: usize, height: usize, data: &[u8]) -> Vec<u8> {
    gx::texture::decode(gx::texture::RGB5A3, width, height, data, &[], 0)
}

/// Tile `n` (below [`TILES`]) cut out of [`Tileset::rgba`], without its border:
/// 24x24 RGBA8.
pub fn tile_rgba(image: &[u8], n: usize) -> Vec<u8> {
    let left = n % 32 * CELL_PIXELS + BORDER;
    let top = n / 32 * CELL_PIXELS + BORDER;
    (top..top + TILE_PIXELS)
        .flat_map(|y| &image[(y * IMAGE_WIDTH + left) * 4..][..TILE_PIXELS * 4])
        .copied()
        .collect()
}

impl Tileset {
    /// Look up an animated cell by its member stem, including `_anime`.
    pub fn animation(&self, stem: &str) -> Option<&Animation> {
        self.animations.iter().find(|a| a.name == stem)
    }

    /// The whole tile image as RGBA8, [`IMAGE_WIDTH`] x [`IMAGE_HEIGHT`].
    pub fn rgba(&self) -> Vec<u8> {
        decode(IMAGE_WIDTH, IMAGE_HEIGHT, &self.texture)
    }

    /// Reads `Stage/Texture/<name>.arc`.
    pub fn parse(name: &str, archive: Vec<u8>) -> Result<Self, Error> {
        Self::from_members(name, crate::archive_files(archive)?)
    }

    pub fn from_members(name: &str, mut members: Vec<(String, Vec<u8>)>) -> Result<Self, Error> {
        let mut take = |path: String| {
            let at = members
                .iter()
                .position(|(p, _)| p.trim_start_matches("./") == path);
            at.map(|at| members.remove(at).1)
                .ok_or_else(|| Error(format!("no member {path}")))
        };
        let collision = parse_collision(&take(format!("BG_chk/d_bgchk_{name}.bin"))?)?;
        let header = take(format!("BG_unt/{name}_hd.bin"))?;
        let objects = parse_objects(&header, &take(format!("BG_unt/{name}.bin"))?)?;
        let packed = take(format!("BG_tex/{name}_tex.bin.LZ"))?;
        let texture = gx::nintendo_lz::decode(&packed, TEXTURE_SIZE)
            .map_err(|e| Error(format!("texture: {e:?}")))?;
        if texture.len() != TEXTURE_SIZE {
            return Err(Error(format!("texture of {} bytes", texture.len())));
        }
        let mut animations = Vec::new();
        let mut other = Vec::new();
        for (path, frames) in members {
            let stem = path
                .trim_start_matches("./")
                .strip_prefix("BG_tex/")
                .and_then(|p| p.strip_suffix(".bin"))
                .filter(|p| p.ends_with("_anime"));
            let Some(stem) = stem else {
                other.push(path);
                continue;
            };
            if frames.is_empty() || frames.len() % FRAME_SIZE != 0 {
                return Err(Error(format!(
                    "{path}: {} bytes is not whole frames",
                    frames.len()
                )));
            }
            animations.push(Animation {
                name: stem.to_string(),
                frames,
            });
        }
        Ok(Self {
            collision,
            objects,
            texture,
            animations,
            other,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_cell_is_not_an_extra_frame() {
        let a = Animation {
            name: String::new(),
            frames: vec![7; 2 * FRAME_SIZE - 1],
        };
        assert_eq!(a.frame(0).unwrap(), &[7; FRAME_SIZE]);
        assert!(a.frame(1).is_none());
        assert!(a.frame(usize::MAX).is_none());
    }

    #[test]
    fn retail_tileset_animations_resolve_and_decode() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let bundle = crate::GameBundle::open(root).unwrap();
        let mut sets = 0;
        let mut frames = 0;
        for asset in bundle.assets().iter() {
            let crate::assets::Id::Tileset(name) = asset.id else {
                continue;
            };
            sets += 1;
            let set = bundle.tileset(name).unwrap();
            assert!(set.animation("").is_none());
            for animation in &set.animations {
                let a = set.animation(&animation.name).unwrap();
                assert!(std::ptr::eq(a, animation));
                assert!(a.frame(a.frame_count()).is_none());
                for i in 0..a.frame_count() {
                    assert_eq!(
                        a.frame_rgba(i).unwrap().len(),
                        CELL_PIXELS * CELL_PIXELS * 4
                    );
                    frames += 1;
                }
            }
        }
        assert_eq!(sets, 67);
        assert!(frames > 0);
    }

    /// An LZ10 stream of literals only.
    fn packed(data: &[u8]) -> Vec<u8> {
        let n = data.len().to_le_bytes();
        let mut out = vec![0x10, n[0], n[1], n[2]];
        for chunk in data.chunks(8) {
            out.push(0);
            out.extend(chunk);
        }
        out
    }

    const DATA: [u8; 18] = [
        0, 7, 1, 0xfe, 0xff, // one tile
        0x90, 1, 8, 0x0e, 0xfe, 0x84, 2, 9, 2, 0xfe, 0xff, // slope of two sections
        0, 0,
    ];
    const HEADER: [u8; 8] = [0, 0, 1, 1, 0, 5, 1, 2];

    fn members() -> Vec<(String, Vec<u8>)> {
        let mut collision = vec![0; TILES * COLLISION_SIZE];
        collision[8..16].copy_from_slice(&[0, 0, 4, 1, 0, 0, 0, 0x35]);
        [
            ("BG_chk/d_bgchk_t.bin", collision),
            ("BG_unt/t.bin", DATA.to_vec()),
            ("BG_unt/t_hd.bin", HEADER.to_vec()),
            ("BG_tex/t_tex.bin.LZ", packed(&vec![3; TEXTURE_SIZE])),
            ("BG_tex/q_anime.bin", vec![0; FRAME_SIZE * 2]),
        ]
        .map(|(path, data)| (path.to_string(), data))
        .to_vec()
    }

    #[test]
    fn members_are_read() {
        let set = Tileset::from_members("t", members()).unwrap();
        assert_eq!(
            set.collision[1],
            Collision {
                flags: 0x401,
                unk_4: [0, 0, 0, 0x35]
            }
        );
        assert_eq!(set.texture.len(), TEXTURE_SIZE);
        assert_eq!(
            (set.animations[0].name.as_str(), set.other.len()),
            ("q_anime", 0)
        );
        let [plain, slope] = &set.objects[..] else {
            panic!()
        };
        assert!(!plain.is_slope() && slope.is_slope());
        assert_eq!(
            (plain.width, plain.height, plain.rows[0].tiles[0].id()),
            (1, 1, 0x107)
        );
        assert_eq!(
            slope.rows.iter().map(|r| r.marker).collect::<Vec<_>>(),
            [Some(0x90), Some(0x84)]
        );
        let tile = slope.rows[0].tiles[0];
        assert!(tile.repeats_x() && !tile.repeats_y());
        assert_eq!((tile.slot(), tile.unk_2), (2, 0x0e));
    }

    #[test]
    fn images_decode_to_rgba() {
        let mut set = Tileset::from_members("t", members()).unwrap();
        set.texture = vec![0; TEXTURE_SIZE];
        // Tile 33's own top left pixel: (36, 36), so block (9, 9), texel 0.
        let at = (9 * (IMAGE_WIDTH / 4) + 9) * 32;
        set.texture[at..at + 2].copy_from_slice(&0xfc00u16.to_be_bytes());
        // The next texel: half transparent green.
        set.texture[at + 2..at + 4].copy_from_slice(&0x40f0u16.to_be_bytes());
        let image = set.rgba();
        assert_eq!(image.len(), IMAGE_WIDTH * IMAGE_HEIGHT * 4);
        let tile = tile_rgba(&image, 33);
        assert_eq!(tile.len(), TILE_PIXELS * TILE_PIXELS * 4);
        assert_eq!(tile[..8], [255, 0, 0, 255, 0, 255, 0, 146]);
        assert!(tile[8..].iter().all(|&b| b == 0));

        let mut frames = vec![0; FRAME_SIZE * 2];
        frames[FRAME_SIZE..FRAME_SIZE + 2].copy_from_slice(&0x801fu16.to_be_bytes());
        let animation = Animation {
            name: String::new(),
            frames,
        };
        assert_eq!(animation.frame_count(), 2);
        assert_eq!(animation.frame_rgba(1).unwrap()[..4], [0, 0, 255, 255]);
        assert_eq!(
            animation.frame_rgba(0).unwrap().len(),
            CELL_PIXELS * CELL_PIXELS * 4
        );
        assert!(animation.frame_rgba(2).is_none());
    }

    #[test]
    fn rejects_bad_files() {
        for missing in 0..4 {
            let mut members = members();
            members.remove(missing);
            assert!(
                Tileset::from_members("t", members).is_err(),
                "without {missing}"
            );
        }
        for end in 0..5 {
            assert!(
                parse_objects(&HEADER[..4], &DATA[..end]).is_err(),
                "cut at {end}"
            );
        }
        assert!(parse_objects(&HEADER[..3], &DATA).is_err());
        // A row with no end mark before the object's.
        assert!(parse_objects(&HEADER[..4], &[0, 1, 0, 0xff]).is_err());
        assert!(parse_collision(&[0; 8]).is_err());
    }
}
