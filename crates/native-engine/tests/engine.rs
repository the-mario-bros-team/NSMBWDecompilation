mod adaptive;
mod atlas;
mod bridge;
mod course_play;
mod navigation;
mod rendering;
mod round19;
mod support;

use game_files::save::{Completion, CourseFlags, Save};
use native_engine::{Command, EngineError, NativeEngine, SAMPLES_PER_TICK, SAMPLE_RATE, TICK_RATE};
use native_runtime::{
    AudioCue, Campaign, CampaignCourse, CourseRole, CourseUnlockGraph, Environment, Hazard, Input,
    MultiplayerMode, SessionPhase, Tide, UnlockEdge,
};
use native_ui::screens::{MenuAction, Screen};
use support::*;

#[test]
fn boot_starts_at_title_with_one_silent_pcm_block() {
    let mut engine = engine();
    let output = frame(&mut engine);
    assert_eq!(output.screen, Screen::Title);
    assert_eq!(output.tick, 1);
    assert_eq!(output.pcm.len(), 800);
    assert_eq!(SAMPLES_PER_TICK * TICK_RATE, SAMPLE_RATE);
    assert!(output.pcm.iter().all(|sample| *sample == [0; 2]));
    assert!(output.world.is_none());
    assert!(output.ui.texts.iter().any(|t| t.text == "Press Confirm"));
}

#[test]
fn real_save_slot_selection_is_carried_into_world_map() {
    let mut engine = configured();
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Previous);
    assert_eq!(engine.screen().save_slot, 2);
    assert_eq!(engine.session().phase(), SessionPhase::SaveSelect);
    for _ in 0..3 {
        menu(&mut engine, MenuAction::Confirm);
    }
    assert_eq!(engine.session().phase(), SessionPhase::WorldMap);
    assert_eq!(engine.screen().screen, Screen::WorldMap);
}

#[test]
fn backing_out_of_save_selection_goes_back_to_title() {
    let mut engine = configured();
    menu(&mut engine, MenuAction::Confirm);
    let output = menu(&mut engine, MenuAction::Back);
    assert_eq!(output.screen, Screen::Title);
    assert_eq!(engine.session().phase(), SessionPhase::Title);
}

#[test]
fn selecting_a_course_outside_the_world_map_is_rejected() {
    let mut engine = configured();
    assert_eq!(
        engine
            .tick(Some(Command::SelectCourse(course(0, 0))), &[])
            .err(),
        Some(EngineError::SelectCourseOnMap)
    );
    assert_eq!(frame(&mut engine).tick, 1);
}

#[test]
fn empty_map_cannot_enter_an_unregistered_stage() {
    let mut engine = engine();
    map(&mut engine, 1);
    assert_eq!(
        engine
            .tick(Some(Command::Menu(MenuAction::Confirm)), &[])
            .err(),
        Some(EngineError::MissingSelection)
    );
    assert_eq!(frame(&mut engine).screen, Screen::WorldMap);
}

#[test]
fn map_cycle_uses_course_order_and_wraps() {
    let mut engine = configured();
    engine
        .register_course(course(0, 5), spec(region(92.0, 112.0)))
        .unwrap();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Previous);
    assert_eq!(engine.selected_course(), Some(course(0, 5)));
    menu(&mut engine, MenuAction::Next);
    assert_eq!(engine.selected_course(), Some(course(0, 0)));
}

#[test]
fn locked_course_cannot_change_screen_or_session() {
    let mut engine = engine();
    engine
        .register_course(course(2, 0), spec(region(92.0, 112.0)))
        .unwrap();
    map(&mut engine, 1);
    assert_eq!(
        engine
            .tick(Some(Command::Menu(MenuAction::Confirm)), &[])
            .err(),
        Some(EngineError::LockedCourse(course(2, 0)))
    );
    assert_eq!(engine.session().phase(), SessionPhase::WorldMap);
    assert_eq!(engine.screen().screen, Screen::WorldMap);
}

#[test]
fn malformed_stage_does_not_partially_enter_gameplay() {
    let mut engine = engine();
    let mut stage = spec(region(92.0, 112.0));
    stage.stage.course.settings.start_entrance = 5;
    engine.register_course(course(0, 0), stage).unwrap();
    map(&mut engine, 1);
    assert!(matches!(
        engine.tick(Some(Command::Menu(MenuAction::Confirm)), &[]),
        Err(EngineError::Stage(_))
    ));
    assert!(engine.session().active_stage().is_none());
    assert_eq!(engine.screen().screen, Screen::WorldMap);
}

#[test]
fn stage_primes_draw_commands_and_runtime_ticks() {
    let mut engine = configured();
    map(&mut engine, 1);
    let output = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(output.screen, Screen::Stage);
    let world = output.world.unwrap();
    assert_eq!(world.tick, 1);
    assert_eq!(world.sprites[0].resource, 19);
    assert!(output.ui.texts.iter().any(|text| text.pane == "timer"));
}

#[test]
fn sixty_gameplay_ticks_decrement_the_timer_once() {
    let mut engine = configured();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    for _ in 1..59 {
        frame(&mut engine);
    }
    assert_eq!(engine.session().hud.timer_seconds, 300);
    let output = frame(&mut engine);
    assert_eq!(output.world.unwrap().tick, 60);
    assert!(output.ui.texts.iter().any(|text| text.text == "TIME 299"));
}

#[test]
fn menu_confirm_does_not_manufacture_a_stage_clear() {
    let mut engine = configured();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    let output = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(output.screen, Screen::Stage);
    assert!(output.committed_save.is_none());
}

#[test]
fn walking_to_goal_commits_a_save_and_reloads_recorded_coins() {
    let mut engine = configured();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    let clear = (0..40)
        .map(|_| right(&mut engine))
        .find(|f| f.screen == Screen::CourseClear)
        .unwrap();
    assert_eq!(
        clear.world.as_ref().unwrap().effects,
        vec![native_runtime::EffectCue::Goal]
    );
    assert!(clear.ui.texts.iter().any(|t| t.text == "Course clear"));
    assert!(clear.cues.iter().any(|(_, cue)| *cue == AudioCue::Goal));
    assert!(clear.pcm.iter().any(|sample| *sample != [0; 2]));
    let bytes = clear.committed_save.unwrap();
    let save = Save::parse(&bytes).unwrap();
    for slot in [&save.regular[0], &save.quick[0]] {
        assert_eq!(slot.courses[0][0].star_coins(), 0b010);
        assert_ne!(slot.courses[0][0].0 & CourseFlags::NORMAL_EXIT, 0);
    }
    assert_eq!(bytes, engine.save_bytes());
    assert_eq!(
        menu(&mut engine, MenuAction::Confirm).screen,
        Screen::WorldMap
    );

    let mut restored = NativeEngine::boot(&bytes, CourseUnlockGraph::default(), None).unwrap();
    map(&mut restored, 1);
    assert_eq!(
        restored.session().save_slot().courses[0][0].star_coins(),
        0b010
    );
    assert_eq!(restored.session().phase(), SessionPhase::WorldMap);
}

#[test]
fn secret_goal_records_only_the_secret_exit_and_opens_its_route() {
    let mut graph = CourseUnlockGraph::default();
    graph.add(UnlockEdge {
        from: course(0, 0),
        to: course(1, 0),
        requires_secret: true,
    });
    let mut engine = NativeEngine::boot(&valid_save(), graph, None).unwrap();
    let mut secret = spec(region(22.0, 48.0));
    secret.secret_goal = Some(region(22.0, 48.0));
    engine.register_course(course(0, 0), secret).unwrap();
    engine
        .register_course(course(1, 0), spec(region(90.0, 150.0)))
        .unwrap();
    map(&mut engine, 1);
    assert!(!engine.session().can_enter(course(1, 0)).unwrap());
    assert_eq!(
        menu(&mut engine, MenuAction::Confirm).screen,
        Screen::CourseClear
    );
    let flags = engine.session().save_slot().courses[0][0].0;
    assert_ne!(flags & CourseFlags::SECRET_EXIT, 0);
    assert_eq!(flags & CourseFlags::NORMAL_EXIT, 0);
    assert!(engine.session().can_enter(course(1, 0)).unwrap());
}

#[test]
fn explicit_quick_save_emits_loadable_bytes_without_entering_stage() {
    let mut engine = configured();
    map(&mut engine, 1);
    let save = menu(&mut engine, MenuAction::QuickSave)
        .committed_save
        .unwrap();
    assert!(Save::parse(&save).is_ok());
    assert_eq!(engine.screen().quick_save_count, 1);
    assert_eq!(engine.session().phase(), SessionPhase::WorldMap);
}

#[test]
fn selected_game_mode_is_used_by_the_multiplayer_runtime() {
    let mut engine = configured();
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Next);
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Next);
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Confirm);
    assert_eq!(
        engine.session().multiplayer.as_ref().unwrap().mode,
        MultiplayerMode::CoinBattle
    );
}

fn co_op(players: u8) {
    let mut engine = configured();
    map(&mut engine, players);
    let entry = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(entry.screen, Screen::Stage);
    assert_eq!(engine.session().players.len(), usize::from(players));
    let hud_players = entry
        .ui
        .texts
        .iter()
        .filter(|text| text.pane.starts_with("player-"))
        .count();
    assert_eq!(hud_players, usize::from(players));
    let mut inputs = vec![Input::default(); usize::from(players)];
    inputs[usize::from(players - 1)].right = true;
    let clear = (0..40)
        .map(|_| engine.tick(None, &inputs).unwrap())
        .find(|f| f.screen == Screen::CourseClear)
        .unwrap();
    assert!(clear.committed_save.is_some());
    assert_eq!(engine.session().save_slot().courses[0][0].star_coins(), 2);
    assert!(
        engine.session().players[usize::from(players - 1)]
            .position
            .x
            > engine.session().players[0].position.x
    );
}

#[test]
fn two_player_story_gameplay_and_hud() {
    co_op(2);
}

#[test]
fn three_player_story_gameplay_and_hud() {
    co_op(3);
}

#[test]
fn four_player_story_gameplay_and_hud() {
    co_op(4);
}

#[test]
fn simultaneous_coin_pickup_is_awarded_only_once() {
    let mut engine = engine();
    let mut stage = spec(region(92.0, 112.0));
    stage.star_coins[2] = Some(region(25.0, 45.0));
    engine.register_course(course(0, 0), stage).unwrap();
    map(&mut engine, 4);
    let output = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(
        output
            .cues
            .iter()
            .filter(|(_, cue)| *cue == AudioCue::Coin)
            .count(),
        1
    );
    assert_eq!(engine.session().hud.star_coins, 1);
    let symbols: Vec<_> = output
        .ui
        .texts
        .iter()
        .filter(|t| t.pane.starts_with("star-coin"))
        .map(|t| t.text.as_str())
        .collect();
    assert_eq!(symbols, ["☆", "☆", "★"]);
}

#[test]
fn timer_expiry_emits_game_over_and_returns_to_map() {
    let mut engine = engine();
    let mut stage = spec(region(250.0, 300.0));
    stage.time_limit = 1;
    engine.register_course(course(0, 0), stage).unwrap();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    for _ in 1..59 {
        frame(&mut engine);
    }
    let fail = frame(&mut engine);
    assert_eq!(fail.screen, Screen::GameOver);
    assert!(fail.committed_save.is_some());
    assert_eq!(
        menu(&mut engine, MenuAction::Confirm).screen,
        Screen::WorldMap
    );
    assert!(engine.session().active_stage().is_none());
}

#[test]
fn tide_causes_game_over_without_a_false_goal() {
    let mut engine = engine();
    let mut stage = spec(region(22.0, 48.0));
    stage.environment = Environment {
        tide: Some(Tide {
            hazard: Hazard::Lava,
            low: 30.0,
            high: 30.0,
            rise_ticks: 0,
            hold_ticks: 1,
            fall_ticks: 0,
            rest_ticks: 0,
        }),
        ..Environment::default()
    };
    engine.register_course(course(0, 0), stage).unwrap();
    map(&mut engine, 1);
    let output = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(output.screen, Screen::GameOver);
    assert_eq!(engine.session().save_slot().courses[0][0].0, 0);
    assert!(output.world.unwrap().effects.is_empty());
}

#[test]
fn pause_retains_world_and_freezes_gameplay_and_pcm() {
    let mut engine = configured();
    map(&mut engine, 1);
    let entering = menu(&mut engine, MenuAction::Confirm);
    engine.set_bgm(Some(stream(0x32)), 0);
    let advancing = frame(&mut engine);
    assert_ne!(entering.world, advancing.world);
    let cursor = engine.bgm_position();
    let pause = menu(&mut engine, MenuAction::Pause);
    assert_eq!(pause.screen, Screen::PauseMenu);
    assert_eq!(pause.world, advancing.world);
    assert!(pause.pcm.iter().all(|sample| *sample == [0; 2]));
    for _ in 0..4 {
        right(&mut engine);
    }
    assert_eq!(engine.bgm_position(), cursor);
    let resumed = menu(&mut engine, MenuAction::Pause);
    assert_eq!(resumed.screen, Screen::Stage);
    assert_eq!(resumed.world.unwrap().tick, 3);
    assert!(resumed.pcm.iter().any(|sample| *sample != [0; 2]));
}

#[test]
fn pause_options_remain_paused_until_stage_resumes() {
    let mut engine = configured();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Pause);
    menu(&mut engine, MenuAction::Next);
    menu(&mut engine, MenuAction::Next);
    assert_eq!(
        menu(&mut engine, MenuAction::Confirm).screen,
        Screen::Options
    );
    assert_eq!(engine.session().tick_count(), 1);
    assert_eq!(
        menu(&mut engine, MenuAction::Back).screen,
        Screen::PauseMenu
    );
    assert_eq!(menu(&mut engine, MenuAction::Back).screen, Screen::Stage);
    assert_eq!(engine.session().tick_count(), 2);
}

#[test]
fn abandoning_a_stage_does_not_commit_progress() {
    let mut engine = configured();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    menu(&mut engine, MenuAction::Pause);
    menu(&mut engine, MenuAction::Next);
    let departure = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(departure.screen, Screen::WorldMap);
    assert!(departure.world.is_none());
    assert!(departure.committed_save.is_none());
    assert!(engine.session().active_stage().is_none());
}

#[test]
fn star_road_unlocks_after_eight_worlds_and_twenty_four_coins_in_the_source_world() {
    let mut graph = CourseUnlockGraph::default();
    let mut roster = Vec::new();
    for world in 0..8 {
        for stage in 0..8 {
            let role = if stage == 7 {
                CourseRole::Castle
            } else {
                CourseRole::Regular
            };
            roster.push(CampaignCourse {
                id: course(world, stage),
                role,
                star_coins: 7,
                secret_exit: false,
            });
            if stage < 7 || world < 7 {
                let next = if stage == 7 {
                    course(world + 1, 0)
                } else {
                    course(world, stage + 1)
                };
                graph.add(UnlockEdge {
                    from: course(world, stage),
                    to: next,
                    requires_secret: false,
                });
            }
        }
        roster.push(CampaignCourse {
            id: course(8, world),
            role: CourseRole::StarRoad,
            star_coins: 7,
            secret_exit: false,
        });
    }
    let mut engine = NativeEngine::boot(
        &valid_save(),
        graph.clone(),
        Some(Campaign::new(roster.clone()).unwrap()),
    )
    .unwrap();
    for world in 0..9 {
        for stage in 0..8 {
            let mut item = spec(region(22.0, 48.0));
            if world == 0 || world == 8 {
                item.star_coins = [Some(region(22.0, 48.0)); 3];
            }
            engine.register_course(course(world, stage), item).unwrap();
        }
    }
    map(&mut engine, 1);
    select(&mut engine, course(8, 0));
    assert_eq!(
        engine
            .tick(Some(Command::Menu(MenuAction::Confirm)), &[])
            .err(),
        Some(EngineError::LockedCourse(course(8, 0)))
    );
    for world in 0..8 {
        for stage in 0..8 {
            select(&mut engine, course(world, stage));
            assert_eq!(
                menu(&mut engine, MenuAction::Confirm).screen,
                Screen::CourseClear
            );
            menu(&mut engine, MenuAction::Confirm);
        }
    }
    assert!(engine.session().can_enter(course(8, 0)).unwrap());
    assert!(!engine.session().can_enter(course(8, 1)).unwrap());
    select(&mut engine, course(8, 0));
    let saved = menu(&mut engine, MenuAction::Confirm)
        .committed_save
        .unwrap();
    let restored = NativeEngine::boot(&saved, graph, Some(Campaign::new(roster).unwrap())).unwrap();
    assert!(restored.session().can_enter(course(8, 0)).unwrap());
    assert_eq!(restored.session().save_slot().courses[8][0].star_coins(), 7);
    assert_ne!(
        restored.session().save_slot().completion.0 & Completion::FINAL_BOSS,
        0
    );
}

#[test]
fn gameplay_cue_creates_one_mixer_voice_and_advances_it_across_frames() {
    let mut engine = configured();
    map(&mut engine, 1);
    menu(&mut engine, MenuAction::Confirm);
    let jump = engine
        .tick(
            None,
            &[Input {
                jump: true,
                ..Input::default()
            }],
        )
        .unwrap();
    assert_eq!(
        jump.cues.iter().map(|(_, cue)| *cue).collect::<Vec<_>>(),
        vec![AudioCue::Jump]
    );
    assert!(jump.pcm.iter().all(|sample| *sample != [0; 2]));
    let tail = frame(&mut engine);
    assert!(tail.cues.is_empty());
    assert!(tail.pcm.iter().all(|sample| *sample != [0; 2]));
    let end = frame(&mut engine);
    assert!(end.pcm[..600].iter().all(|sample| *sample != [0; 2]));
    assert!(end.pcm[600..].iter().all(|sample| *sample == [0; 2]));
}

#[test]
fn caller_layout_is_evaluated_with_menu_text_on_top() {
    use game_files::brlyt::{Kind, Layout, Pane, Surface};
    let mut engine = configured();
    engine.set_layout(
        Screen::Title,
        Layout {
            centered: false,
            size: [640.0, 480.0],
            textures: vec![],
            fonts: vec![],
            materials: vec![],
            panes: vec![Pane {
                name: "title-background".into(),
                parent: None,
                flags: 1,
                origin: 0,
                alpha: 255,
                translate: [4.0, 8.0, 0.0],
                rotate: [0.0; 3],
                scale: [1.0; 2],
                size: [32.0, 18.0],
                kind: Kind::Picture(Surface {
                    corner_colors: [[255; 4]; 4],
                    material: 0,
                    tex_coords: vec![],
                }),
                user_data: Vec::new(),
            }],
            groups: vec![],
        },
    );
    let title = frame(&mut engine);
    assert_eq!(title.ui.quads[0].pane, "title-background");
    assert!(title.ui.texts.iter().any(|t| t.text == "Press Confirm"));
    assert!(menu(&mut engine, MenuAction::Confirm).ui.quads.is_empty());
}

#[test]
fn fresh_boots_produce_identical_world_ui_and_pcm_digests_through_course_clear() {
    let mut a = configured();
    let mut b = configured();
    let mut last = None;
    for action in [MenuAction::Confirm; 5] {
        let (left, right) = (menu(&mut a, action), menu(&mut b, action));
        assert_eq!(left.digests(), right.digests());
        last = Some(left);
    }
    assert!(last.unwrap().digests().world.is_some());
    for _ in 0..40 {
        let (left, right) = (right(&mut a), right(&mut b));
        assert_eq!(left.digests(), right.digests());
        assert_eq!(left, right);
        if left.screen == Screen::CourseClear {
            return;
        }
    }
    panic!("fixture did not clear");
}

#[test]
fn mid_stage_snapshot_replays_world_ui_audio_and_save_until_course_clear() {
    let mut original = configured();
    map(&mut original, 4);
    original.set_bgm(Some(stream(0x42)), 0);
    menu(&mut original, MenuAction::Confirm);
    for _ in 0..7 {
        right(&mut original);
    }
    let checkpoint = original.snapshot();
    let mut restored = NativeEngine::from_snapshot(&checkpoint).unwrap();
    for _ in 0..35 {
        let (left, right) = (right(&mut original), right(&mut restored));
        assert_eq!(left.digests(), right.digests());
        assert_eq!(left, right);
        assert_eq!(
            original.session().snapshot_digest(),
            restored.session().snapshot_digest()
        );
        if left.screen == Screen::CourseClear {
            assert!(right.committed_save.is_some());
            return;
        }
    }
    panic!("fixture did not complete after restore");
}

#[test]
fn mid_voice_snapshot_restores_cursor_and_crossfade_not_just_music_selection() {
    let mut original = configured();
    map(&mut original, 1);
    original.set_bgm(Some(stream(0x32)), 0);
    menu(&mut original, MenuAction::Confirm);
    original.set_bgm(Some(stream(0x76)), 2_100);
    let jump = original
        .tick(
            None,
            &[Input {
                jump: true,
                ..Input::default()
            }],
        )
        .unwrap();
    assert!(jump.cues.iter().any(|(_, c)| *c == AudioCue::Jump));
    let checkpoint = original.snapshot();
    let mut resumed = engine();
    resumed.load_snapshot(&checkpoint).unwrap();
    assert_eq!(original.bgm_position(), resumed.bgm_position());
    for _ in 0..8 {
        let (left, right) = (frame(&mut original), frame(&mut resumed));
        assert_eq!(left.pcm, right.pcm);
        assert_eq!(left.digests(), right.digests());
    }
}

#[test]
fn paused_checkpoint_resumes_with_identical_audio_and_ui() {
    let mut original = configured();
    map(&mut original, 2);
    original.set_bgm(Some(stream(0x42)), 0);
    menu(&mut original, MenuAction::Confirm);
    menu(&mut original, MenuAction::Pause);
    menu(&mut original, MenuAction::Next);
    let mut restored = NativeEngine::from_snapshot(&original.snapshot()).unwrap();
    assert_eq!(restored.screen().selected, 1);
    assert_eq!(frame(&mut restored), frame(&mut original));
    assert_eq!(
        menu(&mut restored, MenuAction::Back),
        menu(&mut original, MenuAction::Back)
    );
}

#[test]
fn spotlight_centers_are_forwarded_from_the_runtime() {
    let mut engine = engine();
    let mut stage = spec(region(92.0, 112.0));
    stage.environment.spotlight_radius = Some(25.0);
    engine.register_course(course(0, 0), stage).unwrap();
    map(&mut engine, 2);
    let output = menu(&mut engine, MenuAction::Confirm);
    assert_eq!(output.spotlights.len(), 2);
    assert_eq!(
        output.spotlights[0].center,
        engine.session().players[0].position
    );
    assert_eq!(output.spotlights[1].radius, 25.0);
}

fn ghost_tape(seats: u8, frames: u32) -> native_runtime::party_replay::PartyReplay {
    let mut tape = native_runtime::party_replay::PartyReplay::new(seats).unwrap();
    for _ in 0..frames {
        tape.push(
            &[Input {
                right: true,
                ..Input::default()
            }; 4][..usize::from(seats)],
        )
        .unwrap();
    }
    tape
}

#[test]
fn ghost_is_tick_aligned_and_cannot_change_live_collision_or_save_state() {
    let mut live = configured();
    map(&mut live, 1);
    menu(&mut live, MenuAction::Confirm);
    let initial = live.snapshot();
    let mut plain = NativeEngine::from_snapshot(&initial).unwrap();
    let mut reference = NativeEngine::from_snapshot(&initial).unwrap();
    live.set_ghost_replay(&ghost_tape(1, 12)).unwrap();
    for _ in 0..8 {
        let race = frame(&mut live);
        let baseline = frame(&mut plain);
        right(&mut reference);
        let ghost = race.world.as_ref().unwrap().sprites.last().unwrap();
        assert_eq!(ghost.position, reference.session().players[0].position);
        assert_ne!(race.digests().world, baseline.digests().world);
        assert_eq!(
            live.session().snapshot_digest(),
            plain.session().snapshot_digest()
        );
        assert_eq!(race.digests().pcm, baseline.digests().pcm);
    }
}

#[test]
fn race_clock_and_ghost_freeze_in_pause_and_resume_after_restore() {
    let mut game = configured();
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    game.set_ghost_replay(&ghost_tape(1, 20)).unwrap();
    frame(&mut game);
    let pause = menu(&mut game, MenuAction::Pause);
    let next = frame(&mut game);
    assert_eq!(pause.digests().world, next.digests().world);
    assert_eq!(game.speedrun().unwrap().current().unwrap().course_ticks, 1);
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(
        menu(&mut game, MenuAction::Pause).digests(),
        menu(&mut restored, MenuAction::Pause).digests()
    );
    assert_eq!(game.speedrun().unwrap().current().unwrap().course_ticks, 2);
}

#[test]
fn ghost_rejects_recordings_from_a_different_party_or_start_state() {
    use native_runtime::party_replay::ReplayDigests;
    let mut game = configured();
    map(&mut game, 2);
    menu(&mut game, MenuAction::Confirm);
    assert!(game.set_ghost_replay(&ghost_tape(1, 5)).is_err());
    let mut wrong = ghost_tape(2, 5);
    wrong.set_digests(ReplayDigests {
        initial_state: 0,
        final_state: 0,
        frames: 0,
    });
    assert!(game.set_ghost_replay(&wrong).is_err());
    assert!(game.speedrun().is_none());
}

#[test]
fn clearing_freezes_and_preserves_the_split_when_returning_to_map() {
    let mut game = configured();
    game.enable_speedrun();
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    for _ in 0..80 {
        if right(&mut game).screen == Screen::CourseClear {
            break;
        }
    }
    let split = game.speedrun().unwrap().last_split().unwrap();
    assert_eq!(split.world_ticks, split.course_ticks);
    menu(&mut game, MenuAction::Confirm);
    assert_eq!(game.speedrun().unwrap().last_split(), Some(split));
    assert_eq!(game.speedrun().unwrap().current(), None);
}

#[test]
fn sound_captions_and_palette_round_trip_with_engine_state() {
    let mut game = configured();
    game.set_hud_palette(native_ui::accessibility::HudPalette::HighContrast);
    game.set_sound_captions(true);
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    let jump = Input {
        jump: true,
        ..Input::default()
    };
    let cue = game.tick(None, &[jump]).unwrap();
    assert!(cue
        .ui
        .texts
        .iter()
        .any(|text| text.pane.starts_with("sound-caption-")));
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(frame(&mut game).digests(), frame(&mut restored).digests());
}

fn rollback_ready(seats: u8) -> NativeEngine {
    let mut game = configured();
    map(&mut game, seats);
    menu(&mut game, MenuAction::Confirm);
    game
}

#[test]
fn rollback_confirms_corrected_stereo_and_cues_exactly_once() {
    use native_engine::rollback::NativeRollback;
    let mut baseline = rollback_ready(2);
    let mut party = NativeRollback::new(
        NativeEngine::from_snapshot(&baseline.snapshot()).unwrap(),
        8,
    )
    .unwrap();
    let silent = Input::default();
    let jump = Input {
        jump: true,
        ..Input::default()
    };
    let first = baseline.tick(None, &[silent, jump]).unwrap();
    let second = baseline.tick(None, &[silent, silent]).unwrap();
    party.push(3, [Some(silent), None, None, None]).unwrap();
    party
        .push(3, [Some(silent), Some(silent), None, None])
        .unwrap();
    let preview = party.preview().unwrap();
    assert!(preview.pcm.iter().all(|sample| *sample == [0, 0]));
    assert!(preview.cues.is_empty());
    assert!(party.drain_confirmed().is_empty());
    party.receive(0, 1, jump).unwrap();
    party.receive(0, 1, jump).unwrap();
    let confirmed = party.drain_confirmed();
    assert_eq!(confirmed[0].1, first);
    assert_eq!(confirmed[1].1, second);
    assert!(confirmed[0]
        .1
        .cues
        .iter()
        .any(|(_, cue)| *cue == AudioCue::Jump));
    assert!(party.drain_confirmed().is_empty());
}

#[test]
fn native_rollback_shows_jitter_and_depth_on_preview_only() {
    let mut party = native_engine::rollback::NativeRollback::new(rollback_ready(2), 8).unwrap();
    party
        .push(3, [Some(Input::default()), None, None, None])
        .unwrap();
    party
        .push(
            3,
            [Some(Input::default()), Some(Input::default()), None, None],
        )
        .unwrap();
    party
        .receive(
            0,
            1,
            Input {
                right: true,
                ..Input::default()
            },
        )
        .unwrap();
    let preview = party.preview().unwrap();
    assert!(preview
        .ui
        .texts
        .iter()
        .any(|text| text.pane == "rollback-status" && text.text.contains("ROLLBACK 1 / 2F")));
    assert!(party.drain_confirmed().iter().all(|(_, frame)| frame
        .ui
        .texts
        .iter()
        .all(|text| text.pane != "rollback-status")));
}

#[test]
fn four_seat_engine_rollback_matches_the_known_membership_schedule() {
    let mut baseline = rollback_ready(4);
    let mut peer = native_engine::rollback::NativeRollback::new(
        NativeEngine::from_snapshot(&baseline.snapshot()).unwrap(),
        16,
    )
    .unwrap();
    for tick in 0..12 {
        let mask = if (4..8).contains(&tick) { 7 } else { 15 };
        let inputs = [
            Input::default(),
            Input {
                right: tick % 3 == 0,
                ..Input::default()
            },
            Input::default(),
            Input::default(),
        ];
        let expected =
            native_runtime::rollback::RollbackMachine::advance(&mut baseline, mask, &inputs)
                .unwrap();
        peer.push(
            mask,
            [
                Some(inputs[0]),
                None,
                Some(inputs[2]),
                (mask == 15).then_some(inputs[3]),
            ],
        )
        .unwrap();
        peer.receive(tick, 1, inputs[1]).unwrap();
        let confirmed = peer.drain_confirmed();
        assert_eq!(confirmed[0].1.digests(), expected.digests());
        assert_eq!(
            peer.engine().session().snapshot_digest(),
            baseline.session().snapshot_digest()
        );
    }
}

#[test]
fn challenge_selection_appears_in_save_picker_and_caps_time_and_lives() {
    let mut game = configured();
    game.set_challenges(native_engine::ChallengeRules {
        low_gravity: true,
        countdown: true,
        ironman: true,
    });
    let picker = menu(&mut game, MenuAction::Confirm);
    assert!(picker
        .ui
        .texts
        .iter()
        .any(|line| line.text == "LOW GRAVITY / TIME ATTACK / IRONMAN"));
    for _ in 0..4 {
        menu(&mut game, MenuAction::Confirm);
    }
    assert_eq!(game.session().hud.timer_seconds, 45);
    assert_eq!(game.session().hud.lives, 1);
    assert!(game.session().ironman_enabled());
}

#[test]
fn low_gravity_launch_gains_height_over_the_same_inputs() {
    let mut normal = rollback_ready(2);
    let mut low = NativeEngine::from_snapshot(&normal.snapshot()).unwrap();
    low.set_challenges(native_engine::ChallengeRules {
        low_gravity: true,
        ..Default::default()
    });
    let jump = [Input {
        jump: true,
        ..Input::default()
    }];
    normal.tick(None, &jump).unwrap();
    low.tick(None, &jump).unwrap();
    for _ in 0..8 {
        frame(&mut normal);
        frame(&mut low);
    }
    assert!(low.session().players[0].position.y > normal.session().players[0].position.y);
}

#[test]
fn settings_menu_persists_audio_volume_in_a_new_engine() {
    let mut game = configured();
    assert_eq!(
        menu(&mut game, MenuAction::Settings).screen,
        Screen::Options
    );
    menu(&mut game, MenuAction::Next);
    let ui = menu(&mut game, MenuAction::Decrease).ui;
    assert!(ui.texts.iter().any(|text| text.text == "Music / 90%"));
    let bytes = game.settings_bytes();
    let mut loaded = configured();
    loaded.load_settings(&bytes).unwrap();
    assert_eq!(loaded.settings_bytes(), bytes);
    menu(&mut loaded, MenuAction::Settings);
    let result = menu(&mut loaded, MenuAction::Next);
    assert!(result
        .ui
        .texts
        .iter()
        .any(|text| text.text == "Music / 90%"));
}

#[test]
fn swapped_controls_route_live_interact_input_to_jump() {
    let mut game = configured();
    menu(&mut game, MenuAction::Settings);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Back);
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    let result = game
        .tick(
            None,
            &[Input {
                interact: true,
                ..Default::default()
            }],
        )
        .unwrap();
    assert!(result.cues.iter().any(|(_, cue)| *cue == AudioCue::Jump));
}

#[test]
fn corrupted_settings_leave_an_existing_preference_unchanged() {
    let mut game = configured();
    game.set_hud_palette(native_ui::accessibility::HudPalette::Colorblind);
    let before = game.settings_bytes();
    let mut broken = before;
    broken[6] ^= 1;
    assert!(game.load_settings(&broken).is_err());
    assert_eq!(game.settings_bytes(), before);
}

#[test]
fn hint_shop_purchase_preserves_campaign_coins_and_enables_authored_movie() {
    let mut raw = Save::parse(&valid_save()).unwrap();
    raw.regular[0].courses[0][0].set_star_coins(3);
    let mut game = NativeEngine::boot(&raw.to_bytes(), CourseUnlockGraph::default(), None).unwrap();
    game.register_course(course(0, 0), spec(region(140.0, 180.0)))
        .unwrap();
    game.register_hint_movie(0, ghost_tape(1, 12)).unwrap();
    map(&mut game, 1);
    assert_eq!(menu(&mut game, MenuAction::Hints).screen, Screen::HintShop);
    let purchase = menu(&mut game, MenuAction::Confirm);
    assert!(purchase
        .ui
        .texts
        .iter()
        .any(|text| text.text == "Jump timing / Unlocked"));
    assert_eq!(game.session().save_slot().courses[0][0].star_coins(), 3);
    menu(&mut game, MenuAction::Back);
    menu(&mut game, MenuAction::Confirm);
    game.tick(Some(Command::PlayHint(0)), &[]).unwrap();
    assert_eq!(game.demo_tick(), Some(1));
}

#[test]
fn locked_hint_movie_cannot_start_during_gameplay() {
    let mut game = configured();
    game.register_hint_movie(1, ghost_tape(1, 12)).unwrap();
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    assert!(game.tick(Some(Command::PlayHint(1)), &[]).is_err());
    assert_eq!(game.demo_tick(), None);
}
