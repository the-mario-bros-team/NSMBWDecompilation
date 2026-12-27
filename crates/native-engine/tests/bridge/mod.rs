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

#[path = "../support/archive_fixture.rs"]
mod archive_fixture;
use archive_fixture::{placements, stage_bytes};

fn u8_archive(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    archive_fixture::pack(&[("course", files)])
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

#[test]
fn authored_archive_installs_an_entry_checkpoint_before_first_tick() {
    use native_runtime::course_play::{CheckpointSpec, CourseFeatures};
    let mut engine = engine();
    authored_archive()
        .register_with_features(
            &mut engine,
            course(0, 0),
            rules(&tilesets()),
            CourseFeatures {
                checkpoint: Some(CheckpointSpec {
                    trigger: region(55.0, 75.0),
                    respawn: point(72.0, 54.0),
                }),
                ..CourseFeatures::default()
            },
        )
        .unwrap();
    map(&mut engine, 1);
    let entry = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(entry.screen, Screen::Stage);
    assert!(engine.session().checkpoint_active());
    assert!(entry
        .world
        .unwrap()
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::CheckpointActive as u32));
}

#[test]
fn invalid_authored_features_do_not_register_the_archive() {
    use native_runtime::course_play::{AssistStep, CourseFeatures};
    let mut engine = engine();
    let result = authored_archive().register_with_features(
        &mut engine,
        course(0, 0),
        rules(&tilesets()),
        CourseFeatures {
            assist: vec![AssistStep {
                frames: 0,
                direction: 0,
                jump: false,
            }],
            ..CourseFeatures::default()
        },
    );
    assert!(matches!(
        result,
        Err(ImportError::Stage("invalid assist step"))
    ));
    assert_eq!(engine.selected_course(), None);
}

#[test]
fn authored_entrance_bounds_also_clamp_multiplayer_camera() {
    let mut engine = engine();
    let archive = authored_archive();
    let sets = tilesets();
    let mut import = rules(&sets);
    import.entrance = Some(2);
    let zone = archive.files()[0]
        .course
        .areas
        .iter()
        .find(|zone| zone.id == 2)
        .unwrap();
    archive.register(&mut engine, course(0, 0), import).unwrap();
    map(&mut engine, 2);
    let output = menu(&mut engine, MenuAction::Confirm);
    let camera = output.world.unwrap().camera;
    let team = engine.session().multiplayer.as_ref().unwrap();
    assert_eq!(
        team.camera.max,
        point(
            f32::from(zone.x) + f32::from(zone.width),
            f32::from(zone.y) + f32::from(zone.height)
        )
    );
    assert!((f32::from(zone.x)..=f32::from(zone.x) + f32::from(zone.width)).contains(&camera.x));
    assert!((f32::from(zone.y)..=f32::from(zone.y) + f32::from(zone.height)).contains(&camera.y));
}

fn wide_archive(origin: (u16, u16), extra: Option<[u16; 5]>) -> CourseArchive {
    let (x, y) = origin;
    let mut layers = vec![[0, x, y, 320, 1], [1, x + 10, y + 1, 1, 1]];
    layers.extend(extra);
    CourseArchive::parse(u8_archive(&[
        ("course1.bin", archive_fixture::wide_stage_bytes(origin)),
        ("course1_bgdatL1.bin", placements(&layers)),
    ]))
    .unwrap()
}

fn limited_archive(origin: (u16, u16), entrance: u8) -> NativeEngine {
    let mut game = engine();
    let sets = tilesets();
    let mut import = rules(&sets);
    import.grid_size = (usize::from(origin.0) + 320, usize::from(origin.1) + 48);
    import.entrance = Some(entrance);
    wide_archive(origin, None)
        .register(&mut game, course(0, 0), import)
        .unwrap();
    map(&mut game, 1);
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    game
}

#[test]
fn wide_low_origin_archive_keeps_all_320_columns() {
    let game = limited_archive((0, 0), 1);
    let grid = game.session().collision_grid();
    assert_eq!(grid.origin(), (0, 0));
    assert_eq!(grid.dimensions(), (320, 48));
    assert!(grid.contains(319, 47));
}

#[test]
fn distant_origin_archive_allocates_only_the_entry_zone() {
    let game = limited_archive((3000, 3000), 1);
    let grid = game.session().collision_grid();
    assert_eq!(grid.origin(), (3000, 3000));
    assert_eq!(grid.dimensions(), (160, 48));
    assert_eq!(grid.cell(3001, 3000).kind, native_runtime::TileKind::Solid);
    assert_eq!(grid.cell(3001, 3001).kind, native_runtime::TileKind::Empty);
}

#[test]
fn alternate_entrance_focuses_the_second_world_space_zone() {
    let game = limited_archive((3000, 3000), 2);
    let session = game.session();
    assert_eq!(session.active_stage().unwrap().current_area(), 2);
    assert_eq!(session.collision_grid().origin(), (3160, 3000));
    assert_eq!(session.players[0].position.x, 3166.0 * 16.0);
}

#[test]
fn local_course_actors_use_the_original_world_coordinates() {
    let mut game = limited_archive((3000, 3000), 2);
    let frame = frame(&mut game).world.unwrap();
    assert!(frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == 30 && sprite.position.x == 3169.0 * 16.0));
    assert!(!frame.sprites.iter().any(|sprite| sprite.resource == 29));
}

#[test]
fn focused_window_supports_floor_contact_and_native_movement() {
    let mut game = limited_archive((3000, 3000), 2);
    let start = game.session().players[0].position;
    for _ in 0..48 {
        right(&mut game);
    }
    let player = &game.session().players[0];
    assert!(player.position.x > start.x + 100.0);
    assert_eq!(player.feet().y, 3001.0 * 16.0);
    assert_eq!(player.motion, native_runtime::player::Motion::Grounded);
}

#[test]
fn translated_quads_keep_the_slope_at_its_world_x() {
    let mut game = limited_archive((3000, 3000), 1);
    let output = frame(&mut game).world.unwrap();
    assert!(output.tiles.iter().any(|tile| {
        tile.material == TileVisual::SlopeRight as u32 && tile.position.x == 3010.0 * 16.0
    }));
    assert!(output
        .tiles
        .iter()
        .all(|tile| tile.position.x >= 3000.0 * 16.0));
}

#[test]
fn focused_camera_follows_players_without_returning_to_global_zero() {
    let mut game = limited_archive((3000, 3000), 2);
    let first = frame(&mut game).world.unwrap().camera.x;
    let mut last = first;
    for _ in 0..24 {
        last = right(&mut game).world.unwrap().camera.x;
    }
    assert!(first >= 3160.0 * 16.0);
    assert!(last > first);
}

#[test]
fn distant_unused_placement_does_not_require_its_tileset() {
    let archive = wide_archive((3000, 3000), Some([0x1000, 3310, 3004, 2, 1]));
    let sets = tilesets();
    let mut import = rules(&sets);
    import.grid_size = (3320, 3048);
    archive
        .register(&mut engine(), course(0, 0), import)
        .unwrap();

    let mut import = rules(&sets);
    import.grid_size = (3320, 3048);
    import.entrance = Some(2);
    assert!(matches!(
        archive.register(&mut engine(), course(0, 0), import),
        Err(ImportError::Stage(
            "collision placement references an unavailable tile object"
        ))
    ));
}

#[test]
fn focused_course_rejects_a_grid_extent_that_excludes_the_entrance() {
    let archive = wide_archive((3000, 3000), None);
    let sets = tilesets();
    let mut import = rules(&sets);
    import.grid_size = (3110, 3048);
    import.entrance = Some(2);
    assert!(matches!(
        archive.register(&mut engine(), course(0, 0), import),
        Err(ImportError::Stage("entry is outside the collision extent"))
    ));
}

#[test]
fn focused_collision_and_render_replay_after_engine_snapshot() {
    let mut original = limited_archive((3000, 3000), 2);
    for _ in 0..12 {
        right(&mut original);
    }
    let mut restored = NativeEngine::from_snapshot(&original.snapshot()).unwrap();
    for _ in 0..24 {
        assert_eq!(
            right(&mut original).digests(),
            right(&mut restored).digests()
        );
    }
    assert_eq!(original.session().snapshot(), restored.session().snapshot());
}

#[test]
fn authored_profile_rule_runs_through_normal_stage_entry() {
    use native_runtime::authored_actors::ActorBehavior;
    let mut game = engine();
    let id = course(0, 0);
    let mut course = spec(region(200.0, 220.0));
    course.stage.course.objects[0].y = 2;
    game.register_course(id, course).unwrap();
    game.register_actor_rules(id, BTreeMap::from([(ProfileId(19), ActorBehavior::Pickup)]))
        .unwrap();
    map(&mut game, 1);
    let entry = menu(&mut game, MenuAction::Confirm);
    assert_eq!(entry.screen, Screen::Stage);
    assert_eq!(game.session().hud.coins, 1);
    assert!(entry
        .cues
        .iter()
        .any(|&(_, cue)| cue == native_runtime::AudioCue::Coin));
    frame(&mut game);
    assert_eq!(game.session().hud.coins, 1);
}

#[test]
fn authored_profiles_remain_marker_only_in_competitive_modes() {
    use native_runtime::authored_actors::ActorBehavior;
    let mut game = engine();
    let id = course(0, 0);
    let mut course = spec(region(200.0, 220.0));
    course.stage.course.objects[0].y = 2;
    game.register_course(id, course).unwrap();
    game.register_actor_rules(id, BTreeMap::from([(ProfileId(19), ActorBehavior::Pickup)]))
        .unwrap();
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Next);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Next);
    menu(&mut game, MenuAction::Confirm);
    let stage = menu(&mut game, MenuAction::Confirm);
    assert_eq!(game.session().hud.coins, 0);
    assert!(stage
        .world
        .unwrap()
        .sprites
        .iter()
        .any(|sprite| sprite.resource == 19));
}

#[test]
fn authored_profile_rules_require_a_registered_course() {
    let mut game = engine();
    assert!(matches!(
        game.register_actor_rules(course(0, 0), Default::default()),
        Err(native_engine::EngineError::UnknownCourse(_))
    ));
}

#[test]
fn unmapped_sprite_remains_a_marker_when_its_number_matches_a_bound_profile() {
    use native_runtime::authored_actors::ActorBehavior;

    let mut bytes = stage_bytes();
    let offset = u32::from_be_bytes(bytes[56..60].try_into().unwrap()) as usize;
    for object in bytes[offset..offset + 32].as_chunks_mut::<16>().0 {
        object[2..4].copy_from_slice(&4_u16.to_be_bytes());
        object[4..6].copy_from_slice(&2_u16.to_be_bytes());
        object[12] = 1;
    }
    let archive = CourseArchive::parse(u8_archive(&[("course1.bin", bytes)])).unwrap();
    let sets = tilesets();
    let mut import = rules(&sets);
    import.profiles = BTreeMap::from([(7, ProfileId(8))]);
    let mut game = engine();
    let id = course(0, 0);
    archive
        .register_with_unmapped_markers(&mut game, id, import)
        .unwrap();
    game.register_actor_rules(id, BTreeMap::from([(ProfileId(8), ActorBehavior::Pickup)]))
        .unwrap();
    map(&mut game, 1);
    let stage = menu(&mut game, MenuAction::Confirm);
    assert_eq!(game.session().hud.coins, 1);
    assert!(game.session().active_stage().unwrap().actors.is_empty());
    let world = stage.world.unwrap();
    assert_eq!(
        world
            .sprites
            .iter()
            .filter(|sprite| sprite.resource == 8)
            .count(),
        1
    );

    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(frame(&mut game).digests(), frame(&mut restored).digests());
    assert_eq!(restored.session().hud.coins, 1);
}

#[test]
fn unmapped_markers_use_the_selected_entrance_area() {
    let archive = authored_archive();
    let sets = tilesets();
    let mut import = rules(&sets);
    import.entrance = Some(2);
    import.profiles.clear();
    let mut game = engine();
    archive
        .register_with_unmapped_markers(&mut game, course(0, 0), import)
        .unwrap();
    map(&mut game, 1);
    let world = menu(&mut game, MenuAction::Confirm).world.unwrap();
    assert!(world.sprites.iter().any(|sprite| sprite.resource == 8));
    assert!(!world.sprites.iter().any(|sprite| sprite.resource == 7));
    assert!(game.session().active_stage().unwrap().actors.is_empty());
}

#[test]
fn authored_checkpoint_and_exit_use_normal_clear_after_snapshot_restore() {
    use native_runtime::authored_actors::ActorBehavior;
    let mut bytes = stage_bytes();
    let offset = u32::from_be_bytes(bytes[56..60].try_into().unwrap()) as usize;
    for (object, x) in bytes[offset..offset + 32]
        .as_chunks_mut::<16>()
        .0
        .iter_mut()
        .zip([5_u16, 11])
    {
        object[2..4].copy_from_slice(&x.to_be_bytes());
        object[4..6].copy_from_slice(&2_u16.to_be_bytes());
        object[12] = 1;
    }
    let archive = CourseArchive::parse(u8_archive(&[
        ("course1.bin", bytes),
        ("course1_bgdatL1.bin", placements(&[[0, 0, 0, 30, 1]])),
    ]))
    .unwrap();
    let mut game = engine();
    let id = course(0, 0);
    archive.register(&mut game, id, rules(&tilesets())).unwrap();
    game.register_actor_rules(
        id,
        BTreeMap::from([
            (ProfileId(29), ActorBehavior::Checkpoint),
            (ProfileId(30), ActorBehavior::Exit),
        ]),
    )
    .unwrap();
    map(&mut game, 1);
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    assert!(!game.session().checkpoint_active());
    for _ in 0..24 {
        let observed = right(&mut game);
        if game.session().checkpoint_active() {
            assert!(observed
                .cues
                .iter()
                .any(|&(_, cue)| cue == native_runtime::AudioCue::Checkpoint));
            break;
        }
    }
    assert!(game.session().checkpoint_active());
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    for _ in 0..60 {
        let frame = right(&mut game);
        let replayed = right(&mut restored);
        assert_eq!(frame.digests(), replayed.digests());
        if frame.screen == Screen::CourseClear {
            break;
        }
    }
    assert_eq!(frame(&mut game).screen, Screen::CourseClear);
    let save = Save::parse(&game.save_bytes()).unwrap();
    assert_ne!(
        save.regular[0].courses[0][0].0 & CourseFlags::NORMAL_EXIT,
        0
    );
}

#[test]
fn spent_reward_block_stays_spent_across_engine_snapshot() {
    use native_runtime::{authored_actors::ActorBehavior, Input};
    let mut game = engine();
    let id = course(0, 0);
    game.register_course(id, spec(region(200.0, 220.0)))
        .unwrap();
    game.register_actor_rules(
        id,
        BTreeMap::from([(ProfileId(19), ActorBehavior::RewardBlock)]),
    )
    .unwrap();
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    let input = |game: &mut NativeEngine, jump| {
        game.tick(
            None,
            &[Input {
                jump,
                ..Input::default()
            }],
        )
        .unwrap()
    };
    input(&mut game, true);
    for _ in 0..24 {
        input(&mut game, false);
    }
    assert_eq!(game.session().hud.coins, 1);
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    for index in 0..25 {
        assert_eq!(
            input(&mut game, index == 0).digests(),
            input(&mut restored, index == 0).digests()
        );
    }
    assert_eq!(restored.session().hud.coins, 1);
    assert_eq!(game.session().snapshot(), restored.session().snapshot());
}

#[test]
fn authored_source_tile_id_dispatches_event_conduit_and_replays_after_restore() {
    use native_runtime::{
        course_events::{
            ChannelChange, ConduitRoute, CourseEvents, EventSwitch, LocationRect, SwitchTrigger,
        },
        Input, TileCell, TileKind,
    };
    let archive = CourseArchive::parse(u8_archive(&[
        ("course1.bin", stage_bytes()),
        (
            "course1_bgdatL1.bin",
            placements(&[[0, 0, 0, 30, 1], [1, 4, 1, 1, 2]]),
        ),
    ]))
    .unwrap();
    let mut sets = tilesets();
    sets[1] = sets[0].clone();
    let row = &mut sets[0].as_mut().unwrap().objects[1].rows[0];
    row.marker = None;
    row.tiles[0].unk_2 = 1;
    let behaviors = BTreeMap::from([
        (1, TileCell::for_kind(TileKind::Water)),
        (257, TileCell::for_kind(TileKind::Pipe)),
    ]);
    let mut game = engine();
    let id = course(0, 0);
    archive
        .register_with_tile_behaviors(&mut game, id, rules(&sets), &behaviors)
        .unwrap();
    game.register_course_events(
        id,
        CourseEvents {
            // Interacting at the entry switch unlocks the route for that same tick.
            locations: vec![
                LocationRect {
                    id: 3,
                    bounds: region(60.0, 72.0),
                },
                LocationRect {
                    id: 4,
                    bounds: native_runtime::Aabb {
                        min: point(224.0, 34.0),
                        max: point(232.0, 42.0),
                    },
                },
            ],
            switches: vec![EventSwitch {
                location: 3,
                channel: 4,
                trigger: SwitchTrigger::Interact,
                change: ChannelChange::Set,
            }],
            conduits: vec![ConduitRoute {
                source: 3,
                destination: 4,
                channel: Some(4),
            }],
            ..CourseEvents::default()
        },
    )
    .unwrap();
    map(&mut game, 1);
    let stage = menu(&mut game, MenuAction::Confirm);
    assert_eq!(stage.screen, Screen::Stage);
    assert!(stage
        .world
        .unwrap()
        .tiles
        .iter()
        .any(|tile| tile.material == TileVisual::Conduit as u32));
    assert_eq!(game.session().event_channels(), 0);
    assert_eq!(
        game.session().collision_grid().cell(4, 1).kind,
        TileKind::Pipe
    );
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    let press = Input {
        interact: true,
        ..Input::default()
    };
    let used = game.tick(None, &[press]).unwrap();
    assert_eq!(
        used.digests(),
        restored.tick(None, &[press]).unwrap().digests()
    );
    assert_eq!(game.session().event_channels(), 1 << 4);
    assert_eq!(game.session().players[0].position, point(228.0, 38.0));
    assert!(used
        .cues
        .iter()
        .any(|&(_, cue)| cue == native_runtime::AudioCue::AreaChange));
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(
        game.tick(None, &[press]).unwrap().digests(),
        restored.tick(None, &[press]).unwrap().digests()
    );
    assert_eq!(game.session().snapshot(), restored.session().snapshot());
}

#[test]
fn authored_medal_and_scoring_exit_replay_through_clear_and_save() {
    use native_runtime::authored_actors::ActorBehavior;
    let mut bytes = stage_bytes();
    let offset = u32::from_be_bytes(bytes[56..60].try_into().unwrap()) as usize;
    for (object, x) in bytes[offset..offset + 32]
        .as_chunks_mut::<16>()
        .0
        .iter_mut()
        .zip([5_u16, 9])
    {
        object[2..4].copy_from_slice(&x.to_be_bytes());
        object[4..6].copy_from_slice(&2_u16.to_be_bytes());
        object[12] = 1;
    }
    let archive = CourseArchive::parse(u8_archive(&[
        ("course1.bin", bytes),
        ("course1_bgdatL1.bin", placements(&[[0, 0, 0, 30, 1]])),
    ]))
    .unwrap();
    let mut game = engine();
    let id = course(0, 0);
    let sets = tilesets();
    archive.register(&mut game, id, rules(&sets)).unwrap();
    game.register_actor_rules(
        id,
        BTreeMap::from([
            (ProfileId(29), ActorBehavior::Medal(0)),
            (ProfileId(30), ActorBehavior::ScoringExit),
        ]),
    )
    .unwrap();
    map(&mut game, 1);
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    for _ in 0..48 {
        assert_eq!(right(&mut game).screen, Screen::Stage);
        if game.session().players[0].goal_capture {
            break;
        }
    }
    assert!(game.session().players[0].goal_capture);
    assert_eq!(game.session().authored_medals(), 1);
    assert_eq!(game.session().hud.star_coins, 1);
    let initial_score = game.session().hud.score;
    let snapshot = game.session().snapshot();
    assert_eq!(&snapshot[4..6], &6_u16.to_le_bytes());
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    for tick in 0..18 {
        let actual = frame(&mut game);
        let replay = frame(&mut restored);
        assert_eq!(actual.digests(), replay.digests());
        assert_eq!(
            actual.screen,
            if tick == 17 {
                Screen::CourseClear
            } else {
                Screen::Stage
            }
        );
    }
    assert!(game.session().hud.score >= initial_score + 100);
    assert_eq!(game.save_bytes(), restored.save_bytes());
    let save = Save::parse(&game.save_bytes()).unwrap();
    assert_ne!(
        save.regular[0].courses[0][0].0 & CourseFlags::NORMAL_EXIT,
        0
    );
}

#[test]
fn moving_authored_combat_shot_survives_midflight_restore() {
    use native_runtime::{authored_actors::ActorBehavior, Input, PowerUp};
    let mut game = engine();
    let id = course(0, 0);
    let mut authored = spec(region(220.0, 240.0));
    let mut target = authored.stage.course.objects[0];
    authored.stage.course.objects[0].y = 2;
    target.kind = 12;
    target.x = 5;
    target.y = 2;
    authored.stage.course.objects.push(target);
    authored.profiles.insert(12, ProfileId(24));
    game.register_course(id, authored).unwrap();
    game.register_actor_rules(
        id,
        BTreeMap::from([
            (ProfileId(19), ActorBehavior::PowerPickup(PowerUp::Ice)),
            (ProfileId(24), ActorBehavior::Patrol),
        ]),
    )
    .unwrap();
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    assert_eq!(game.session().players[0].power, PowerUp::Ice);
    let ability = Input {
        spin: true,
        ..Input::default()
    };
    let shot = game.tick(None, &[ability]).unwrap();
    assert!(shot
        .world
        .unwrap()
        .sprites
        .iter()
        .any(|s| s.resource == Marker::Particle as u32));
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    for _ in 0..20 {
        assert_eq!(frame(&mut game).digests(), frame(&mut restored).digests());
        assert_eq!(game.session().snapshot(), restored.session().snapshot());
    }
}

#[test]
fn every_advanced_manifest_rule_replays_from_a_live_engine_snapshot() {
    use native_runtime::{authored_actors::ActorBehavior, Input};
    let names = [
        "flare-pickup",
        "frost-pickup",
        "rotor-pickup",
        "current-pickup",
        "compact-pickup",
        "shield-pickup",
        "kickable-prop",
        "falling-mass",
        "orbit-platform",
        "swing-platform",
        "balance-platform",
        "medal-1",
        "medal-2",
        "medal-3",
        "scoring-exit",
    ];
    for name in names {
        let mut game = engine();
        let id = course(0, 0);
        let behavior = ActorBehavior::from_name(name).unwrap();
        let mut authored = spec(region(220.0, 240.0));
        // Put carried and collectible actors within reach, and leave a clear
        // vertical path for moving platforms and the falling obstacle.
        authored.stage.course.objects[0].y = if matches!(
            behavior,
            ActorBehavior::FallingMass
                | ActorBehavior::OrbitPlatform
                | ActorBehavior::SwingPlatform
                | ActorBehavior::BalancePlatform
        ) {
            5
        } else {
            2
        };
        game.register_course(id, authored).unwrap();
        game.register_actor_rules(id, BTreeMap::from([(ProfileId(19), behavior)]))
            .unwrap();
        map(&mut game, 1);
        assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
        let activate = Input {
            interact: true,
            spin: true,
            ..Input::default()
        };
        game.tick(None, &[activate]).unwrap();
        let snapshot = game.snapshot();
        let mut restored = NativeEngine::from_snapshot(&snapshot).unwrap();
        for tick in 0..30 {
            let input = Input {
                right: tick < 14,
                crouch: tick == 2,
                interact: tick == 4,
                spin: tick == 8,
                jump: tick == 10,
                ground_pound: tick == 12,
                ..Input::default()
            };
            assert_eq!(
                game.tick(None, &[input]).unwrap().digests(),
                restored.tick(None, &[input]).unwrap().digests(),
                "{name}, tick {tick}",
            );
            assert_eq!(
                game.session().snapshot(),
                restored.session().snapshot(),
                "{name}, tick {tick}"
            );
        }
    }
}

#[test]
fn four_player_party_crosses_three_linked_areas_and_returns_with_progress() {
    use native_runtime::{
        authored_actors::ActorBehavior, stage::AreaLink, Input, PowerUp, TransitionKind,
    };
    let mut game = engine();
    let id = course(0, 0);
    let mut authored = spec(region(450.0, 465.0));
    let area = authored.stage.course.areas[0];
    authored.stage.course.areas = (0..3_u8)
        .map(|id| game_files::course::Area {
            id,
            x: u16::from(id) * 128,
            width: 128,
            ..area
        })
        .collect();
    let original = authored.stage.course.entrances[0];
    authored.stage.course.entrances = [(1, 0, 2), (2, 1, 10), (3, 2, 18), (4, 1, 12)]
        .into_iter()
        .map(|(id, area, x)| game_files::course::Entrance {
            id,
            area,
            x,
            ..original
        })
        .collect();
    let object = authored.stage.course.objects[0];
    authored.stage.course.objects = vec![
        game_files::course::Object {
            area: 0,
            y: 2,
            ..object
        },
        game_files::course::Object {
            kind: 8,
            area: 1,
            x: 10,
            y: 2,
            ..object
        },
        game_files::course::Object {
            kind: 9,
            area: 2,
            x: 18,
            y: 2,
            ..object
        },
    ];
    authored
        .profiles
        .extend([(8, ProfileId(20)), (9, ProfileId(21))]);
    game.register_course(id, authored).unwrap();
    game.register_actor_rules(
        id,
        BTreeMap::from([
            (ProfileId(19), ActorBehavior::PowerPickup(PowerUp::Fire)),
            (ProfileId(20), ActorBehavior::Medal(0)),
            (ProfileId(21), ActorBehavior::Pickup),
        ]),
    )
    .unwrap();
    let link = |source_area, x, entrance, kind| AreaLink {
        source_area,
        trigger: region(x - 12.0, x + 12.0),
        kind,
        entrance,
    };
    game.register_area_links(
        id,
        vec![
            link(0, 34.0_f32, 2, TransitionKind::Pipe),
            link(1, 160.0, 3, TransitionKind::Door),
            link(2, 288.0, 4, TransitionKind::Pipe),
            link(1, 192.0, 1, TransitionKind::Door),
        ],
    )
    .unwrap();
    map(&mut game, 4);
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    assert_eq!(game.session().players[0].power, PowerUp::Fire);
    let stock = game.session().save_slot().stock;
    let initial_time = game.session().hud.timer_frames;
    assert!(game.bubble_player(3));
    let interact = [Input {
        interact: true,
        ..Input::default()
    }];
    let first = game.tick(None, &interact).unwrap();
    assert!(first
        .cues
        .iter()
        .any(|&(_, cue)| cue == native_runtime::AudioCue::AreaChange));
    assert_eq!(game.session().active_stage().unwrap().current_area(), 1);
    assert!(game.session().multiplayer.as_ref().unwrap().players[3].bubble);
    assert_eq!(game.session().authored_medals(), 1);
    let snapshot = game.snapshot();
    assert_eq!(&game.session().snapshot()[4..6], &7_u16.to_le_bytes());
    let mut restored = NativeEngine::from_snapshot(&snapshot).unwrap();
    for area in [2, 1, 0] {
        assert_eq!(frame(&mut game).digests(), frame(&mut restored).digests());
        let a = game.tick(None, &interact).unwrap();
        let b = restored.tick(None, &interact).unwrap();
        assert_eq!(a.digests(), b.digests());
        assert_eq!(game.session().active_stage().unwrap().current_area(), area);
        assert_eq!(game.session().snapshot(), restored.session().snapshot());
    }
    assert!(game.session().active_stage().unwrap().actors.is_empty());
    assert_eq!(game.session().players[0].power, PowerUp::Fire);
    assert_eq!(game.session().authored_medals(), 1);
    assert_eq!(game.session().save_slot().stock, stock);
    assert_eq!(game.session().hud.coins, 1);
    assert_eq!(game.session().hud.timer_frames, initial_time + 7);
    for _ in 0..12 {
        assert_eq!(frame(&mut game).digests(), frame(&mut restored).digests());
    }
    let rescue = [
        Input::default(),
        Input {
            jump: true,
            ..Input::default()
        },
    ];
    let popped = game.tick(None, &rescue).unwrap();
    assert_eq!(
        popped.digests(),
        restored.tick(None, &rescue).unwrap().digests()
    );
    assert!(!game.session().multiplayer.as_ref().unwrap().players[3].bubble);
    assert!(popped
        .cues
        .iter()
        .any(|&(_, cue)| cue == native_runtime::AudioCue::PowerUp));
}

#[test]
fn four_player_jump_effects_pan_from_the_emitting_seat() {
    use native_runtime::{AudioCue, Input};
    let mut game = engine();
    let mut authored = spec(region(480.0, 500.0));
    authored.spawn = point(240.0, 28.0);
    game.register_course(course(0, 0), authored).unwrap();
    game.set_spatial_sound(AudioCue::Jump, effect(2400, 64), 200);
    map(&mut game, 4);
    menu(&mut game, MenuAction::Confirm);
    let mut spread = [Input::default(); 4];
    spread[0].left = true;
    spread[3].right = true;
    for _ in 0..20 {
        game.tick(None, &spread).unwrap();
    }
    let mut copy = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    let jump = Input {
        jump: true,
        ..Input::default()
    };
    let left = game.tick(None, &[jump]).unwrap();
    let right = copy
        .tick(
            None,
            &[Input::default(), Input::default(), Input::default(), jump],
        )
        .unwrap();
    let channel = |frame: &native_engine::EngineFrame, index| {
        frame
            .pcm
            .iter()
            .map(|sample| i64::from(sample[index]).abs())
            .sum::<i64>()
    };
    assert!(channel(&left, 0) > channel(&left, 1));
    assert!(channel(&right, 1) > channel(&right, 0));
}

#[test]
fn simultaneous_four_player_finish_commits_one_save_and_shows_four_badges() {
    let mut game = engine();
    game.register_course(course(0, 0), spec(region(42.0, 50.0)))
        .unwrap();
    map(&mut game, 4);
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    let input = native_runtime::Input {
        right: true,
        ..Default::default()
    };
    let cleared = (0..24)
        .find_map(|_| {
            let frame = game.tick(None, &[input; 4]).unwrap();
            (frame.screen == Screen::CourseClear).then_some(frame)
        })
        .unwrap();
    assert!(cleared.committed_save.is_some());
    assert!(game
        .session()
        .players
        .iter()
        .all(|player| player.goal_capture));
    assert_eq!(
        cleared
            .ui
            .texts
            .iter()
            .filter(|text| text.text.ends_with(" FINISHED"))
            .count(),
        4
    );
    assert!(frame(&mut game).committed_save.is_none());
}
