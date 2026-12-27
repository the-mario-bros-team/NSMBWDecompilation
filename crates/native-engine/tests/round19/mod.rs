use super::support::*;
use game_files::save::{Completion, Save};
use native_engine::{ArenaSpec, BridgeSpan, Command, NativeEngine};
use native_runtime::{
    encounter::{ArenaKind, ArenaPhase},
    inventory::StockItem,
    render_list::Marker,
    Aabb, AudioCue, Campaign, CampaignCourse, CourseRole, CourseUnlockGraph, Input, PowerUp,
};
use native_ui::screens::{MenuAction, Screen};

fn map_game(stock: Option<StockItem>) -> NativeEngine {
    let mut save = Save::parse(&valid_save()).unwrap();
    if let Some(stock) = stock {
        save.regular[0].stock[stock.index()] = 1;
    }
    let mut game =
        NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None).unwrap();
    game.register_course(course(0, 0), spec(region(200.0, 240.0)))
        .unwrap();
    game
}

fn arena_spec(kind: ArenaKind) -> ArenaSpec {
    ArenaSpec {
        kind,
        body: Aabb {
            min: point(68.0, 10.0),
            max: point(90.0, 50.0),
        },
        objective: region(28.0, 45.0),
        bridge: (kind == ArenaKind::BridgeKeeper).then_some(BridgeSpan {
            row: 0,
            first: 1,
            last: 2,
        }),
    }
}

fn arena_game(kind: ArenaKind, goal: Aabb) -> NativeEngine {
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].player_modes[0] = game_files::save::Powerup::Fire as u8;
    let mut game =
        NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None).unwrap();
    game.register_course(course(0, 0), spec(goal)).unwrap();
    game.register_arena(course(0, 0), arena_spec(kind)).unwrap();
    map(&mut game, 1);
    game
}

fn attack(game: &mut NativeEngine, tick: usize) -> native_engine::EngineFrame {
    game.tick(
        None,
        &[Input {
            spin: tick.is_multiple_of(7),
            ..Input::default()
        }],
    )
    .unwrap()
}

#[test]
fn title_configuration_selects_three_slots_and_four_party_sizes() {
    for slot in 0..3 {
        let mut game = map_game(None);
        game.configure_start(Some(slot), 4).unwrap();
        assert_eq!(game.screen().save_slot, slot);
        assert_eq!(game.screen().player_count, 4);
    }
}

#[test]
fn save_picker_displays_all_three_profiles_and_quick_presence() {
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].completion.0 |= Completion::EMPTY;
    save.quick[0].completion.0 |= Completion::EMPTY;
    let mut game =
        NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None).unwrap();
    let picker = menu(&mut game, MenuAction::Confirm);
    for (index, label) in [
        (0, "1 EMPTY"),
        (1, "2 SAVED + QUICK"),
        (2, "3 SAVED + QUICK"),
    ] {
        assert!(picker
            .ui
            .texts
            .iter()
            .any(|t| t.pane == format!("save-slot-{index}") && t.text == label));
    }
}

#[test]
fn explicit_copy_targets_any_other_file() {
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].score = 213;
    save.quick[0].score = 117;
    let mut game =
        NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None).unwrap();
    menu(&mut game, MenuAction::Confirm);
    let output = game.tick(Some(Command::CopySaveTo(2)), &[]).unwrap();
    let copied = Save::parse(&output.committed_save.unwrap()).unwrap();
    assert_eq!((copied.regular[2].score, copied.quick[2].score), (213, 117));
    assert_eq!(game.screen().copied_slots, [(0, 2)]);
    assert_eq!(output.screen, Screen::SaveSelect);
}

#[test]
fn legacy_copy_menu_copies_to_next_slot() {
    let mut game = map_game(None);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Previous);
    assert!(menu(&mut game, MenuAction::Copy).committed_save.is_some());
    assert_eq!(game.screen().copied_slots, [(2, 0)]);
}

#[test]
fn erase_menu_seals_both_records_and_keeps_picker_open() {
    let mut game = map_game(None);
    menu(&mut game, MenuAction::Confirm);
    menu(&mut game, MenuAction::Next);
    let erased = menu(&mut game, MenuAction::Erase);
    let image = Save::parse(&erased.committed_save.unwrap()).unwrap();
    assert!(image.regular[1].is_empty() && image.quick[1].is_empty());
    assert_eq!(erased.screen, Screen::SaveSelect);
    assert!(erased.ui.texts.iter().any(|line| line.text == "2 EMPTY"));
}

#[test]
fn save_picker_operations_are_rejected_in_world_map() {
    let mut game = map_game(None);
    map(&mut game, 1);
    let before = game.save_bytes();
    assert!(game.tick(Some(Command::CopySaveTo(1)), &[]).is_err());
    assert_eq!(game.save_bytes(), before);
}

#[test]
fn picker_quick_save_activates_the_selected_pair() {
    let bytes = native_runtime::SaveSession::empty_image();
    let mut game = NativeEngine::boot(&bytes, CourseUnlockGraph::default(), None).unwrap();
    game.configure_start(Some(2), 1).unwrap();
    menu(&mut game, MenuAction::Confirm);
    let output = menu(&mut game, MenuAction::QuickSave);
    let save = Save::parse(&output.committed_save.unwrap()).unwrap();
    assert_eq!(save.header.selected_file, 2);
    assert!(save.quick_active(2).unwrap());
    assert!(!save.quick_active(0).unwrap());
    assert_eq!(output.screen, Screen::WorldMap);
}

#[test]
fn map_stock_widget_shows_inventory_and_use_equips_next_stage() {
    let mut game = map_game(Some(StockItem::Ice));
    map(&mut game, 2);
    assert!(frame(&mut game).ui.texts.iter().any(|t| t.text == "ICE 1"));
    let command = Command::UseStock {
        player: 1,
        item: StockItem::Ice,
    };
    let output = game.tick(Some(command), &[]).unwrap();
    assert!(output.ui.texts.iter().any(|t| t.text == "ICE 0"));
    assert!(output.committed_save.is_some());
    menu(&mut game, MenuAction::Confirm);
    assert_eq!(game.session().players[1].power, PowerUp::Ice);
    assert_eq!(game.session().players[0].power, PowerUp::Small);
}

#[test]
fn nonparty_members_cannot_consume_inventory() {
    let mut game = map_game(Some(StockItem::Fire));
    map(&mut game, 1);
    let before = game.save_bytes();
    assert!(game
        .tick(
            Some(Command::UseStock {
                player: 1,
                item: StockItem::Fire
            }),
            &[]
        )
        .is_err());
    assert_eq!(before, game.save_bytes());
}

#[test]
fn queued_star_survives_checkpoint_and_drives_priority_audio() {
    let mut game = map_game(Some(StockItem::Star));
    map(&mut game, 1);
    game.tick(
        Some(Command::UseStock {
            player: 0,
            item: StockItem::Star,
        }),
        &[],
    )
    .unwrap();
    let mut restore = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    let enter = menu(&mut restore, MenuAction::Confirm);
    assert_eq!(enter, menu(&mut game, MenuAction::Confirm));
    assert!(restore.session().players[0].invincibility > 0);
    assert!(restore.music_state().priority);
}

#[test]
fn queued_star_cannot_spend_another_from_the_same_player() {
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].stock[StockItem::Star.index()] = 2;
    let mut game =
        NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None).unwrap();
    map(&mut game, 1);
    let command = Command::UseStock {
        player: 0,
        item: StockItem::Star,
    };
    game.tick(Some(command), &[]).unwrap();
    assert!(game.tick(Some(command), &[]).is_err());
    assert_eq!(game.session().save_slot().stock[StockItem::Star.index()], 1);
}

#[test]
fn gift_house_is_a_selectable_map_node_with_a_one_time_reward() {
    let mut game = map_game(None);
    let house = course(0, 5);
    game.register_gift_house(house, StockItem::Propeller)
        .unwrap();
    map(&mut game, 1);
    select(&mut game, house);
    let gift = menu(&mut game, MenuAction::Confirm);
    assert_eq!(gift.screen, Screen::WorldMap);
    assert!(gift.ui.texts.iter().any(|t| t.text == "GIFT PROPELLER"));
    assert!(gift.committed_save.is_some());
    assert!(game
        .tick(Some(Command::Menu(MenuAction::Confirm)), &[])
        .is_err());
    assert_eq!(
        game.session().save_slot().stock[StockItem::Propeller.index()],
        1
    );
}

#[test]
fn arena_blocks_the_exit_during_its_intro() {
    let mut game = arena_game(ArenaKind::Sentinel, region(30.0, 50.0));
    let started = menu(&mut game, MenuAction::Confirm);
    assert_eq!(started.screen, Screen::Stage);
    assert_eq!(game.encounter().unwrap().phase(), ArenaPhase::Intro);
    assert!(started.committed_save.is_none());
    assert!(started.ui.quads.iter().any(|q| q.pane == "arena-health-1"));
    assert!(started
        .world
        .unwrap()
        .sprites
        .iter()
        .any(|sprite| sprite.resource == Marker::Boss as u32));
}

#[test]
fn projectile_impact_changes_the_rendered_boss_health() {
    let mut game = arena_game(ArenaKind::Sentinel, region(150.0, 200.0));
    let original = menu(&mut game, MenuAction::Confirm);
    let bar = original
        .ui
        .quads
        .iter()
        .find(|q| q.pane == "arena-health-1")
        .unwrap();
    let hit = (0..100)
        .map(|i| attack(&mut game, i))
        .find(|f| f.cues.iter().any(|(_, cue)| *cue == AudioCue::Stomp))
        .unwrap();
    let now = hit
        .ui
        .quads
        .iter()
        .find(|q| q.pane == "arena-health-1")
        .unwrap();
    assert!(now.points[1].x < bar.points[1].x);
    assert_eq!(game.encounter().unwrap().health().0, 2);
}

#[test]
fn key_arena_clears_only_after_objective_and_exit() {
    let mut game = arena_game(ArenaKind::Sentinel, region(30.0, 48.0));
    menu(&mut game, MenuAction::Confirm);
    let goal = (0..250)
        .map(|i| attack(&mut game, i))
        .find(|f| f.screen == Screen::CourseClear)
        .unwrap();
    assert_eq!(game.encounter().unwrap().phase(), ArenaPhase::Cleared);
    assert!(goal.committed_save.is_some());
    assert!(goal
        .cues
        .iter()
        .any(|(_, cue)| *cue == AudioCue::Checkpoint));
}

#[test]
fn bridge_switch_changes_collision_and_removes_bridge_visual_tiles() {
    let mut game = arena_game(ArenaKind::BridgeKeeper, region(150.0, 200.0));
    let first = menu(&mut game, MenuAction::Confirm);
    assert!(first
        .world
        .unwrap()
        .tiles
        .iter()
        .any(|q| q.position == point(32.0, 0.0)));
    let opened = (0..330)
        .map(|i| attack(&mut game, i))
        .find(|f| f.cues.iter().any(|(_, cue)| *cue == AudioCue::Checkpoint))
        .unwrap();
    assert!(!opened
        .world
        .unwrap()
        .tiles
        .iter()
        .any(|q| q.position == point(32.0, 0.0)));
    let before = game.session().players[0].position.y;
    frame(&mut game);
    assert!(game.session().players[0].position.y < before);
}

#[test]
fn in_flight_projectile_replays_exactly_after_snapshot() {
    let mut original = arena_game(ArenaKind::Duelist, region(150.0, 200.0));
    menu(&mut original, MenuAction::Confirm);
    let saved_at = (0..120)
        .find(|&i| {
            attack(&mut original, i)
                .world
                .unwrap()
                .sprites
                .iter()
                .any(|sprite| sprite.resource == Marker::Particle as u32)
        })
        .unwrap();
    let mut restored = NativeEngine::from_snapshot(&original.snapshot()).unwrap();
    for i in saved_at + 1..saved_at + 55 {
        assert_eq!(attack(&mut original, i), attack(&mut restored, i));
    }
    assert_eq!(original.encounter(), restored.encounter());
}

#[test]
fn invalid_bridge_span_is_rejected_without_registering_an_arena() {
    let mut game = map_game(None);
    let mut arena = arena_spec(ArenaKind::BridgeKeeper);
    arena.bridge.as_mut().unwrap().last = 300;
    assert!(game.register_arena(course(0, 0), arena).is_err());
    map(&mut game, 1);
    menu(&mut game, MenuAction::Confirm);
    assert!(game.encounter().is_none());
}

#[test]
fn final_authored_castle_announces_new_star_road_gates() {
    let mut roster = Vec::new();
    for world in 0..9 {
        for slot in 0..8 {
            let role = match (world, slot) {
                (8, _) => CourseRole::StarRoad,
                (_, 7) => CourseRole::Castle,
                _ => CourseRole::Regular,
            };
            roster.push(CampaignCourse {
                id: course(world, slot),
                role,
                secret_exit: false,
                star_coins: 7,
            });
        }
    }
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].worlds[7].set_unlocked(true);
    for slot in 0..8 {
        save.regular[0].courses[0][slot].set_star_coins(7);
        save.regular[0].courses[1][slot].set_star_coins(if slot == 7 { 3 } else { 7 });
    }
    let mut game = NativeEngine::boot(
        &save.to_bytes(),
        CourseUnlockGraph::default(),
        Some(Campaign::new(roster).unwrap()),
    )
    .unwrap();
    game.register_course(course(7, 7), spec(region(25.0, 60.0)))
        .unwrap();
    map(&mut game, 1);
    let clear = menu(&mut game, MenuAction::Confirm);
    assert_eq!(clear.screen, Screen::CourseClear);
    assert_eq!(game.opened_star_road(), 1);
    assert!(clear
        .ui
        .texts
        .iter()
        .any(|line| line.text == "UNLOCKED 9-1"));
    assert!(clear
        .cues
        .iter()
        .any(|(_, cue)| *cue == AudioCue::AreaChange));
    assert!(game.session().can_enter(course(8, 0)).unwrap());
    assert!(!game.session().can_enter(course(8, 1)).unwrap());
}
