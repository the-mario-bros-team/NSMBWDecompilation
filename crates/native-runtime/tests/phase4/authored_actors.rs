use super::*;
use native_runtime::{
    authored_actors::ActorBehavior, render_list::Marker, AudioCue, Input, SessionPhase,
};

fn game(players: u8, behavior: Option<ActorBehavior>) -> GameSession {
    let mut file = stage_file();
    file.course.objects[0].x = 4;
    file.course.objects[0].y = 2;
    let stage = StageRuntime::boot(file, BTreeMap::from([(7, ProfileId(0x123))])).unwrap();
    let mut game = session(CourseUnlockGraph::default());
    game.enter_stage(course(0, 0), stage, players, MultiplayerMode::StoryCoop)
        .unwrap();
    for (i, player) in game.players.iter_mut().enumerate() {
        player.position = point(64.0 + i as f32 * 70.0, 32.0);
    }
    if let Some(behavior) = behavior {
        game.configure_actor_rules(BTreeMap::from([(ProfileId(0x123), behavior)]))
            .unwrap();
    }
    game
}

#[test]
fn profile_markers_do_not_receive_implicit_behavior() {
    let mut game = game(1, None);
    let frame = game.tick(&[]).unwrap().frame;
    assert!(frame.sprites.iter().any(|sprite| sprite.resource == 0x123));
    assert_eq!(game.hud.coins, 0);
    assert_eq!(game.snapshot()[4..6], 2u16.to_le_bytes());
}

#[test]
fn authored_pickup_awards_one_coin_and_disappears() {
    let mut game = game(1, Some(ActorBehavior::Pickup));
    let frame = game.tick(&[]).unwrap().frame;
    assert_eq!(game.players[0].coins, 1);
    assert_eq!(game.hud.coins, 1);
    assert!(game
        .audio
        .events()
        .iter()
        .any(|&(_, cue)| cue == AudioCue::Coin));
    assert!(!frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Item as u32));
    game.tick(&[]).unwrap();
    assert_eq!(game.hud.coins, 1);
}

#[test]
fn simultaneous_pickup_awards_only_the_first_active_player() {
    let mut game = game(2, Some(ActorBehavior::Pickup));
    game.players[1].position = game.players[0].position;
    game.tick(&[]).unwrap();
    assert_eq!(game.players[0].coins, 1);
    assert_eq!(game.players[1].coins, 0);
}

#[test]
fn a_bubbled_party_member_cannot_collect_pickups() {
    let mut game = game(2, Some(ActorBehavior::Pickup));
    assert!(game.bubble_player(0));
    let result = game.tick(&[]).unwrap();
    assert_eq!(result.phase, SessionPhase::Stage);
    assert_eq!(game.hud.coins, 0);
    assert!(result
        .frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Item as u32));
}

#[test]
fn authored_patrol_reverses_within_its_range() {
    let mut game = game(1, Some(ActorBehavior::Patrol));
    game.players[0].position = point(160.0, 36.0);
    let mut positions = Vec::new();
    for _ in 0..75 {
        let frame = game.tick(&[]).unwrap().frame;
        let patrol = frame
            .sprites
            .iter()
            .find(|sprite| sprite.resource == Marker::Enemy as u32)
            .unwrap();
        positions.push(patrol.position.x);
    }
    assert!(positions.iter().all(|x| (32.0..=96.0).contains(x)));
    assert!(positions.windows(2).any(|window| window[0] > window[1]));
    assert!(positions.windows(2).any(|window| window[0] < window[1]));
}

#[test]
fn descending_contact_defeats_the_patrol_and_bounces() {
    let mut game = game(1, Some(ActorBehavior::Patrol));
    game.players[0].position.y = 54.0;
    game.players[0].velocity.y = -6.0;
    let world = game.tick(&[]).unwrap().frame;
    assert!(!world
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Enemy as u32));
    assert_eq!(game.hud.score, 100);
    assert!(game.players[0].velocity.y > 0.0);
}

#[test]
fn lateral_patrol_contact_has_a_deterministic_knockback() {
    let mut game = game(1, Some(ActorBehavior::Patrol));
    let world = game.tick(&[]).unwrap().frame;
    assert!(world
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Enemy as u32));
    assert_eq!(game.players[0].invincibility, 30);
    assert!(game.players[0].velocity.x < 0.0);
}

#[test]
fn launch_requires_descending_contact_above_the_pad() {
    let mut game = game(1, Some(ActorBehavior::LaunchPad));
    game.tick(&[]).unwrap();
    assert_ne!(game.players[0].velocity.y, 9.0);
    game.players[0].position = point(64.0, 54.0);
    game.players[0].velocity.y = -5.0;
    game.tick(&[]).unwrap();
    assert_eq!(game.players[0].velocity.y, 9.0);
    assert!(game
        .audio
        .events()
        .iter()
        .any(|&(_, cue)| cue == AudioCue::Jump));
}

#[test]
fn patrol_movement_and_contact_replay_exactly_after_snapshot() {
    let mut game = game(1, Some(ActorBehavior::Patrol));
    game.players[0].position = point(130.0, 35.0);
    for _ in 0..18 {
        game.tick(&[]).unwrap();
    }
    let snapshot = game.snapshot();
    assert_eq!(snapshot[4..6], 3u16.to_le_bytes());
    let mut restored = GameSession::from_snapshot(&snapshot).unwrap();
    for _ in 0..42 {
        let left = Input {
            left: true,
            ..Input::default()
        };
        assert_eq!(game.tick(&[left]).unwrap(), restored.tick(&[left]).unwrap());
    }
    assert_eq!(game.snapshot(), restored.snapshot());
}

#[test]
fn consumed_pickup_stays_removed_after_restore() {
    let mut game = game(1, Some(ActorBehavior::Pickup));
    game.tick(&[]).unwrap();
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    let out = restored.tick(&[]).unwrap();
    assert!(!out
        .frame
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Item as u32));
    assert_eq!(restored.hud.coins, 1);
}
