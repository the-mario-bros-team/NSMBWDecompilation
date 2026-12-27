use native_ui::{
    layout_tree::UiFrame,
    navigation::{render_navigation, CourseChoice, CourseKind},
    screens::{Character, MenuAction, Screen, ScreenFlow},
};

fn screen(screen: Screen) -> ScreenFlow {
    let mut flow = ScreenFlow::default();
    flow.enter(screen);
    flow
}

fn has(frame: &UiFrame, text: &str) -> bool {
    frame.texts.iter().any(|entry| entry.text == text)
}

fn title() -> ScreenFlow {
    screen(Screen::Title)
}

fn choice(index: u8, kind: CourseKind, unlocked: bool, selected: bool) -> CourseChoice {
    CourseChoice {
        world: 0,
        course: index,
        kind,
        unlocked,
        selected,
    }
}

#[test]
fn title_defaults_to_play_and_quick_start_is_preserved() {
    let mut flow = title();
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.screen, Screen::SaveSelect);
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.screen, Screen::PlayerCount);
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.screen, Screen::ModeSelect);
}

#[test]
fn title_focus_activates_controls_and_is_restored() {
    let mut flow = title();
    flow.handle(MenuAction::Next);
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.screen, Screen::Controls);
    flow.handle(MenuAction::Back);
    assert_eq!(flow.screen, Screen::Title);
    assert_eq!(flow.selected, 1);
}

#[test]
fn title_highlight_tracks_the_selected_action() {
    let mut flow = title();
    let start = render_navigation(&flow, &[]);
    assert_eq!(start.quads[0].pane, "title-choice-0-focus");
    flow.handle(MenuAction::Previous);
    let end = render_navigation(&flow, &[]);
    assert_eq!(end.quads[0].pane, "title-choice-1-focus");
    assert_ne!(start.stable_hash(), end.stable_hash());
}

#[test]
fn save_picker_hints_show_supported_operations_and_keep_slot_on_return() {
    let mut flow = screen(Screen::SaveSelect);
    flow.handle(MenuAction::Previous);
    let frame = render_navigation(&flow, &[]);
    for operation in ["Open", "Copy", "Erase", "Quick Save"] {
        assert!(frame.texts[0].text.contains(operation));
    }
    flow.handle(MenuAction::Controls);
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.save_slot, 2);
    assert_eq!(flow.screen, Screen::SaveSelect);
}

#[test]
fn world_map_can_open_and_close_the_course_browser() {
    let mut flow = screen(Screen::WorldMap);
    flow.handle(MenuAction::Courses);
    assert_eq!(flow.screen, Screen::CourseSelect);
    flow.handle(MenuAction::Back);
    assert_eq!(flow.screen, Screen::WorldMap);
    flow.handle(MenuAction::Courses);
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.screen, Screen::Stage);
}

#[test]
fn world_map_hints_surface_courses_and_characters() {
    let flow = screen(Screen::WorldMap);
    let frame = render_navigation(&flow, &[]);
    assert!(frame.texts[0].text.contains("Courses"));
    assert!(frame.texts[0].text.contains("Characters"));
}

#[test]
fn browser_renders_special_course_kinds_and_lock_status() {
    let flow = screen(Screen::CourseSelect);
    let frame = render_navigation(
        &flow,
        &[
            choice(0, CourseKind::Course, true, false),
            choice(1, CourseKind::Ambush, false, true),
            choice(2, CourseKind::Cannon, true, false),
            choice(3, CourseKind::Gift, true, false),
        ],
    );
    assert!(has(&frame, "World 1  /  Ambush 2  |  Locked"));
    assert!(has(&frame, "World 1  /  Warp cannon 3"));
    assert!(has(&frame, "World 1  /  Gift house 4"));
    assert_eq!(frame.quads[0].pane, "course-0-1-focus");
}

#[test]
fn browser_window_keeps_the_selected_row_visible() {
    let flow = screen(Screen::CourseSelect);
    let courses: Vec<_> = (0..9)
        .map(|i| choice(i, CourseKind::Course, true, i == 8))
        .collect();
    let frame = render_navigation(&flow, &courses);
    assert_eq!(frame.texts.len(), 6);
    assert_eq!(frame.texts[0].pane, "course-0-4");
    assert_eq!(frame.quads[0].pane, "course-0-8-focus");
}

#[test]
fn empty_course_browser_draws_status_without_a_focus_rect() {
    let flow = screen(Screen::CourseSelect);
    let frame = render_navigation(&flow, &[]);
    assert!(has(&frame, "No courses available"));
    assert!(frame.quads.is_empty());
}

#[test]
fn character_carousel_wraps_in_both_directions() {
    let mut flow = screen(Screen::PlayerCount);
    flow.handle(MenuAction::Characters);
    assert_eq!(flow.character_focus(), Some((0, Character::Scout)));
    flow.handle(MenuAction::Previous);
    assert_eq!(flow.character_focus(), Some((0, Character::Runner)));
    flow.handle(MenuAction::Next);
    assert_eq!(flow.character_focus(), Some((0, Character::Scout)));
}

#[test]
fn character_preview_does_not_commit_until_confirmed() {
    let mut flow = screen(Screen::PlayerCount);
    flow.handle(MenuAction::Characters);
    flow.handle(MenuAction::Next);
    assert_eq!(flow.characters[0], Character::Scout);
    assert!(has(&render_navigation(&flow, &[]), "Player 1  /  Pilot"));
    flow.handle(MenuAction::Confirm);
    assert_eq!(flow.characters[0], Character::Pilot);
    assert_eq!(flow.screen, Screen::PlayerCount);
}

#[test]
fn character_select_accepts_every_party_size_and_returns_to_map() {
    for size in 1..=4 {
        let mut flow = screen(Screen::WorldMap);
        flow.player_count = size;
        flow.handle(MenuAction::Characters);
        let frame = render_navigation(&flow, &[]);
        assert_eq!(frame.texts.len(), usize::from(size) + 1);
        for seat in 0..size {
            assert_eq!(flow.character_focus().unwrap().0, seat);
            flow.handle(MenuAction::Confirm);
        }
        assert_eq!(flow.screen, Screen::WorldMap);
    }
}

#[test]
fn back_in_party_picker_revisits_the_previous_seat() {
    let mut flow = screen(Screen::PlayerCount);
    flow.player_count = 3;
    flow.handle(MenuAction::Characters);
    flow.handle(MenuAction::Next);
    flow.handle(MenuAction::Confirm);
    flow.handle(MenuAction::Back);
    assert_eq!(flow.character_focus(), Some((0, Character::Pilot)));
    flow.handle(MenuAction::Back);
    assert_eq!(flow.screen, Screen::PlayerCount);
}

#[test]
fn pause_draws_all_options_with_one_focus() {
    let mut flow = screen(Screen::PauseMenu);
    flow.handle(MenuAction::Next);
    let frame = render_navigation(&flow, &[]);
    for label in ["Resume", "World map", "Options", "Title"] {
        assert!(has(&frame, label));
    }
    let panes: Vec<_> = frame.quads.iter().map(|quad| quad.pane.as_str()).collect();
    assert_eq!(panes, ["pause-panel", "pause-choice-1-focus"]);
}

#[test]
fn pause_controls_preserves_paused_state_and_return_focus() {
    let mut flow = screen(Screen::PauseMenu);
    flow.handle(MenuAction::Next);
    flow.handle(MenuAction::Controls);
    assert!(flow.is_paused());
    flow.handle(MenuAction::Controls);
    assert_eq!(flow.selected, 1);
    assert_eq!(flow.screen, Screen::PauseMenu);
    flow.handle(MenuAction::Pause);
    assert!(!flow.is_paused());
}

#[test]
fn title_controls_are_not_a_paused_game() {
    let mut flow = title();
    flow.handle(MenuAction::Controls);
    assert_eq!(flow.screen, Screen::Controls);
    assert!(!flow.is_paused());
}

#[test]
fn multiplayer_control_hints_include_bubble_only_for_a_party() {
    let mut flow = title();
    flow.handle(MenuAction::Controls);
    let bubble = "Bubble  /  Ask a teammate for rescue";
    assert!(!has(&render_navigation(&flow, &[]), bubble));
    flow.player_count = 2;
    assert!(has(&render_navigation(&flow, &[]), bubble));
}
