use super::*;
use native_runtime::{
    player::Motion, Aabb, AudioCueQueue, Environment, Hazard, HudState, Input, Player,
    SessionPhase, Tide, Wind,
};

fn region() -> Aabb {
    Aabb {
        min: point(32.0, 32.0),
        max: point(192.0, 192.0),
    }
}

fn water() -> Environment {
    Environment {
        water: Some(region()),
        ..Environment::default()
    }
}

fn player() -> Player {
    let mut player = Player::default();
    player.position = point(100.0, 100.0);
    player
}

fn step(player: &mut Player, input: Input, environment: Environment) {
    player.tick_in_environment(
        input,
        &CollisionGrid::new(16, 16),
        &mut HudState::default(),
        &mut AudioCueQueue::default(),
        environment,
        0,
    );
}

fn tide(hazard: Hazard) -> Tide {
    Tide {
        hazard,
        low: 0.0,
        high: 80.0,
        rise_ticks: 8,
        hold_ticks: 4,
        fall_ticks: 8,
        rest_ticks: 4,
    }
}

#[test]
fn submerged_players_rise_from_buoyancy() {
    let (mut wet, mut dry) = (player(), player());
    step(&mut wet, Input::default(), water());
    step(&mut dry, Input::default(), Environment::default());
    assert!(wet.position.y > 100.0);
    assert!(dry.position.y < 100.0);
}

#[test]
fn water_drag_reduces_horizontal_speed_more_than_air() {
    let mut wet = player();
    wet.velocity.x = 4.5;
    wet.motion = Motion::Airborne;
    let mut dry = wet.clone();
    step(&mut wet, Input::default(), water());
    step(&mut dry, Input::default(), Environment::default());
    assert!(wet.velocity.x < dry.velocity.x);
}

#[test]
fn swimming_stroke_and_dive_work_without_ground_contact() {
    let mut swimmer = player();
    swimmer.motion = Motion::Airborne;
    let mut diver = swimmer.clone();
    step(
        &mut swimmer,
        Input {
            jump: true,
            ..Input::default()
        },
        water(),
    );
    step(
        &mut diver,
        Input {
            crouch: true,
            ..Input::default()
        },
        water(),
    );
    assert_eq!(swimmer.velocity.y, 2.8);
    assert!(diver.velocity.y < 0.0);
    assert_ne!(diver.motion, Motion::Crouching);
}

#[test]
fn swimming_stops_above_the_water_boundary() {
    let mut player = player();
    player.position.y = 200.0;
    step(&mut player, Input::default(), water());
    assert!(player.velocity.y < 0.0);
}

#[test]
fn grounded_ice_preserves_momentum() {
    let ice = Environment {
        ice: Some(region()),
        ..Environment::default()
    };
    let mut skater = player();
    skater.velocity.x = 4.0;
    let mut runner = skater.clone();
    step(&mut skater, Input::default(), ice);
    step(&mut runner, Input::default(), Environment::default());
    assert!(skater.velocity.x > runner.velocity.x);
}

#[test]
fn ice_reduces_traction_when_changing_direction() {
    let ice = Environment {
        ice: Some(region()),
        ..Environment::default()
    };
    let mut skater = player();
    skater.velocity.x = 1.0;
    let mut runner = skater.clone();
    let input = Input {
        left: true,
        ..Input::default()
    };
    step(&mut skater, input, ice);
    step(&mut runner, input, Environment::default());
    assert!(skater.velocity.x > runner.velocity.x);
}

#[test]
fn airborne_movement_does_not_use_ice_traction() {
    let ice = Environment {
        ice: Some(region()),
        ..Environment::default()
    };
    let mut skater = player();
    skater.motion = Motion::Airborne;
    skater.velocity.x = 2.0;
    let mut runner = skater.clone();
    step(&mut skater, Input::default(), ice);
    step(&mut runner, Input::default(), Environment::default());
    assert_eq!(skater, runner);
}

#[test]
fn gusts_use_the_stage_tick_and_repeat_after_the_idle_window() {
    let mut session = session(CourseUnlockGraph::default());
    enter(&mut session, course(0, 0), 1);
    session.players[0].position = point(100.0, 100.0);
    session.set_environment(Environment {
        wind: Some(Wind {
            acceleration: 1.0,
            period: 3,
            active_ticks: 1,
        }),
        ..Environment::default()
    });
    let mut velocities = Vec::new();
    for _ in 0..4 {
        session.tick(&[]).unwrap();
        velocities.push(session.players[0].velocity.x);
    }
    assert!(velocities[0] > 0.0 && velocities[1] < velocities[0]);
    assert!(velocities[2] < velocities[1] && velocities[3] > velocities[2]);
}

#[test]
fn bonus_room_gravity_extends_jump_ascent() {
    let (mut normal, mut bonus) = (player(), player());
    let input = Input {
        jump: true,
        ..Input::default()
    };
    step(&mut normal, input, Environment::default());
    step(&mut bonus, input, Environment::bonus_room());
    assert!(bonus.position.y > normal.position.y);
}

#[test]
fn lava_tide_rises_holds_falls_and_restarts_at_integer_ticks() {
    let lava = tide(Hazard::Lava);
    assert_eq!(
        [0, 4, 8, 11, 12, 16, 20, 23, 24].map(|tick| lava.height(tick)),
        [0.0, 40.0, 80.0, 80.0, 80.0, 40.0, 0.0, 0.0, 0.0]
    );
    let environment = Environment {
        tide: Some(lava),
        ..Environment::default()
    };
    assert_eq!(environment.hazard_at(point(0.0, 40.0), 3), None);
    assert_eq!(
        environment.hazard_at(point(0.0, 40.0), 4),
        Some(Hazard::Lava)
    );
}

#[test]
fn rising_poison_causes_one_campaign_death_in_solo() {
    let mut session = campaign_session();
    enter(&mut session, course(0, 0), 1);
    session.players[0].position = point(80.0, 48.0);
    session.set_environment(Environment {
        tide: Some(tide(Hazard::Poison)),
        ..Environment::default()
    });
    for _ in 0..4 {
        assert!(session.tick(&[]).unwrap().hazard_hits.is_empty());
    }
    let output = session.tick(&[]).unwrap();
    assert_eq!(output.hazard_hits, vec![(0, Hazard::Poison)]);
    assert_eq!(output.phase, SessionPhase::GameOver);
    assert_eq!(session.save_slot().deaths[0][0], 1);
}

#[test]
fn co_op_tide_reports_the_hit_once_while_the_other_player_continues() {
    let mut session = campaign_session();
    enter(&mut session, course(0, 0), 2);
    session.players[0].position = point(80.0, 40.0);
    session.players[1].position = point(100.0, 140.0);
    let lava = Tide {
        low: 35.0,
        ..tide(Hazard::Lava)
    };
    session.set_environment(Environment {
        tide: Some(lava),
        ..Environment::default()
    });
    assert_eq!(
        session.tick(&[]).unwrap().hazard_hits,
        vec![(0, Hazard::Lava)]
    );
    let next = session.tick(&[]).unwrap();
    assert!(next.hazard_hits.is_empty());
    assert_eq!(next.phase, SessionPhase::Stage);
    assert!(!session.multiplayer.as_ref().unwrap().players[0].alive);
}

#[test]
fn dark_cave_spotlight_follows_player_and_has_a_circular_radius() {
    let mut session = session(CourseUnlockGraph::default());
    enter(&mut session, course(0, 0), 1);
    session.players[0].position = point(100.0, 100.0);
    assert!(session.tick(&[]).unwrap().spotlights.is_empty());
    session.set_environment(Environment {
        spotlight_radius: Some(24.0),
        ..Environment::default()
    });
    let output = session
        .tick(&[Input {
            right: true,
            ..Input::default()
        }])
        .unwrap();
    let light = output.spotlights[0];
    let center = session.players[0].position;
    assert_eq!(light.center, center);
    assert!(light.illuminates(point(center.x + 24.0, center.y)));
    assert!(!light.illuminates(point(center.x + 20.0, center.y + 20.0)));
}
