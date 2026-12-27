//! Static BG_chk behavior for a single tile in a course area. For a placed
//! object, first use [`Area::tile_object`] and take the [`ObjectTile::id`]
//! of the desired cell. A BGDat object number is not a collision index.
//!
//! These are the stored flags before game-mode substitutions, block hits or
//! coin collection. Masks used by the movement code live in [`flag`]. The
//! remaining bit and subtype names follow Puzzle-Updated's Wii Behaviour
//! Documentation. Preserve overlapping bits and unknown values.

use crate::scene::Area;
use crate::tileset::{self, flag, Collision, ObjectTile, Tileset};
use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Behavior {
    pub flags: u32,
    pub reserved: u8,
    pub terrain: u8,
    pub variant: u8,
    /// Interpretation depends on the flags, e.g. slope shape or block contents.
    pub kind: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    Left,
    Right,
    Up,
    Down,
    DownShape(u8),
    Unknown(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slope {
    pub intercept: f32,
    pub gradient: f32,
}

impl Slope {
    /// Evaluate the line in native 16-unit tile coordinates. The steep
    /// shapes can extend outside the cell, so this does not clamp.
    pub fn height_at(self, x: f32) -> f32 {
        self.intercept + self.gradient * x
    }

    // Floor coefficients at 0x802EF3F0. Ceiling shapes (0x802EF488)
    // reflect the same lines about y = 8. Shape 10 is flat.
    fn floor(shape: u8) -> Option<Self> {
        let (intercept, gradient) = match shape {
            0 => (16.0, -1.0),
            1 => (0.0, 1.0),
            2 => (16.0, -0.5),
            3 => (8.0, -0.5),
            4 => (0.0, 0.5),
            5 => (8.0, 0.5),
            6 => (16.0, -2.0),
            7 => (32.0, -2.0),
            8 => (-16.0, 2.0),
            9 => (0.0, 2.0),
            10 => (0.0, 0.0),
            11..=14 => (4.0 * f32::from(15 - shape), -0.25),
            15..=18 => (4.0 * f32::from(shape - 15), 0.25),
            _ => return None,
        };
        Some(Self {
            intercept,
            gradient,
        })
    }
}

impl Collision {
    pub fn behavior(self) -> Behavior {
        let [reserved, terrain, variant, kind] = self.unk_4;
        Behavior {
            flags: self.flags,
            reserved,
            terrain,
            variant,
            kind,
        }
    }
}

impl Tileset {
    /// Index local to this tileset, with no slot bits.
    pub fn behavior(&self, tile: u8) -> Option<Behavior> {
        self.collision
            .get(usize::from(tile))
            .copied()
            .map(Collision::behavior)
    }
}

impl Area {
    /// Resolve a ten-bit tile ID across Pa0..Pa3. Do not alias a missing
    /// slot or an out-of-range ID back onto Pa0.
    pub fn tile_behavior(&self, id: u16) -> Option<Behavior> {
        let set = self.tilesets.get(usize::from(id >> 8))?.as_ref()?;
        set.data.behavior(id as u8)
    }

    /// A cell may reference a different slot from its enclosing object.
    pub fn cell_behavior(&self, cell: ObjectTile) -> Option<Behavior> {
        self.tile_behavior(cell.id())
    }
}

/// Read just a BG_chk/d_bgchk_*.bin member without decoding the texture.
pub fn parse(data: &[u8]) -> Result<Vec<Behavior>, Error> {
    Ok(tileset::parse_collision(data)?
        .into_iter()
        .map(Collision::behavior)
        .collect())
}

impl Behavior {
    fn has(self, mask: u32) -> bool {
        self.flags & mask != 0
    }

    /// The movement resolver's solid mask, including top-only platforms.
    pub fn is_solid(self) -> bool {
        self.has(flag::SOLID_MASK)
    }

    pub fn blocks_side(self) -> bool {
        self.has(flag::WALL_MASK)
    }

    pub fn is_full_solid(self) -> bool {
        self.has(1)
    }

    pub fn is_partial_solid(self) -> bool {
        self.has(0x800)
    }

    pub fn solid_on_top(self) -> bool {
        self.has(0x8000)
    }

    pub fn solid_on_bottom(self) -> bool {
        self.has(0x2000)
    }

    pub fn is_coin(self) -> bool {
        self.has(2)
    }

    pub fn is_question_block(self) -> bool {
        self.has(flag::QUESTION_BLOCK)
    }

    pub fn is_explodable(self) -> bool {
        self.has(8)
    }

    pub fn is_brick(self) -> bool {
        self.has(flag::BREAKABLE_BLOCK)
    }

    pub fn is_climbable(self) -> bool {
        self.has(flag::CLIMBABLE)
    }

    pub fn is_pipe(self) -> bool {
        self.has(flag::PIPE)
    }

    pub fn hazard(self) -> Option<Hazard> {
        if !self.has(flag::DAMAGE) {
            return None;
        }
        Some(match self.kind {
            0 => Hazard::Left,
            1 => Hazard::Right,
            2 => Hazard::Up,
            3 => Hazard::Down,
            n @ 4..=6 => Hazard::DownShape(n),
            n => Hazard::Unknown(n),
        })
    }

    /// Unknown shapes return None. The flag and kind remain available.
    pub fn floor_slope(self) -> Option<Slope> {
        if self.has(flag::FLOOR_SLOPE) {
            Slope::floor(self.kind)
        } else {
            None
        }
    }

    pub fn ceiling_slope(self) -> Option<Slope> {
        if !self.has(flag::CEILING_SLOPE) {
            return None;
        }
        let line = Slope::floor(self.kind)?;
        Some(Slope {
            intercept: 16.0 - line.intercept,
            gradient: -line.gradient,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(flags: u32, kind: u8) -> Behavior {
        Collision {
            flags,
            unk_4: [0, 0, 0, kind],
        }
        .behavior()
    }

    #[test]
    fn big_endian_table_preserves_combined_and_unknown_bits() {
        let mut bytes = [0; 256 * 8];
        bytes[..8].copy_from_slice(&[0, 0, 0x20, 4, 0, 0, 0, 2]);
        bytes[255 * 8..].copy_from_slice(&[0x80, 1, 0x10, 1, 9, 13, 6, 2]);
        let table = parse(&bytes).unwrap();
        assert_eq!(table.len(), 256);
        assert!(table[0].is_question_block() && table[0].solid_on_bottom());
        assert!(!table[0].blocks_side());
        assert_eq!(table[0].hazard(), None);
        assert_eq!(table[1], tile(0, 0));
        let last = table[255];
        assert_eq!(last.flags, 0x8001_1001);
        assert_eq!((last.reserved, last.terrain, last.variant), (9, 13, 6));
        assert!(last.is_pipe() && last.is_full_solid() && last.blocks_side());
        assert_eq!(last.hazard(), Some(Hazard::Up));
        assert!(parse(&bytes[1..]).is_err());
        assert!(parse(&[0; 2049]).is_err());
    }

    #[test]
    fn independent_masks_and_subtypes() {
        assert!(tile(2, 0).is_coin());
        assert!(!tile(2, 0).is_solid());
        assert!(tile(8, 0).is_explodable());
        assert!(tile(16, 0).is_brick() && tile(16, 0).is_solid());
        assert!(tile(0x400, 0).is_climbable());
        assert!(tile(0x800, 0).is_partial_solid());
        let platform = tile(0x8000, 0);
        assert!(platform.solid_on_top() && platform.is_solid());
        assert!(!platform.blocks_side() && !platform.is_full_solid());
        assert_eq!(tile(0x1000, 5).hazard(), Some(Hazard::DownShape(5)));
        assert_eq!(tile(0x1000, 99).hazard(), Some(Hazard::Unknown(99)));
    }

    #[test]
    fn mirrored_slopes_and_out_of_range_shapes() {
        for shape in 0..19 {
            let floor = tile(32, shape).floor_slope().unwrap();
            let ceiling = tile(64, shape).ceiling_slope().unwrap();
            for x in [0.0, 8.0, 16.0] {
                assert_eq!(floor.height_at(x) + ceiling.height_at(x), 16.0);
            }
        }
        assert_eq!(tile(32, 11).floor_slope().unwrap().height_at(8.0), 14.0);
        assert!(tile(32, 0).ceiling_slope().is_none());
        assert!(tile(64, 0).floor_slope().is_none());
        assert!(tile(32, 19).floor_slope().is_none());
        assert!(tile(64, 255).ceiling_slope().is_none());
    }

    #[test]
    fn retail_slope_coefficients() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let path = root.join("../sys/main.dol");
        if !path.is_file() {
            return;
        }
        let dol = std::fs::read(path).unwrap();
        for (address, mask) in [(0x802e_f3f0, 32), (0x802e_f488, 64)] {
            let data = crate::profiles::section_tail(&dol, address).unwrap();
            for shape in 0..19 {
                let t = tile(mask, shape);
                let slope = t.floor_slope().or_else(|| t.ceiling_slope()).unwrap();
                let pos = usize::from(shape) * 8;
                assert_eq!(slope.intercept, f32::from_bits(crate::be32(data, pos)));
                assert_eq!(slope.gradient, f32::from_bits(crate::be32(data, pos + 4)));
            }
        }
    }

    #[test]
    fn retail_behavior_tables() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let mut slots = [0usize; 4];
        let mut totals = [0usize; 8];
        for entry in std::fs::read_dir(root.join("Stage/Texture")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "arc") {
                continue;
            }
            let stem = path.file_stem().unwrap().to_str().unwrap();
            let slot = usize::from(stem.as_bytes()[2] - b'0');
            let set = Tileset::parse(stem, std::fs::read(&path).unwrap()).unwrap();
            slots[slot] += 1;
            for i in 0..=255 {
                let b = set.behavior(i).unwrap();
                let attrs = [
                    b.is_solid(),
                    b.blocks_side(),
                    b.is_coin(),
                    b.is_question_block(),
                    b.is_brick(),
                    b.hazard().is_some(),
                    b.floor_slope().is_some(),
                    b.ceiling_slope().is_some(),
                ];
                for (n, present) in totals.iter_mut().zip(attrs) {
                    *n += usize::from(present);
                }
            }
        }
        assert_eq!(slots, [5, 40, 16, 6]);
        assert_eq!(totals, [6782, 6585, 15, 50, 5, 56, 406, 173]);
    }

    #[test]
    fn retail_area_uses_cell_slot() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let scene = crate::scene::Loader::default()
            .load(1, 1, |path| {
                std::fs::read(root.join(path)).map_err(|e| Error(e.to_string()))
            })
            .unwrap();
        let area = scene.area(1).unwrap();
        assert!(area.tile_behavior(0x1e).unwrap().is_coin());
        assert!(area.tile_behavior(0x30).unwrap().is_brick());
        assert_eq!(area.tile_behavior(0x3f).unwrap().hazard(), Some(Hazard::Up));
        for slot in 0u8..3 {
            let cell = ObjectTile {
                control: 0,
                tile: 0x1e,
                unk_2: 0xfc | slot,
            };
            let set = area.tilesets[usize::from(slot)].as_ref().unwrap();
            assert_eq!(area.cell_behavior(cell), set.data.behavior(0x1e));
        }
        assert!(area.tile_behavior(0x300).is_none());
        assert!(area.tile_behavior(0x400).is_none());
    }
}
