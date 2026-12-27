use game_files::bmg::{Bmg, Message, Piece};
use native_ui::{
    hud::{HudRenderer, MatchMode, MatchPlayer},
    localized::{Language, LocalizedBmg, TagAction},
    Rect, UiFrame,
};

const WHITE: [u8; 4] = [255; 4];
const KEY: (u32, u32) = (3, 9);

fn book(text: Vec<Piece>) -> Bmg {
    Bmg {
        messages: vec![Message {
            id: 0x309,
            group: KEY.0,
            index: KEY.1,
            scale: 100,
            font: 3,
            unk_7: vec![],
            text,
        }],
        other: vec![],
    }
}

fn text(s: &str) -> Piece {
    Piece::Text(s.into())
}
fn tag(id: u16, data: &[u8]) -> Piece {
    Piece::Tag {
        group: 7,
        id,
        data: data.to_vec(),
    }
}
fn bounds(width: f32) -> Rect {
    Rect {
        x: 10.0,
        y: 20.0,
        width,
        height: 100.0,
    }
}

fn catalog(pieces: Vec<Piece>) -> LocalizedBmg {
    let mut c = LocalizedBmg::default();
    c.insert(Language::En, book(pieces));
    c.bind_tag(7, 1, TagAction::Color);
    c.bind_tag(7, 2, TagAction::ResetColor);
    c.bind_tag(7, 3, TagAction::Button("A".into()));
    c.bind_tag(7, 4, TagAction::Icon("+".into()));
    c.bind_tag(7, 5, TagAction::Newline);
    c
}

fn layout(c: &LocalizedBmg, width: f32) -> UiFrame {
    c.layout(Language::En, KEY, bounds(width), 10.0, WHITE)
        .unwrap()
}

fn words(f: &UiFrame) -> String {
    f.texts.iter().map(|t| t.text.as_str()).collect::<String>()
}

#[test]
fn six_language_entries_keep_authored_unicode() {
    let mut c = LocalizedBmg::default();
    let entries = [
        (Language::En, "Trail"),
        (Language::Fr, "Sentier d’été"),
        (Language::Es, "Río"),
        (Language::De, "Pfad über"),
        (Language::It, "Città alta"),
        (Language::Jp, "春の道"),
    ];
    for (lang, value) in entries {
        c.insert(lang, book(vec![text(value)]));
    }
    for (lang, value) in entries {
        assert_eq!(
            words(&c.layout(lang, KEY, bounds(300.0), 10.0, WHITE).unwrap()),
            value
        );
    }
}

#[test]
fn a_missing_selected_entry_uses_english() {
    let mut c = catalog(vec![text("Anchor")]);
    c.insert(
        Language::Fr,
        Bmg {
            messages: vec![],
            other: vec![],
        },
    );
    assert_eq!(
        words(
            &c.layout(Language::Fr, KEY, bounds(100.0), 10.0, WHITE)
                .unwrap()
        ),
        "Anchor"
    );
}

#[test]
fn a_present_empty_translation_remains_empty() {
    let mut c = catalog(vec![text("Fallback")]);
    c.insert(Language::Jp, book(vec![]));
    assert!(c
        .layout(Language::Jp, KEY, bounds(100.0), 10.0, WHITE)
        .unwrap()
        .texts
        .is_empty());
}

#[test]
fn missing_key_returns_no_commands() {
    assert!(catalog(vec![text("Other")])
        .layout(Language::En, (3, 8), bounds(100.0), 10.0, WHITE)
        .is_none());
}

#[test]
fn color_and_reset_only_affect_following_runs() {
    let f = layout(
        &catalog(vec![
            text("A"),
            tag(1, &[12, 34, 56, 78]),
            text("B"),
            tag(2, &[]),
            text("C"),
        ]),
        100.0,
    );
    assert_eq!(
        f.texts.iter().map(|t| t.colors[0]).collect::<Vec<_>>(),
        [WHITE, [12, 34, 56, 78], WHITE]
    );
}

#[test]
fn invalid_color_payload_and_unknown_tags_are_ignored() {
    let f = layout(
        &catalog(vec![tag(1, &[7]), tag(99, &[1, 2]), text("Still")]),
        100.0,
    );
    assert_eq!(words(&f), "Still");
    assert_eq!(f.texts[0].colors, [WHITE; 2]);
}

#[test]
fn button_commands_emit_clipped_label_and_background() {
    let f = layout(&catalog(vec![tag(3, &[])]), 100.0);
    assert_eq!(words(&f), "A");
    assert_eq!(f.quads[0].pane, "bmg-button");
    assert_eq!(f.quads[0].clip, Some(bounds(100.0)));
    assert_eq!(f.texts[0].font, 3);
}

#[test]
fn icon_remains_distinct_from_button() {
    let f = layout(&catalog(vec![tag(4, &[]), tag(3, &[])]), 100.0);
    assert_eq!(
        f.quads.iter().map(|q| q.pane.as_str()).collect::<Vec<_>>(),
        ["bmg-icon", "bmg-button"]
    );
    assert_eq!(words(&f), "+A");
}

#[test]
fn explicit_newline_advances_the_baseline() {
    let f = layout(
        &catalog(vec![text("Above"), tag(5, &[]), text("Below")]),
        100.0,
    );
    assert_eq!(f.texts[0].bounds.x, f.texts[1].bounds.x);
    assert!(f.texts[0].bounds.y < f.texts[1].bounds.y);
}

#[test]
fn long_latin_words_wrap_at_char_boundaries_when_required() {
    let f = layout(&catalog(vec![text("Überfluss")]), 25.0);
    assert_eq!(words(&f), "Überfluss");
    assert!(f.texts.len() > 1);
}

#[test]
fn latin_word_that_fits_on_its_own_line_is_not_split() {
    let f = layout(&catalog(vec![text("un mont")]), 30.0);
    assert!(f
        .texts
        .iter()
        .any(|t| t.text == "mont" && t.bounds.y > 20.0));
}

#[test]
fn japanese_wraps_without_spaces_at_full_width_cells() {
    let f = layout(&catalog(vec![text("山道入口")]), 20.0);
    assert_eq!(
        f.texts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(),
        ["山道", "入口"]
    );
    assert_eq!(f.texts[0].bounds.width, 20.0);
}

#[test]
fn combining_accent_does_not_consume_an_extra_cell() {
    let f = layout(&catalog(vec![text("e\u{301}a")]), 13.0);
    assert_eq!(f.texts.len(), 1);
    assert_eq!(words(&f), "e\u{301}a");
}

#[test]
fn invalid_bounds_emit_no_geometry() {
    assert!(layout(&catalog(vec![text("hidden")]), f32::NAN)
        .texts
        .is_empty());
    assert!(layout(&catalog(vec![tag(3, &[])]), 0.0).quads.is_empty());
}

#[test]
fn competitive_overlay_covers_four_players_bubbles_elimination_and_ties() {
    let players = [
        MatchPlayer {
            id: 0,
            coins: 2,
            stars: 0,
            score: 200,
            bubbled: true,
            alive: true,
        },
        MatchPlayer {
            id: 1,
            coins: 7,
            stars: 0,
            score: 700,
            bubbled: false,
            alive: true,
        },
        MatchPlayer {
            id: 2,
            coins: 0,
            stars: 0,
            score: 0,
            bubbled: false,
            alive: false,
        },
        MatchPlayer {
            id: 3,
            coins: 7,
            stars: 0,
            score: 700,
            bubbled: false,
            alive: true,
        },
    ];
    let f = HudRenderer::competitive(MatchMode::CoinBattle, &players, &[1, 3]);
    for label in [
        "COIN BATTLE",
        "P1 BUBBLE",
        "P2 WIN",
        "P3 OUT",
        "P4 WIN",
        "7 C  0 S  700 P",
    ] {
        assert!(f.texts.iter().any(|t| t.text == label));
    }
}

#[test]
fn map_progress_reflects_each_star_coin_bit() {
    let f = HudRenderer::course_progress(0b101);
    assert_eq!(
        f.texts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(),
        ["★", "☆", "★"]
    );
    assert!(f.texts[0].bounds.x < f.texts[1].bounds.x);
}

#[test]
fn authored_binary_bmg_reaches_the_formatter() {
    fn section(file: &mut Vec<u8>, name: &[u8; 4], payload: &[u8]) {
        file.extend(name);
        file.extend((8 + payload.len() as u32).to_be_bytes());
        file.extend(payload);
    }
    let mut b = b"MESGbmg1".to_vec();
    b.resize(32, 0);
    b[15] = 3;
    b[16] = 2;
    section(
        &mut b,
        b"INF1",
        &[0, 1, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 3, 0],
    );
    let mut text = "道"
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect::<Vec<_>>();
    text.extend([0, 26, 6, 7, 0, 3, 0, 0]);
    section(&mut b, b"DAT1", &text);
    section(&mut b, b"MID1", &[0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 3, 9]);
    let mut c = catalog(vec![]);
    c.insert(Language::Jp, Bmg::parse(&b).unwrap());
    let f = c
        .layout(Language::Jp, KEY, bounds(100.0), 10.0, WHITE)
        .unwrap();
    assert_eq!(words(&f), "道A");
    assert_eq!(f.quads[0].pane, "bmg-button");
}

fn ranked_party() -> [MatchPlayer; 4] {
    [2, 0, 3, 1].map(|id| MatchPlayer {
        id,
        coins: 2,
        stars: 1,
        score: 1200,
        bubbled: false,
        alive: true,
    })
}

#[test]
fn battle_timer_highlights_the_last_three_seconds() {
    let regular = HudRenderer::battle_timer(4);
    let urgent = HudRenderer::battle_timer(3);
    assert_eq!(urgent.texts[0].text, "TIME 003");
    assert_ne!(regular.texts[0].colors, urgent.texts[0].colors);
}

#[test]
fn changing_only_one_seats_medals_changes_its_hud_line() {
    let mut players = ranked_party();
    let start = HudRenderer::competitive(MatchMode::CoinBattle, &players, &[]);
    players[1].stars += 1;
    let next = HudRenderer::competitive(MatchMode::CoinBattle, &players, &[]);
    assert_eq!(
        start
            .texts
            .iter()
            .zip(&next.texts)
            .filter(|(a, b)| a != b)
            .count(),
        1
    );
    assert_ne!(start.stable_hash(), next.stable_hash());
}

#[test]
fn podium_uses_score_order_and_shares_winner_platform_height() {
    let frame = HudRenderer::battle_podium(&ranked_party(), &[2, 0]);
    assert_eq!(
        frame
            .texts
            .iter()
            .map(|t| t.text.as_str())
            .collect::<Vec<_>>(),
        ["#1  P3", "#1  P1", "#3  P4", "#4  P2"]
    );
    assert_eq!(frame.quads[0].points[0].y, frame.quads[1].points[0].y);
    assert!(frame.quads[0].points[0].y < frame.quads[2].points[0].y);
}

#[test]
fn podium_caps_geometry_at_four_seats() {
    let players = ranked_party().repeat(2);
    let frame = HudRenderer::battle_podium(&players, &[2]);
    assert_eq!(frame.quads.len(), 4);
    assert_eq!(frame.texts.len(), 4);
    assert!(frame
        .quads
        .iter()
        .flat_map(|quad| quad.points)
        .all(|p| (0.0..640.0).contains(&p.x)));
}

#[test]
fn demo_takeover_prompt_has_a_stable_pane() {
    let hint = HudRenderer::demo_hint();
    assert_eq!(hint.texts[0].pane, "demo-hint");
    assert_eq!(hint.stable_hash(), HudRenderer::demo_hint().stable_hash());
}
