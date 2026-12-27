use super::*;
use game_files::save::{Completion, CourseFlags};
use native_runtime::{SaveSession, SlotKind};

#[test]
fn nine_world_campaign_reaches_a_five_star_save_profile() {
    let mut session = campaign_session();
    assert_eq!(session.completion_rank(), Some(0));
    for world in 0..8 {
        assert!(session.can_enter(course(world, 0)).unwrap());
        assert!(!session.can_enter(course(8, world)).unwrap());
        clear(&mut session, course(world, 0), true, 0);
        for stage in 0..8 {
            clear(&mut session, course(world, stage), false, 7);
        }
    }
    assert_eq!(session.completion_rank(), Some(3));
    assert!(session.save_slot().worlds[8].unlocked());
    for stage in 0..8 {
        assert!(session.can_enter(course(8, stage)).unwrap());
        clear(&mut session, course(8, stage), false, 7);
    }
    assert_eq!(session.completion_rank(), Some(5));
    let save = SaveSession::parse(&session.save_bytes()).unwrap();
    let all = Completion::FINAL_BOSS
        | Completion::ALL_GOALS
        | Completion::ALL_REGULAR_COINS
        | Completion::ALL_SPECIAL_COINS
        | Completion::COMPLETE;
    for kind in [SlotKind::Regular, SlotKind::Quick] {
        assert_eq!(save.slot(kind, 0).completion.0 & all, all);
    }
}

#[test]
fn star_road_waits_for_final_castle_even_with_all_coins_in_one_world() {
    let mut session = campaign_session();
    for stage in 0..8 {
        clear(&mut session, course(0, stage), false, 7);
    }
    let map = Campaign::new(campaign_courses()).unwrap();
    assert_eq!(map.world_star_coins(session.save_slot(), 0), Some(24));
    assert!(!session.can_enter(course(8, 0)).unwrap());
    assert!(!session.save_slot().worlds[8].unlocked());
}

#[test]
fn star_road_gates_each_course_at_24_coins_from_its_own_world() {
    let mut session = campaign_session();
    for world in 0..8 {
        for stage in 0..8 {
            let coins = if world == 0 || (world == 1 && stage < 7) {
                7
            } else if world == 1 {
                3
            } else {
                0
            };
            clear(&mut session, course(world, stage), false, coins);
        }
    }
    let map = Campaign::new(campaign_courses()).unwrap();
    assert_eq!(map.world_star_coins(session.save_slot(), 1), Some(23));
    assert!(session.can_enter(course(8, 0)).unwrap());
    assert!(!session.can_enter(course(8, 1)).unwrap());
    clear(&mut session, course(1, 7), false, 4);
    assert!(session.can_enter(course(8, 1)).unwrap());
    assert!(!session.can_enter(course(8, 2)).unwrap());
}

#[test]
fn secret_exit_unlocks_branch_without_clearing_normal_route() {
    let mut session = campaign_session();
    assert!(!session.can_enter(course(0, 3)).unwrap());
    clear(&mut session, course(0, 0), true, 0);
    assert!(session.can_enter(course(0, 3)).unwrap());
    assert!(!session.can_enter(course(0, 1)).unwrap());
    let flags = session.save_slot().courses[0][0].0;
    assert_ne!(flags & CourseFlags::SECRET_EXIT, 0);
    assert_eq!(flags & CourseFlags::NORMAL_EXIT, 0);
}

#[test]
fn tower_airship_and_castle_progress_over_authored_routes() {
    let mut session = campaign_session();
    let map = Campaign::new(campaign_courses()).unwrap();
    for (stage, role) in [
        (2, CourseRole::Tower),
        (5, CourseRole::Airship),
        (7, CourseRole::Castle),
    ] {
        let id = course(0, stage);
        assert_eq!(map.course(id).unwrap().role, role);
        assert!(!session.can_enter(id).unwrap());
    }
    for stage in 0..7 {
        clear(&mut session, course(0, stage), false, 7);
        assert!(session.can_enter(course(0, stage + 1)).unwrap());
        assert!(!session.can_enter(course(1, 0)).unwrap());
    }
    clear(&mut session, course(0, 7), false, 7);
    assert!(session.can_enter(course(1, 0)).unwrap());
}

#[test]
fn entering_a_locked_campaign_stage_keeps_the_session_unchanged() {
    let mut session = campaign_session();
    let before = session.snapshot();
    assert!(session
        .enter_stage(course(8, 2), stage(), 1, MultiplayerMode::StoryCoop)
        .is_err());
    assert_eq!(session.snapshot(), before);
}

#[test]
fn invalid_completion_leaves_the_slot_unchanged() {
    let mut session = campaign_session();
    clear(&mut session, course(0, 0), false, 7);
    enter(&mut session, course(0, 1), 1);
    let before = session.snapshot();
    assert!(session.clear_course(true, 7, 50).is_err());
    assert!(session.clear_course(false, 8, 50).is_err());
    assert_eq!(session.snapshot(), before);
}

#[test]
fn super_guide_activates_on_the_eighth_death_and_survives_save_reload() {
    let mut session = campaign_session();
    let id = course(0, 0);
    enter(&mut session, id, 1);
    for _ in 0..7 {
        assert!(!session.record_death().unwrap());
    }
    assert!(!session.super_guide_available(id));
    session.game_over();
    assert!(session.super_guide_available(id));
    assert_eq!(session.save_slot().deaths[0][0], 8);
    let save_data = session.save_bytes();
    let restored = GameSession::new(&save_data, route_graph(), CollisionGrid::default())
        .unwrap()
        .with_campaign(Campaign::new(campaign_courses()).unwrap());
    assert!(restored.super_guide_available(id));
    assert_ne!(
        restored.save_slot().completion.0 & Completion::SUPER_GUIDE_TRIGGERED,
        0
    );
}

#[test]
fn super_guide_uses_independent_course_and_slot_counters() {
    let mut session = campaign_session();
    enter(&mut session, course(0, 0), 1);
    for _ in 0..8 {
        session.record_death().unwrap();
    }
    assert!(!session.super_guide_available(course(0, 1)));
    session.select_slot(1).unwrap();
    assert!(!session.super_guide_available(course(0, 0)));
    session.select_slot(0).unwrap();
    assert!(session.super_guide_available(course(0, 0)));
}

#[test]
fn death_counter_saturates_and_game_over_counts_only_once() {
    let mut session = campaign_session();
    enter(&mut session, course(0, 0), 1);
    for _ in 0..260 {
        session.record_death().unwrap();
    }
    assert_eq!(session.save_slot().deaths[0][0], u8::MAX);
    session.select_slot(1).unwrap();
    enter(&mut session, course(0, 0), 1);
    session.game_over();
    session.game_over();
    assert_eq!(session.save_slot().deaths[0][0], 1);
}

#[test]
fn campaign_rejects_duplicate_course_metadata() {
    let mut courses = campaign_courses();
    courses.push(courses[0]);
    assert!(Campaign::new(courses).is_err());
}

#[test]
fn campaign_rejects_missing_castle_and_incomplete_coin_roster() {
    let mut courses = campaign_courses();
    courses
        .iter_mut()
        .find(|c| c.id == course(2, 7))
        .unwrap()
        .role = CourseRole::Regular;
    assert!(Campaign::new(courses).is_err());
    let mut courses = campaign_courses();
    courses[0].star_coins = 3;
    assert!(Campaign::new(courses).is_err());
}

fn completed_campaign() -> GameSession {
    use game_files::save::Save;
    let campaign = Campaign::new(campaign_courses()).unwrap();
    let mut save = Save::parse(&valid_save()).unwrap();
    for course in campaign.courses() {
        let flags = &mut save.regular[0].courses[usize::from(course.id.world)]
            [usize::from(course.id.course)];
        flags.0 = CourseFlags::NORMAL_EXIT
            | if course.secret_exit {
                CourseFlags::SECRET_EXIT
            } else {
                0
            };
        flags.set_star_coins(course.star_coins);
    }
    save.regular[0]
        .worlds
        .iter_mut()
        .for_each(|world| world.set_unlocked(true));
    GameSession::new(&save.to_bytes(), route_graph(), CollisionGrid::default())
        .unwrap()
        .with_campaign(campaign)
}

#[test]
fn shiny_five_star_profile_survives_native_archive_round_trip() {
    let session = completed_campaign();
    assert_eq!(session.completion_rank(), Some(5));
    assert!(session.profile_badges().unwrap().shiny);
    let restored = GameSession::new(
        &session.save_archive_bytes(),
        route_graph(),
        CollisionGrid::default(),
    )
    .unwrap()
    .with_campaign(Campaign::new(campaign_courses()).unwrap());
    assert_eq!(restored.profile_badges(), session.profile_badges());
}

#[test]
fn guide_offered_but_not_used_does_not_tarnish_native_stars() {
    let mut session = completed_campaign();
    enter(&mut session, course(0, 0), 1);
    for _ in 0..8 {
        session.record_death().unwrap();
    }
    assert!(session.super_guide_available(course(0, 0)));
    let archive = session.save_archive_bytes();
    let restored = GameSession::new(&archive, route_graph(), CollisionGrid::default())
        .unwrap()
        .with_campaign(Campaign::new(campaign_courses()).unwrap());
    assert!(restored.profile_badges().unwrap().shiny);
    assert!(
        GameSession::from_snapshot(&session.snapshot())
            .unwrap()
            .profile_badges()
            .unwrap()
            .shiny
    );
}

#[test]
fn activating_guide_tarnishes_the_profile_even_after_a_manual_takeover() {
    use native_runtime::course_play::{AssistStep, CourseFeatures};
    let mut session = completed_campaign();
    enter(&mut session, course(0, 0), 1);
    for _ in 0..8 {
        session.record_death().unwrap();
    }
    session
        .configure_course_features(CourseFeatures {
            assist: vec![AssistStep {
                frames: 2,
                direction: 1,
                jump: false,
            }],
            ..CourseFeatures::default()
        })
        .unwrap();
    session.start_assist().unwrap();
    assert!(session.stop_assist());
    let restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert_eq!(restored.completion_rank(), Some(5));
    assert!(!restored.profile_badges().unwrap().shiny);
}

#[test]
fn legacy_guide_exit_is_conservatively_tarnished_when_importing_raw_save() {
    use game_files::save::Save;
    let mut image = Save::parse(&completed_campaign().save_bytes()).unwrap();
    image.regular[0].courses[0][0].0 |= CourseFlags::GUIDE_NORMAL_EXIT;
    let restored = GameSession::new(&image.to_bytes(), route_graph(), CollisionGrid::default())
        .unwrap()
        .with_campaign(Campaign::new(campaign_courses()).unwrap());
    assert!(!restored.profile_badges().unwrap().shiny);
    assert_eq!(restored.completion_rank(), Some(5));
}
