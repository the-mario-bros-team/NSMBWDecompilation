use super::support::*;
use game_files::{
    save::{CourseFlags, Save},
    tileset::{flag, Collision, Object, ObjectTile, Row, Tileset},
};
use native_engine::{
    rasterizer::{Framebuffer, Resolution, TileVisual},
    retail_bridge::{boot_from_save, CourseArchive, CourseImport, ImportError},
    NativeEngine,
};
use native_runtime::{
    render_list::Marker, Boss, BossKind, CourseUnlockGraph, Environment, ProfileId, Yoshi,
};
use native_ui::screens::{MenuAction, Screen};
use std::collections::BTreeMap;

fn be16(bytes: &mut [u8], index: usize, value: u16) {
    bytes[index..index + 2].copy_from_slice(&value.to_be_bytes());
}

fn stage_bytes() -> Vec<u8> {
    let mut blocks: [Vec<u8>; 14] = std::array::from_fn(|_| Vec::new());
    blocks[0] = vec![0; 128];
    blocks[0][..7].copy_from_slice(b"fixture");
    blocks[1] = vec![0; 20];
    blocks[1][16] = 1;
    blocks[6] = vec![0; 3 * 20];
    for (id, e) in blocks[6].as_chunks_mut::<20>().0.iter_mut().enumerate() {
        be16(e, 0, [4, 8, 10][id]);
        be16(e, 2, 2);
        e[8] = (id + 1) as u8;
        e[10] = u8::MAX;
        e[13] = if id == 0 { 1 } else { 2 };
        if id == 2 {
            e[9] = 2;
        }
    }
    blocks[7] = vec![0; 32];
    for (i, object) in blocks[7].as_chunks_mut::<16>().0.iter_mut().enumerate() {
        be16(object, 0, 7 + i as u16);
        be16(object, 2, 5 + i as u16);
        be16(object, 4, 3);
        object[12] = (i + 1) as u8;
    }
    blocks[7].extend([255; 4]);
    blocks[9] = vec![0; 48];
    for (i, area) in blocks[9].as_chunks_mut::<24>().0.iter_mut().enumerate() {
        be16(area, 4, 480);
        be16(area, 6, 256);
        area[12] = (i + 1) as u8;
    }
    let mut bytes = vec![0; 14 * 8];
    for (i, block) in blocks.into_iter().enumerate() {
        let offset = bytes.len() as u32;
        bytes[i * 8..i * 8 + 4].copy_from_slice(&offset.to_be_bytes());
        bytes[i * 8 + 4..i * 8 + 8].copy_from_slice(&(block.len() as u32).to_be_bytes());
        bytes.extend(block);
    }
    bytes
}

fn placements(entries: &[[u16; 5]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for &entry in entries {
        bytes.extend(entry.into_iter().flat_map(u16::to_be_bytes));
    }
    bytes.extend([255; 2]);
    bytes
}

fn u8_archive(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut names = b"\0course\0".to_vec();
    let offsets = files
        .iter()
        .map(|(name, _)| {
            let at = names.len() as u32;
            names.extend_from_slice(name.as_bytes());
            names.push(0);
            at
        })
        .collect::<Vec<_>>();
    let count = files.len() as u32 + 2;
    let size = 12 * count + names.len() as u32;
    let data_start = (32 + size).next_multiple_of(32);
    let mut bytes = Vec::new();
    for word in [
        0x55aa_382d,
        32,
        size,
        data_start,
        0,
        0,
        0,
        0,
        1 << 24,
        0,
        count,
        1 << 24 | 1,
        0,
        count,
    ] {
        bytes.extend_from_slice(&word.to_be_bytes());
    }
    let mut start = data_start;
    for ((_, data), index) in files.iter().zip(offsets) {
        for word in [index, start, data.len() as u32] {
            bytes.extend_from_slice(&word.to_be_bytes());
        }
        start += (data.len() as u32).next_multiple_of(32);
    }
    bytes.extend(names);
    bytes.resize(data_start as usize, 0);
    for (_, data) in files {
        bytes.extend_from_slice(data);
        bytes.resize(bytes.len().next_multiple_of(32), 0);
    }
    bytes
}

fn authored_archive() -> CourseArchive {
    CourseArchive::parse(u8_archive(&[
        ("course1.bin", stage_bytes()),
        ("course1_bgdatL0.bin", placements(&[[0, 2, 5, 2, 1]])),
        (
            "course1_bgdatL1.bin",
            placements(&[[0, 0, 0, 30, 1], [1, 12, 1, 1, 1]]),
        ),
        ("course1_bgdatL2.bin", placements(&[[0, 0, 3, 6, 2]])),
        ("course2.bin", stage_bytes()),
    ]))
    .unwrap()
}

fn tilesets() -> [Option<Tileset>; 4] {
    let object = |tile, marker| Object {
        width: 1,
        height: 1,
        rows: vec![Row {
            marker,
            tiles: vec![ObjectTile {
                control: 3,
                tile,
                unk_2: 0,
            }],
        }],
    };
    [
        Some(Tileset {
            collision: vec![
                Collision {
                    flags: flag::SOLID_MASK & !flag::BREAKABLE_BLOCK,
                    unk_4: [0; 4],
                },
                Collision {
                    flags: flag::FLOOR_SLOPE,
                    unk_4: [0; 4],
                },
            ],
            objects: vec![object(0, None), object(1, Some(0x80))],
            texture: Vec::new(),
            animations: Vec::new(),
            other: Vec::new(),
        }),
        None,
        None,
        None,
    ]
}

fn rules(sets: &[Option<Tileset>; 4]) -> CourseImport<'_> {
    CourseImport {
        file_number: 1,
        entrance: None,
        profiles: BTreeMap::from([(7, ProfileId(29)), (8, ProfileId(30))]),
        tilesets: sets,
        collision_layer: 1,
        grid_size: (32, 16),
        time_limit: 300,
        environment: Environment::default(),
        normal_goal: region(500.0, 510.0),
        secret_goal: None,
        star_coins: [None; 3],
    }
}

fn registered() -> NativeEngine {
    let mut engine = engine();
    authored_archive()
        .register(&mut engine, course(0, 0), rules(&tilesets()))
        .unwrap();
    engine
}

#[test]
fn archive_keeps_all_files_zones_entrances_and_layer_records() {
    let archive = authored_archive();
    assert_eq!(
        archive
            .files()
            .iter()
            .map(|file| file.number)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    let file = &archive.files()[0];
    assert_eq!(file.course.areas.len(), 2);
    assert_eq!(file.course.entrances.len(), 3);
    assert_eq!(file.layers[0].as_ref().unwrap()[0].y, 5);
    assert_eq!(file.layers[1].as_ref().unwrap()[1].object(), 1);
    assert_eq!(file.layers[2].as_ref().unwrap()[0].width, 6);
}

#[test]
fn rejects_bad_archive_without_attempting_to_enter_a_course() {
    assert!(matches!(
        CourseArchive::parse(vec![1, 2, 3]),
        Err(ImportError::File(_))
    ));
}

#[test]
fn rejects_valid_archive_without_a_course_member() {
    assert!(matches!(
        CourseArchive::parse(u8_archive(&[("notes", vec![0])])),
        Err(ImportError::Stage("archive contains no course files"))
    ));
}

#[test]
fn rejects_course_records_that_run_outside_the_member() {
    let mut bad = stage_bytes();
    bad[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(matches!(
        CourseArchive::parse(u8_archive(&[("course1.bin", bad)])),
        Err(ImportError::File(_))
    ));
}

#[test]
fn refuses_missing_file_or_entrance_without_registering_partial_data() {
    let archive = authored_archive();
    let mut engine = engine();
    let sets = tilesets();
    let mut options = rules(&sets);
    options.file_number = 3;
    assert!(matches!(
        archive.register(&mut engine, course(0, 1), options),
        Err(ImportError::Stage("course file is missing"))
    ));
    let mut options = rules(&sets);
    options.entrance = Some(9);
    assert!(matches!(
        archive.register(&mut engine, course(0, 1), options),
        Err(ImportError::Stage("entry entrance is missing"))
    ));
    assert_eq!(engine.selected_course(), None);
}

#[test]
fn refuses_cross_file_destination_as_a_spawn_entrance() {
    let sets = tilesets();
    let mut options = rules(&sets);
    options.entrance = Some(3);
    assert!(matches!(
        authored_archive().register(&mut engine(), course(0, 1), options),
        Err(ImportError::Stage(
            "entry entrance must spawn in a zone of this file"
        ))
    ));
}

#[test]
fn rejects_invalid_or_undersized_collision_grids() {
    let sets = tilesets();
    let mut options = rules(&sets);
    options.grid_size = (usize::MAX, usize::MAX);
    assert!(matches!(
        authored_archive().register(&mut engine(), course(0, 1), options),
        Err(ImportError::Stage("invalid collision grid size"))
    ));
    let mut options = rules(&sets);
    options.grid_size = (8, 8);
    assert!(matches!(
        authored_archive().register(&mut engine(), course(0, 1), options),
        Err(ImportError::Stage("placement exceeds collision grid"))
    ));
}

#[test]
fn rejects_missing_collision_objects_instead_of_creating_empty_floor() {
    let sets = [None, None, None, None];
    assert!(matches!(
        authored_archive().register(&mut engine(), course(0, 1), rules(&sets)),
        Err(ImportError::Stage(
            "collision placement references an unavailable tile object"
        ))
    ));
}

#[test]
fn rejects_unavailable_collision_tiles_in_an_existing_object() {
    let mut sets = tilesets();
    sets[0].as_mut().unwrap().collision.clear();
    assert!(matches!(
        authored_archive().register(&mut engine(), course(0, 1), rules(&sets)),
        Err(ImportError::Stage(
            "collision object references an unavailable tile"
        ))
    ));
}

#[test]
fn selected_entry_uses_its_zone_and_only_spawns_its_actors() {
    let mut engine = engine();
    let sets = tilesets();
    let mut options = rules(&sets);
    options.file_number = 2;
    options.entrance = Some(2);
    authored_archive()
        .register(&mut engine, course(0, 0), options)
        .unwrap();
    map(&mut engine, 1);
    let entry = menu(&mut engine, MenuAction::Confirm);
    let stage = engine.session().active_stage().unwrap();
    assert_eq!(stage.file_number, 2);
    assert_eq!(stage.current_area(), 2);
    assert_eq!(engine.session().players[0].position.x, 128.0);
    let world = entry.world.unwrap();
    assert!(world.sprites.iter().any(|sprite| sprite.resource == 30));
    assert!(!world.sprites.iter().any(|sprite| sprite.resource == 29));
}

#[test]
fn imported_floor_and_slopes_become_visible_native_geometry() {
    let mut engine = registered();
    map(&mut engine, 1);
    let first = menu(&mut engine, MenuAction::Confirm);
    let world = first.world.unwrap();
    for kind in [
        TileVisual::Solid,
        TileVisual::SlopeRight,
        TileVisual::Scenery,
        TileVisual::Foreground,
    ] {
        assert!(world.tiles.iter().any(|tile| tile.material == kind as u32));
    }
    for _ in 0..40 {
        frame(&mut engine);
    }
    assert_eq!(engine.session().players[0].position.y, 28.0);
}

#[test]
fn stage_camera_tracks_the_player_and_dynamic_markers_are_emitted() {
    let mut engine = registered();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    let companion = Yoshi {
        position: point(70.0, 34.0),
        ..Yoshi::default()
    };
    let mut boss = Boss::new(BossKind::Bowser);
    boss.position = point(125.0, 42.0);
    engine.attach_companion(companion).unwrap();
    engine.attach_boss(boss).unwrap();
    let world = right(&mut engine).world.unwrap();
    assert_eq!(world.camera.x, engine.session().players[0].position.x);
    assert!(world.camera.x > 64.0);
    for marker in [Marker::Player, Marker::Companion, Marker::Boss] {
        assert!(world
            .sprites
            .iter()
            .any(|sprite| sprite.resource == marker as u32));
    }
}

#[test]
fn save_bridge_validates_crc_and_reuses_the_header_selected_slot() {
    let mut save = Save::parse(&valid_save()).unwrap();
    save.header.selected_file = 2;
    save.regular[2].lives[0] = 8;
    let mut bytes = save.to_bytes();
    let mut engine = boot_from_save(&bytes, CourseUnlockGraph::default(), None).unwrap();
    assert_eq!(engine.screen().save_slot, 2);
    map(&mut engine, 1);
    assert_eq!(engine.session().save_slot().lives[0], 8);
    bytes[16] ^= 1;
    assert!(matches!(
        boot_from_save(&bytes, CourseUnlockGraph::default(), None),
        Err(ImportError::File(_))
    ));
}

#[test]
fn imported_course_commits_a_save_that_reloads_through_the_bridge() {
    let sets = tilesets();
    let mut options = rules(&sets);
    options.normal_goal = region(62.0, 80.0);
    options.star_coins[0] = Some(region(62.0, 80.0));
    let mut engine = engine();
    authored_archive()
        .register(&mut engine, course(0, 0), options)
        .unwrap();
    map(&mut engine, 1);
    let clear = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(clear.screen, Screen::CourseClear);
    let mut reload = boot_from_save(
        &clear.committed_save.unwrap(),
        CourseUnlockGraph::default(),
        None,
    )
    .unwrap();
    map(&mut reload, 1);
    let flags = reload.session().save_slot().courses[0][0];
    assert_ne!(flags.0 & CourseFlags::NORMAL_EXIT, 0);
    assert_eq!(flags.star_coins(), 1);
}

#[test]
fn authored_archive_runs_180_ticks_with_pixels_pcm_and_hud() {
    let mut engine = registered();
    engine.set_bgm(Some(stream(0x32)), 0);
    map(&mut engine, 1);
    let entry = menu(&mut engine, MenuAction::Confirm);
    let mut output = Framebuffer::new(Resolution::R640x360);
    output.render(&entry);
    let beginning = output.pixel_digest();
    for _ in 1..179 {
        let intermediate = frame(&mut engine);
        assert_eq!(intermediate.screen, Screen::Stage);
        assert_eq!(intermediate.pcm.len(), 800);
    }
    let last = frame(&mut engine);
    output.render(&last);
    assert_eq!(last.world.unwrap().tick, 180);
    assert_ne!(output.pixel_digest(), beginning);
    assert!(output
        .rgba()
        .as_chunks::<4>()
        .0
        .contains(&[60, 109, 83, 255]));
    assert!(last.pcm.iter().any(|sample| *sample != [0; 2]));
    assert!(last.ui.texts.iter().any(|line| line.text == "TIME 297"));
}

#[test]
fn imported_geometry_and_pixel_digest_survive_snapshot_restore() {
    let mut original = registered();
    map(&mut original, 1);
    menu(&mut original, MenuAction::Confirm);
    right(&mut original);
    let mut restored = NativeEngine::from_snapshot(&original.snapshot()).unwrap();
    let mut a = Framebuffer::new(Resolution::R854x480);
    let mut b = Framebuffer::new(Resolution::R854x480);
    let (left, right) = (right(&mut original), right(&mut restored));
    a.render(&left);
    b.render(&right);
    assert_eq!(a, b);
    assert_eq!(a.pixel_digest(), b.pixel_digest());
}
