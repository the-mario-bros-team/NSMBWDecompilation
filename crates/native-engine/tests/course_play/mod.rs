use super::support::*;
use native_engine::{
    rasterizer::{Framebuffer, Resolution},
    replay::InputScript,
    Command, EngineFrame, NativeEngine,
};
use native_runtime::{
    course_play::{AssistStatus, AssistStep, CheckpointSpec, CourseFeatures, Forage, ForageKind},
    render_list::Marker,
    AudioCue, Campaign, CampaignCourse, CourseRole, CourseUnlockGraph, Environment, Hazard, Input,
    PowerUp, SaveSession, SlotKind, Tide,
};
use native_ui::screens::{MenuAction, Screen};

fn room(
    players: u8,
    deaths: u8,
    setup: impl FnOnce(&mut native_engine::CourseSpec, &mut CourseFeatures),
) -> NativeEngine {
    let id = course(0, 0);
    let mut save = SaveSession::parse(&SaveSession::empty_image()).unwrap();
    save.slot_mut(SlotKind::Regular, 0).unwrap().deaths[0][0] = deaths;
    let roster = (0..8).flat_map(|world| {
        (0..8)
            .map(move |index| CampaignCourse {
                id: course(world, index),
                role: if index == 7 {
                    CourseRole::Castle
                } else {
                    CourseRole::Regular
                },
                star_coins: 7,
                secret_exit: false,
            })
            .chain(std::iter::once(CampaignCourse {
                id: course(8, world),
                role: CourseRole::StarRoad,
                star_coins: 7,
                secret_exit: false,
            }))
    });
    let campaign = Campaign::new(roster).unwrap();
    let mut game = NativeEngine::boot(
        &save.to_bytes(),
        CourseUnlockGraph::default(),
        Some(campaign),
    )
    .unwrap();
    let mut stage = spec(region(410.0, 440.0));
    let mut features = CourseFeatures::default();
    setup(&mut stage, &mut features);
    game.register_course(id, stage).unwrap();
    game.register_course_features(id, features).unwrap();
    for cue in [
        AudioCue::AreaChange,
        AudioCue::PowerUp,
        AudioCue::Checkpoint,
    ] {
        game.set_sound(cue, effect(2200, 800));
    }
    map(&mut game, players);
    game
}

fn start(game: &mut NativeEngine) -> EngineFrame {
    let output = menu(game, MenuAction::Confirm);
    assert_eq!(output.screen, Screen::Stage);
    output
}

fn bubble() -> Input {
    Input {
        bubble: true,
        ..Input::default()
    }
}

fn interact() -> Input {
    Input {
        interact: true,
        ..Input::default()
    }
}

fn checkpoint(x: f32) -> CheckpointSpec {
    CheckpointSpec {
        trigger: region(x - 3.0, x + 3.0),
        respawn: point(x + 30.0, 90.0),
    }
}

fn route() -> Vec<AssistStep> {
    vec![
        AssistStep {
            frames: 12,
            direction: 1,
            jump: false,
        },
        AssistStep {
            frames: 4,
            direction: 1,
            jump: true,
        },
    ]
}

fn ready(_: &mut native_engine::CourseSpec, features: &mut CourseFeatures) {
    features.assist = route();
}

fn marker(frame: &EngineFrame, marker: Marker) -> bool {
    frame
        .world
        .as_ref()
        .unwrap()
        .sprites
        .iter()
        .any(|sprite| sprite.resource == marker as u32)
}

fn label(frame: &EngineFrame, value: &str) -> bool {
    frame.ui.texts.iter().any(|text| text.text == value)
}

#[test]
fn four_player_input_emits_bubble_world_marker() {
    let mut game = room(4, 0, |_, _| {});
    start(&mut game);
    let output = game.tick(None, &[Input::default(), bubble()]).unwrap();
    assert!(marker(&output, Marker::Bubble));
    assert!(game.session().multiplayer.as_ref().unwrap().players[1].bubble);
}

#[test]
fn all_bubbles_commit_exactly_one_course_loss() {
    let mut game = room(3, 0, |_, _| {});
    start(&mut game);
    let out = game.tick(None, &[bubble(); 3]).unwrap();
    assert_eq!(out.screen, Screen::GameOver);
    assert!(out.committed_save.is_some());
    frame(&mut game);
    assert_eq!(game.session().save_slot().deaths[0][0], 1);
}

#[test]
fn bubbled_player_does_not_trigger_goal() {
    let mut game = room(2, 0, |stage, _| {
        stage.normal_goal.min = point(30.0, 44.0);
        stage.normal_goal.max = point(38.0, 55.0);
    });
    start(&mut game);
    let out = game.tick(None, &[bubble()]).unwrap();
    assert_eq!(out.screen, Screen::Stage);
    assert!(marker(&out, Marker::Bubble));
}

#[test]
fn bubble_state_survives_pause_and_snapshot() {
    let mut game = room(2, 0, |_, _| {});
    start(&mut game);
    game.tick(None, &[bubble()]).unwrap();
    menu(&mut game, MenuAction::Pause);
    let paused_tick = game.session().tick_count();
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    for _ in 0..15 {
        assert_eq!(frame(&mut game).digests(), frame(&mut restored).digests());
    }
    assert_eq!(game.session().tick_count(), paused_tick);
    let out = menu(&mut game, MenuAction::Pause);
    assert_eq!(out, menu(&mut restored, MenuAction::Pause));
    assert!(marker(&out, Marker::Bubble));
}

#[test]
fn teammate_jump_contact_rescues_and_plays_pcm() {
    let mut game = room(2, 0, |_, _| {});
    start(&mut game);
    game.tick(None, &[bubble()]).unwrap();
    for _ in 0..12 {
        frame(&mut game);
    }
    let jump = Input {
        jump: true,
        jump_held: true,
        ..Input::default()
    };
    let rescued = (0..5)
        .map(|_| game.tick(None, &[Input::default(), jump]).unwrap())
        .find(|out| !marker(out, Marker::Bubble))
        .unwrap();
    assert!(rescued
        .cues
        .iter()
        .any(|(_, cue)| *cue == AudioCue::PowerUp));
    assert!(rescued.pcm.iter().any(|sample| *sample != [0; 2]));
}

#[test]
fn reached_checkpoint_renders_and_mixes_its_cue() {
    let mut game = room(1, 0, |_, features| {
        features.checkpoint = Some(checkpoint(34.0))
    });
    let out = start(&mut game);
    assert!(marker(&out, Marker::CheckpointActive));
    assert!(label(&out, "CHECKPOINT REACHED"));
    assert!(out.cues.iter().any(|(_, cue)| *cue == AudioCue::Checkpoint));
    assert!(out.pcm.iter().any(|sample| *sample != [0; 2]));
}

#[test]
fn unreached_checkpoint_has_distinct_visual_state() {
    let mut game = room(1, 0, |_, features| {
        features.checkpoint = Some(checkpoint(170.0))
    });
    let out = start(&mut game);
    assert!(marker(&out, Marker::Checkpoint));
    assert!(!label(&out, "CHECKPOINT REACHED"));
}

#[test]
fn checkpoint_recovers_from_rising_tide_in_play() {
    let mut game = room(1, 0, |stage, features| {
        features.checkpoint = Some(checkpoint(34.0));
        stage.environment = Environment {
            tide: Some(Tide {
                hazard: Hazard::Lava,
                low: 0.0,
                high: 48.0,
                rise_ticks: 4,
                hold_ticks: 20,
                fall_ticks: 0,
                rest_ticks: 1,
            }),
            ..Environment::default()
        };
    });
    start(&mut game);
    for _ in 0..6 {
        assert_eq!(frame(&mut game).screen, Screen::Stage);
    }
    assert_eq!(game.session().save_slot().lives[0], 4);
    assert!(game.session().players[0].position.y > 75.0);
}

#[test]
fn feature_registration_rejects_unknown_course() {
    assert!(engine()
        .register_course_features(course(0, 0), CourseFeatures::default())
        .is_err());
}

#[test]
fn assist_marker_and_banner_wait_for_eighth_loss() {
    for deaths in [7, 8] {
        let mut game = room(1, deaths, ready);
        let out = start(&mut game);
        assert_eq!(marker(&out, Marker::Assist), deaths == 8);
        assert_eq!(label(&out, "COURSE ASSIST READY"), deaths == 8);
    }
}

#[test]
fn assist_rejects_map_commands_and_coop_start() {
    let mut game = room(2, 8, ready);
    assert!(game.tick(Some(Command::StartAssist), &[]).is_err());
    start(&mut game);
    assert!(game.tick(Some(Command::StartAssist), &[]).is_err());
}

#[test]
fn assist_moves_and_can_hand_control_back_early() {
    let mut game = room(1, 8, ready);
    start(&mut game);
    let output = game.tick(Some(Command::StartAssist), &[]).unwrap();
    assert!(label(&output, "COURSE ASSIST ACTIVE"));
    for _ in 0..5 {
        frame(&mut game);
    }
    assert!(game.session().players[0].position.x > 40.0);
    game.tick(Some(Command::StopAssist), &[]).unwrap();
    assert_eq!(game.session().assist_status(), Some(AssistStatus::Ready));
}

#[test]
fn assist_reaches_course_goal_and_commits_save() {
    let mut game = room(1, 8, |stage, features| {
        stage.normal_goal = region(49.0, 58.0);
        features.assist = route();
    });
    start(&mut game);
    game.tick(Some(Command::StartAssist), &[]).unwrap();
    let out = (0..20)
        .map(|_| frame(&mut game))
        .find(|out| out.screen == Screen::CourseClear)
        .unwrap();
    assert!(out.committed_save.is_some());
}

#[test]
fn mid_assist_snapshot_matches_world_ui_pcm_and_pixels() {
    let mut game = room(1, 8, ready);
    start(&mut game);
    game.tick(Some(Command::StartAssist), &[]).unwrap();
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    let mut before = Framebuffer::new(Resolution::R640x360);
    let mut after = Framebuffer::new(Resolution::R640x360);
    for _ in 0..19 {
        let baseline = frame(&mut game);
        let replay = frame(&mut restored);
        assert_eq!(baseline.digests(), replay.digests());
        before.render(&baseline);
        after.render(&replay);
        assert_eq!(before.pixel_digest(), after.pixel_digest());
    }
}

#[test]
fn eight_real_timeouts_unlock_assist_and_write_loss_counts() {
    let mut game = room(1, 0, |stage, features| {
        stage.time_limit = 1;
        features.assist = route();
    });
    for loss in 1..=8 {
        start(&mut game);
        let output = (0..60)
            .map(|_| frame(&mut game))
            .find(|out| out.screen == Screen::GameOver)
            .unwrap();
        let save = SaveSession::parse(&output.committed_save.unwrap()).unwrap();
        assert_eq!(save.selected_slot().deaths[0][0], loss);
        assert_eq!(
            menu(&mut game, MenuAction::Confirm).screen,
            Screen::WorldMap
        );
    }
    assert!(label(&start(&mut game), "COURSE ASSIST READY"));
}

#[test]
fn glider_fruit_reward_updates_player_audio_and_markers() {
    let mut game = room(1, 0, |_, features| {
        features.glider = Some(point(34.0, 28.0));
        features.forage = vec![
            Forage {
                position: point(49.0, 28.0),
                kind: ForageKind::Fruit
            };
            3
        ];
    });
    let out = start(&mut game);
    assert!(marker(&out, Marker::Glider));
    assert!(marker(&out, Marker::Item));
    for _ in 0..2 {
        game.tick(None, &[interact()]).unwrap();
        frame(&mut game);
    }
    let out = game.tick(None, &[interact()]).unwrap();
    assert_eq!(game.session().players[0].power, PowerUp::Super);
    assert!(out.pcm.iter().any(|sample| *sample != [0; 2]));
    assert!(!marker(&out, Marker::Item));
}

#[test]
fn replay_parser_expands_bubble_and_interact() {
    let script: InputScript = "b*3 i .".parse().unwrap();
    assert_eq!(script.len(), 5);
    assert_eq!(script.input_at(1), bubble());
    assert_eq!(script.input_at(3), interact());
    assert_eq!(script.input_at(4), Input::default());
}

#[test]
fn authored_movement_and_companion_audio_replay_through_engine_checkpoint() {
    use native_runtime::stage_dynamics::{AutoScroll, StageDynamics};
    let mut game = room(4, 0, |stage, features| {
        features.glider = Some(stage.spawn);
    });
    game.register_stage_dynamics(
        course(0, 0),
        StageDynamics {
            advanced_movement: true,
            scroll: Some(AutoScroll {
                start_x: 40.0,
                end_x: 180.0,
                speed: 2.0,
                max_lag: None,
            }),
        },
    )
    .unwrap();
    game.set_music_stems(Some(stream(0x23)), None);
    start(&mut game);
    let mut held = [Input::default(); 4];
    held[0] = interact();
    game.tick(None, &held).unwrap();
    assert!(game.session().companion_mounted());
    assert!(game.music_state().percussion);
    game.tick(None, &[Input::default(); 4]).unwrap();
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();

    let mut frames = vec![[Input::default(); 4]; 9];
    frames[0][0] = Input {
        crouch: true,
        interact: true,
        ..Input::default()
    };
    frames[2][0] = Input {
        spin: true,
        right: true,
        ..Input::default()
    };
    frames[4][0] = Input {
        ground_pound: true,
        ..Input::default()
    };
    for input in frames {
        let actual = game.tick(None, &input).unwrap();
        let replay = restored.tick(None, &input).unwrap();
        assert_eq!(actual.digests(), replay.digests());
        assert_eq!(
            game.session().snapshot_digest(),
            restored.session().snapshot_digest()
        );
        assert!(!game.music_state().percussion);
    }
    assert!(!game.session().companion_mounted());
}
