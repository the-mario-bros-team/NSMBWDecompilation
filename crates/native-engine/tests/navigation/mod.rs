use super::support::*;
use game_files::save::{CourseFlags, Save};
use native_engine::{
    retail_bridge::boot_from_save, Command, EngineError, EngineFrame, NativeEngine,
};
use native_runtime::{party_replay::PartyReplay, AudioCue, CourseUnlockGraph, Input, UnlockEdge};
use native_ui::screens::{Character, MenuAction, Screen};

fn pane(frame: &EngineFrame, id: &str) -> bool {
    frame.ui.texts.iter().any(|text| text.pane == id)
}

fn has(frame: &EngineFrame, label: &str) -> bool {
    frame.ui.texts.iter().any(|text| text.text == label)
}

fn catalog(locked: bool) -> NativeEngine {
    let from = course(0, 0);
    let to = course(0, 1);
    let mut graph = CourseUnlockGraph::default();
    if locked {
        graph.add(UnlockEdge {
            from,
            to,
            requires_secret: false,
        });
    }
    let mut game = NativeEngine::boot(&valid_save(), graph, None).unwrap();
    game.register_course(from, spec(region(100.0, 110.0)))
        .unwrap();
    game.register_course(to, spec(region(150.0, 175.0)))
        .unwrap();
    game
}

fn jump() -> Input {
    Input {
        jump: true,
        jump_held: true,
        ..Input::default()
    }
}

fn spatial_jump(area_x: u16, area_width: u16, range: u32) -> EngineFrame {
    let mut game = engine();
    let mut stage = spec(region(450.0, 480.0));
    stage.stage.course.areas[0].x = area_x;
    stage.stage.course.areas[0].width = area_width;
    game.register_course(course(0, 0), stage).unwrap();
    game.set_spatial_sound(AudioCue::Jump, effect(6000, 800), range);
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    let frame = game.tick(None, &[jump()]).unwrap();
    assert!(frame.cues.iter().any(|(_, cue)| *cue == AudioCue::Jump));
    frame
}

#[test]
fn title_can_open_controls_then_continue_to_the_file_picker() {
    let mut game = catalog(false);
    let controls = menu(&mut game, MenuAction::Controls);
    assert_eq!(controls.screen, Screen::Controls);
    assert!(has(&controls, "Move  /  Left and right"));
    assert_eq!(menu(&mut game, MenuAction::Back).screen, Screen::Title);
    assert_eq!(
        menu(&mut game, MenuAction::Confirm).screen,
        Screen::SaveSelect
    );
}

#[test]
fn save_picker_controls_keep_the_selected_slot() {
    let mut game = catalog(false);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Previous);
    menu(&mut game, MenuAction::Controls);
    let out = menu(&mut game, MenuAction::Back);
    assert_eq!(out.screen, Screen::SaveSelect);
    assert_eq!(game.screen().save_slot, 2);
    assert!(pane(&out, "menu-hint"));
}

#[test]
fn course_browser_moves_focus_and_keeps_map_selection_on_back() {
    let mut game = catalog(false);
    map(&mut game, 1);
    let out = menu(&mut game, MenuAction::Courses);
    assert_eq!(out.screen, Screen::CourseSelect);
    assert!(pane(&out, "course-0-0") && pane(&out, "course-0-1"));
    let moved = menu(&mut game, MenuAction::Next);
    assert!(moved
        .ui
        .quads
        .iter()
        .any(|quad| quad.pane == "course-0-1-focus"));
    assert_eq!(menu(&mut game, MenuAction::Back).screen, Screen::WorldMap);
    assert_eq!(game.selected_course(), Some(course(0, 1)));
}

#[test]
fn direct_selection_in_browser_enters_the_chosen_course() {
    let mut game = catalog(false);
    map(&mut game, 1);
    menu(&mut game, MenuAction::Courses);
    let chosen = game
        .tick(Some(Command::SelectCourse(course(0, 1))), &[])
        .unwrap();
    assert_eq!(chosen.screen, Screen::CourseSelect);
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    assert_eq!(game.selected_course(), Some(course(0, 1)));
}

#[test]
fn browser_shows_lock_and_confirm_does_not_mutate_save() {
    let mut game = catalog(true);
    map(&mut game, 1);
    menu(&mut game, MenuAction::Courses);
    let out = menu(&mut game, MenuAction::Next);
    assert!(has(&out, "World 1  /  Course 2  |  Locked"));
    let before = game.save_bytes();
    assert_eq!(
        game.tick(Some(Command::Menu(MenuAction::Confirm)), &[]),
        Err(EngineError::LockedCourse(course(0, 1)))
    );
    assert_eq!(game.save_bytes(), before);
    assert_eq!(game.screen().screen, Screen::CourseSelect);
}

#[test]
fn four_character_seats_commit_then_return_to_map() {
    let mut game = catalog(false);
    map(&mut game, 4);
    let out = menu(&mut game, MenuAction::Characters);
    assert_eq!(out.screen, Screen::CharacterSelect);
    assert!(pane(&out, "character-3"));
    for _ in 0..4 {
        menu(&mut game, MenuAction::Next);
        menu(&mut game, MenuAction::Confirm);
    }
    assert_eq!(game.screen().screen, Screen::WorldMap);
    assert_eq!(
        game.screen().characters,
        [
            Character::Pilot,
            Character::Diver,
            Character::Runner,
            Character::Scout
        ]
    );
}

#[test]
fn selected_character_changes_the_player_marker_and_pixels() {
    use native_engine::rasterizer::{Framebuffer, Resolution};
    let mut original = catalog(false);
    map(&mut original, 1);
    let mut changed = NativeEngine::from_snapshot(&original.snapshot()).unwrap();
    menu(&mut changed, MenuAction::Characters);
    menu(&mut changed, MenuAction::Next);
    menu(&mut changed, MenuAction::Confirm);
    let a = menu(&mut original, MenuAction::Confirm);
    let b = menu(&mut changed, MenuAction::Confirm);
    let mut target = Framebuffer::new(Resolution::R640x360);
    target.render(&a);
    let before = target.pixel_digest();
    target.render(&b);
    assert_ne!(target.pixel_digest(), before);
    assert_eq!(original.session().snapshot(), changed.session().snapshot());
}

#[test]
fn character_preview_and_focus_are_restored_before_commit() {
    let mut game = catalog(false);
    map(&mut game, 2);
    menu(&mut game, MenuAction::Characters);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Next);
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(
        restored.screen().character_focus(),
        Some((1, Character::Diver))
    );
    assert_eq!(
        menu(&mut restored, MenuAction::Confirm),
        menu(&mut game, MenuAction::Confirm)
    );
}

#[test]
fn pause_controls_freeze_game_and_audio_then_restore_pause_focus() {
    let mut game = catalog(false);
    game.set_bgm(Some(stream(0x32)), 0);
    map(&mut game, 2);
    menu(&mut game, MenuAction::Confirm);
    let tick = game.session().tick_count();
    let cursor = game.bgm_position();
    menu(&mut game, MenuAction::Pause);
    menu(&mut game, MenuAction::Next);
    let controls = menu(&mut game, MenuAction::Controls);
    assert_eq!(controls.screen, Screen::Controls);
    assert!(pane(&controls, "control-bubble"));
    let pause = menu(&mut game, MenuAction::Back);
    assert_eq!(pause.screen, Screen::PauseMenu);
    assert_eq!(game.screen().selected, 1);
    assert_eq!(game.session().tick_count(), tick);
    assert_eq!(game.bgm_position(), cursor);
    assert!(pause.pcm.iter().all(|sample| *sample == [0, 0]));
}

#[test]
fn opt_in_preview_is_audible_while_stage_cursors_stay_idle() {
    let mut game = catalog(false);
    game.set_bgm(Some(stream(0x32)), 0);
    game.set_pause_duck_q15(Some(8192));
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    let position = game.bgm_position();
    let tick = game.session().tick_count();
    for output in [
        menu(&mut game, MenuAction::Pause),
        menu(&mut game, MenuAction::Controls),
    ] {
        assert!(output.pcm.iter().any(|sample| *sample != [0, 0]));
    }
    assert_eq!(game.bgm_position(), position);
    assert_eq!(game.session().tick_count(), tick);
}

#[test]
fn engine_snapshot_preserves_ducked_preview_pcm_and_resume() {
    let mut game = catalog(false);
    game.set_bgm(Some(stream(0x32)), 0);
    game.set_pause_duck_q15(Some(8192));
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Pause);
    let mut other = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(frame(&mut game), frame(&mut other));
    assert_eq!(
        menu(&mut game, MenuAction::Pause),
        menu(&mut other, MenuAction::Pause)
    );
    assert_eq!(game.bgm_position(), other.bgm_position());
}

#[test]
fn lead_player_to_right_of_camera_pans_toward_right_speaker() {
    let rendered = spatial_jump(0, 10, 100);
    assert!(rendered.pcm[0][1] > rendered.pcm[0][0]);
}

#[test]
fn lead_player_to_left_of_camera_pans_toward_left_speaker() {
    let rendered = spatial_jump(100, 160, 150);
    assert!(rendered.pcm[0][0] > rendered.pcm[0][1]);
}

#[test]
fn spatial_effect_is_silent_beyond_camera_listener_range() {
    let muted = spatial_jump(0, 10, 5);
    assert!(muted.pcm.iter().all(|sample| *sample == [0, 0]));
    let audible = spatial_jump(0, 10, 80);
    assert!(audible.pcm.iter().any(|sample| *sample != [0, 0]));
}

#[test]
fn full_suite_smoke_title_save_pause_clear_replay_reload() {
    let mut game = catalog(false);
    game.set_bgm(Some(stream(0x32)), 0);
    game.set_pause_duck_q15(Some(8192));
    game.set_sound(AudioCue::Goal, effect(7000, 800));
    assert_eq!(frame(&mut game).screen, Screen::Title);
    assert_eq!(
        menu(&mut game, MenuAction::Confirm).screen,
        Screen::SaveSelect
    );
    menu(&mut game, MenuAction::Previous);
    assert_eq!(game.screen().save_slot, 2);
    assert_eq!(
        menu(&mut game, MenuAction::Confirm).screen,
        Screen::PlayerCount
    );
    menu(&mut game, MenuAction::Next);
    menu(&mut game, MenuAction::Characters);
    menu(&mut game, MenuAction::Next);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Confirm);
    assert_eq!(
        menu(&mut game, MenuAction::Confirm).screen,
        Screen::WorldMap
    );
    assert_eq!(
        menu(&mut game, MenuAction::Courses).screen,
        Screen::CourseSelect
    );
    assert_eq!(menu(&mut game, MenuAction::Confirm).screen, Screen::Stage);
    let tick = game.session().tick_count();
    assert_eq!(menu(&mut game, MenuAction::Pause).screen, Screen::PauseMenu);
    assert_eq!(
        menu(&mut game, MenuAction::Controls).screen,
        Screen::Controls
    );
    assert_eq!(menu(&mut game, MenuAction::Back).screen, Screen::PauseMenu);
    assert_eq!(game.session().tick_count(), tick);
    assert_eq!(menu(&mut game, MenuAction::Pause).screen, Screen::Stage);

    let mut replay = PartyReplay::new(2).unwrap();
    let mut digest = Vec::new();
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    let mut committed = None;
    for _ in 0..90 {
        let inputs = [
            Input {
                right: true,
                ..Input::default()
            },
            Input::default(),
        ];
        replay.push(&inputs).unwrap();
        let out = game.tick(None, &inputs).unwrap();
        digest.push(out.digests());
        if out.screen == Screen::CourseClear {
            committed = out.committed_save;
            break;
        }
    }
    let save = committed.expect("authored course must commit on clear");
    let replay = PartyReplay::from_bytes(&replay.to_bytes()).unwrap();
    for (tick, expected) in digest.into_iter().enumerate() {
        let input = replay.input_at(tick as u32).unwrap();
        assert_eq!(
            restored.tick(None, &input[..2]).unwrap().digests(),
            expected
        );
    }
    assert_eq!(restored.session().snapshot(), game.session().snapshot());

    let decoded = Save::parse(&save).unwrap();
    assert_eq!(decoded.header.selected_file, 2);
    assert_ne!(
        decoded.regular[2].courses[0][0].0 & CourseFlags::NORMAL_EXIT,
        0
    );
    let mut rebooted = boot_from_save(&save, CourseUnlockGraph::default(), None).unwrap();
    rebooted
        .register_course(course(0, 0), spec(region(100.0, 110.0)))
        .unwrap();
    map(&mut rebooted, 1);
    assert_eq!(rebooted.screen().save_slot, 2);
    assert_ne!(
        rebooted.session().save_slot().courses[0][0].0 & CourseFlags::NORMAL_EXIT,
        0
    );
}

type CourseBindings =
    std::collections::BTreeMap<(String, game_files::worldmap::Node), native_runtime::CourseId>;

fn route_map() -> (Vec<game_files::worldmap::Section>, CourseBindings) {
    use game_files::worldmap::{Point, Route, Section, Terrain};
    let points = [*b"A001", *b"B001", *b"C001"]
        .into_iter()
        .enumerate()
        .map(|(number, name)| Point {
            number: number as u8,
            name,
            tags: vec![],
            related_points: vec![],
            events: vec![],
            alternate_events: vec![],
        })
        .collect();
    let sections = vec![Section {
        name: "W1".into(),
        points,
        routes: vec![Route {
            from: *b"A001",
            to: *b"C001",
            terrain: Terrain::Road,
            groups: vec![],
        }],
    }];
    let bindings = [*b"A001", *b"B001", *b"C001"]
        .into_iter()
        .enumerate()
        .map(|(index, node)| (("W1".into(), node), course(0, index as u8)))
        .collect();
    (sections, bindings)
}

#[test]
fn imported_world_map_navigation_follows_authored_arrows() {
    let (sections, bindings) = route_map();
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].courses[0][0].0 |= CourseFlags::NORMAL_EXIT;
    let mut game = NativeEngine::boot_from_worldmap(
        &save.to_bytes(),
        &sections,
        &bindings,
        &Default::default(),
        None,
    )
    .unwrap();
    for index in 0..3 {
        game.register_course(course(0, index), spec(region(230.0, 250.0)))
            .unwrap();
    }
    map(&mut game, 1);
    assert_eq!(game.selected_course(), Some(course(0, 0)));
    menu(&mut game, MenuAction::Next);
    assert_eq!(game.selected_course(), Some(course(0, 2)));
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(
        menu(&mut game, MenuAction::Previous).digests(),
        menu(&mut restored, MenuAction::Previous).digests()
    );
    assert_eq!(game.selected_course(), Some(course(0, 0)));
}

#[test]
fn importing_world_map_rejects_secret_policy_for_a_missing_route() {
    let (sections, bindings) = route_map();
    let secrets = std::collections::BTreeSet::from([("W1".into(), *b"A001", *b"B001")]);
    assert!(
        NativeEngine::boot_from_worldmap(&valid_save(), &sections, &bindings, &secrets, None)
            .is_err()
    );
}

#[test]
fn importing_world_map_rejects_bindings_for_absent_nodes() {
    let (sections, mut bindings) = route_map();
    bindings.insert(("W1".into(), *b"D001"), course(0, 3));
    assert!(NativeEngine::boot_from_worldmap(
        &valid_save(),
        &sections,
        &bindings,
        &Default::default(),
        None
    )
    .is_err());
}

#[test]
fn corrupted_native_save_boots_from_backup_with_selected_profile_intact() {
    let mut raw = Save::parse(&valid_save()).unwrap();
    raw.header.selected_file = 2;
    raw.regular[2].score = 12200;
    let encoded = native_runtime::SaveSession::parse(&raw.to_bytes())
        .unwrap()
        .archive_bytes();
    let mut corrupted = encoded.clone();
    corrupted[500] ^= 1;
    let (mut game, recovered) = native_engine::retail_bridge::boot_from_save_with_backup(
        &corrupted,
        &encoded,
        CourseUnlockGraph::default(),
        None,
    )
    .unwrap();
    assert!(recovered);
    let picker = menu(&mut game, MenuAction::Confirm);
    assert_eq!(picker.screen, Screen::SaveSelect);
    assert_eq!(game.screen().save_slot, 2);
    assert_eq!(game.session().save_profile(2).unwrap().0.score, 12200);
    assert_eq!(game.save_archive_bytes(), encoded);
}

#[test]
fn archived_profile_copy_and_erase_survive_boot_through_save_picker() {
    let mut raw = Save::parse(&valid_save()).unwrap();
    raw.regular[0].score = 891;
    let archive = native_runtime::SaveSession::parse(&raw.to_bytes())
        .unwrap()
        .archive_bytes();
    let mut game = boot_from_save(&archive, CourseUnlockGraph::default(), None).unwrap();
    menu(&mut game, MenuAction::Confirm);
    game.tick(Some(Command::CopySaveTo(1)), &[]).unwrap();
    menu(&mut game, MenuAction::Erase);
    let result = native_runtime::SaveSession::parse(&game.save_archive_bytes()).unwrap();
    assert!(result.slot(native_runtime::SlotKind::Regular, 0).is_empty());
    assert_eq!(result.slot(native_runtime::SlotKind::Regular, 1).score, 891);
}
