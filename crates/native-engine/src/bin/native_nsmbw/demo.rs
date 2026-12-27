use game_files::course::{Area, Course, Entrance, Object, Settings, StageFile};
use native_audio::PcmVoice;
use native_engine::{Command, CourseSpec, NativeEngine};
use native_runtime::{
    Aabb, AudioCue, CollisionGrid, CourseId, CourseUnlockGraph, Environment, Input, ProfileId,
    TileCell, TileKind, Vec3,
};
use native_ui::screens::MenuAction;
use std::{collections::BTreeMap, error::Error};

pub(super) fn boot(
    slot: Option<u8>,
    players: u8,
    boss: bool,
) -> Result<NativeEngine, Box<dyn Error>> {
    let mut save = game_files::save::Save::parse(&blank_save())?;
    let mut spec = training_course();
    if boss {
        for profile in &mut save.regular {
            profile
                .player_modes
                .fill(game_files::save::Powerup::Fire as u8);
        }
        spec.normal_goal = zone(186.0, 0.0, 25.0, 100.0);
    }
    let mut engine = NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None)?;
    engine.configure_start(slot, players)?;
    let id = CourseId {
        world: 0,
        course: 0,
    };
    engine.register_course(id, spec)?;
    if boss {
        engine.register_arena(
            id,
            native_engine::ArenaSpec {
                kind: native_runtime::encounter::ArenaKind::BridgeKeeper,
                body: zone(102.0, 12.0, 22.0, 38.0),
                objective: zone(143.0, 0.0, 18.0, 80.0),
                bridge: Some(native_engine::BridgeSpan {
                    row: 0,
                    first: 6,
                    last: 7,
                }),
            },
        )?;
    }
    add_effects(&mut engine);
    enter_first_course(&mut engine)?;
    Ok(engine)
}

pub(super) fn add_effects(engine: &mut NativeEngine) {
    for (cue, level, length, pan) in [
        (AudioCue::Jump, 3600, 2700, 50),
        (AudioCue::Coin, 4100, 1800, 80),
        (AudioCue::Goal, 4800, 4500, 64),
        (AudioCue::HurryUp, 2100, 3600, 64),
        (AudioCue::Stomp, 3100, 900, 64),
        (AudioCue::Checkpoint, 3900, 1300, 64),
        (AudioCue::AreaChange, 1900, 900, 50),
        (AudioCue::PowerUp, 2600, 1200, 74),
    ] {
        let voice = PcmVoice::new(pulse(level, length), 48_000, false, 4, pan);
        if matches!(cue, AudioCue::Jump | AudioCue::Stomp) {
            engine.set_spatial_sound(cue, voice, 320);
        } else {
            engine.set_sound(cue, voice);
        }
    }
}

pub(super) fn enter_first_course(
    engine: &mut NativeEngine,
) -> Result<(), native_engine::EngineError> {
    for _ in 0..5 {
        engine.tick(Some(Command::Menu(MenuAction::Confirm)), &[])?;
    }
    Ok(())
}

/// Short, decaying impacts. These are effects, with no melody or music bed.
pub(super) fn pulse(level: i32, length: usize) -> Vec<i16> {
    let count = length as i32;
    (0..count)
        .map(|index| {
            let envelope = level * (count - index) / count;
            let sign = if (index / (13 + index / 180)) & 1 == 0 {
                1
            } else {
                -1
            };
            (sign * envelope) as i16
        })
        .collect()
}

pub(super) fn default_input(tick: usize) -> Input {
    Input {
        right: true,
        jump: tick == 0,
        jump_held: tick == 0,
        ..Input::default()
    }
}

fn point(x: f32, y: f32) -> Vec3 {
    Vec3 { x, y, z: 0.0 }
}

pub(super) fn zone(x: f32, y: f32, width: f32, height: f32) -> Aabb {
    Aabb {
        min: Vec3 {
            z: -1.0,
            ..point(x, y)
        },
        max: Vec3 {
            z: 1.0,
            ..point(x + width, y + height)
        },
    }
}

pub(super) fn training_course() -> CourseSpec {
    // A new straight training course with optional elevated pickups.
    let mut grid = CollisionGrid::new(48, 20);
    let floor = TileCell {
        flags: 1,
        kind: TileKind::Solid,
        ..TileCell::default()
    };
    for column in 0..48 {
        grid.set(column, 0, floor);
    }
    for column in 11..15 {
        grid.set(
            column,
            5,
            TileCell {
                flags: game_files::tileset::flag::BREAKABLE_BLOCK,
                kind: TileKind::Breakable,
                ..TileCell::default()
            },
        );
    }
    for column in [6, 8, 16, 18] {
        grid.set(
            column,
            1,
            TileCell {
                kind: TileKind::Coin,
                ..TileCell::default()
            },
        );
    }

    CourseSpec {
        stage: StageFile {
            number: 1,
            course: Course {
                tilesets: [[0; 0x20]; 4],
                settings: Settings {
                    unk_0: [0; 16],
                    start_entrance: 1,
                    unk_11: [0; 3],
                },
                scroll_limits: vec![],
                block3: vec![],
                backgrounds_a: vec![],
                backgrounds_b: vec![],
                entrances: vec![Entrance {
                    x: 4,
                    y: 2,
                    unk_4: [0; 4],
                    id: 1,
                    dest_file: 0,
                    dest_entrance: u8::MAX,
                    kind: 0,
                    unk_c: 0,
                    area: 1,
                    unk_e: 0,
                    unk_f: 0,
                    flags: 0,
                    unk_12: [0; 2],
                }],
                objects: [9, 17, 23]
                    .into_iter()
                    .map(|x| Object {
                        kind: 1,
                        x,
                        y: 4,
                        unk_6: [0; 6],
                        area: 1,
                        unk_d: [0; 3],
                    })
                    .collect(),
                object_kinds: vec![],
                areas: vec![Area {
                    x: 0,
                    y: 0,
                    width: 768,
                    height: 320,
                    color_obj: 0,
                    unk_a: 0,
                    id: 1,
                    unk_d: 0,
                    zoom_type: 0,
                    zoom_id: 0,
                    zoom_change: 0,
                    mask_no: 0,
                    background_a: 0,
                    background_b: 0,
                    direction: 0,
                    unk_15: 0,
                    bgm: 0,
                    bgm_mode: 0,
                }],
                block10: vec![],
                scroll_areas: vec![],
                runs: vec![],
                nodes: vec![],
            },
            layers: [None, None, None],
        },
        profiles: BTreeMap::from([(1, ProfileId(5))]),
        grid,
        spawn: point(64.0, 28.0),
        time_limit: 180,
        environment: Environment::default(),
        normal_goal: zone(320.0, 0.0, 20.0, 128.0),
        secret_goal: None,
        star_coins: [
            Some(zone(103.0, 0.0, 26.0, 160.0)),
            Some(zone(186.0, 32.0, 24.0, 65.0)),
            Some(zone(280.0, 0.0, 20.0, 160.0)),
        ],
    }
}

pub(super) fn blank_save() -> Vec<u8> {
    native_runtime::SaveSession::empty_image()
}
