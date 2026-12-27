use super::*;
use game_files::course::Tile;
use native_runtime::{
    Aabb, ActorKind, AudioCue, Boss, BossKind, Environment, Input, SessionPhase, SnapshotError,
    TileCell, TileKind, Wind, Yoshi, YoshiFood,
};

fn assert_invalid(data: &[u8], error: SnapshotError) {
    assert_eq!(GameSession::from_snapshot(data).err(), Some(error));
}

fn replay_fixture() -> GameSession {
    let mut grid = CollisionGrid::new(32, 32);
    grid.set(
        6,
        6,
        TileCell {
            kind: TileKind::Coin,
            ..TileCell::default()
        },
    );
    let mut session = GameSession::new(&valid_save(), route_graph(), grid)
        .unwrap()
        .with_campaign(Campaign::new(campaign_courses()).unwrap());
    session.select_slot(2).unwrap();
    let mut file = stage_file();
    file.layers[1] = Some(vec![Tile {
        unk_0: 0x2001,
        x: 1,
        y: 3,
        width: 4,
        height: 5,
    }]);
    let mut stage = StageRuntime::boot(file, BTreeMap::from([(7, ProfileId(0x123))])).unwrap();
    stage.set_camera_target(point(52.0, -20.0));
    let parent = stage
        .actors
        .spawn(ActorKind::Enemy, point(90.0, 80.0), point(4.0, 5.0), None);
    let child = stage.actors.spawn(
        ActorKind::Effect,
        point(80.0, 100.0),
        point(2.0, 3.0),
        Some(parent),
    );
    stage.actors.get_mut(parent).unwrap().velocity = point(4.0, 2.0);
    stage.actors.get_mut(child).unwrap().velocity = point(1.0, 3.0);
    session
        .enter_stage(course(0, 0), stage, 2, MultiplayerMode::StoryCoop)
        .unwrap();
    session.players[0].position = point(100.0, 100.0);
    session.players[1].position = point(160.0, 112.0);
    session.multiplayer.as_mut().unwrap().collect_star(1);
    session.set_environment(Environment {
        water: Some(Aabb {
            min: point(32.0, 32.0),
            max: point(340.0, 340.0),
        }),
        wind: Some(Wind {
            acceleration: 0.1,
            period: 7,
            active_ticks: 3,
        }),
        spotlight_radius: Some(60.0),
        ..Environment::default()
    });
    let mut yoshi = Yoshi::default();
    yoshi.mount(0);
    yoshi.swallow(YoshiFood::Berry);
    session.attach_yoshi(yoshi);
    let mut boss = Boss::new(BossKind::Koopaling);
    boss.position = point(40.0, 50.0);
    session.attach_boss(boss);
    session.audio.emit(AudioCue::Checkpoint);
    session.hud.timer_seconds = 101;
    session
}

fn input(tick: usize) -> [Input; 2] {
    let right = (tick / 8).is_multiple_of(2);
    [
        Input {
            left: !right,
            right,
            jump: tick.is_multiple_of(9),
            jump_held: tick.is_multiple_of(5),
            ..Input::default()
        },
        Input {
            right: tick.is_multiple_of(3),
            crouch: tick.is_multiple_of(4),
            ..Input::default()
        },
    ]
}

#[test]
fn restored_mid_stage_session_replays_bit_exactly_at_every_tick() {
    let mut original = replay_fixture();
    for tick in 0..37 {
        original.tick(&input(tick)).unwrap();
    }
    let bytes = original.snapshot();
    let mut restored = GameSession::from_snapshot(&bytes).unwrap();
    assert_eq!(restored.snapshot(), bytes);
    let checkpoint = restored.snapshot_digest();
    for tick in 37..180 {
        let inputs = input(tick);
        assert_eq!(
            original.tick(&inputs),
            restored.tick(&inputs),
            "tick {tick}"
        );
        assert_eq!(
            original.snapshot_digest(),
            restored.snapshot_digest(),
            "digest at {tick}"
        );
    }
    assert_ne!(restored.snapshot_digest(), checkpoint);
    assert_eq!(restored.snapshot(), original.snapshot());
}

#[test]
fn snapshot_round_trip_preserves_title_and_map_phases() {
    let mut original = session(CourseUnlockGraph::default());
    assert_eq!(
        GameSession::from_snapshot(&original.snapshot())
            .unwrap()
            .phase(),
        SessionPhase::Title
    );
    original.select_slot(2).unwrap();
    let restored = GameSession::from_snapshot(&original.snapshot()).unwrap();
    assert_eq!(restored.phase(), SessionPhase::WorldMap);
    assert_eq!(restored.snapshot(), original.snapshot());
}

#[test]
fn snapshot_restores_actors_with_ids_parent_links_and_tick_counters() {
    let mut session = replay_fixture();
    session.tick(&[]).unwrap();
    session.tick(&[]).unwrap();
    let restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    let actors = &restored.active_stage().unwrap().actors;
    let actors: Vec<_> = actors.iter().collect();
    assert_eq!(actors.len(), 3);
    assert_eq!(actors[2].parent, Some(actors[1].id));
    assert_eq!(actors[1].children, vec![actors[2].id]);
    assert_eq!(actors[2].execute_count, 2);
    assert!(actors[1].position.x > 90.0);
}

#[test]
fn snapshot_restores_undrained_audio_and_the_following_sequence_number() {
    let mut session = replay_fixture();
    let first = session.audio.drain().next().unwrap();
    session.audio.emit(AudioCue::AreaChange);
    let mut restore = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert_eq!(
        restore.audio.events(),
        &[(first.0 + 1, AudioCue::AreaChange)]
    );
    assert_eq!(restore.audio.emit(AudioCue::Jump), first.0 + 2);
}

#[test]
fn snapshot_preserves_collected_collision_tiles() {
    let mut session = replay_fixture();
    session.tick(&[]).unwrap();
    assert_eq!(session.players[0].coins, 1);
    let mut restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert_eq!(restored.players[0].coins, 1);
    restored.players[0].position = point(100.0, 100.0);
    restored.tick(&[]).unwrap();
    assert_eq!(restored.players[0].coins, 1);
}

#[test]
fn snapshot_preserves_ieee_float_bits() {
    let mut session = replay_fixture();
    session.players[0].position.z = f32::from_bits(0x7fc1_2345);
    session.players[1].position.z = -0.0;
    let restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert_eq!(restored.players[0].position.z.to_bits(), 0x7fc1_2345);
    assert_eq!(restored.players[1].position.z.to_bits(), 0x8000_0000);
}

#[test]
fn campaign_and_slot_state_continue_after_snapshot_restore() {
    let mut session = campaign_session();
    session.select_slot(2).unwrap();
    enter(&mut session, course(0, 0), 1);
    for _ in 0..7 {
        session.record_death().unwrap();
    }
    let mut restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert!(restored.record_death().unwrap());
    restored.clear_course(true, 7, 20).unwrap();
    assert!(restored.can_enter(course(0, 3)).unwrap());
    assert!(!restored.can_enter(course(0, 1)).unwrap());
    restored.select_slot(0).unwrap();
    assert!(!restored.super_guide_available(course(0, 0)));
    restored.select_slot(2).unwrap();
    assert!(restored.super_guide_available(course(0, 0)));
}

#[test]
fn snapshot_restores_game_over_and_course_clear() {
    let mut session = campaign_session();
    enter(&mut session, course(0, 0), 1);
    session.game_over();
    let mut restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert_eq!(restored.phase(), SessionPhase::GameOver);
    assert_eq!(restored.save_slot().deaths[0][0], 1);
    enter(&mut restored, course(0, 0), 1);
    restored.clear_course(false, 7, 0).unwrap();
    let mut cleared = GameSession::from_snapshot(&restored.snapshot()).unwrap();
    assert_eq!(cleared.phase(), SessionPhase::CourseClear);
    cleared.return_to_map();
    assert!(cleared.active_stage().is_none());
    assert!(cleared.can_enter(course(0, 1)).unwrap());
}

#[test]
fn snapshot_rejects_bad_magic() {
    let mut bytes = replay_fixture().snapshot();
    bytes[0] ^= 1;
    assert_invalid(&bytes, SnapshotError::InvalidMagic);
}

#[test]
fn snapshot_rejects_unknown_version() {
    let mut bytes = replay_fixture().snapshot();
    bytes[4..6].copy_from_slice(&u16::MAX.to_le_bytes());
    assert_invalid(&bytes, SnapshotError::UnsupportedVersion(u16::MAX));
}

#[test]
fn legacy_actor_rules_keep_the_version_three_snapshot() {
    use native_runtime::authored_actors::ActorBehavior;
    let mut session = replay_fixture();
    session
        .configure_actor_rules(BTreeMap::from([(ProfileId(0x123), ActorBehavior::Patrol)]))
        .unwrap();
    session.tick(&[]).unwrap();
    // Match a replay frame boundary, where the engine has drained cue origins.
    session.audio.drain().for_each(drop);
    let bytes = session.snapshot();
    assert_eq!(&bytes[4..6], &3_u16.to_le_bytes());
    assert_eq!(
        GameSession::from_snapshot(&bytes).unwrap().snapshot(),
        bytes
    );
}

#[test]
fn snapshot_rejects_truncated_header_or_payload() {
    let bytes = replay_fixture().snapshot();
    for len in [0, 3, 4, 5, 6, 14, bytes.len() / 2, bytes.len() - 1] {
        assert_invalid(&bytes[..len], SnapshotError::Truncated);
    }
}

#[test]
fn snapshot_rejects_trailing_data() {
    let mut bytes = replay_fixture().snapshot();
    bytes.push(0);
    assert_invalid(&bytes, SnapshotError::TrailingBytes);
}

#[test]
fn snapshot_rejects_impossible_collection_lengths() {
    let mut bytes = replay_fixture().snapshot();
    bytes[6..14].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(matches!(
        GameSession::from_snapshot(&bytes).err(),
        Some(SnapshotError::Truncated | SnapshotError::InvalidState("size out of range"))
    ));
}

#[test]
fn snapshot_rejects_unparseable_embedded_save() {
    let mut bytes = replay_fixture().snapshot();
    bytes[14] ^= 1;
    assert_invalid(&bytes, SnapshotError::InvalidState("invalid slot data"));
}
