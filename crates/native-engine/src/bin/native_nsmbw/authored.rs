use super::{
    actor_audit::ActorBindings,
    demo,
    options::{goal_region, ArchiveOptions},
};
use game_files::course::StageFile;
use native_engine::{
    retail_bridge::{boot_from_save, load_collision_tileset, CourseArchive, CourseImport},
    NativeEngine,
};
use native_runtime::{
    stage::AreaLink, tile_collision::CELL_SIZE, CourseId, CourseUnlockGraph, Environment,
    TransitionKind,
};
use std::{error::Error, fs};

pub(super) fn boot(
    options: &ArchiveOptions,
    slot: Option<u8>,
    players: u8,
    bindings: ActorBindings,
) -> Result<NativeEngine, Box<dyn Error>> {
    let archive = CourseArchive::parse(fs::read(&options.path)?)?;
    let file = match options.file {
        Some(number) => archive.files().iter().find(|file| file.number == number),
        None => archive.files().iter().min_by_key(|file| file.number),
    }
    .ok_or("course file is missing")?;
    let mut tilesets = [None, None, None, None];
    for (slot, path) in options.tilesets.iter().enumerate() {
        if let Some(path) = path {
            let name = std::str::from_utf8(file.course.tileset(slot))
                .map_err(|_| "tileset name must be UTF-8")?;
            tilesets[slot] = Some(load_collision_tileset(name, fs::read(path)?)?);
        }
    }
    let save = options
        .save_in
        .as_ref()
        .map(fs::read)
        .transpose()?
        .unwrap_or_else(demo::blank_save);
    let mut engine = boot_from_save(&save, CourseUnlockGraph::default(), None)?;
    engine.configure_start(slot, players)?;
    let profiles = file
        .course
        .objects
        .iter()
        .filter_map(|object| {
            bindings
                .profile(object.kind)
                .map(|profile| (object.kind, profile))
        })
        .collect();
    let dimensions = grid_size(file);
    let goal = options.goal.unwrap_or_else(|| {
        demo::zone(
            (dimensions.0 as f32 + 1.0) * CELL_SIZE,
            0.0,
            CELL_SIZE,
            CELL_SIZE,
        )
    });
    let id = CourseId {
        world: 0,
        course: 0,
    };
    let import = CourseImport {
        file_number: file.number,
        entrance: options.entrance,
        profiles,
        tilesets: &tilesets,
        collision_layer: 1,
        grid_size: dimensions,
        time_limit: 180,
        environment: Environment::default(),
        normal_goal: goal,
        secret_goal: None,
        star_coins: [None; 3],
    };
    if bindings.uses_explicit_aliases() {
        archive.register_with_unmapped_markers(&mut engine, id, import)?;
    } else {
        archive.register(&mut engine, id, import)?;
    }
    if !bindings.rules.is_empty() {
        engine.register_actor_rules(id, bindings.rules)?;
    }
    if let Some(path) = &options.area_links {
        engine.register_area_links(id, parse_links(&fs::read_to_string(path)?)?)?;
    }
    demo::add_effects(&mut engine);
    demo::enter_first_course(&mut engine)?;
    Ok(engine)
}

fn parse_links(manifest: &str) -> Result<Vec<AreaLink>, String> {
    let mut links = Vec::new();
    for (index, line) in manifest.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default();
        let fields: Vec<_> = line.split_ascii_whitespace().collect();
        let fail = || {
            format!(
                "invalid area link at line {} (expected AREA pipe|door ENTRANCE X,Y,W,H)",
                index + 1
            )
        };
        match fields.as_slice() {
            [] => {}
            [area, kind, target, rect] => {
                let kind = match *kind {
                    "pipe" => TransitionKind::Pipe,
                    "door" => TransitionKind::Door,
                    _ => return Err(fail()),
                };
                links.push(AreaLink {
                    source_area: area.parse().map_err(|_| fail())?,
                    entrance: target.parse().map_err(|_| fail())?,
                    trigger: goal_region((*rect).into()).map_err(|_| fail())?,
                    kind,
                });
            }
            _ => return Err(fail()),
        }
    }
    Ok(links)
}

fn grid_size(file: &StageFile) -> (usize, usize) {
    let (mut columns, mut rows) = (32usize, 32usize);
    for tile in file.layers[1].iter().flatten() {
        columns = columns.max(usize::from(tile.x) + usize::from(tile.width) + 1);
        rows = rows.max(usize::from(tile.y) + usize::from(tile.height) + 1);
    }
    for area in &file.course.areas {
        let extent =
            |start, size| ((f32::from(start) + f32::from(size)) / CELL_SIZE).ceil() as usize + 1;
        columns = columns.max(extent(area.x, area.width));
        rows = rows.max(extent(area.y, area.height));
    }
    for entry in &file.course.entrances {
        columns = columns.max(usize::from(entry.x) + 2);
        rows = rows.max(usize::from(entry.y) + 2);
    }
    (columns, rows)
}
