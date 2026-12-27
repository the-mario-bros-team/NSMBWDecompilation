//! Model packet loss as a gap followed by retransmission. No sleeps or sockets
//! are needed to reproduce a schedule or compare the final simulation state.
use hle_ios::wiimote::Input;
use netplay::rollback::{Error, Rollback, Row, Samples};

fn step(state: &mut u64, field: u64, row: Row) {
    *state = state.wrapping_mul(17).wrapping_add(field);
    for i in row {
        *state = state.wrapping_mul(31).wrapping_add(u64::from(i.buttons));
    }
}
fn button(buttons: u16) -> Input {
    Input {
        connected: true,
        buttons,
        ..Input::default()
    }
}
fn inputs(n: usize, f: u16) -> Samples {
    std::array::from_fn(|s| (s < n).then(|| button(f * 10 + s as u16)))
}
fn exercise(n: usize) {
    let mut exact = Rollback::new(n, 10, 0, 5, step).unwrap();
    let mut jitter = Rollback::new(n, 10, 0, 5, step).unwrap();
    let mut late = Vec::new();
    for f in 0..10 {
        let mut samples = inputs(n, f);
        exact.advance(samples).unwrap();
        for (s, sample) in samples.iter_mut().enumerate().take(n).skip(1) {
            if !(s + f as usize).is_multiple_of(3) {
                late.push((u64::from(f), s, sample.take().unwrap()));
            }
        }
        jitter.advance(samples).unwrap();
    }
    assert_ne!(exact.state(), jitter.state());
    for (f, s, i) in late.into_iter().rev() {
        jitter.confirm(f, s, i).unwrap();
        assert_eq!(jitter.confirm(f, s, i), Ok(0));
    }
    assert_eq!(exact.state(), jitter.state());
    assert_eq!(exact.next_field(), jitter.next_field());
}
#[test]
fn two_players_recover_lost_frames() {
    exercise(2);
}
#[test]
fn three_players_recover_interleaved_gaps() {
    exercise(3);
}
#[test]
fn four_players_converge_after_reverse_delivery() {
    exercise(4);
}

#[test]
fn prediction_repeats_until_next_known_sample() {
    let mut r = Rollback::new(2, 4, 0, 0, |s: &mut u64, _, row| {
        *s += u64::from(row[1].buttons)
    })
    .unwrap();
    r.advance(inputs(2, 1)).unwrap();
    for _ in 0..2 {
        assert_eq!(r.advance(inputs(1, 0)).unwrap()[1].buttons, 11);
    }
    r.advance(inputs(2, 4)).unwrap();
    assert_eq!(r.confirm(1, 1, button(15)), Ok(3));
    assert_eq!(*r.state(), 11 + 15 + 15 + 41);
}

#[test]
fn unconfirmed_history_stalls_instead_of_evicting_a_gap() {
    let mut r = Rollback::new(2, 1, 5, 0, step).unwrap();
    r.advance(inputs(1, 0)).unwrap();
    let before = *r.state();
    assert_eq!(r.advance(inputs(2, 1)), Err(Error::WindowFull));
    assert_eq!((*r.state(), r.next_field()), (before, 6));
    assert_eq!(r.confirm(5, 1, Input::default()), Ok(0));
    r.advance(inputs(2, 1)).unwrap();
    assert_eq!(r.confirm(5, 1, button(1)), Err(Error::UnknownField));
}

#[test]
fn duplicate_conflict_cannot_rewrite_confirmed_row() {
    let mut r = Rollback::new(3, 2, 0, 0, step).unwrap();
    r.advance(inputs(3, 1)).unwrap();
    let before = *r.state();
    assert_eq!(r.confirm(0, 1, button(12)), Err(Error::ConflictingInput));
    assert_eq!(r.confirm(1, 1, button(11)), Err(Error::UnknownField));
    assert_eq!(*r.state(), before);
}

#[test]
fn reconnect_resets_history_and_seeds_the_next_prediction() {
    let mut r = Rollback::new(2, 3, 6, 0, step).unwrap();
    r.advance(inputs(1, 1)).unwrap();
    let seed = inputs(2, 5).map(Option::unwrap_or_default);
    r.resync(50, 123, seed).unwrap();
    assert_eq!(r.confirm(6, 1, button(1)), Err(Error::UnknownField));
    assert_eq!(*r.state(), 123);
    assert_eq!(r.advance([None; 4]).unwrap(), seed);
}

#[test]
fn invalid_roster_inputs_and_resync_do_not_mutate_state() {
    for (n, cap) in [(1, 1), (5, 1), (2, 0), (2, 65)] {
        assert!(Rollback::new(n, cap, 0, 0, step).is_err());
    }
    let mut r = Rollback::new(2, 4, 0, 0, step).unwrap();
    assert_eq!(r.advance(inputs(3, 0)), Err(Error::InvalidInput));
    let mut bad = button(1);
    bad.tilt = f32::NAN;
    assert_eq!(
        r.advance([Some(bad), None, None, None]),
        Err(Error::InvalidInput)
    );
    assert_eq!(r.confirm(0, usize::MAX, bad), Err(Error::InvalidInput));
    assert_eq!(r.resync(4, 42, [bad; 4]), Err(Error::InvalidConfig));
    assert_eq!((*r.state(), r.next_field()), (0, 0));
}

#[test]
fn final_field_never_wraps() {
    let mut r = Rollback::new(2, 2, u64::MAX - 1, 0, step).unwrap();
    r.advance(inputs(2, 0)).unwrap();
    assert_eq!(r.advance(inputs(2, 1)), Err(Error::UnknownField));
    assert_eq!(r.next_field(), u64::MAX);
}
