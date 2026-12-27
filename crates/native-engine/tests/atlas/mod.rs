use super::support::*;
use game_files::save::CourseFlags;
use native_engine::{ArenaSpec, Command, EngineError, NativeEngine};
use native_runtime::{
    encounter::{ArenaKind, ArenaPhase},
    party_replay::PartyReplay,
    Campaign, CourseId, Input, SaveSession, SlotKind,
};
use native_ui::screens::{MenuAction, Screen};

fn game_with(seed: impl FnOnce(&mut game_files::save::Slot)) -> NativeEngine {
    let mut save = SaveSession::parse(&SaveSession::empty_image()).unwrap();
    seed(save.slot_mut(SlotKind::Regular, 0).unwrap());
    let (campaign, graph) = Campaign::original();
    let mut engine = NativeEngine::boot(&save.to_bytes(), graph, Some(campaign)).unwrap();
    for id in [course(0, 0), course(0, 9), course(2, 0)] {
        engine
            .register_course(id, spec(region(400.0, 430.0)))
            .unwrap();
    }
    engine
}

fn cannon() -> CourseId {
    course(0, 8)
}

fn unlock_cannon(slot: &mut game_files::save::Slot) {
    slot.courses[0][1].0 |= CourseFlags::SECRET_EXIT;
}

fn activate(engine: &mut NativeEngine) -> Result<native_engine::EngineFrame, EngineError> {
    select(engine, cannon());
    engine.tick(Some(Command::Menu(MenuAction::Confirm)), &[])
}

#[test]
fn locked_cannon_stays_on_map_and_does_not_write_save() {
    let mut engine = game_with(|_| {});
    map(&mut engine, 1);
    let save = engine.save_bytes();
    assert_eq!(
        activate(&mut engine),
        Err(EngineError::LockedCourse(cannon()))
    );
    assert_eq!(engine.screen().screen, Screen::WorldMap);
    assert_eq!(engine.save_bytes(), save);
}

#[test]
fn cannon_activation_selects_landing_and_commits_a_warp_cue() {
    let mut engine = game_with(unlock_cannon);
    map(&mut engine, 1);
    let out = activate(&mut engine).unwrap();
    assert_eq!(out.screen, Screen::WorldMap);
    assert_eq!(engine.selected_course(), Some(course(2, 0)));
    assert!(out
        .cues
        .iter()
        .any(|(_, cue)| *cue == native_runtime::AudioCue::AreaChange));
    let save = SaveSession::parse(&out.committed_save.unwrap()).unwrap();
    assert!(save.selected_slot().worlds[2].unlocked());
}

#[test]
fn cannon_landing_is_playable_after_save_reload() {
    let mut engine = game_with(unlock_cannon);
    map(&mut engine, 1);
    let bytes = activate(&mut engine).unwrap().committed_save.unwrap();
    let (atlas, graph) = Campaign::original();
    let mut reloaded = NativeEngine::boot(&bytes, graph, Some(atlas)).unwrap();
    reloaded
        .register_course(course(2, 0), spec(region(400.0, 430.0)))
        .unwrap();
    map(&mut reloaded, 1);
    assert_eq!(
        menu(&mut reloaded, MenuAction::Confirm).screen,
        Screen::Stage
    );
}

#[test]
fn map_cycles_through_cannons_without_course_archives() {
    let mut engine = game_with(unlock_cannon);
    map(&mut engine, 1);
    let out = menu(&mut engine, MenuAction::Next);
    assert_eq!(engine.selected_course(), Some(cannon()));
    assert!(out.ui.texts.iter().any(|line| line.text == "Warp cannon"));
}

#[test]
fn cannon_nodes_cannot_be_replaced_by_courses_or_gifts() {
    let mut engine = game_with(|_| {});
    assert!(engine
        .register_course(cannon(), spec(region(400.0, 430.0)))
        .is_err());
    assert!(engine
        .register_gift_house(cannon(), native_runtime::inventory::StockItem::Mushroom)
        .is_err());
}

#[test]
fn accessible_ambush_requires_an_arena_spec() {
    let mut engine = game_with(|slot| slot.courses[0][2].0 |= CourseFlags::NORMAL_EXIT);
    map(&mut engine, 1);
    select(&mut engine, course(0, 9));
    let result = engine.tick(Some(Command::Menu(MenuAction::Confirm)), &[]);
    assert_eq!(
        result,
        Err(EngineError::Stage("ambush needs an authored arena"))
    );
    assert_eq!(engine.screen().screen, Screen::WorldMap);
}

#[test]
fn ambush_stage_goal_waits_for_the_authored_encounter() {
    let mut engine = game_with(|slot| slot.courses[0][2].0 |= CourseFlags::NORMAL_EXIT);
    engine
        .register_course(course(0, 9), spec(region(26.0, 45.0)))
        .unwrap();
    engine
        .register_arena(
            course(0, 9),
            ArenaSpec {
                kind: ArenaKind::Sentinel,
                body: region(86.0, 113.0),
                objective: region(55.0, 77.0),
                bridge: None,
            },
        )
        .unwrap();
    map(&mut engine, 1);
    select(&mut engine, course(0, 9));
    assert_eq!(menu(&mut engine, MenuAction::Confirm).screen, Screen::Stage);
    assert_eq!(engine.encounter().unwrap().phase(), ArenaPhase::Intro);
    assert_eq!(frame(&mut engine).screen, Screen::Stage);
}

#[test]
fn bonus_course_still_requires_its_own_world_coins() {
    let mut engine = game_with(|slot| {
        slot.courses[7][7].0 |= CourseFlags::NORMAL_EXIT;
        for index in 0..8 {
            slot.courses[0][index].set_star_coins(7);
        }
    });
    engine
        .register_course(course(8, 0), spec(region(400.0, 430.0)))
        .unwrap();
    engine
        .register_course(course(8, 1), spec(region(400.0, 430.0)))
        .unwrap();
    map(&mut engine, 1);
    assert!(engine.session().can_enter(course(8, 0)).unwrap());
    assert!(!engine.session().can_enter(course(8, 1)).unwrap());
}

#[test]
fn verified_input_tape_matches_engine_frame_hash_for_every_party_size() {
    for players in 1..=4 {
        let mut live = game_with(|_| {});
        map(&mut live, players);
        menu(&mut live, MenuAction::Confirm);
        let mut restored = NativeEngine::from_snapshot(&live.snapshot()).unwrap();
        let mut tape = PartyReplay::new(players).unwrap();
        let mut digests = Vec::new();
        for tick in 0..40 {
            let controls: [Input; 4] = std::array::from_fn(|player| Input {
                right: tick % 11 > player,
                jump: tick % 13 == player,
                jump_held: tick % 13 < player + 3,
                ..Input::default()
            });
            let party = &controls[..usize::from(players)];
            tape.push(party).unwrap();
            digests.push(live.tick(None, party).unwrap().digests());
        }
        let tape = PartyReplay::from_bytes(&tape.to_bytes()).unwrap();
        for (tick, expected) in digests.into_iter().enumerate() {
            let input = tape.input_at(tick as u32).unwrap();
            assert_eq!(
                restored
                    .tick(None, &input[..usize::from(players)])
                    .unwrap()
                    .digests(),
                expected
            );
        }
        assert_eq!(restored.session().snapshot(), live.session().snapshot());
    }
}

#[test]
fn engine_session_reports_badges_for_the_selected_profile() {
    let game = game_with(|slot| slot.courses[7][7].0 |= CourseFlags::NORMAL_EXIT);
    let badges = game.session().profile_badges().unwrap();
    assert!(badges.finale);
    assert!(!badges.all_exits);
    assert_eq!(game.session().completion_rank(), Some(1));
}
