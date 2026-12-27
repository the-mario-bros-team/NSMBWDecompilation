//! Bounded, zone-local collision data. Coordinates grow right and down.
//! Layer 1 contains collision placements. Layers 0 and 2 are decorative.
use super::{Area, Entrance, Object, Stage, Tile};
use crate::scene::Scene;
use crate::tileset::{self, ObjectTile, Tileset};
use crate::tileset_behavior::Behavior;
use crate::Error;

/// Largest measured retail zone is 649 by 28. Also bound overlapping work.
pub const MAX_ZONE_CELLS: usize = 32_768;
const MAX_WRITES: usize = 1 << 20;
const UNIT: i32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneCell {
    pub id: u16,
    pub behavior: Behavior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalEntrance {
    /// Retains pipe kind, flags and the original encoded destination.
    pub source: Entrance,
    pub position: [i32; 2],
    /// Resolved (file, zone, entrance). Some exits have no in-stage target.
    pub target: Option<(u8, u8, u8)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalSpawn {
    pub source: Object,
    pub position: [i32; 2],
}

impl LocalSpawn {
    pub fn is_flagpole(self) -> bool {
        self.source.kind == 113
    }
    pub fn is_coin(self) -> bool {
        self.source.kind == 147
    }
    pub fn is_star_coin(self) -> bool {
        self.source.kind == 32
    }
}

/// Counts describe final cells (overlapping attributes count independently).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ZoneSummary {
    pub solids: usize,
    pub platforms: usize,
    pub pipes: usize,
    pub coin_tiles: usize,
    pub coin_spawns: usize,
    pub flagpoles: usize,
    pub entrances: usize,
    pub slope_objects: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedZoneGrid {
    pub file: u8,
    pub bounds: Area,
    /// Pixel coordinates of cell (0,0) in the original course file.
    pub origin: [i32; 2],
    pub width: usize,
    pub height: usize,
    pub entrances: Vec<LocalEntrance>,
    pub spawns: Vec<LocalSpawn>,
    pub summary: ZoneSummary,
    cells: Vec<Option<ZoneCell>>,
}

impl NormalizedZoneGrid {
    /// Signed pixel positions preserve off-screen spawns and entrances.
    pub fn local(&self, x: u16, y: u16) -> [i32; 2] {
        [i32::from(x) - self.origin[0], i32::from(y) - self.origin[1]]
    }

    pub fn cell(&self, x: usize, y: usize) -> Option<ZoneCell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.cells
            .get(y.checked_mul(self.width)?.checked_add(x)?)?
            .as_ref()
            .copied()
    }

    /// Occupied cells and their local pixel coordinates, in row-major order.
    pub fn occupied(&self) -> impl Iterator<Item = ([i32; 2], ZoneCell)> + '_ {
        let stride = self.width.max(1);
        self.cells.iter().enumerate().filter_map(move |(n, c)| {
            Some((
                [(n % stride) as i32 * UNIT, (n / stride) as i32 * UNIT],
                (*c)?,
            ))
        })
    }

    fn new(file: u8, bounds: Area) -> Result<Self, Error> {
        let axis = |p: u16, len: u16| {
            let start = i32::from(p) / UNIT * UNIT;
            (start, (usize::from(p % 16) + usize::from(len)).div_ceil(16))
        };
        let (x, width) = axis(bounds.x, bounds.width);
        let (y, height) = axis(bounds.y, bounds.height);
        if bounds.width == 0 || bounds.height == 0 || width * height > MAX_ZONE_CELLS {
            return Err(Error("invalid or excessive zone dimensions".into()));
        }
        Ok(Self {
            file,
            bounds,
            origin: [x, y],
            width,
            height,
            entrances: Vec::new(),
            spawns: Vec::new(),
            summary: ZoneSummary::default(),
            cells: vec![None; width * height],
        })
    }

    fn populate(
        mut self,
        layer: &[Tile],
        sets: [Option<&Tileset>; 4],
        spawns: &[Object],
        entrances: &[Entrance],
        resolve: impl Fn(&Entrance) -> Option<(u8, u8, u8)>,
    ) -> Result<Self, Error> {
        if layer.len() > 65536 || spawns.len() > 65536 || entrances.len() > 256 {
            return Err(Error("too many course records".into()));
        }
        let mut budget = MAX_WRITES;
        for tile in layer {
            let [x, y] = [
                i32::from(tile.x as i16) - self.origin[0] / UNIT,
                i32::from(tile.y as i16) - self.origin[1] / UNIT,
            ];
            let (w, h) = (i32::from(tile.width), i32::from(tile.height));
            let right = (x + w).min(self.width as i32);
            let bottom = (y + h).min(self.height as i32);
            let (left, top) = (x.max(0), y.max(0));
            if left >= right || top >= bottom {
                continue;
            }
            let obj = sets
                .get(tile.tileset())
                .copied()
                .flatten()
                .and_then(|s| s.objects.get(usize::from(tile.object())))
                .ok_or_else(|| Error("missing collision object".into()))?;
            let cost = ((right - left) * (bottom - top)) as usize;
            budget = budget
                .checked_sub(cost)
                .and_then(|n| n.checked_sub(obj.rows.len()))
                .ok_or_else(|| Error("excessive zone overlap".into()))?;
            if obj.rows.is_empty() {
                return Err(Error("empty tile object".into()));
            }
            let repeat = run(&obj.rows, |r| {
                r.tiles.first().is_some_and(ObjectTile::repeats_y)
            });
            let slope = obj.is_slope().then(|| {
                obj.rows
                    .iter()
                    .position(|r| r.marker == Some(0x84))
                    .unwrap_or(obj.rows.len())
            });
            self.summary.slope_objects += usize::from(slope.is_some());
            for j in top..bottom {
                let dy = (j - y) as usize;
                let row = &obj.rows[index(obj.rows.len(), repeat, dy, h as usize)];
                budget = budget
                    .checked_sub(row.tiles.len())
                    .ok_or_else(|| Error("excessive tile commands".into()))?;
                let horizontal = run(&row.tiles, ObjectTile::repeats_x);
                for i in left..right {
                    let dx = (i - x) as usize;
                    let command = if let Some(rows) = slope {
                        slope_cell(obj, rows, dx, dy, w as usize, h as usize)
                    } else if row.tiles.is_empty() {
                        None
                    } else {
                        row.tiles
                            .get(index(row.tiles.len(), horizontal, dx, w as usize))
                    };
                    let Some(cmd) = command else { continue };
                    if cmd.id() == 0 {
                        continue;
                    }
                    let behavior = sets[usize::from(cmd.slot())]
                        .and_then(|s| s.behavior(cmd.tile))
                        .ok_or_else(|| Error("missing tile behavior".into()))?;
                    self.cells[j as usize * self.width + i as usize] = Some(ZoneCell {
                        id: cmd.id(),
                        behavior,
                    });
                }
            }
        }
        for &source in spawns.iter().filter(|o| o.area == self.bounds.id) {
            self.spawns.push(LocalSpawn {
                source,
                position: self.local(source.x, source.y),
            });
        }
        for &source in entrances.iter().filter(|e| e.area == self.bounds.id) {
            self.entrances.push(LocalEntrance {
                source,
                position: self.local(source.x, source.y),
                target: resolve(&source),
            });
        }
        for c in self.cells.iter().flatten() {
            let b = c.behavior;
            self.summary.solids += usize::from(b.is_solid());
            self.summary.platforms += usize::from(b.solid_on_top());
            self.summary.pipes += usize::from(b.is_pipe());
            self.summary.coin_tiles += usize::from(b.is_coin());
        }
        self.summary.entrances = self.entrances.len();
        self.summary.flagpoles = self.spawns.iter().filter(|s| s.is_flagpole()).count();
        self.summary.coin_spawns = self.spawns.iter().filter(|s| s.is_coin()).count();
        Ok(self)
    }
}

// Preserve fixed edges on either side of the repeating run. Clipping is
// applied to the destination only, so it never restarts a repeated pattern.
fn run<T>(items: &[T], repeats: impl Fn(&T) -> bool) -> Option<(usize, usize)> {
    let start = items.iter().position(&repeats)?;
    let len = items[start..].iter().take_while(|t| repeats(t)).count();
    Some((start, len))
}
fn index(n: usize, repeat: Option<(usize, usize)>, pos: usize, size: usize) -> usize {
    let Some((start, len)) = repeat else {
        return pos % n;
    };
    let tail = n - start - len;
    if pos < start {
        pos
    } else if size - pos <= tail {
        n - (size - pos)
    } else {
        start + (pos - start) % len
    }
}

/// Static slope stamp. The marker selects ascent and ceiling orientation.
/// Keep the slope tile itself for the runtime's sub-cell height calculation.
fn slope_cell(
    obj: &tileset::Object,
    rows: usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> Option<&ObjectTile> {
    let first = obj.rows.first()?;
    let marker = first.marker?;
    let w = first.tiles.len();
    if w == 0 || rows == 0 {
        return None;
    }
    let count = width.div_ceil(w).min(height / rows);
    let column = x / w;
    if column >= count {
        return None;
    }
    let step = if marker & 1 == 0 {
        count - 1 - column
    } else {
        column
    };
    // The section starting at 0x84 backs the ramp on the solid side.
    // Mirror the stamp position for a ceiling, preserving its own row order.
    let index = if marker & 2 == 0 {
        y.checked_sub(step * rows)?
    } else {
        let top = height - (step + 1) * rows;
        if y >= top + rows {
            return None;
        } else if y < top {
            rows + top - 1 - y
        } else {
            y - top
        }
    };
    let row = obj.rows.get(index)?;
    row.tiles.get(x % w)
}

impl Stage {
    /// Use with Stage::parse and the four slots named by the selected file.
    pub fn normalized_zone(
        &self,
        file: u8,
        id: u8,
        sets: [Option<&Tileset>; 4],
    ) -> Result<NormalizedZoneGrid, Error> {
        let area = |n| self.files.iter().find(|a| a.number == n);
        let a = area(file).ok_or_else(|| Error("missing course file".into()))?;
        let bounds = a
            .course
            .areas
            .iter()
            .find(|z| z.id == id)
            .ok_or_else(|| Error("missing zone".into()))?;
        NormalizedZoneGrid::new(file, *bounds)?.populate(
            a.layers[1].as_deref().unwrap_or_default(),
            sets,
            &a.course.objects,
            &a.course.entrances,
            |e| {
                let dest = area(if e.dest_file == 0 { file } else { e.dest_file })?;
                let target = if e.dest_entrance == 255 {
                    dest.course.settings.start_entrance
                } else {
                    e.dest_entrance
                };
                let entry = dest.course.entrances.iter().find(|v| v.id == target)?;
                Some((dest.number, entry.area, entry.id))
            },
        )
    }
}

impl Scene {
    /// Uses the assets already resolved by the scene or course package loader.
    pub fn normalized_zone(&self, file: u8, id: u8) -> Result<NormalizedZoneGrid, Error> {
        let area = self
            .area(file)
            .ok_or_else(|| Error("missing course file".into()))?;
        let zone = area.zone(id).ok_or_else(|| Error("missing zone".into()))?;
        NormalizedZoneGrid::new(file, zone.bounds)?.populate(
            area.layers[1].as_deref().unwrap_or_default(),
            area.tilesets
                .each_ref()
                .map(|s| s.as_ref().map(|v| v.data.as_ref())),
            &zone.spawns,
            &zone.entrances,
            |e| {
                self.destination(file, e)
                    .map(|(a, t)| (a.number, t.area, t.id))
            },
        )
    }
}

#[cfg(test)]
mod tests;
