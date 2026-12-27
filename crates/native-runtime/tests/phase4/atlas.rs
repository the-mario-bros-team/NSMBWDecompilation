use super::*;
use game_files::save::{Completion, CourseFlags};
use native_runtime::{
    party_replay::{PartyReplay, ReplayDigests, ReplayError},
    Input, ProfileBadges, SaveSession, SlotKind,
};

fn campaign_game() -> GameSession {
    let (campaign, graph) = Campaign::original();
    GameSession::new(
        &SaveSession::empty_image(),
        graph,
        CollisionGrid::new(32, 32),
    )
    .unwrap()
    .with_campaign(campaign)
}

#[test]
fn original_roster_contains_eight_worlds_and_eight_bonus_courses() {
    let (atlas, graph) = Campaign::original();
    atlas.validate_graph(&graph).unwrap();
    for world in 0..8 {
        assert_eq!(
            atlas.course(course(world, 7)).unwrap().role,
            CourseRole::Castle
        );
        assert_eq!(
            atlas.course(course(world, 9)).unwrap().role,
            CourseRole::Ambush
        );
        assert_eq!(
            atlas.course(course(8, world)).unwrap().role,
            CourseRole::StarRoad
        );
    }
}

#[test]
fn original_routes_start_at_only_the_opening_course() {
    let mut session = campaign_game();
    assert!(session.can_enter(course(0, 0)).unwrap());
    for index in 1..=9 {
        assert!(!session.can_enter(course(0, index)).unwrap());
    }
    assert!(session.activate_cannon(course(0, 8)).is_err());
}

#[test]
fn secret_branch_and_normal_exit_unlock_different_nodes() {
    let mut normal = campaign_game();
    clear(&mut normal, course(0, 0), false, 0);
    clear(&mut normal, course(0, 1), false, 0);
    assert!(normal.can_enter(course(0, 2)).unwrap());
    assert!(!normal.can_enter(course(0, 8)).unwrap());

    let mut secret = campaign_game();
    clear(&mut secret, course(0, 0), false, 0);
    clear(&mut secret, course(0, 1), true, 0);
    assert!(secret.can_enter(course(0, 8)).unwrap());
    assert!(!secret.can_enter(course(0, 2)).unwrap());
}

#[test]
fn cannon_selects_landing_and_persists_world_unlock_in_both_records() {
    let mut session = campaign_game();
    clear(&mut session, course(0, 0), false, 0);
    clear(&mut session, course(0, 1), true, 0);
    assert_eq!(session.activate_cannon(course(0, 8)).unwrap(), course(2, 0));
    assert!(session.can_enter(course(2, 0)).unwrap());
    assert!(!session.can_enter(course(1, 0)).unwrap());
    let save = SaveSession::parse(&session.save_bytes()).unwrap();
    for kind in [SlotKind::Regular, SlotKind::Quick] {
        let slot = save.slot(kind, 0);
        assert!(slot.worlds[2].unlocked());
        assert_ne!(slot.courses[0][8].0 & CourseFlags::NORMAL_EXIT, 0);
    }
}

#[test]
fn cannon_refuses_stage_entry_even_after_discovery() {
    let mut session = campaign_game();
    clear(&mut session, course(0, 0), false, 0);
    clear(&mut session, course(0, 1), true, 0);
    assert!(session
        .enter_stage(course(0, 8), stage(), 1, MultiplayerMode::StoryCoop)
        .is_err());
    assert!(session.can_enter(course(0, 8)).unwrap());
}

#[test]
fn unavailable_or_wrong_kind_cannon_does_not_change_save() {
    let mut session = campaign_game();
    session.leave_for_world_map();
    let before = session.save_bytes();
    assert!(session.activate_cannon(course(0, 8)).is_err());
    assert!(session.activate_cannon(course(0, 0)).is_err());
    assert_eq!(before, session.save_bytes());
}

#[test]
fn ambush_blocks_tower_until_its_normal_clear() {
    let mut session = campaign_game();
    for index in 0..=2 {
        clear(&mut session, course(0, index), false, 0);
    }
    assert!(session.can_enter(course(0, 9)).unwrap());
    assert!(!session.can_enter(course(0, 3)).unwrap());
    clear(&mut session, course(0, 9), false, 0);
    assert!(session.can_enter(course(0, 3)).unwrap());
}

#[test]
fn authored_graph_rejects_routes_with_impossible_secret_flags() {
    let (atlas, mut graph) = Campaign::original();
    graph.add(UnlockEdge {
        from: course(0, 0),
        to: course(0, 6),
        requires_secret: true,
    });
    assert_eq!(
        atlas.validate_graph(&graph),
        Err("invalid campaign route or exit")
    );
}

#[test]
fn authored_graph_validates_unique_forward_cannon_landing() {
    let (atlas, mut graph) = Campaign::original();
    assert_eq!(atlas.cannons().count(), 6);
    graph.add(UnlockEdge {
        from: course(0, 8),
        to: course(5, 0),
        requires_secret: false,
    });
    assert_eq!(atlas.cannon_destination(&graph, course(0, 8)), None);
    assert!(atlas.validate_graph(&graph).is_err());
}

#[test]
fn profile_five_badges_follow_full_original_progression() {
    let mut session = campaign_game();
    assert_eq!(session.profile_badges(), Some(ProfileBadges::default()));
    for world in 0..8 {
        for index in [0, 1, 2, 9, 3, 4, 5, 6, 7] {
            clear(
                &mut session,
                course(world, index),
                false,
                if index == 9 { 0 } else { 7 },
            );
        }
        if world < 6 {
            clear(&mut session, course(world, 1), true, 0);
            session.activate_cannon(course(world, 8)).unwrap();
        }
        if world < 7 {
            assert_eq!(session.star_road_mask(), 0);
        }
    }
    assert_eq!(session.star_road_mask(), u8::MAX);
    assert_eq!(session.completion_rank(), Some(3));
    for index in 0..8 {
        clear(&mut session, course(8, index), false, 7);
    }
    assert_eq!(session.completion_rank(), Some(5));
    assert!(session.profile_badges().unwrap().all_exits);
    let expected = Completion::COMPLETE
        | Completion::FINAL_BOSS
        | Completion::ALL_GOALS
        | Completion::ALL_REGULAR_COINS
        | Completion::ALL_SPECIAL_COINS;
    assert_eq!(session.save_slot().completion.0 & expected, expected);
}

#[test]
fn role_and_cannon_progress_survive_a_session_snapshot() {
    let mut session = campaign_game();
    clear(&mut session, course(0, 0), false, 3);
    clear(&mut session, course(0, 1), true, 4);
    let mut restored = GameSession::from_snapshot(&session.snapshot()).unwrap();
    assert_eq!(
        restored.campaign_course(course(0, 9)).unwrap().role,
        CourseRole::Ambush
    );
    assert_eq!(
        restored.activate_cannon(course(0, 8)),
        session.activate_cannon(course(0, 8))
    );
    assert_eq!(restored.snapshot(), session.snapshot());
}

fn tape(players: u8) -> PartyReplay {
    PartyReplay::new(players).unwrap()
}

#[test]
fn input_replay_rejects_invalid_party_on_create_or_append() {
    assert_eq!(PartyReplay::new(0), Err(ReplayError::InvalidParty));
    assert_eq!(PartyReplay::new(5), Err(ReplayError::InvalidParty));
    let mut replay = tape(2);
    assert_eq!(
        replay.push(&[Input::default()]),
        Err(ReplayError::InvalidParty)
    );
    assert_eq!(replay.ticks(), 0);
}

#[test]
fn idle_replay_encodes_one_change_for_hundreds_of_ticks() {
    let mut replay = tape(4);
    for _ in 0..600 {
        replay.push(&[Input::default(); 4]).unwrap();
    }
    assert_eq!(replay.to_bytes().len(), 24);
    assert_eq!(PartyReplay::from_bytes(&replay.to_bytes()).unwrap(), replay);
    assert_eq!(replay.input_at(599), Some([Input::default(); 4]));
    assert_eq!(replay.input_at(600), None);
}

#[test]
fn replay_preserves_all_button_bits_and_party_slots() {
    let all = Input {
        left: true,
        right: true,
        jump: true,
        jump_held: true,
        crouch: true,
        ground_pound: true,
        spin: true,
        bubble: true,
        interact: true,
    };
    let mut replay = tape(4);
    for index in 0..4 {
        let mut frame = [Input::default(); 4];
        frame[index] = all;
        replay.push(&frame).unwrap();
    }
    let restored = PartyReplay::from_bytes(&replay.to_bytes()).unwrap();
    for index in 0..4 {
        assert_eq!(restored.input_at(index).unwrap()[index as usize], all);
    }
    assert_eq!(replay.to_bytes(), restored.to_bytes());
}

#[test]
fn recorded_change_takes_effect_on_its_exact_tick() {
    let mut replay = tape(1);
    let right = Input {
        right: true,
        ..Input::default()
    };
    for _ in 0..4 {
        replay.push(&[Input::default()]).unwrap();
    }
    for _ in 0..4 {
        replay.push(&[right]).unwrap();
    }
    for index in 0..8 {
        assert_eq!(replay.input_at(index).unwrap()[0].right, index >= 4);
    }
}

#[test]
fn replay_rejects_reserved_bits_and_new_versions() {
    let mut bytes = tape(1).to_bytes();
    bytes[4] = u8::MAX;
    assert_eq!(
        PartyReplay::from_bytes(&bytes),
        Err(ReplayError::UnsupportedVersion(u8::MAX))
    );
    bytes[4] = 1;
    bytes[7] = 1;
    assert_eq!(
        PartyReplay::from_bytes(&bytes),
        Err(ReplayError::InvalidHeader)
    );
}

#[test]
fn replay_rejects_noncanonical_ticks_and_unknown_buttons() {
    let mut replay = tape(1);
    replay.push(&[Input::default()]).unwrap();
    replay
        .push(&[Input {
            jump: true,
            ..Input::default()
        }])
        .unwrap();
    let mut bytes = replay.to_bytes();
    bytes[18] = 0;
    assert_eq!(
        PartyReplay::from_bytes(&bytes),
        Err(ReplayError::InvalidRecords)
    );
    bytes[18] = 1;
    bytes[23] = 8;
    assert_eq!(
        PartyReplay::from_bytes(&bytes),
        Err(ReplayError::InvalidRecords)
    );
}

#[test]
fn sealed_digests_round_trip_and_appending_invalidates_them() {
    let mut replay = tape(1);
    replay.push(&[Input::default()]).unwrap();
    let expected = ReplayDigests {
        initial_state: 9,
        final_state: 7,
        frames: 4,
    };
    replay.set_digests(expected);
    let bytes = replay.to_bytes();
    assert_eq!(
        PartyReplay::from_bytes(&bytes).unwrap().digests(),
        Some(expected)
    );
    assert_eq!(
        PartyReplay::from_bytes(&bytes[..bytes.len() - 1]),
        Err(ReplayError::InvalidRecords)
    );
    replay.push(&[Input::default()]).unwrap();
    assert_eq!(replay.digests(), None);
}

#[test]
fn replay_of_independent_party_controls_reproduces_every_runtime_frame() {
    for players in 1..=4 {
        let mut live = campaign_game();
        enter(&mut live, course(0, 0), players);
        let mut replay = tape(players);
        let mut frames = Vec::new();
        let mut restored = GameSession::from_snapshot(&live.snapshot()).unwrap();
        for tick in 0..80 {
            let controls: [Input; 4] = std::array::from_fn(|id| Input {
                right: (tick + id * 5) % 20 >= 8,
                jump: tick == id * 4,
                jump_held: (id * 4..id * 4 + 5).contains(&tick),
                ..Input::default()
            });
            replay.push(&controls[..usize::from(players)]).unwrap();
            frames.push(live.tick(&controls[..usize::from(players)]).unwrap());
        }
        let replay = PartyReplay::from_bytes(&replay.to_bytes()).unwrap();
        for (i, expected) in frames.into_iter().enumerate() {
            let inputs = replay.input_at(i as u32).unwrap();
            assert_eq!(
                restored.tick(&inputs[..usize::from(players)]).unwrap(),
                expected
            );
        }
        assert_eq!(restored.snapshot(), live.snapshot());
    }
}
