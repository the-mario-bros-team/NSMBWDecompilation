//! Layout commands for the native controller's navigation screens.
use crate::{
    layout_tree::{Point, Rect, UiFrame, UiQuad, UiText},
    screens::{Screen, ScreenFlow, PAUSE_OPTIONS},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseKind {
    Course,
    Ambush,
    Cannon,
    Gift,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CourseChoice {
    pub world: u8,
    pub course: u8,
    pub kind: CourseKind,
    pub unlocked: bool,
    pub selected: bool,
}

/// Draw controls for the current menu. The engine owns live availability and
/// supplies the course list in navigation order.
pub fn render_navigation(flow: &ScreenFlow, courses: &[CourseChoice]) -> UiFrame {
    let mut frame = UiFrame::default();
    match flow.screen {
        Screen::Title => {
            for (i, label) in ["Play", "Controls"].into_iter().enumerate() {
                row(
                    &mut frame,
                    format!("title-choice-{i}"),
                    label.into(),
                    114.0 + 30.0 * i as f32,
                    i == usize::from(flow.selected),
                );
            }
            hint(&mut frame, "Next / Previous  Choose     Confirm  Open");
        }
        Screen::SaveSelect => hint(
            &mut frame,
            "Confirm  Open     Copy     Erase     Quick Save",
        ),
        Screen::PlayerCount => hint(
            &mut frame,
            "Next / Previous  Party size     Characters  Choose     Confirm  Continue",
        ),
        Screen::WorldMap => hint(
            &mut frame,
            "Courses  Browse     Characters  Choose     Confirm  Enter     Quick Save",
        ),
        Screen::Credits => hint(&mut frame, "Confirm  Return to the world map"),
        Screen::PauseMenu => {
            frame.quads.push(UiQuad {
                pane: "pause-panel".into(),
                points: [
                    Point { x: 10.0, y: 138.0 },
                    Point { x: 456.0, y: 138.0 },
                    Point { x: 10.0, y: 274.0 },
                    Point { x: 456.0, y: 274.0 },
                ],
                colors: [[17, 27, 40, 224]; 4],
                material: None,
                alpha: 255,
                clip: None,
            });
            for (i, label) in PAUSE_OPTIONS.into_iter().enumerate() {
                row(
                    &mut frame,
                    format!("pause-choice-{i}"),
                    label.into(),
                    150.0 + 30.0 * i as f32,
                    i == usize::from(flow.selected),
                );
            }
            hint(
                &mut frame,
                "Confirm  Select     Back  Resume     Controls  Help",
            );
        }
        Screen::CourseSelect => {
            let selected = courses
                .iter()
                .position(|choice| choice.selected)
                .unwrap_or(0);
            let start = selected
                .saturating_sub(2)
                .min(courses.len().saturating_sub(5));
            if courses.is_empty() {
                row(
                    &mut frame,
                    "course-empty".into(),
                    "No courses available".into(),
                    108.0,
                    false,
                );
            }
            for (i, choice) in courses.iter().skip(start).take(5).enumerate() {
                let kind = match choice.kind {
                    CourseKind::Course => "Course",
                    CourseKind::Ambush => "Ambush",
                    CourseKind::Cannon => "Warp cannon",
                    CourseKind::Gift => "Gift house",
                };
                let world = u16::from(choice.world) + 1;
                let course = u16::from(choice.course) + 1;
                let status = if choice.unlocked { "" } else { "  |  Locked" };
                row(
                    &mut frame,
                    format!("course-{}-{}", choice.world, choice.course),
                    format!("World {world}  /  {kind} {course}{status}"),
                    108.0 + 29.0 * i as f32,
                    choice.selected,
                );
            }
            hint(
                &mut frame,
                "Next / Previous  Browse     Confirm  Enter     Back  World map",
            );
        }
        Screen::CharacterSelect => {
            if let Some((seat, preview)) = flow.character_focus() {
                for (i, character) in flow
                    .characters
                    .iter()
                    .take(usize::from(flow.player_count))
                    .enumerate()
                {
                    let focused = i == usize::from(seat);
                    let character = if focused { preview } else { *character };
                    row(
                        &mut frame,
                        format!("character-{i}"),
                        format!("Player {}  /  {}", i + 1, character.label()),
                        108.0 + 32.0 * i as f32,
                        focused,
                    );
                }
            }
            hint(
                &mut frame,
                "Next / Previous  Change     Confirm  Choose     Back  Previous",
            );
        }
        Screen::Options => {
            let settings = flow.settings;
            use crate::accessibility::HudPalette;
            let labels = [
                format!(
                    "Controls / {}",
                    if settings.swap_jump_interact {
                        "Swap jump and interact"
                    } else {
                        "Standard"
                    }
                ),
                format!("Music / {}%", settings.music * 10),
                format!("Effects / {}%", settings.effects * 10),
                format!(
                    "Display / {}",
                    match settings.palette {
                        HudPalette::Standard => "Standard",
                        HudPalette::HighContrast => "High contrast",
                        HudPalette::Colorblind => "Colorblind",
                    }
                ),
                format!(
                    "Sound captions / {}",
                    if settings.captions { "On" } else { "Off" }
                ),
                "Return".into(),
            ];
            for (index, label) in labels.into_iter().enumerate() {
                row(
                    &mut frame,
                    format!("setting-{index}"),
                    label,
                    104.0 + index as f32 * 30.0,
                    usize::from(flow.selected) == index,
                );
            }
            hint(
                &mut frame,
                "Confirm / Left / Right  Adjust     Back  Return",
            );
        }
        Screen::Controls => {
            let actions = [
                "Move  /  Left and right",
                "Jump  /  Hold for height",
                "Interact  /  Use nearby objects",
                "Pause  /  Open menu",
            ];
            for (i, label) in actions.into_iter().enumerate() {
                row(
                    &mut frame,
                    format!("control-{i}"),
                    label.into(),
                    104.0 + 29.0 * i as f32,
                    false,
                );
            }
            if flow.player_count > 1 {
                row(
                    &mut frame,
                    "control-bubble".into(),
                    "Bubble  /  Ask a teammate for rescue".into(),
                    220.0,
                    false,
                );
            }
            hint(&mut frame, "Back  Return");
        }
        _ => {}
    }
    frame
}

pub fn render_hint_shop(flow: &ScreenFlow, medals: u16) -> UiFrame {
    let mut frame = UiFrame::default();
    for (index, (name, price)) in crate::settings::HINTS.into_iter().enumerate() {
        let status = if flow.settings.hint_owned(flow.save_slot, index as u8) {
            "Unlocked".into()
        } else {
            format!("{price} Star Coins")
        };
        row(
            &mut frame,
            format!("hint-{index}"),
            format!("{name} / {status}"),
            124.0 + index as f32 * 34.0,
            usize::from(flow.selected) == index,
        );
    }
    frame.texts.push(text(
        "hint-credit".into(),
        format!(
            "Star Coins available: {}",
            flow.settings.hint_budget(flow.save_slot, medals)
        ),
        240.0,
        false,
    ));
    hint(&mut frame, "Confirm  Unlock     Back  World map");
    frame
}

fn hint(frame: &mut UiFrame, value: &str) {
    frame
        .texts
        .push(text("menu-hint".into(), value.into(), 378.0, false));
}

fn row(frame: &mut UiFrame, pane: String, label: String, y: f32, focused: bool) {
    if focused {
        frame.quads.push(UiQuad {
            pane: format!("{pane}-focus"),
            points: [
                Point {
                    x: 12.0,
                    y: y - 3.0,
                },
                Point {
                    x: 438.0,
                    y: y - 3.0,
                },
                Point {
                    x: 12.0,
                    y: y + 21.0,
                },
                Point {
                    x: 438.0,
                    y: y + 21.0,
                },
            ],
            colors: [[27, 49, 72, 230]; 4],
            material: None,
            alpha: 255,
            clip: None,
        });
    }
    frame.texts.push(text(pane, label, y, focused));
}

fn text(pane: String, text: String, y: f32, focused: bool) -> UiText {
    let color = if focused {
        [255, 222, 149, 255]
    } else {
        [237, 244, 255, 255]
    };
    UiText {
        pane,
        text,
        bounds: Rect {
            x: 20.0,
            y,
            width: 610.0,
            height: 19.0,
        },
        colors: [color; 2],
        font: 0,
        font_size: [14.0; 2],
        alignment: 0,
        alpha: 255,
        clip: None,
    }
}

#[cfg(test)]
mod pause_overlay_tests {
    use super::*;

    #[test]
    fn pause_places_the_panel_under_selection_and_focus_changes_the_digest() {
        let mut flow = ScreenFlow::default();
        flow.enter(Screen::PauseMenu);
        let first = render_navigation(&flow, &[]);
        assert_eq!(first.quads[0].pane, "pause-panel");
        assert_eq!(first.quads[1].pane, "pause-choice-0-focus");
        flow.selected = 1;
        let second = render_navigation(&flow, &[]);
        assert_eq!(second.quads[1].pane, "pause-choice-1-focus");
        assert_ne!(first.stable_hash(), second.stable_hash());
    }
}

#[cfg(test)]
mod campaign_navigation_tests {
    use super::*;
    use crate::screens::MenuAction;

    #[test]
    fn title_help_round_trip_restores_rendered_focus() {
        let mut flow = ScreenFlow::default();
        flow.handle(MenuAction::Next);
        let title = render_navigation(&flow, &[]).stable_hash();
        flow.handle(MenuAction::Confirm);
        assert_eq!(flow.screen, Screen::Controls);
        assert_ne!(render_navigation(&flow, &[]).stable_hash(), title);
        flow.handle(MenuAction::Back);
        assert_eq!(render_navigation(&flow, &[]).stable_hash(), title);
    }

    #[test]
    fn save_slot_survives_controls_and_advances_to_player_count() {
        let mut flow = ScreenFlow::default();
        flow.handle(MenuAction::Confirm);
        flow.handle(MenuAction::Previous);
        flow.handle(MenuAction::Controls);
        flow.handle(MenuAction::Confirm);
        assert_eq!((flow.screen, flow.save_slot), (Screen::SaveSelect, 2));
        flow.handle(MenuAction::Confirm);
        assert_eq!((flow.screen, flow.save_slot), (Screen::PlayerCount, 2));
    }

    #[test]
    fn paused_controls_return_to_same_menu_option_before_resume() {
        let mut flow = ScreenFlow::default();
        flow.enter(Screen::Stage);
        flow.handle(MenuAction::Pause);
        flow.handle(MenuAction::Previous);
        let pause = render_navigation(&flow, &[]).stable_hash();
        flow.handle(MenuAction::Controls);
        flow.handle(MenuAction::Back);
        assert_eq!(render_navigation(&flow, &[]).stable_hash(), pause);
        flow.handle(MenuAction::Pause);
        assert_eq!(flow.screen, Screen::Stage);
    }
}
