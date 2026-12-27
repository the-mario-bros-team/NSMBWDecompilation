use super::*;
use game_files::save::{CourseFlags, Save};
use native_runtime::{
    encounter::{ArenaEncounter, ArenaKind, ArenaObjective, ArenaPhase, ArenaStrike},
    inventory::{StockItem, StockUse},
    PowerUp, SaveSession, SlotKind,
};

fn arena(kind: ArenaKind) -> ArenaEncounter {
    ArenaEncounter::for_world(0, kind).unwrap()
}

fn expose(arena: &mut ArenaEncounter) {
    for _ in 0..80 {
        if arena.phase() == ArenaPhase::Exposed {
            return;
        }
        arena.tick();
    }
    panic!("arena never opened a hit window");
}

fn defeat(arena: &mut ArenaEncounter) {
    while arena.health().0 > 0 {
        expose(arena);
        assert!(arena.strike(ArenaStrike::Stomp));
    }
}

#[test]
fn all_eight_authored_arena_tiers_are_available() {
    for world in 0..8 {
        for kind in [
            ArenaKind::Sentinel,
            ArenaKind::Duelist,
            ArenaKind::BridgeKeeper,
        ] {
            assert!(ArenaEncounter::for_world(world, kind).is_some());
        }
    }
    assert!(ArenaEncounter::for_world(8, ArenaKind::Sentinel).is_none());
}

#[test]
fn later_arena_tiers_have_more_health() {
    assert!(
        ArenaEncounter::for_world(7, ArenaKind::Sentinel)
            .unwrap()
            .health()
            .1
            > arena(ArenaKind::Sentinel).health().1
    );
}

#[test]
fn intro_and_guarded_arena_reject_damage() {
    let mut challenge = arena(ArenaKind::Sentinel);
    assert!(!challenge.strike(ArenaStrike::Projectile));
    for _ in 0..16 {
        challenge.tick();
    }
    assert_eq!(challenge.phase(), ArenaPhase::Guarded);
    assert!(!challenge.strike(ArenaStrike::Stomp));
    assert_eq!(challenge.health().0, challenge.health().1);
}

#[test]
fn recovery_frames_reject_consecutive_hits() {
    let mut challenge = arena(ArenaKind::Sentinel);
    expose(&mut challenge);
    assert!(challenge.strike(ArenaStrike::Projectile));
    for _ in 0..17 {
        challenge.tick();
        assert!(!challenge.strike(ArenaStrike::Stomp));
    }
    assert_eq!(challenge.phase(), ArenaPhase::Recovery);
    challenge.tick();
    assert_eq!(challenge.phase(), ArenaPhase::Guarded);
    assert_eq!(challenge.health().0, 2);
}

#[test]
fn duelist_takes_an_extra_point_from_stomp_but_not_projectile() {
    let mut a = arena(ArenaKind::Duelist);
    expose(&mut a);
    let mut b = a;
    a.strike(ArenaStrike::Stomp);
    b.strike(ArenaStrike::Projectile);
    assert_eq!(a.health().0 + 1, b.health().0);
}

#[test]
fn a_key_cannot_be_taken_before_the_encounter_is_defeated() {
    let mut challenge = arena(ArenaKind::Sentinel);
    assert!(!challenge.activate(ArenaObjective::Key));
    defeat(&mut challenge);
    assert!(!challenge.activate(ArenaObjective::BridgeSwitch));
    assert!(challenge.activate(ArenaObjective::Key));
    assert_eq!(challenge.phase(), ArenaPhase::Cleared);
    assert!(!challenge.activate(ArenaObjective::Key));
}

#[test]
fn bridge_keeper_releases_only_its_bridge_objective() {
    let mut challenge = arena(ArenaKind::BridgeKeeper);
    defeat(&mut challenge);
    assert_eq!(challenge.objective(), ArenaObjective::BridgeSwitch);
    assert!(!challenge.activate(ArenaObjective::Key));
    assert!(challenge.activate(ArenaObjective::BridgeSwitch));
}

#[test]
fn damaged_encounter_opens_shorter_hit_windows() {
    let mut a = arena(ArenaKind::Duelist);
    expose(&mut a);
    let mut untouched = a;
    assert!(a.strike(ArenaStrike::Stomp));
    expose(&mut a);
    for _ in 0..22 {
        a.tick();
        untouched.tick();
    }
    assert_eq!(a.phase(), ArenaPhase::Guarded);
    assert_eq!(untouched.phase(), ArenaPhase::Exposed);
}

#[test]
fn fresh_image_contains_three_empty_regular_and_quick_profiles() {
    let bytes = SaveSession::empty_image();
    let save = Save::parse(&bytes).unwrap();
    assert_eq!(save.header.selected_file, -1);
    for profile in save.regular.iter().chain(&save.quick) {
        assert!(profile.is_empty());
        assert_eq!(profile.player_ids, [0, 1, 2, 3]);
    }
    assert_eq!(save.to_bytes(), bytes);
}

#[test]
fn copy_clones_both_records_and_preserves_destination_independence() {
    let mut save = SaveSession::parse(&valid_save()).unwrap();
    save.slot_mut(SlotKind::Regular, 0).unwrap().score = 77;
    save.slot_mut(SlotKind::Quick, 0).unwrap().score = 88;
    save.copy_file(0, 2).unwrap();
    save.slot_mut(SlotKind::Regular, 0).unwrap().score = 99;
    let reopened = Save::parse(&save.to_bytes()).unwrap();
    assert_eq!(
        (reopened.regular[2].score, reopened.quick[2].score),
        (77, 88)
    );
    assert_eq!(reopened.regular[0].score, 99);
}

#[test]
fn invalid_or_empty_source_copy_is_atomic() {
    let bytes = SaveSession::empty_image();
    let mut save = SaveSession::parse(&bytes).unwrap();
    for (from, to) in [(0, 1), (0, 0), (3, 1), (1, 3)] {
        assert!(save.copy_file(from, to).is_err());
        assert_eq!(save.to_bytes(), bytes);
    }
}

#[test]
fn erase_clears_both_selected_profiles_without_touching_the_others() {
    let mut save = SaveSession::parse(&valid_save()).unwrap();
    save.slot_mut(SlotKind::Regular, 2).unwrap().score = 123;
    save.slot_mut(SlotKind::Regular, 1).unwrap().stock = [17; 7];
    save.quick_save(1).unwrap();
    save.erase_file(1).unwrap();
    let reopened = Save::parse(&save.to_bytes()).unwrap();
    assert!(reopened.regular[1].is_empty() && reopened.quick[1].is_empty());
    assert_eq!(reopened.regular[1].stock, [0; 7]);
    assert_eq!(reopened.regular[2].score, 123);
}

#[test]
fn erase_clears_unmodeled_slot_payload_too() {
    let mut bytes = valid_save();
    let start = 0x6a0 + 0x980;
    let opaque = start + 0x940;
    bytes[opaque] = 0xd6;
    super::super::seal(&mut bytes[start..start + 0x980]);
    let mut save = SaveSession::parse(&bytes).unwrap();
    assert_eq!(save.to_bytes()[opaque], 0xd6);
    save.erase_file(1).unwrap();
    assert_eq!(save.to_bytes()[opaque], 0);
}

#[test]
fn quick_save_sets_presence_and_keeps_the_regular_profile() {
    let mut save = SaveSession::parse(&SaveSession::empty_image()).unwrap();
    save.quick_save(0).unwrap();
    let reopened = Save::parse(&save.to_bytes()).unwrap();
    assert!(reopened.quick_active(0).unwrap());
    assert!(reopened.regular[0].is_empty());
}

#[test]
fn selecting_a_file_persists_only_the_selected_header() {
    let mut game = session(CourseUnlockGraph::default());
    game.select_slot(2).unwrap();
    let bytes = game.save_bytes();
    assert_eq!(Save::parse(&bytes).unwrap().header.selected_file, 2);
    assert!(game.select_slot(3).is_err());
    assert_eq!(game.save_bytes(), bytes);
}

#[test]
fn every_inventory_item_debits_its_own_slot() {
    let mut bytes = Save::parse(&valid_save()).unwrap();
    bytes.regular[0].stock = [1; 7];
    let mut game = GameSession::new(
        &bytes.to_bytes(),
        CourseUnlockGraph::default(),
        CollisionGrid::default(),
    )
    .unwrap();
    game.select_slot(0).unwrap();
    for item in StockItem::ALL {
        let used = game.use_stock(0, item).unwrap();
        assert_eq!(
            used,
            if item == StockItem::Star {
                StockUse::StarReady
            } else {
                StockUse::Equipped
            }
        );
        assert_eq!(game.save_slot().stock[item.index()], 0);
    }
}

#[test]
fn equivalent_equipment_and_invalid_recipient_leave_stock_untouched() {
    let mut bytes = Save::parse(&valid_save()).unwrap();
    bytes.regular[0].stock[StockItem::Fire.index()] = 2;
    let mut game = GameSession::new(
        &bytes.to_bytes(),
        CourseUnlockGraph::default(),
        CollisionGrid::default(),
    )
    .unwrap();
    game.select_slot(0).unwrap();
    assert!(game.use_stock(4, StockItem::Fire).is_err());
    game.use_stock(0, StockItem::Fire).unwrap();
    let before = game.save_bytes();
    assert!(game.use_stock(0, StockItem::Fire).is_err());
    assert_eq!(game.save_bytes(), before);
    enter(&mut game, course(0, 0), 1);
    assert_eq!(game.players[0].power, PowerUp::Fire);
    assert!(game.use_stock(0, StockItem::Fire).is_err());
}

#[test]
fn claimed_gift_house_does_not_issue_repeat_rewards_after_reload() {
    let mut game = session(CourseUnlockGraph::default());
    let gift = course(0, 4);
    game.select_slot(0).unwrap();
    game.claim_gift(gift, StockItem::Mini).unwrap();
    assert_eq!(game.save_slot().stock[StockItem::Mini.index()], 1);
    let bytes = game.save_bytes();
    let save = Save::parse(&bytes).unwrap();
    assert_ne!(save.quick[0].courses[0][4].0 & CourseFlags::NORMAL_EXIT, 0);
    let mut restored = GameSession::new(
        &bytes,
        CourseUnlockGraph::default(),
        CollisionGrid::default(),
    )
    .unwrap();
    restored.select_slot(0).unwrap();
    assert!(restored.claim_gift(gift, StockItem::Mini).is_err());
    assert_eq!(restored.save_bytes(), bytes);
}

#[test]
fn gift_rejects_a_locked_node_or_full_stock_without_consuming_it() {
    let mut bytes = Save::parse(&valid_save()).unwrap();
    bytes.regular[0].stock[StockItem::Ice.index()] = u8::MAX;
    let mut game = GameSession::new(
        &bytes.to_bytes(),
        CourseUnlockGraph::default(),
        CollisionGrid::default(),
    )
    .unwrap();
    game.select_slot(0).unwrap();
    let before = game.save_bytes();
    assert!(game.claim_gift(course(1, 2), StockItem::Fire).is_err());
    assert!(game.claim_gift(course(0, 2), StockItem::Ice).is_err());
    assert_eq!(game.save_bytes(), before);
}

#[test]
fn star_road_mask_requires_the_final_clear_and_exact_named_world_coins() {
    let mut save = Save::parse(&valid_save()).unwrap();
    for i in 0..8 {
        save.regular[0].courses[0][i].set_star_coins(7);
        save.regular[0].courses[1][i].set_star_coins(if i == 7 { 3 } else { 7 });
    }
    let model = Campaign::new(campaign_courses()).unwrap();
    let load = |save: &Save| {
        GameSession::new(&save.to_bytes(), route_graph(), CollisionGrid::default())
            .unwrap()
            .with_campaign(model.clone())
    };
    assert_eq!(load(&save).star_road_mask(), 0);
    save.regular[0].courses[7][7].0 |= CourseFlags::NORMAL_EXIT;
    assert_eq!(load(&save).star_road_mask(), 1);
    save.regular[0].courses[1][7].set_star_coins(7);
    assert_eq!(load(&save).star_road_mask(), 3);
}
