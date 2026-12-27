use crate::{Point, Rect, UiFrame, UiQuad, UiText};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DebugOverlay {
    pub frames_per_second: Option<u16>,
    pub tick: u64,
    pub low_gravity: bool,
    pub countdown: bool,
    pub ironman: bool,
    pub rollback_frames: u32,
    /// Zero-based quick slot, if the controller has selected one.
    pub quick_slot: Option<u8>,
}

impl DebugOverlay {
    pub fn append(self, frame: &mut UiFrame) {
        let bounds = Rect {
            x: 8.0,
            y: 285.0,
            width: 332.0,
            height: 67.0,
        };
        frame.quads.push(UiQuad {
            pane: "debug-panel".into(),
            points: [
                Point {
                    x: bounds.x,
                    y: bounds.y,
                },
                Point {
                    x: bounds.x + bounds.width,
                    y: bounds.y,
                },
                Point {
                    x: bounds.x,
                    y: bounds.y + bounds.height,
                },
                Point {
                    x: bounds.x + bounds.width,
                    y: bounds.y + bounds.height,
                },
            ],
            colors: [[12, 20, 32, 236]; 4],
            material: None,
            alpha: 255,
            clip: Some(bounds),
        });
        let fps = self
            .frames_per_second
            .map_or("--".into(), |fps| fps.to_string());
        let slot = self
            .quick_slot
            .filter(|slot| *slot < 10)
            .map_or("--".into(), |slot| (slot + 1).to_string());
        let challenges = [
            self.low_gravity.then_some("LOW GRAVITY"),
            self.countdown.then_some("COUNTDOWN"),
            self.ironman.then_some("IRONMAN"),
        ];
        let active = challenges
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" / ");
        let active = if active.is_empty() { "NONE" } else { &active };
        for (row, (pane, text)) in [
            ("debug-clock", format!("FPS {fps}   TICK {}", self.tick)),
            ("debug-challenges", active.to_owned()),
            (
                "debug-rollback",
                format!("ROLLBACK {}   QUICK SLOT {slot}", self.rollback_frames),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            frame.texts.push(UiText {
                pane: pane.into(),
                text,
                bounds: Rect {
                    x: 15.0,
                    y: 290.0 + row as f32 * 18.0,
                    width: 318.0,
                    height: 18.0,
                },
                colors: [[246, 248, 251, 255]; 2],
                font: 0,
                font_size: [12.0, 12.0],
                alignment: 0,
                alpha: 255,
                clip: Some(bounds),
            });
        }
    }
}

/// Short, bounded menu entrance fade. Navigation remains immediately live.
pub fn apply_menu_entrance(frame: &mut UiFrame, elapsed_ticks: u8) {
    let alpha = 159 + u16::from(elapsed_ticks.min(6)) * 16;
    let fade = |old| (u16::from(old) * alpha / 255) as u8;
    for quad in &mut frame.quads {
        quad.alpha = fade(quad.alpha);
    }
    for text in &mut frame.texts {
        text.alpha = fade(text.alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(config: DebugOverlay) -> UiFrame {
        let mut canvas = UiFrame::default();
        config.append(&mut canvas);
        canvas
    }

    #[test]
    fn clock_and_seats_display_without_live_metrics() {
        let canvas = frame(DebugOverlay::default());
        assert_eq!(canvas.texts[0].text, "FPS --   TICK 0");
        assert!(canvas.texts[2].text.ends_with("QUICK SLOT --"));
    }

    #[test]
    fn final_slot_is_numbered_ten() {
        let canvas = frame(DebugOverlay {
            quick_slot: Some(9),
            ..DebugOverlay::default()
        });
        assert!(canvas.texts[2].text.ends_with("QUICK SLOT 10"));
    }

    #[test]
    fn invalid_slot_has_no_unbounded_display_value() {
        let canvas = frame(DebugOverlay {
            quick_slot: Some(255),
            ..DebugOverlay::default()
        });
        assert!(canvas.texts[2].text.ends_with("QUICK SLOT --"));
    }

    #[test]
    fn shows_active_modifiers_in_fixed_order() {
        let canvas = frame(DebugOverlay {
            ironman: true,
            low_gravity: true,
            countdown: true,
            ..DebugOverlay::default()
        });
        assert_eq!(canvas.texts[1].text, "LOW GRAVITY / COUNTDOWN / IRONMAN");
    }

    #[test]
    fn live_metrics_change_digest_deterministically() {
        let values = DebugOverlay {
            tick: 180,
            frames_per_second: Some(58),
            rollback_frames: 3,
            ..DebugOverlay::default()
        };
        assert_eq!(frame(values).stable_hash(), frame(values).stable_hash());
        assert_ne!(
            frame(values).stable_hash(),
            frame(DebugOverlay::default()).stable_hash()
        );
    }

    #[test]
    fn entrance_does_not_remove_or_move_focused_menu_rows() {
        let original = frame(DebugOverlay::default());
        let mut start = original.clone();
        apply_menu_entrance(&mut start, 0);
        assert_eq!(start.texts[0].bounds, original.texts[0].bounds);
        assert_eq!(start.texts[0].text, original.texts[0].text);
        assert!(start.texts[0].alpha < original.texts[0].alpha);
        let mut finished = original.clone();
        apply_menu_entrance(&mut finished, 6);
        assert_eq!(finished, original);
    }
}
