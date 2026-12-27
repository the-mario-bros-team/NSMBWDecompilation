use super::*;
use native_runtime::{
    rollback::{Rollback, RollbackError},
    Input, TileCell, TileKind,
};

fn game(seats: u8) -> GameSession {
    let mut game = GameSession::new(
        &native_runtime::SaveSession::empty_image(),
        CourseUnlockGraph::default(),
        CollisionGrid::default(),
    )
    .unwrap();
    enter(&mut game, course(0, 0), seats);
    let mut grid = CollisionGrid::new(32, 16);
    for x in 0..32 {
        grid.set(x, 0, TileCell::for_kind(TileKind::Solid));
    }
    game.set_collision_grid(grid);
    for (index, player) in game.players.iter_mut().enumerate() {
        player.position = point(48.0 + index as f32 * 32.0, 28.0);
    }
    game
}

fn jitter(seats: u8, seed: u32, dropout: bool) {
    use std::collections::BTreeMap;
    let mut ordered = Rollback::new(game(seats), 1).unwrap();
    let mut delayed = Rollback::new(game(seats), 24).unwrap();
    let full = (1 << seats) - 1;
    let mut deliveries = BTreeMap::<u64, Vec<(u64, usize, Input)>>::new();
    let mut truth = Vec::new();
    let mut actual = Vec::new();
    let mut state = seed;
    for tick in 0..96 {
        let mask = if dropout && (20..42).contains(&tick) {
            full & !(1 << (seats - 1))
        } else {
            full
        };
        let mut inputs = [None; 4];
        for (seat, input) in inputs.iter_mut().enumerate().take(usize::from(seats)) {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            if mask & (1 << seat) == 0 {
                continue;
            }
            let bits = state >> 16;
            let sample = Input {
                right: bits & 3 == 1,
                left: bits & 3 == 2,
                jump: bits & 15 == 1,
                jump_held: bits & 8 != 0,
                ..Input::default()
            };
            *input = Some(sample);
            if seat != 0 {
                // Drop every fifth initial packet. Its redundant delivery
                // arrives later than the normal jitter distribution.
                let lag = if (tick + seat as u64).is_multiple_of(5) {
                    11
                } else {
                    1 + u64::from(bits % 7)
                };
                deliveries
                    .entry(tick + lag)
                    .or_default()
                    .push((tick, seat, sample));
            }
        }
        ordered.push(mask, inputs).unwrap();
        truth.extend(ordered.drain_confirmed());
        let local = [inputs[0], None, None, None];
        delayed.push(mask, local).unwrap();
        if let Some(packets) = deliveries.remove(&tick) {
            for (frame, seat, sample) in packets.into_iter().rev() {
                delayed.receive(frame, seat, sample).unwrap();
                delayed.receive(frame, seat, sample).unwrap();
            }
        }
        actual.extend(delayed.drain_confirmed());
    }
    for packets in deliveries.into_values() {
        for (frame, seat, sample) in packets.into_iter().rev() {
            delayed.receive(frame, seat, sample).unwrap();
        }
        actual.extend(delayed.drain_confirmed());
    }
    assert_eq!(actual.len(), truth.len());
    for ((tick, ordered), (other, delayed)) in truth.iter().zip(&actual) {
        assert_eq!(tick, other);
        assert_eq!(
            ordered, delayed,
            "seat count {seats} seed {seed} tick {tick}"
        );
    }
    assert_eq!(
        delayed.machine().snapshot_digest(),
        ordered.machine().snapshot_digest()
    );
    assert!(delayed.stats().corrections > 0);
}

macro_rules! scenarios {
    ($($name:ident: $count:literal, $seed:literal, $drop:literal;)+) => {
        $(#[test] fn $name() { jitter($count, $seed, $drop); })+
    };
}
scenarios! {
    two_seats_out_of_order: 2, 111, false;
    two_seats_loss_and_rejoin: 2, 822, true;
    two_seats_second_seed: 2, 12314, false;
    three_seats_out_of_order: 3, 329, false;
    three_seats_loss_and_rejoin: 3, 2303, true;
    three_seats_second_seed: 3, 901, false;
    four_seats_out_of_order: 4, 440, false;
    four_seats_loss_and_rejoin: 4, 98, true;
    four_seats_second_seed: 4, 6787, false;
}

#[test]
fn reserved_seats_rejoin_in_a_bubble_after_snapshot_restore() {
    let mut game = game(4);
    let before = game.save_bytes();
    game.configure_connected_seats(1).unwrap();
    assert_eq!(game.connected_seats(), 1);
    assert!(!game.multiplayer.as_ref().unwrap().players[2].alive);
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    restored.configure_connected_seats(5).unwrap();
    assert!(restored.multiplayer.as_ref().unwrap().players[2].bubble);
    assert!(!restored.multiplayer.as_ref().unwrap().players[1].alive);
    assert_eq!(restored.save_bytes(), before);
}

#[test]
fn invalid_masks_leave_the_simulation_unchanged() {
    let mut game = game(2);
    let digest = game.snapshot_digest();
    assert!(game.configure_connected_seats(0).is_err());
    assert!(game.configure_connected_seats(5).is_err());
    assert_eq!(game.snapshot_digest(), digest);
}

#[test]
fn unconfirmed_history_backpressures_and_can_be_drained_once() {
    let mut timeline = Rollback::new(game(2), 1).unwrap();
    let idle = Input::default();
    assert_eq!(timeline.push(3, [Some(idle), None, None, None]), Ok(0));
    assert_eq!(
        timeline.push(3, [Some(idle), None, None, None]),
        Err(RollbackError::WindowFull)
    );
    assert!(timeline.drain_confirmed().is_empty());
    timeline.receive(0, 1, idle).unwrap();
    assert_eq!(timeline.drain_confirmed().len(), 1);
    assert!(timeline.drain_confirmed().is_empty());
    assert_eq!(
        timeline.receive(0, 1, idle),
        Err(RollbackError::OutsideWindow)
    );
}

#[test]
fn conflicting_authoritative_packet_does_not_rewrite_history() {
    let mut timeline = Rollback::new(game(2), 2).unwrap();
    let idle = Some(Input::default());
    timeline.push(3, [idle, idle, None, None]).unwrap();
    let before = timeline.machine().snapshot_digest();
    assert_eq!(
        timeline.receive(
            0,
            1,
            Input {
                right: true,
                ..Input::default()
            }
        ),
        Err(RollbackError::ConflictingInput)
    );
    assert_eq!(timeline.machine().snapshot_digest(), before);
}

#[test]
fn a_predicted_neutral_packet_confirms_without_resimulation() {
    let mut timeline = Rollback::new(game(2), 2).unwrap();
    timeline
        .push(3, [Some(Input::default()), None, None, None])
        .unwrap();
    timeline.receive(0, 1, Input::default()).unwrap();
    assert_eq!(timeline.stats().corrections, 0);
    assert_eq!(timeline.drain_confirmed().len(), 1);
}

#[test]
fn challenge_ironman_ends_on_hit_even_with_a_life_reserve() {
    let mut game = game(2);
    game.configure_ironman(true);
    let mut restored = GameSession::from_snapshot(&game.snapshot()).unwrap();
    let environment = native_runtime::Environment {
        tide: Some(native_runtime::Tide {
            hazard: native_runtime::Hazard::Lava,
            low: 50.0,
            high: 50.0,
            rise_ticks: 1,
            hold_ticks: 1,
            fall_ticks: 1,
            rest_ticks: 1,
        }),
        ..native_runtime::Environment::default()
    };
    restored.set_environment(environment);
    let tick = restored.tick(&[]).unwrap();
    assert_eq!(tick.phase, native_runtime::SessionPhase::GameOver);
    assert_eq!(restored.hud.lives, 0);
}

#[test]
fn simultaneous_host_seat_handoff_keeps_a_walking_player() {
    let mut game = game(2);
    game.configure_connected_seats(1).unwrap();
    game.configure_connected_seats(2).unwrap();
    let team = game.multiplayer.as_ref().unwrap();
    assert!(team.players[1].alive && !team.players[1].bubble);
    assert_eq!(
        game.tick(&[]).unwrap().phase,
        native_runtime::SessionPhase::Stage
    );
}
