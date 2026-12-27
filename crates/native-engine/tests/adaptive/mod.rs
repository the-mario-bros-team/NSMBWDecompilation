use super::support::*;
use game_files::{
    bmg::{Bmg, Message, Piece},
    save::Save,
};
use native_engine::{CourseSpec, NativeEngine};
use native_runtime::{
    multiplayer::MultiplayerMode, Aabb, AudioCue, Environment, Input, TileCell, TileKind, Yoshi,
};
use native_ui::{
    localized::{Language, LocalizedBmg},
    screens::{MenuAction, Screen},
};

fn choose(engine: &mut NativeEngine, mode: MultiplayerMode, count: u8) {
    menu(engine, MenuAction::Confirm);
    menu(engine, MenuAction::Confirm);
    for _ in 1..count {
        menu(engine, MenuAction::Next);
    }
    menu(engine, MenuAction::Confirm);
    match mode {
        MultiplayerMode::CoinBattle => {
            menu(engine, MenuAction::Next);
        }
        MultiplayerMode::FreeForAll => {
            menu(engine, MenuAction::Previous);
        }
        MultiplayerMode::StoryCoop => {}
    }
    assert_eq!(menu(engine, MenuAction::Confirm).screen, Screen::WorldMap);
}

fn game(mode: MultiplayerMode, stage: CourseSpec) -> NativeEngine {
    let mut game = engine();
    game.register_course(course(0, 0), stage).unwrap();
    choose(&mut game, mode, 4);
    game
}

fn coin_stage() -> CourseSpec {
    let mut stage = spec(region(200.0, 240.0));
    stage.grid.set(
        2,
        1,
        TileCell {
            kind: TileKind::Coin,
            ..TileCell::default()
        },
    );
    stage
}

#[test]
fn four_player_coin_battle_claims_a_shared_cell_once() {
    let mut game = game(MultiplayerMode::CoinBattle, coin_stage());
    let first = menu(&mut game, MenuAction::Confirm);
    assert_eq!(first.screen, Screen::Stage);
    assert_eq!(
        first
            .cues
            .iter()
            .filter(|(_, cue)| *cue == AudioCue::Coin)
            .count(),
        1
    );
    let mp = game.session().multiplayer.as_ref().unwrap();
    assert_eq!(
        mp.players.iter().map(|p| p.coins).collect::<Vec<_>>(),
        [1, 0, 0, 0]
    );
    assert!(!first
        .world
        .unwrap()
        .tiles
        .iter()
        .any(|tile| tile.material == native_engine::rasterizer::TileVisual::Coin as u32));
}

#[test]
fn competitive_coin_ownership_survives_snapshot_restore() {
    let mut original = game(MultiplayerMode::CoinBattle, coin_stage());
    menu(&mut original, MenuAction::Confirm);
    let mut restored = NativeEngine::from_snapshot(&original.snapshot()).unwrap();
    assert_eq!(frame(&mut original), frame(&mut restored));
    assert_eq!(
        restored.session().multiplayer.as_ref().unwrap().players[0].coins,
        1
    );
}

#[test]
fn competitive_goal_resolves_without_mutating_story_save() {
    let mut stage = coin_stage();
    stage.normal_goal = region(30.0, 42.0);
    let mut game = game(MultiplayerMode::CoinBattle, stage);
    let before = game.save_bytes();
    let result = menu(&mut game, MenuAction::Confirm);
    assert_eq!(result.screen, Screen::CourseClear);
    assert!(result.committed_save.is_none());
    assert_eq!(game.save_bytes(), before);
    let score = game.match_result().unwrap();
    assert_eq!(score.winners, [0]);
    assert_eq!(score.standings[0].coins, 1);
    assert!(result.ui.texts.iter().any(|t| t.text == "P1 WIN"));
}

#[test]
fn coin_battle_timeout_produces_standings_instead_of_game_over() {
    let mut stage = coin_stage();
    stage.time_limit = 1;
    let mut game = game(MultiplayerMode::CoinBattle, stage);
    menu(&mut game, MenuAction::Confirm);
    for _ in 1..60 {
        frame(&mut game);
    }
    assert_eq!(game.screen().screen, Screen::CourseClear);
    assert_eq!(game.match_result().unwrap().winners, [0]);
}

#[test]
fn equal_competitive_scores_share_the_win_in_id_order() {
    let mut game = game(MultiplayerMode::FreeForAll, spec(region(30.0, 42.0)));
    menu(&mut game, MenuAction::Confirm);
    assert_eq!(game.match_result().unwrap().winners, [0, 1, 2, 3]);
}

#[test]
fn four_player_free_for_all_scores_a_descending_contact() {
    let mut game = game(MultiplayerMode::FreeForAll, spec(region(200.0, 240.0)));
    menu(&mut game, MenuAction::Confirm);
    game.tick(
        None,
        &[Input {
            jump: true,
            ..Input::default()
        }],
    )
    .unwrap();
    for _ in 0..64 {
        frame(&mut game);
        if game.session().multiplayer.as_ref().unwrap().players[0].score > 0 {
            break;
        }
    }
    let players = &game.session().multiplayer.as_ref().unwrap().players;
    assert_eq!(players.len(), 4);
    assert_eq!(players[0].score, 200);
    assert!(players[1..].iter().all(|p| p.score == 0));
}

#[test]
fn competitive_bubble_and_rescue_update_hud_and_exclude_self_rescue() {
    let mut game = game(MultiplayerMode::CoinBattle, coin_stage());
    menu(&mut game, MenuAction::Confirm);
    assert!(game.bubble_player(2));
    assert!(!game.rescue_player(2, 2));
    assert!(frame(&mut game)
        .ui
        .texts
        .iter()
        .any(|t| t.text == "P3 BUBBLE"));
    assert!(game.rescue_player(2, 0));
    assert!(frame(&mut game).ui.texts.iter().any(|t| t.text == "P3"));
}

#[test]
fn single_player_cannot_enter_competitive_match() {
    let mut game = configured();
    choose(&mut game, MultiplayerMode::CoinBattle, 1);
    assert!(game
        .tick(Some(native_engine::Command::Menu(MenuAction::Confirm)), &[])
        .is_err());
    assert_eq!(game.screen().screen, Screen::WorldMap);
}

#[test]
fn competitive_result_survives_snapshot_and_is_cleared_on_return_to_map() {
    let mut game = game(MultiplayerMode::CoinBattle, spec(region(30.0, 42.0)));
    menu(&mut game, MenuAction::Confirm);
    let mut saved = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(saved.match_result(), game.match_result());
    menu(&mut saved, MenuAction::Confirm);
    assert!(saved.match_result().is_none());
}

#[test]
fn hurry_cue_switches_music_rate_once() {
    let mut stage = spec(region(240.0, 300.0));
    stage.time_limit = 101;
    let mut game = game(MultiplayerMode::StoryCoop, stage);
    game.set_bgm(Some(stream(0x27)), 0);
    menu(&mut game, MenuAction::Confirm);
    for _ in 1..59 {
        frame(&mut game);
    }
    assert!(!game.music_state().hurry);
    let tick = frame(&mut game);
    assert!(tick.cues.iter().any(|(_, cue)| *cue == AudioCue::HurryUp));
    assert!(!game.music_state().hurry);
    for _ in 0..59 {
        assert!(!frame(&mut game)
            .cues
            .iter()
            .any(|(_, cue)| *cue == AudioCue::HurryUp));
        assert!(!game.music_state().hurry);
    }
    frame(&mut game);
    assert!(game.music_state().hurry);
}

#[test]
fn submerged_listener_controls_underwater_filter() {
    let mut stage = spec(region(240.0, 300.0));
    stage.environment = Environment {
        water: Some(Aabb {
            min: point(0.0, 0.0),
            max: point(200.0, 100.0),
        }),
        ..Environment::default()
    };
    let mut game = game(MultiplayerMode::StoryCoop, stage);
    menu(&mut game, MenuAction::Confirm);
    assert!(game.music_state().underwater);
    menu(&mut game, MenuAction::Pause);
    menu(&mut game, MenuAction::Next);
    menu(&mut game, MenuAction::Confirm);
    assert!(!game.music_state().underwater);
}

#[test]
fn mounted_companion_enables_supplied_percussion_stem() {
    let mut game = game(MultiplayerMode::StoryCoop, spec(region(240.0, 300.0)));
    game.set_bgm(Some(stream(0x27)), 0);
    game.set_music_stems(Some(stream(0x44)), None);
    menu(&mut game, MenuAction::Confirm);
    let mut mounted = Yoshi::default();
    mounted.mount(0);
    game.attach_companion(mounted).unwrap();
    let wet = frame(&mut game);
    assert!(game.music_state().percussion);
    game.attach_companion(Yoshi::default()).unwrap();
    let dry = frame(&mut game);
    assert!(!game.music_state().percussion);
    assert_ne!(wet.pcm, dry.pcm);
}

#[test]
fn invincibility_override_is_snapshot_exact() {
    let mut game = game(MultiplayerMode::StoryCoop, spec(region(240.0, 300.0)));
    game.set_bgm(Some(stream(0x17)), 0);
    game.set_music_stems(None, Some(stream(0x55)));
    menu(&mut game, MenuAction::Confirm);
    game.set_invincibility_music(true);
    frame(&mut game);
    assert!(game.music_state().priority);
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(frame(&mut game), frame(&mut restored));
    game.set_invincibility_music(false);
    assert_ne!(frame(&mut game).pcm, frame(&mut restored).pcm);
    assert!(!game.music_state().priority);
}

#[test]
fn paused_adaptive_audio_stays_silent_and_resumes_identically() {
    let mut game = game(MultiplayerMode::StoryCoop, spec(region(240.0, 300.0)));
    game.set_bgm(Some(stream(0x27)), 0);
    game.set_music_stems(None, Some(stream(0x65)));
    menu(&mut game, MenuAction::Confirm);
    game.set_invincibility_music(true);
    frame(&mut game);
    assert!(menu(&mut game, MenuAction::Pause)
        .pcm
        .iter()
        .all(|s| *s == [0; 2]));
    let mut restored = NativeEngine::from_snapshot(&game.snapshot()).unwrap();
    assert_eq!(
        menu(&mut game, MenuAction::Pause),
        menu(&mut restored, MenuAction::Pause)
    );
}

fn book(title: &str) -> Bmg {
    Bmg {
        messages: vec![Message {
            id: 1,
            group: 0,
            index: 1,
            scale: 100,
            font: 2,
            unk_7: vec![],
            text: vec![Piece::Text(title.into())],
        }],
        other: vec![],
    }
}

#[test]
fn world_map_banner_uses_selected_locale_and_snapshots_it() {
    let mut game = configured();
    let mut catalog = LocalizedBmg::default();
    catalog.insert(Language::En, book("Canopy"));
    catalog.insert(Language::Jp, book("春の道"));
    game.set_localization(catalog, Language::Jp);
    game.set_course_banner(course(0, 0), (0, 1));
    map(&mut game, 1);
    let snapshot = game.snapshot();
    game.set_language(Language::En);
    let french = frame(&mut game);
    assert!(french
        .ui
        .texts
        .iter()
        .any(|t| t.pane == "bmg-text" && t.text == "Canopy"));
    let mut restored = NativeEngine::from_snapshot(&snapshot).unwrap();
    assert!(frame(&mut restored)
        .ui
        .texts
        .iter()
        .any(|t| t.pane == "bmg-text" && t.text == "春の道"));
}

#[test]
fn map_badges_use_saved_star_coins_before_stage_entry() {
    let mut save = Save::parse(&valid_save()).unwrap();
    save.regular[0].courses[0][0].set_star_coins(0b101);
    let mut game = NativeEngine::boot(&save.to_bytes(), Default::default(), None).unwrap();
    game.register_course(course(0, 0), spec(region(200.0, 240.0)))
        .unwrap();
    map(&mut game, 1);
    let output = frame(&mut game);
    let badges: Vec<_> = output
        .ui
        .texts
        .iter()
        .filter(|t| t.pane.starts_with("map-star-coin"))
        .map(|t| t.text.as_str())
        .collect();
    assert_eq!(badges, ["★", "☆", "★"]);
}

#[test]
fn story_coop_uses_story_hud_instead_of_match_standings() {
    let mut game = game(MultiplayerMode::StoryCoop, coin_stage());
    let output = menu(&mut game, MenuAction::Confirm);
    assert!(output.ui.texts.iter().any(|t| t.pane == "player-0-score"));
    assert!(!output.ui.texts.iter().any(|t| t.pane == "match-mode"));
    assert!(game.bubble_player(3));
    assert!(frame(&mut game)
        .ui
        .texts
        .iter()
        .any(|t| t.text == "P4 BUBBLE"));
}
