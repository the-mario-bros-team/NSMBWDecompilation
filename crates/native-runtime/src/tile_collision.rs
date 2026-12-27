//! Axis aligned tile collision over parsed course tile records.
//!
//! Tile records and tileset collision flags come from `game-files`. Unknown
//! collision bits are preserved; only documented flags drive this resolver.

use crate::actor::{Aabb, Vec3};
use game_files::{
    course::Tile,
    tileset::{self, Tileset},
};
use std::collections::BTreeMap;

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
    Pipe,
    Ice,
    Water,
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

/// Explicit caller-authored overrides keyed by the full 10-bit source tile ID.
pub type TileBehaviors = BTreeMap<u16, TileCell>;

impl TileCell {
    pub fn for_kind(kind: TileKind) -> Self {
        use tileset::flag;
        let solid = flag::SOLID_MASK & !flag::BREAKABLE_BLOCK;
        let flags = match kind {
            TileKind::Solid | TileKind::Ice => solid,
            TileKind::Question => solid | flag::QUESTION_BLOCK,
            TileKind::Breakable => flag::SOLID_MASK,
            TileKind::Damage => flag::DAMAGE,
            TileKind::Semisolid => flag::SOLID_MASK & !flag::WALL_MASK,
            TileKind::Pipe => flag::PIPE,
            TileKind::Empty | TileKind::Coin | TileKind::Water => 0,
        };
        Self {
            flags,
            kind,
            slope: Slope::Flat,
        }
    }

    pub fn on_slope(mut self, slope: Slope) -> Self {
        self.flags &= !(tileset::flag::FLOOR_SLOPE | tileset::flag::CEILING_SLOPE);
        self.flags |= match slope {
            Slope::RisingLeft | Slope::RisingRight => tileset::flag::FLOOR_SLOPE,
            Slope::CeilingRisingLeft | Slope::CeilingRisingRight => tileset::flag::CEILING_SLOPE,
            Slope::Flat => 0,
        };
        if slope != Slope::Flat {
            self.flags &= !(tileset::flag::SOLID_MASK | tileset::flag::WALL_MASK);
        }
        self.slope = slope;
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contact {
    pub grounded: bool,
    pub ceiling: bool,
    pub wall_left: bool,
    pub wall_right: bool,
    pub bumped: Vec<(i32, i32)>,
}

/// Maximum dense allocation used by authored course collision.
pub const MAX_COURSE_CELLS: usize = 1 << 20;
const FOCUS_EDGE: usize = 256;
const WINDOW_TAG: u64 = u64::MAX;

/// A dense window indexed by world-space tile coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridWindow {
    origin: (usize, usize),
    size: (usize, usize),
}

impl GridWindow {
    pub fn new(origin: (usize, usize), size: (usize, usize)) -> Option<Self> {
        let (w, h) = size;
        (w != 0
            && h != 0
            && w.checked_mul(h)? <= MAX_COURSE_CELLS
            && origin.0.checked_add(w)? <= i32::MAX as usize
            && origin.1.checked_add(h)? <= i32::MAX as usize)
            .then_some(Self { origin, size })
    }

    /// Fit a requested zone and its entrance into the course extent.
    /// A very large zone uses an entrance-centered 256 by 256 tile window.
    pub fn focused(
        extent: (usize, usize),
        minimum: (usize, usize),
        maximum: (usize, usize),
        entrance: (usize, usize),
    ) -> Option<Self> {
        if entrance.0 >= extent.0
            || entrance.1 >= extent.1
            || minimum.0 > maximum.0
            || minimum.1 > maximum.1
        {
            return None;
        }
        let x = minimum.0.min(entrance.0);
        let y = minimum.1.min(entrance.1);
        let right = maximum.0.max(entrance.0 + 1).min(extent.0);
        let top = maximum.1.max(entrance.1 + 1).min(extent.1);
        let (width, height) = (right - x, top - y);
        if width
            .checked_mul(height)
            .is_some_and(|n| n <= FOCUS_EDGE * FOCUS_EDGE)
        {
            return Self::new((x, y), (width, height));
        }
        let (w, h) = (width.min(FOCUS_EDGE), height.min(FOCUS_EDGE));
        Self::new(
            (
                entrance.0.saturating_sub(w / 2).clamp(x, right - w),
                entrance.1.saturating_sub(h / 2).clamp(y, top - h),
            ),
            (w, h),
        )
    }

    pub fn origin(self) -> (usize, usize) {
        self.origin
    }

    pub fn dimensions(self) -> (usize, usize) {
        self.size
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollisionGrid {
    width: usize,
    height: usize,
    cells: Vec<TileCell>,
    window_origin: Option<(usize, usize)>,
}

impl crate::snapshot::State for CollisionGrid {
    fn write(&self, output: &mut Vec<u8>) {
        if let Some((x, y)) = self.window_origin {
            WINDOW_TAG.write(output);
            x.write(output);
            y.write(output);
        }
        self.width.write(output);
        self.height.write(output);
        self.cells.write(output);
    }

    fn read(
        input: &mut crate::snapshot::Reader<'_>,
    ) -> Result<Self, crate::snapshot::SnapshotError> {
        use crate::snapshot::SnapshotError::InvalidState;
        let tag = u64::read(input)?;
        let (window_origin, width) = if tag == WINDOW_TAG {
            (
                Some((usize::read(input)?, usize::read(input)?)),
                usize::read(input)?,
            )
        } else {
            (
                None,
                usize::try_from(tag).map_err(|_| InvalidState("size out of range"))?,
            )
        };
        let height = usize::read(input)?;
        if window_origin.is_some_and(|origin| GridWindow::new(origin, (width, height)).is_none()) {
            return Err(InvalidState("invalid collision window"));
        }
        let cells: Vec<TileCell> = Vec::read(input)?;
        if width.checked_mul(height) != Some(cells.len()) {
            return Err(InvalidState("invalid collision grid dimensions"));
        }
        Ok(Self {
            width,
            height,
            cells,
            window_origin,
        })
    }
}

impl CollisionGrid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![TileCell::default(); width.saturating_mul(height)],
            window_origin: None,
        }
    }
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    pub fn with_window(window: GridWindow) -> Self {
        let (width, height) = window.size;
        let mut grid = Self::new(width, height);
        grid.window_origin = Some(window.origin);
        grid
    }

    pub fn origin(&self) -> (usize, usize) {
        self.window_origin.unwrap_or_default()
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        let (left, bottom) = self.origin();
        let x = x.checked_sub(left)?;
        let y = y.checked_sub(bottom)?;
        if x < self.width && y < self.height {
            Some(y * self.width + x)
        } else {
            None
        }
    }

    pub fn contains(&self, x: usize, y: usize) -> bool {
        self.index(x, y).is_some()
    }

    pub fn clamp_camera(&self, mut camera: Vec3) -> Vec3 {
        if let Some((x, y)) = self.window_origin {
            camera.x = camera
                .x
                .clamp(x as f32 * CELL_SIZE, (x + self.width) as f32 * CELL_SIZE);
            camera.y = camera
                .y
                .clamp(y as f32 * CELL_SIZE, (y + self.height) as f32 * CELL_SIZE);
        }
        camera
    }

    pub fn set(&mut self, x: usize, y: usize, cell: TileCell) {
        if let Some(index) = self.index(x, y) {
            self.cells[index] = cell;
        }
    }

    pub fn cell(&self, x: i32, y: i32) -> TileCell {
        let index = usize::try_from(x)
            .ok()
            .zip(usize::try_from(y).ok())
            .and_then(|(x, y)| self.index(x, y));
        index.map_or(
            TileCell {
                flags: tileset::flag::SOLID_MASK,
                kind: TileKind::Solid,
                slope: Slope::Flat,
            },
            |index| self.cells[index],
        )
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
        grid.apply_layer(layer, sets, &TileBehaviors::new());
        grid
    }

    pub fn from_layer_in(layer: &[Tile], sets: &[Option<Tileset>; 4], window: GridWindow) -> Self {
        let mut grid = Self::with_window(window);
        grid.apply_layer(layer, sets, &TileBehaviors::new());
        grid
    }

    pub fn kind_at(&self, point: Vec3) -> TileKind {
        self.cell_at(point).kind
    }

    pub(crate) fn cell_at(&self, point: Vec3) -> TileCell {
        self.cell(
            (point.x / CELL_SIZE).floor() as i32,
            (point.y / CELL_SIZE).floor() as i32,
        )
    }

    /// Fill this grid's window from the selected collision layer.
    pub fn apply_layer(
        &mut self,
        layer: &[Tile],
        sets: &[Option<Tileset>; 4],
        behaviors: &TileBehaviors,
    ) {
        let (left, bottom) = self.origin();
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
            let (x0, y0) = (usize::from(placed.x), usize::from(placed.y));
            let x1 = (x0 + usize::from(placed.width)).min(left + self.width);
            let y1 = (y0 + usize::from(placed.height)).min(bottom + self.height);
            for y in y0.max(bottom)..y1 {
                let row = &obj.rows[(y - y0) % obj.rows.len()];
                for x in x0.max(left)..x1 {
                    if row.tiles.is_empty() {
                        continue;
                    }
                    let source = &row.tiles[(x - x0) % row.tiles.len()];
                    if let Some(cell) = behaviors.get(&source.id()) {
                        self.set(x, y, *cell);
                        continue;
                    }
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
                    self.set(x, y, TileCell { flags, kind, slope });
                }
            }
        }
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
    pub(crate) fn extended_tiles(&self) -> bool {
        self.cells
            .iter()
            .any(|cell| matches!(cell.kind, TileKind::Pipe | TileKind::Ice | TileKind::Water))
    }

    pub(crate) fn touches_kind(&self, bounds: Aabb, kind: TileKind) -> bool {
        let (x0, x1) = cell_span(bounds.min.x + 0.01, bounds.max.x - 0.01);
        let (y0, y1) = cell_span(bounds.min.y + 0.01, bounds.max.y - 0.01);
        (y0..=y1).any(|y| (x0..=x1).any(|x| self.cell(x, y).kind == kind))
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
    #[test]
    fn authored_materials_preserve_floor_slope_and_block_contacts() {
        let mut grid = CollisionGrid::new(6, 6);
        let slope = TileCell::for_kind(TileKind::Solid).on_slope(Slope::RisingRight);
        grid.set(1, 1, slope);
        grid.set(2, 3, TileCell::for_kind(TileKind::Question));
        grid.set(3, 3, TileCell::for_kind(TileKind::Breakable));

        let half = Vec3 {
            x: 3.0,
            y: 5.0,
            z: 0.0,
        };
        let mut position = Vec3 {
            x: 24.0,
            y: 31.0,
            ..Vec3::ZERO
        };
        let mut fall = Vec3 {
            y: -6.0,
            ..Vec3::ZERO
        };
        assert!(grid.resolve(&mut position, &mut fall, half).grounded);
        assert_eq!(position.y, 29.0);
        assert_eq!(slope.flags & tileset::flag::WALL_MASK, 0);

        for (x, center) in [(2, 40.0), (3, 56.0)] {
            let mut under_block = Vec3 {
                x: center,
                y: 40.0,
                ..Vec3::ZERO
            };
            let mut rise = Vec3 {
                y: 6.0,
                ..Vec3::ZERO
            };
            let bump = grid.resolve(&mut under_block, &mut rise, half);
            assert!(bump.ceiling);
            assert_eq!(bump.bumped, [(x, 3)]);
        }
    }
}
