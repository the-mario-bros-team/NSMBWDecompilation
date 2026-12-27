use super::*;
use native_runtime::{
    course_play::{AssistStatus, AssistStep, CheckpointSpec, CourseFeatures, Forage, ForageKind},
    player::Motion,
    render_list::Marker,
    Aabb, AudioCue, Environment, Hazard, Input, PowerUp, SaveSession, SessionPhase, SlotKind, Tide,
    TileCell, TileKind,
};

fn game(players: u8, mode: MultiplayerMode, lives: u8) -> GameSession {
    let image = SaveSession::empty_image();
    let mut save = SaveSession::parse(&image).unwrap();
    save.slot_mut(SlotKind::Regular, 0)
        .unwrap()
        .lives
        .fill(lives);
    let mut grid = CollisionGrid::new(32, 16);
    for column in 0..32 {
        grid.set(
            column,
            0,
            TileCell {
                flags: game_files::tileset::flag::SOLID_MASK,
                kind: TileKind::Solid,
                ..TileCell::default()
            },
        );
    }
    let mut game = GameSession::new(&save.to_bytes(), route_graph(), grid)
        .unwrap()
        .with_campaign(Campaign::new(campaign_courses()).unwrap());
    game.enter_stage(course(0, 0), stage(), players, mode)
        .unwrap();
    for (i, player) in game.players.iter_mut().enumerate() {
        player.position = point(32.0 + 64.0 * i as f32, 28.0);
    }
    game
}

fn co_op(players: u8) -> GameSession {
    game(players, MultiplayerMode::StoryCoop, 5)
}

fn bubble() -> Input {
    Input {
        bubble: true,
        ..Input::default()
    }
}

fn action() -> Input {
    Input {
        interact: true,
        ..Input::default()
    }
}

fn team(game: &GameSession) -> &native_runtime::Multiplayer {
    game.multiplayer.as_ref().unwrap()
}

fn hazard(y: f32) -> Environment {
    Environment {
        tide: Some(Tide {
            hazard: Hazard::Poison,
            low: y,
            high: y,
            rise_ticks: 0,
            hold_ticks: 0,
            fall_ticks: 0,
            rest_ticks: 1,
        }),
        ..Environment::default()
    }
}

fn checkpoint() -> CheckpointSpec {
    CheckpointSpec {
        trigger: Aabb {
            min: point(28.0, 20.0),
            max: point(39.0, 36.0),
        },
        respawn: point(128.0, 60.0),
    }
}

fn with_checkpoint() -> GameSession {
    let mut game = co_op(1);
    game.configure_course_features(CourseFeatures {
        checkpoint: Some(checkpoint()),
        ..CourseFeatures::default()
    })
    .unwrap();
    game
}

fn practice(lost: u8) -> GameSession {
    let mut game = co_op(1);
    game.configure_course_features(CourseFeatures {
        assist: vec![
            AssistStep {
                frames: 5,
                direction: 1,
                jump: false,
            },
            AssistStep {
                frames: 3,
                direction: 0,
                jump: true,
            },
        ],
        ..CourseFeatures::default()
    })
    .unwrap();
    for _ in 0..lost {
        game.record_death().unwrap();
    }
    game
}

fn glider(kinds: &[ForageKind]) -> GameSession {
    let mut game = co_op(1);
    game.configure_course_features(CourseFeatures {
        glider: Some(point(32.0, 28.0)),
        forage: kinds
            .iter()
            .map(|kind| Forage {
                kind: *kind,
                position: point(49.0, 28.0),
            })
            .collect(),
        ..CourseFeatures::default()
    })
    .unwrap();
    game
}

#[test]
fn voluntary_bubble_preserves_lives_and_marks_sprite() {
    let mut game = co_op(2);
    let tick = game.tick(&[bubble()]).unwrap();
    assert!(team(&game).players[0].bubble);
    assert_eq!(game.save_slot().lives[0], 5);
    assert!(tick
        .frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Bubble as u32));
}

#[test]
fn solo_and_competitive_bubble_inputs_are_ignored() {
    let mut solo = co_op(1);
    assert_eq!(solo.tick(&[bubble()]).unwrap().phase, SessionPhase::Stage);
    let mut race = game(2, MultiplayerMode::CoinBattle, 5);
    race.tick(&[bubble(), bubble()]).unwrap();
    assert!(team(&race).players.iter().all(|player| !player.bubble));
}

#[test]
fn teammate_contact_rescues_after_bubble_delay() {
    let mut game = co_op(2);
    game.tick(&[bubble()]).unwrap();
    game.players[1].position = point(32.0, 55.0);
    game.tick(&[]).unwrap();
    assert!(team(&game).players[0].bubble);
    for _ in 0..11 {
        game.players[1].position = point(32.0, 55.0);
        game.players[1].velocity = Vec3::ZERO;
        game.tick(&[bubble()]).unwrap();
    }
    assert!(!team(&game).players[0].bubble);
    assert!(game.players[0].invincibility > 0);
    game.tick(&[bubble()]).unwrap();
    assert!(!team(&game).players[0].bubble);
}

#[test]
fn distant_and_bubbled_players_cannot_rescue() {
    let mut game = co_op(3);
    game.players[1].position = game.players[0].position;
    game.tick(&[bubble(), bubble()]).unwrap();
    for _ in 0..18 {
        game.tick(&[]).unwrap();
    }
    assert!(team(&game).players[0].bubble);
    assert!(team(&game).players[1].bubble);
    assert!(!team(&game).players[2].bubble);
}

#[test]
fn all_bubbled_party_wipes_once_even_with_checkpoint() {
    let mut game = co_op(4);
    game.configure_course_features(CourseFeatures {
        checkpoint: Some(checkpoint()),
        ..CourseFeatures::default()
    })
    .unwrap();
    game.tick(&[]).unwrap();
    assert!(game.checkpoint_active());
    assert_eq!(
        game.tick(&[bubble(); 4]).unwrap().phase,
        SessionPhase::GameOver
    );
    assert_eq!(game.save_slot().deaths[0][0], 1);
    game.game_over();
    assert_eq!(game.save_slot().deaths[0][0], 1);
}

#[test]
fn hazard_death_consumes_one_life_and_bubbles_near_survivor() {
    let mut game = co_op(2);
    game.players[1].position.y = 60.0;
    game.set_environment(hazard(18.0));
    let result = game.tick(&[]).unwrap();
    assert_eq!(result.hazard_hits, [(0, Hazard::Poison)]);
    assert_eq!(game.save_slot().lives[..2], [4, 5]);
    assert!(team(&game).players[0].bubble);
    assert!(game.players[0].position.y > 60.0);
}

#[test]
fn no_remaining_lives_means_no_rescue_bubble() {
    let mut game = game(2, MultiplayerMode::StoryCoop, 1);
    game.players[1].position.y = 60.0;
    game.set_environment(hazard(18.0));
    game.tick(&[]).unwrap();
    assert!(!team(&game).players[0].alive);
    assert!(!team(&game).players[0].bubble);
    assert_eq!(game.save_slot().lives[0], 0);
    assert_eq!(game.phase(), SessionPhase::Stage);
}

#[test]
fn solo_hazard_without_reached_checkpoint_is_game_over() {
    let mut game = with_checkpoint();
    game.set_environment(hazard(18.0));
    assert_eq!(game.tick(&[]).unwrap().phase, SessionPhase::GameOver);
    assert!(!game.checkpoint_active());
}

#[test]
fn checkpoint_activates_once_and_changes_marker() {
    let mut game = with_checkpoint();
    let frame = game.tick(&[]).unwrap().frame;
    assert!(game.checkpoint_active());
    assert!(frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::CheckpointActive as u32));
    game.tick(&[]).unwrap();
    assert_eq!(
        game.audio
            .events()
            .iter()
            .filter(|(_, cue)| *cue == AudioCue::Checkpoint)
            .count(),
        1
    );
}

#[test]
fn active_checkpoint_respawns_at_authored_position_after_hazard() {
    let mut game = with_checkpoint();
    game.tick(&[]).unwrap();
    game.set_environment(hazard(18.0));
    assert_eq!(game.tick(&[]).unwrap().phase, SessionPhase::Stage);
    assert_eq!(game.players[0].position, checkpoint().respawn);
    assert_eq!(game.save_slot().lives[0], 4);
    assert!(game.players[0].invincibility > 0);
}

#[test]
fn checkpoint_is_scoped_to_active_course() {
    let mut game = with_checkpoint();
    game.tick(&[]).unwrap();
    enter(&mut game, course(0, 0), 1);
    assert!(!game.checkpoint_active());
    assert!(!game
        .tick(&[])
        .unwrap()
        .frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Checkpoint as u32));
}

#[test]
fn checkpoint_snapshot_replays_hazard_respawn_exactly() {
    let mut game = with_checkpoint();
    game.tick(&[]).unwrap();
    game.set_environment(hazard(18.0));
    let start = game.snapshot();
    let first = game.tick(&[]).unwrap();
    let mut restored = GameSession::from_snapshot(&start).unwrap();
    assert_eq!(restored.tick(&[]).unwrap(), first);
    assert_eq!(restored.snapshot(), game.snapshot());
}

#[test]
fn assist_requires_eight_losses_and_an_authored_route() {
    assert_eq!(practice(7).assist_status(), None);
    assert!(practice(7).start_assist().is_err());
    assert_eq!(practice(8).assist_status(), Some(AssistStatus::Ready));
    let mut unauthored = co_op(1);
    for _ in 0..9 {
        unauthored.record_death().unwrap();
    }
    assert!(unauthored.start_assist().is_err());
}

#[test]
fn assist_drives_movement_then_returns_control() {
    let mut game = practice(8);
    game.start_assist().unwrap();
    for _ in 0..8 {
        game.tick(&[Input {
            left: true,
            ..Input::default()
        }])
        .unwrap();
    }
    assert!(game.players[0].position.x > 38.0);
    assert!(game.players[0].position.y > 28.0);
    assert_eq!(game.assist_status(), Some(AssistStatus::Ready));
}

#[test]
fn assist_cursor_round_trips_mid_route() {
    let mut game = practice(8);
    game.start_assist().unwrap();
    game.tick(&[]).unwrap();
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    for _ in 0..8 {
        assert_eq!(game.tick(&[]).unwrap(), restored.tick(&[]).unwrap());
    }
    assert_eq!(game.snapshot_digest(), restored.snapshot_digest());
}

#[test]
fn can_end_assist_early() {
    let mut game = practice(8);
    game.start_assist().unwrap();
    assert!(game.stop_assist());
    assert!(!game.stop_assist());
    game.tick(&[Input {
        left: true,
        ..Input::default()
    }])
    .unwrap();
    assert!(game.players[0].position.x < 32.0);
}

#[test]
fn glider_airborne_lift_has_a_finite_budget() {
    let mut game = glider(&[]);
    game.tick(&[action()]).unwrap();
    game.players[0].position.y = 90.0;
    game.players[0].motion = Motion::Airborne;
    // Isolate the glider lift from the player's normal held-jump boost.
    game.players[0].jump_hold = 12;
    let held = Input {
        jump_held: true,
        ..Input::default()
    };
    game.tick(&[held]).unwrap();
    assert!(game.players[0].velocity.y > 0.0);
    for _ in 0..20 {
        game.tick(&[held]).unwrap();
    }
    assert!(game.players[0].velocity.y < 0.0);
}

#[test]
fn three_fruits_grant_a_power_reward_and_held_action_does_not_repeat() {
    let mut game = glider(&[ForageKind::Fruit; 3]);
    for _ in 0..8 {
        game.tick(&[action()]).unwrap();
    }
    assert_eq!(game.players[0].power, PowerUp::Small);
    for _ in 0..2 {
        game.tick(&[]).unwrap();
        game.tick(&[action()]).unwrap();
    }
    assert_eq!(game.players[0].power, PowerUp::Super);
    assert!(game.players[0].invincibility > 0);
}

#[test]
fn seed_throw_has_a_projectile_and_replays_from_snapshot() {
    let mut game = glider(&[ForageKind::Seed]);
    game.tick(&[action()]).unwrap();
    game.tick(&[]).unwrap();
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    let tick = game.tick(&[action()]).unwrap();
    assert!(tick
        .frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Particle as u32 && sprite.position.x > 42.0));
    assert_eq!(restored.tick(&[action()]).unwrap(), tick);
    assert_eq!(restored.snapshot_digest(), game.snapshot_digest());
}

#[test]
fn feature_validation_rejects_nonfinite_positions_and_empty_assist_steps() {
    assert!(CourseFeatures {
        glider: Some(point(f32::NAN, 2.0)),
        ..CourseFeatures::default()
    }
    .validate()
    .is_err());
    assert!(CourseFeatures {
        assist: vec![AssistStep {
            frames: 0,
            direction: 1,
            jump: false
        }],
        ..CourseFeatures::default()
    }
    .validate()
    .is_err());
}

#[test]
fn event_locations_track_the_party_and_survive_snapshot_restore() {
    use native_runtime::course_events::{
        ChannelChange, CourseEvents, EventSwitch, LocationRect, SwitchTrigger,
    };
    let mut game = co_op(2);
    let rectangle = |id, x: f32| LocationRect {
        id,
        bounds: Aabb {
            min: point(x - 12.0, 20.0),
            max: point(x + 12.0, 36.0),
        },
    };
    game.configure_course_events(CourseEvents {
        locations: vec![rectangle(1, 32.0), rectangle(1, 96.0), rectangle(2, 32.0)],
        switches: vec![
            EventSwitch {
                location: 1,
                channel: 63,
                trigger: SwitchTrigger::Enter,
                change: ChannelChange::Toggle,
            },
            EventSwitch {
                location: 2,
                channel: 0,
                trigger: SwitchTrigger::Interact,
                change: ChannelChange::Toggle,
            },
        ],
        ..CourseEvents::default()
    })
    .unwrap();
    game.tick(&[action(), action()]).unwrap();
    assert_eq!(game.event_channels(), 1 << 63 | 1);
    let saved = game.snapshot();
    assert_eq!(&saved[4..6], &5_u16.to_le_bytes());
    let mut restored = GameSession::from_snapshot(&saved).unwrap();
    assert_eq!(restored.snapshot(), saved);
    for input in [
        [action(), action()],
        [Input::default(); 2],
        [action(), action()],
    ] {
        assert_eq!(game.tick(&input).unwrap(), restored.tick(&input).unwrap());
        assert_eq!(game.snapshot(), restored.snapshot());
    }
    assert_eq!(game.event_channels(), 1 << 63);
    game.players[0].position = point(160.0, 28.0);
    game.tick(&[]).unwrap();
    assert_eq!(game.event_channels(), 1 << 63);
    game.players[1].position = point(192.0, 28.0);
    game.tick(&[]).unwrap();
    game.players[0].position = point(32.0, 28.0);
    game.tick(&[]).unwrap();
    assert_eq!(game.event_channels(), 0);
}

#[test]
fn course_event_configuration_rejects_ambiguous_destinations() {
    use native_runtime::course_events::{ConduitRoute, CourseEvents, LocationRect};
    let mut game = co_op(1);
    let rect = LocationRect {
        id: 1,
        bounds: checkpoint().trigger,
    };
    let destination = LocationRect { id: 2, ..rect };
    assert_eq!(
        game.configure_course_events(CourseEvents {
            locations: vec![rect, destination, destination],
            conduits: vec![ConduitRoute {
                source: 1,
                destination: 2,
                channel: None
            }],
            ..CourseEvents::default()
        }),
        Err("invalid or ambiguous conduit route")
    );
    assert_eq!(game.event_channels(), 0);
}

#[test]
fn authored_ice_and_water_tiles_dispatch_existing_player_physics() {
    let mut game = co_op(2);
    game.players[0].position = point(40.0, 28.0);
    game.players[1].position = point(104.0, 28.0);
    let mut grid = game.collision_grid().clone();
    grid.set(2, 0, TileCell::for_kind(TileKind::Ice));
    grid.set(6, 1, TileCell::for_kind(TileKind::Water));
    game.set_collision_grid(grid);
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    let input = [
        Input {
            right: true,
            ..Input::default()
        },
        Input {
            jump: true,
            ..Input::default()
        },
    ];
    assert_eq!(game.tick(&input).unwrap(), restored.tick(&input).unwrap());
    assert_eq!(game.players[0].velocity.x, 0.18);
    assert_eq!(game.players[1].velocity.y, 2.8);
    assert_eq!(game.snapshot(), restored.snapshot());
}

#[test]
fn tile_hazard_costs_one_life_and_uses_the_existing_checkpoint_flow() {
    let mut game = with_checkpoint();
    game.tick(&[]).unwrap();
    assert!(game.checkpoint_active());
    let mut grid = game.collision_grid().clone();
    grid.set(5, 1, TileCell::for_kind(TileKind::Damage));
    game.set_collision_grid(grid);
    game.players[0].position = point(88.0, 28.0);
    let result = game.tick(&[]).unwrap();
    assert_eq!(result.hazard_hits, [(0, Hazard::Tile)]);
    assert_eq!(game.save_slot().lives[0], 4);
    assert_eq!(game.players[0].position, checkpoint().respawn);
}

#[test]
fn story_bounce_uses_swept_contact_without_awarding_competitive_points() {
    let mut game = co_op(4);
    game.players[1].position = point(32.0, 53.0);
    game.players[1].velocity.y = -4.0;
    let report = game.tick(&[]).unwrap();
    assert_eq!(report.phase, SessionPhase::Stage);
    assert!(game.players[1].velocity.y > 0.0);
    assert_eq!(
        game.players[1].position.y,
        game.players[0].position.y + 24.0
    );
    assert_eq!(team(&game).players[1].score, 0);
    assert!(team(&game).players.iter().all(|player| player.alive));
}

#[test]
fn four_player_spatial_cue_origins_survive_runtime_snapshot() {
    let mut game = co_op(4);
    let jump = Input {
        jump: true,
        ..Input::default()
    };
    game.tick(&[jump; 4]).unwrap();
    let snapshot = game.snapshot();
    assert_eq!(&snapshot[4..6], &7_u16.to_le_bytes());
    let mut restored = GameSession::from_snapshot(&snapshot).unwrap();
    let origins = game.audio.drain_with_origins().collect::<Vec<_>>();
    assert_eq!(
        origins,
        restored.audio.drain_with_origins().collect::<Vec<_>>()
    );
    assert_eq!(
        origins
            .into_iter()
            .filter(|&(_, cue, _)| cue == AudioCue::Jump)
            .map(|(_, _, x)| x)
            .collect::<Vec<_>>(),
        [Some(32), Some(96), Some(160), Some(224)]
    );
}

fn scroll_spec(max_lag: Option<f32>) -> native_runtime::stage_dynamics::StageDynamics {
    use native_runtime::stage_dynamics::{AutoScroll, StageDynamics};
    StageDynamics {
        advanced_movement: true,
        scroll: Some(AutoScroll {
            start_x: 32.0,
            end_x: 90.0,
            speed: 2.0,
            max_lag,
        }),
    }
}

#[test]
fn advanced_stage_restores_input_edges_and_autoscroll_on_all_four_seats() {
    let mut game = co_op(4);
    game.configure_stage_dynamics(scroll_spec(None)).unwrap();
    game.tick(&[Input::default(); 4]).unwrap();
    let jump = [Input {
        jump: true,
        jump_held: true,
        ..Input::default()
    }; 4];
    game.tick(&jump).unwrap();
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    for input in [jump, jump, [Input::default(); 4], jump] {
        assert_eq!(game.tick(&input).unwrap(), restored.tick(&input).unwrap());
        assert_eq!(game.snapshot(), restored.snapshot());
    }
}

#[test]
fn an_autoscroll_hit_uses_checkpoint_respawn() {
    let mut game = with_checkpoint();
    game.configure_stage_dynamics(scroll_spec(Some(3.0)))
        .unwrap();
    let first = game.tick(&[]).unwrap();
    assert_eq!(first.frame.camera.x, 34.0);
    assert!(game.checkpoint_active());
    game.tick(&[]).unwrap();
    let hit = game.tick(&[]).unwrap();
    assert_eq!(hit.hazard_hits, [(0, Hazard::Scroll)]);
    assert_eq!(game.players[0].position, checkpoint().respawn);
}

#[test]
fn tide_takes_precedence_if_the_camera_also_overtakes_a_player() {
    let mut game = co_op(1);
    let mut motion = scroll_spec(Some(1.0));
    motion.scroll.as_mut().unwrap().start_x = 75.0;
    game.configure_stage_dynamics(motion).unwrap();
    game.set_environment(hazard(64.0));
    assert_eq!(game.tick(&[]).unwrap().hazard_hits, [(0, Hazard::Poison)]);
}

#[test]
fn competitive_play_cannot_configure_story_camera_hazards() {
    let mut game = game(2, MultiplayerMode::CoinBattle, 5);
    assert!(game
        .configure_stage_dynamics(scroll_spec(Some(1.0)))
        .is_err());
}

#[test]
fn leaving_a_course_resets_its_autoscroll() {
    let mut game = co_op(1);
    game.configure_stage_dynamics(scroll_spec(None)).unwrap();
    assert_eq!(game.tick(&[]).unwrap().frame.camera.x, 34.0);
    game.leave_for_world_map();
    game.enter_stage(course(0, 0), stage(), 1, MultiplayerMode::StoryCoop)
        .unwrap();
    assert_ne!(game.tick(&[]).unwrap().frame.camera.x, 34.0);
}
