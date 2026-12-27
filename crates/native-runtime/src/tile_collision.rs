//! Axis aligned tile collision over parsed course tile records.
//!
//! Tile records and tileset collision flags come from `game-files`. Unknown
//! collision bits are preserved; only documented flags drive this resolver.

use crate::actor::{Aabb, Vec3};
use game_files::{
    course::Tile,
    tileset::{self, Tileset},
};

pub const CELL_SIZE: f32 = 16.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileKind {
    #[default]
    Empty,
    Solid,
    Breakable,
    Question,
    Coin,
    Damage,
    Semisolid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slope {
    #[default]
    Flat,
    RisingRight,
    RisingLeft,
    CeilingRisingRight,
    CeilingRisingLeft,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileCell {
    pub flags: u32,
    pub kind: TileKind,
    pub slope: Slope,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contact {
    pub grounded: bool,
    pub ceiling: bool,
    pub wall_left: bool,
    pub wall_right: bool,
    pub bumped: Vec<(i32, i32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollisionGrid {
    width: usize,
    height: usize,
    cells: Vec<TileCell>,
}

impl crate::snapshot::State for CollisionGrid {
    fn write(&self, output: &mut Vec<u8>) {
        self.width.write(output);
        self.height.write(output);
        self.cells.write(output);
    }

    fn read(
        input: &mut crate::snapshot::Reader<'_>,
    ) -> Result<Self, crate::snapshot::SnapshotError> {
        let width = usize::read(input)?;
        let height = usize::read(input)?;
        let cells = Vec::read(input)?;
        if width.checked_mul(height) != Some(cells.len()) {
            return Err(crate::snapshot::SnapshotError::InvalidState(
                "invalid collision grid dimensions",
            ));
        }
        Ok(Self {
            width,
            height,
            cells,
        })
    }
}

impl CollisionGrid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![TileCell::default(); width.saturating_mul(height)],
        }
    }
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    pub fn set(&mut self, x: usize, y: usize, cell: TileCell) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = cell;
        }
    }
    pub fn cell(&self, x: i32, y: i32) -> TileCell {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            TileCell {
                flags: tileset::flag::SOLID_MASK,
                kind: TileKind::Solid,
                slope: Slope::Flat,
            }
        } else {
            self.cells[y as usize * self.width + x as usize]
        }
    }

    /// Builds a bounded grid by expanding each course placement. Object rows
    /// repeat cyclically where the placed rectangle exceeds their source data.
    pub fn from_layer(
        layer: &[Tile],
        sets: &[Option<Tileset>; 4],
        width: usize,
        height: usize,
    ) -> Self {
        let mut grid = Self::new(width, height);
        for placed in layer {
            let Some(set) = sets.get(placed.tileset()).and_then(Option::as_ref) else {
                continue;
            };
            let Some(obj) = set.objects.get(usize::from(placed.object())) else {
                continue;
            };
            if obj.rows.is_empty() || obj.rows.iter().all(|r| r.tiles.is_empty()) {
                continue;
            }
            for dy in 0..usize::from(placed.height) {
                for dx in 0..usize::from(placed.width) {
                    let row = &obj.rows[dy % obj.rows.len()];
                    if row.tiles.is_empty() {
                        continue;
                    }
                    let source = &row.tiles[dx % row.tiles.len()];
                    let Some(source_set) = sets
                        .get(usize::from(source.slot()))
                        .and_then(Option::as_ref)
                    else {
                        continue;
                    };
                    let Some(collision) = source_set.collision.get(usize::from(source.tile)) else {
                        continue;
                    };
                    let flags = collision.flags;
                    let slope = match row.marker {
                        Some(0x80) | Some(0x90) => Slope::RisingRight,
                        Some(0x81) | Some(0x91) => Slope::RisingLeft,
                        Some(0x82) | Some(0x92) => Slope::CeilingRisingRight,
                        Some(0x83) | Some(0x93) => Slope::CeilingRisingLeft,
                        _ => Slope::Flat,
                    };
                    let kind = if flags & tileset::flag::QUESTION_BLOCK != 0 {
                        TileKind::Question
                    } else if flags & tileset::flag::BREAKABLE_BLOCK != 0 {
                        TileKind::Breakable
                    } else if flags & tileset::flag::DAMAGE != 0 {
                        TileKind::Damage
                    } else if flags & tileset::flag::SOLID_MASK != 0
                        || flags & (tileset::flag::FLOOR_SLOPE | tileset::flag::CEILING_SLOPE) != 0
                    {
                        TileKind::Solid
                    } else {
                        TileKind::Empty
                    };
                    grid.set(
                        usize::from(placed.x) + dx,
                        usize::from(placed.y) + dy,
                        TileCell { flags, kind, slope },
                    );
                }
            }
        }
        grid
    }

    pub fn resolve(&self, position: &mut Vec3, velocity: &mut Vec3, half: Vec3) -> Contact {
        let mut out = Contact::default();
        let dx = velocity.x;
        position.x += dx;
        if dx != 0.0 {
            let (x0, x1) = cell_span(position.x - half.x, position.x + half.x);
            let (y0, y1) = cell_span(position.y - half.y + 0.01, position.y + half.y - 0.01);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    if self.cell(x, y).flags & tileset::flag::WALL_MASK != 0 {
                        if dx > 0.0 {
                            position.x = position.x.min(x as f32 * CELL_SIZE - half.x);
                            out.wall_right = true;
                        } else {
                            position.x = position.x.max((x + 1) as f32 * CELL_SIZE + half.x);
                            out.wall_left = true;
                        }
                        velocity.x = 0.0;
                    }
                }
            }
        }
        let dy = velocity.y;
        position.y += dy;
        if dy != 0.0 {
            let proposed_bottom = position.y - half.y;
            let (x0, x1) = cell_span(position.x - half.x + 0.01, position.x + half.x - 0.01);
            let (y0, y1) = cell_span(position.y - half.y, position.y + half.y);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let cell = self.cell(x, y);
                    if cell.flags & tileset::flag::SOLID_MASK == 0
                        && cell.flags & (tileset::flag::FLOOR_SLOPE | tileset::flag::CEILING_SLOPE)
                            == 0
                    {
                        continue;
                    }
                    if dy > 0.0 && cell.kind == TileKind::Semisolid {
                        continue;
                    }
                    if dy < 0.0 {
                        if cell.flags & tileset::flag::FLOOR_SLOPE != 0 && cell.slope != Slope::Flat
                        {
                            let mut t =
                                ((position.x - x as f32 * CELL_SIZE) / CELL_SIZE).clamp(0.0, 1.0);
                            if cell.slope == Slope::RisingLeft {
                                t = 1.0 - t;
                            }
                            let surface = y as f32 * CELL_SIZE + t * CELL_SIZE;
                            if proposed_bottom > surface {
                                continue;
                            }
                            position.y = position.y.max(surface + half.y);
                        } else {
                            position.y = position.y.max((y + 1) as f32 * CELL_SIZE + half.y);
                        }
                        out.grounded = true;
                    } else {
                        position.y = position.y.min(y as f32 * CELL_SIZE - half.y);
                        out.ceiling = true;
                        if cell.kind == TileKind::Question || cell.kind == TileKind::Breakable {
                            out.bumped.push((x, y));
                        }
                    }
                    velocity.y = 0.0;
                }
            }
        }
        out
    }
    pub fn overlaps_kind(&self, bounds: Aabb, kind: TileKind) -> Vec<(i32, i32)> {
        let (x0, x1) = cell_span(bounds.min.x, bounds.max.x);
        let (y0, y1) = cell_span(bounds.min.y, bounds.max.y);
        let mut v = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                if self.cell(x, y).kind == kind {
                    v.push((x, y));
                }
            }
        }
        v
    }
}
fn cell_span(a: f32, b: f32) -> (i32, i32) {
    (
        (a / CELL_SIZE).floor() as i32,
        (b / CELL_SIZE).floor() as i32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floor_resolves_and_ceiling_sets_contact() {
        let mut g = CollisionGrid::new(5, 5);
        for x in 0..5 {
            g.set(
                x,
                0,
                TileCell {
                    flags: tileset::flag::SOLID_MASK,
                    kind: TileKind::Solid,
                    slope: Slope::Flat,
                },
            );
        }
        let (mut p, mut v) = (
            Vec3 {
                x: 24.,
                y: 22.,
                z: 0.,
            },
            Vec3 {
                x: 0.,
                y: -8.,
                z: 0.,
            },
        );
        let c = g.resolve(
            &mut p,
            &mut v,
            Vec3 {
                x: 5.,
                y: 5.,
                z: 0.,
            },
        );
        assert!(c.grounded);
        assert_eq!(p.y, 21.);
        assert_eq!(v.y, 0.);
    }
    #[test]
    fn adjacent_solids_preserve_floor_contact() {
        let mut grid = CollisionGrid::new(4, 4);
        let solid = TileCell {
            flags: tileset::flag::SOLID_MASK,
            kind: TileKind::Solid,
            slope: Slope::Flat,
        };
        grid.set(0, 0, solid);
        grid.set(1, 0, solid);
        let mut position = Vec3 {
            x: 16.0,
            y: 22.0,
            z: 0.0,
        };
        let mut velocity = Vec3 {
            x: 0.0,
            y: -8.0,
            z: 0.0,
        };
        let contact = grid.resolve(
            &mut position,
            &mut velocity,
            Vec3 {
                x: 5.0,
                y: 5.0,
                z: 0.0,
            },
        );
        assert_eq!(position.y, 21.0);
        assert_eq!(velocity.y, 0.0);
        assert!(contact.grounded);
        assert!(!contact.ceiling);
    }

    #[test]
    fn stacked_solids_preserve_wall_contact() {
        let mut grid = CollisionGrid::new(4, 4);
        let solid = TileCell {
            flags: tileset::flag::SOLID_MASK,
            kind: TileKind::Solid,
            slope: Slope::Flat,
        };
        grid.set(2, 0, solid);
        grid.set(2, 1, solid);
        let mut position = Vec3 {
            x: 24.0,
            y: 16.0,
            z: 0.0,
        };
        let mut velocity = Vec3 {
            x: 7.0,
            y: 0.0,
            z: 0.0,
        };
        let contact = grid.resolve(
            &mut position,
            &mut velocity,
            Vec3 {
                x: 5.0,
                y: 5.0,
                z: 0.0,
            },
        );
        assert_eq!(position.x, 27.0);
        assert_eq!(velocity.x, 0.0);
        assert!(contact.wall_right);
        assert!(!contact.wall_left);
    }

    #[test]
    fn world_boundary_is_solid() {
        let g = CollisionGrid::new(2, 2);
        let mut p = Vec3 {
            x: 4.,
            y: 4.,
            z: 0.,
        };
        let mut v = Vec3 {
            x: -3.,
            y: 0.,
            z: 0.,
        };
        assert!(
            g.resolve(
                &mut p,
                &mut v,
                Vec3 {
                    x: 2.,
                    y: 2.,
                    z: 0.
                }
            )
            .wall_left
        );
    }
    #[test]
    fn question_bump_is_reported() {
        let mut g = CollisionGrid::new(3, 3);
        g.set(
            1,
            1,
            TileCell {
                flags: tileset::flag::SOLID_MASK | tileset::flag::QUESTION_BLOCK,
                kind: TileKind::Question,
                slope: Slope::Flat,
            },
        );
        let mut p = Vec3 {
            x: 24.,
            y: 6.,
            z: 0.,
        };
        let mut v = Vec3 {
            x: 0.,
            y: 8.,
            z: 0.,
        };
        let c = g.resolve(
            &mut p,
            &mut v,
            Vec3 {
                x: 4.,
                y: 4.,
                z: 0.,
            },
        );
        assert_eq!(c.bumped, vec![(1, 1)]);
    }
    #[test]
    fn rising_right_slope_has_x_dependent_surface() {
        let mut g = CollisionGrid::new(4, 3);
        g.set(
            1,
            0,
            TileCell {
                flags: tileset::flag::FLOOR_SLOPE,
                kind: TileKind::Solid,
                slope: Slope::RisingRight,
            },
        );
        let mut p = Vec3 {
            x: 30.,
            y: 15.,
            z: 0.,
        };
        let mut v = Vec3 {
            x: 0.,
            y: -4.,
            z: 0.,
        };
        let c = g.resolve(
            &mut p,
            &mut v,
            Vec3 {
                x: 2.,
                y: 2.,
                z: 0.,
            },
        );
        assert!(c.grounded);
        assert!((p.y - 16.).abs() < 0.001);
    }
    #[test]
    fn semisolid_does_not_block_upward_motion() {
        let mut g = CollisionGrid::new(3, 3);
        g.set(
            1,
            1,
            TileCell {
                flags: tileset::flag::SOLID_MASK,
                kind: TileKind::Semisolid,
                slope: Slope::Flat,
            },
        );
        let mut p = Vec3 {
            x: 24.,
            y: 12.,
            z: 0.,
        };
        let mut v = Vec3 {
            x: 0.,
            y: 5.,
            z: 0.,
        };
        let c = g.resolve(
            &mut p,
            &mut v,
            Vec3 {
                x: 3.,
                y: 3.,
                z: 0.,
            },
        );
        assert!(!c.ceiling);
        assert_eq!(v.y, 5.);
    }
}
