//! Adapters for caller-authored courses and save images using the existing file readers.

use crate::{rasterizer::TileVisual, CourseSpec, EngineError, NativeEngine};
use game_files::{
    archive_files,
    course::{Stage, StageFile},
    tileset::{parse_collision, parse_objects, Tileset},
};
use native_runtime::course_play::CourseFeatures;
use native_runtime::{
    stage::COURSE_CELL,
    tile_collision::{GridWindow, Slope, TileBehaviors, CELL_SIZE, MAX_COURSE_CELLS},
    Aabb, ActorId, Campaign, CollisionGrid, CourseId, CourseUnlockGraph, Environment, ProfileId,
    Quad, Sprite, TileKind, Vec3,
};
use std::{collections::BTreeMap, fmt};

const MAX_ARCHIVE_AXIS: usize = 2 * u16::MAX as usize + 2;

#[derive(Debug)]
pub enum ImportError {
    File(game_files::Error),
    Engine(EngineError),
    Stage(&'static str),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::Engine(error) => error.fmt(f),
            Self::Stage(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for ImportError {}

/// Rules and assets supplied by the author. The archive provides placement,
/// zones and entrances. Actor profiles, exits and timing are explicit.
pub struct CourseImport<'a> {
    pub file_number: u8,
    pub entrance: Option<u8>,
    pub profiles: BTreeMap<u16, ProfileId>,
    pub tilesets: &'a [Option<Tileset>; 4],
    pub collision_layer: usize,
    pub grid_size: (usize, usize),
    pub time_limit: u32,
    pub environment: Environment,
    pub normal_goal: Aabb,
    pub secret_goal: Option<Aabb>,
    pub star_coins: [Option<Aabb>; 3],
}

pub struct CourseArchive(Stage);

impl CourseArchive {
    pub fn parse(bytes: Vec<u8>) -> Result<Self, ImportError> {
        let stage = Stage::parse(bytes).map_err(ImportError::File)?;
        if stage.files.is_empty() {
            return Err(ImportError::Stage("archive contains no course files"));
        }
        Ok(Self(stage))
    }

    pub fn files(&self) -> &[StageFile] {
        &self.0.files
    }

    /// Secondary files can be entered by a connection from another file,
    /// even when their nominal start is not a local spawn. For a standalone
    /// preview, use a recorded inbound entrance and keep the actual archive
    /// topology and bytes untouched.
    pub fn arrival_preview(&self, number: u8) -> Result<Option<Self>, ImportError> {
        let file = self
            .files()
            .iter()
            .find(|file| file.number == number)
            .ok_or(ImportError::Stage("course file is missing"))?;
        let start = file.course.settings.start_entrance;
        let valid = |entry: &&game_files::course::Entrance| {
            file.course.areas.iter().any(|zone| zone.id == entry.area)
        };
        if file
            .course
            .entrances
            .iter()
            .filter(valid)
            .any(|entry| entry.id == start && entry.dest_file == 0)
        {
            return Ok(None);
        }
        let inbound = self
            .files()
            .iter()
            .filter(|other| other.number != number)
            .flat_map(|other| &other.course.entrances)
            .filter(|entry| entry.dest_file == number)
            .map(|entry| {
                if entry.dest_entrance == u8::MAX {
                    start
                } else {
                    entry.dest_entrance
                }
            })
            .find_map(|id| {
                file.course
                    .entrances
                    .iter()
                    .filter(valid)
                    .find(|entry| entry.id == id)
            });
        let chosen = inbound
            .or_else(|| {
                file.course
                    .entrances
                    .iter()
                    .filter(valid)
                    .find(|entry| entry.dest_file == 0)
            })
            .or_else(|| file.course.entrances.iter().find(valid))
            .ok_or(ImportError::Stage(
                "course file has no recorded arrival in a zone",
            ))?;
        let mut preview = file.clone();
        preview.course.settings.start_entrance = chosen.id;
        let arrival = preview
            .course
            .entrances
            .iter_mut()
            .find(|entry| entry.id == chosen.id)
            .ok_or(ImportError::Stage("preview entrance is missing"))?;
        arrival.dest_file = 0;
        arrival.dest_entrance = u8::MAX;
        Ok(Some(Self(Stage {
            files: vec![preview],
            other: Vec::new(),
        })))
    }

    pub fn register(
        &self,
        engine: &mut NativeEngine,
        id: CourseId,
        import: CourseImport<'_>,
    ) -> Result<(), ImportError> {
        self.register_with_features(engine, id, import, CourseFeatures::default())
    }

    /// Register an authored archive and explicit gameplay rules together.
    pub fn register_with_features(
        &self,
        engine: &mut NativeEngine,
        id: CourseId,
        import: CourseImport<'_>,
        features: CourseFeatures,
    ) -> Result<(), ImportError> {
        self.register_inner(engine, id, import, features, false, &TileBehaviors::new())
    }

    /// Register explicit profiles and draw other sprite records as static markers.
    pub fn register_with_unmapped_markers(
        &self,
        engine: &mut NativeEngine,
        id: CourseId,
        import: CourseImport<'_>,
    ) -> Result<(), ImportError> {
        self.register_inner(
            engine,
            id,
            import,
            CourseFeatures::default(),
            true,
            &TileBehaviors::new(),
        )
    }

    /// Override behaviors by source tile ID for a caller-authored archive.
    pub fn register_with_tile_behaviors(
        &self,
        engine: &mut NativeEngine,
        id: CourseId,
        import: CourseImport<'_>,
        behaviors: &TileBehaviors,
    ) -> Result<(), ImportError> {
        self.register_inner(
            engine,
            id,
            import,
            CourseFeatures::default(),
            false,
            behaviors,
        )
    }

    fn register_inner(
        &self,
        engine: &mut NativeEngine,
        id: CourseId,
        import: CourseImport<'_>,
        features: CourseFeatures,
        show_unmapped_markers: bool,
        behaviors: &TileBehaviors,
    ) -> Result<(), ImportError> {
        if behaviors.keys().any(|id| *id >= 1024) {
            return Err(ImportError::Stage(
                "tile behavior ID exceeds four tileset slots",
            ));
        }
        features.validate().map_err(ImportError::Stage)?;
        let mut file = self
            .0
            .files
            .iter()
            .find(|file| file.number == import.file_number)
            .cloned()
            .ok_or(ImportError::Stage("course file is missing"))?;
        let entrance_id = import
            .entrance
            .unwrap_or(file.course.settings.start_entrance);
        let start = file
            .course
            .entrances
            .iter()
            .find(|entrance| entrance.id == entrance_id)
            .ok_or(ImportError::Stage("entry entrance is missing"))?;
        let area = file
            .course
            .areas
            .iter()
            .find(|area| area.id == start.area)
            .filter(|_| start.dest_file == 0)
            .ok_or(ImportError::Stage(
                "entry entrance must spawn in a zone of this file",
            ))?;
        let spawn = Vec3 {
            x: f32::from(start.x) * COURSE_CELL,
            y: f32::from(start.y) * COURSE_CELL,
            z: 0.0,
        };
        file.course.settings.start_entrance = entrance_id;
        let collision = file
            .layers
            .get(import.collision_layer)
            .ok_or(ImportError::Stage("invalid collision layer"))?
            .as_deref()
            .unwrap_or_default();
        let (width, height) = import.grid_size;
        if !(1..=MAX_ARCHIVE_AXIS).contains(&width) || !(1..=MAX_ARCHIVE_AXIS).contains(&height) {
            return Err(ImportError::Stage("invalid collision grid size"));
        }
        let window = if width
            .checked_mul(height)
            .is_none_or(|n| n > MAX_COURSE_CELLS)
        {
            let size = CELL_SIZE as usize;
            let min = (usize::from(area.x) / size, usize::from(area.y) / size);
            let max = (
                (usize::from(area.x) + usize::from(area.width)).div_ceil(size),
                (usize::from(area.y) + usize::from(area.height)).div_ceil(size),
            );
            Some(
                GridWindow::focused(
                    import.grid_size,
                    min,
                    max,
                    (usize::from(start.x), usize::from(start.y)),
                )
                .ok_or(ImportError::Stage("entry is outside the collision extent"))?,
            )
        } else {
            None
        };
        for tile in collision {
            let (x, y) = (usize::from(tile.x), usize::from(tile.y));
            let (right, top) = (x + usize::from(tile.width), y + usize::from(tile.height));
            if right > width || top > height {
                return Err(ImportError::Stage("placement exceeds collision grid"));
            }
            if let Some(window) = window {
                let (left, bottom) = window.origin();
                let (columns, rows) = window.dimensions();
                if right <= left || top <= bottom || x >= left + columns || y >= bottom + rows {
                    continue;
                }
            }
            let object = import
                .tilesets
                .get(tile.tileset())
                .and_then(Option::as_ref)
                .and_then(|set| set.objects.get(usize::from(tile.object())));
            let object = object.ok_or(ImportError::Stage(
                "collision placement references an unavailable tile object",
            ))?;
            let mut tiles = object.rows.iter().flat_map(|row| &row.tiles);
            if tiles.clone().next().is_none()
                || tiles.any(|tile| {
                    import.tilesets[usize::from(tile.slot())]
                        .as_ref()
                        .is_none_or(|set| usize::from(tile.tile) >= set.collision.len())
                })
            {
                return Err(ImportError::Stage(
                    "collision object references an unavailable tile",
                ));
            }
        }
        let mut grid = if let Some(window) = window {
            CollisionGrid::with_window(window)
        } else {
            CollisionGrid::new(width, height)
        };
        grid.apply_layer(collision, import.tilesets, behaviors);
        if !grid.contains(usize::from(start.x), usize::from(start.y)) {
            return Err(ImportError::Stage("entry is outside the collision extent"));
        }
        engine
            .register_course_with_layer(
                id,
                CourseSpec {
                    stage: file,
                    profiles: import.profiles,
                    grid,
                    spawn,
                    time_limit: import.time_limit,
                    environment: import.environment,
                    normal_goal: import.normal_goal,
                    secret_goal: import.secret_goal,
                    star_coins: import.star_coins,
                },
                import.collision_layer,
                show_unmapped_markers,
            )
            .map_err(ImportError::Engine)?;
        engine
            .register_course_features(id, features)
            .map_err(ImportError::Engine)
    }
}

/// Load just the authored collision table and object commands. Procedural
/// frame rendering does not consume texture or animation members.
pub fn load_collision_tileset(name: &str, bytes: Vec<u8>) -> Result<Tileset, ImportError> {
    if name.is_empty() {
        return Err(ImportError::Stage("course does not name this tileset slot"));
    }
    let mut members = archive_files(bytes).map_err(ImportError::File)?;
    let mut take_member = |path: String| {
        let index = members
            .iter()
            .position(|(member, _)| member.trim_start_matches("./") == path)
            .ok_or_else(|| {
                ImportError::File(game_files::Error(format!("missing tileset member {path}")))
            })?;
        Ok::<_, ImportError>(members.remove(index).1)
    };
    let collision = parse_collision(&take_member(format!("BG_chk/d_bgchk_{name}.bin"))?)
        .map_err(ImportError::File)?;
    let header = take_member(format!("BG_unt/{name}_hd.bin"))?;
    let commands = take_member(format!("BG_unt/{name}.bin"))?;
    let objects = parse_objects(&header, &commands).map_err(ImportError::File)?;
    Ok(Tileset {
        collision,
        objects,
        texture: Vec::new(),
        animations: Vec::new(),
        other: members.into_iter().map(|(path, _)| path).collect(),
    })
}

/// Boot with the header-selected regular slot highlighted in the save menu.
pub fn boot_from_save(
    bytes: &[u8],
    graph: CourseUnlockGraph,
    campaign: Option<Campaign>,
) -> Result<NativeEngine, ImportError> {
    let save = native_runtime::SaveSession::parse(bytes).map_err(ImportError::File)?;
    boot_validated_save(save, graph, campaign)
}

/// Recover a corrupt input using a separate, validated backup without mutating either file.
pub fn boot_from_save_with_backup(
    bytes: &[u8],
    backup: &[u8],
    graph: CourseUnlockGraph,
    campaign: Option<Campaign>,
) -> Result<(NativeEngine, bool), ImportError> {
    let (save, recovered) =
        native_runtime::SaveSession::recover(bytes, backup).map_err(ImportError::File)?;
    Ok((boot_validated_save(save, graph, campaign)?, recovered))
}

fn boot_validated_save(
    save: native_runtime::SaveSession,
    graph: CourseUnlockGraph,
    campaign: Option<Campaign>,
) -> Result<NativeEngine, ImportError> {
    let mut engine =
        NativeEngine::boot(&save.archive_bytes(), graph, campaign).map_err(ImportError::File)?;
    engine.state.screen.save_slot = save.selected_index() as u8;
    Ok(engine)
}

pub(crate) fn unmapped_markers(course: &CourseSpec) -> BTreeMap<u8, Vec<Sprite>> {
    let mut markers = BTreeMap::<u8, Vec<Sprite>>::new();
    for (index, object) in course.stage.course.objects.iter().enumerate() {
        if !course.profiles.contains_key(&object.kind) {
            let marker = Sprite {
                // Use a distinct range from the stage registry and player markers.
                actor: ActorId((1 << 63) | index as u64),
                position: Vec3 {
                    x: f32::from(object.x) * COURSE_CELL,
                    y: f32::from(object.y) * COURSE_CELL,
                    z: 0.0,
                },
                resource: u32::from(object.kind),
                layer: 0,
            };
            markers.entry(object.area).or_default().push(marker);
        }
    }
    markers
}

pub(crate) fn geometry(course: &CourseSpec, collision_layer: usize) -> Vec<Quad> {
    let mut quads = Vec::new();
    let quad = |x, y, width, height, visual: TileVisual| Quad {
        position: Vec3 { x, y, z: 0.0 },
        size: Vec3 {
            x: width,
            y: height,
            z: 0.0,
        },
        material: visual as u32,
    };
    for (layer, placements) in course.stage.layers.iter().enumerate().rev() {
        if layer == collision_layer {
            let (width, height) = course.grid.dimensions();
            let (left, bottom) = course.grid.origin();
            for y in bottom..bottom + height {
                for x in left..left + width {
                    let cell = course.grid.cell(x as i32, y as i32);
                    let visual = match (cell.kind, cell.slope) {
                        (_, Slope::RisingRight) => TileVisual::SlopeRight,
                        (_, Slope::RisingLeft) => TileVisual::SlopeLeft,
                        (_, Slope::CeilingRisingRight) => TileVisual::CeilingRight,
                        (_, Slope::CeilingRisingLeft) => TileVisual::CeilingLeft,
                        (TileKind::Solid | TileKind::Semisolid, _) => TileVisual::Solid,
                        (TileKind::Breakable, _) => TileVisual::Breakable,
                        (TileKind::Question, _) => TileVisual::Question,
                        (TileKind::Coin, _) => TileVisual::Coin,
                        (TileKind::Damage, _) => TileVisual::Hazard,
                        (TileKind::Pipe, _) => TileVisual::Conduit,
                        (TileKind::Ice, _) => TileVisual::Ice,
                        (TileKind::Water, _) => TileVisual::Water,
                        (TileKind::Empty, _) => continue,
                    };
                    quads.push(quad(
                        x as f32 * CELL_SIZE,
                        y as f32 * CELL_SIZE,
                        CELL_SIZE,
                        CELL_SIZE,
                        visual,
                    ));
                }
            }
            continue;
        }
        let visual = if layer < collision_layer {
            TileVisual::Foreground
        } else {
            TileVisual::Scenery
        };
        for placement in placements.iter().flatten() {
            quads.push(quad(
                f32::from(placement.x) * CELL_SIZE,
                f32::from(placement.y) * CELL_SIZE,
                f32::from(placement.width) * CELL_SIZE,
                f32::from(placement.height) * CELL_SIZE,
                visual,
            ));
        }
    }
    quads
}
