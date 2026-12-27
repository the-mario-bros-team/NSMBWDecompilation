//! Optional HUD appearance and tick-based visual sound cues.
use crate::{Color, Point, Rect, UiFrame, UiQuad, UiText};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HudPalette {
    #[default]
    Standard,
    HighContrast,
    Colorblind,
}

impl HudPalette {
    pub fn apply(self, frame: &mut UiFrame) {
        match self {
            Self::Standard => {}
            Self::HighContrast => {
                for text in &mut frame.texts {
                    if text.alpha == 0 {
                        continue;
                    }
                    let Rect {
                        x,
                        y,
                        width,
                        height,
                    } = text.bounds;
                    frame.quads.push(panel(
                        format!("contrast-{}", text.pane),
                        x,
                        y,
                        width,
                        height,
                        [0, 0, 0, 240],
                        text.clip,
                    ));
                    text.colors = text.colors.map(|color| [255, 255, 255, color[3]]);
                }
            }
            Self::Colorblind => {
                for color in frame
                    .quads
                    .iter_mut()
                    .flat_map(|entry| &mut entry.colors)
                    .chain(frame.texts.iter_mut().flat_map(|entry| &mut entry.colors))
                {
                    let [r, g, b, alpha] = *color;
                    // Preserve neutrals and already distinct blues. Warm
                    // signals become amber and green signals become blue.
                    if r.abs_diff(g).max(g.abs_diff(b)).max(r.abs_diff(b)) >= 24 && b < r.max(g) {
                        let level = r.max(g);
                        *color = if g > r {
                            [level / 4, (u16::from(level) * 2 / 3) as u8, level, alpha]
                        } else {
                            [level, (u16::from(level) * 3 / 4) as u8, level / 8, alpha]
                        };
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCaption {
    Jump,
    Coin,
    Impact,
    PowerUp,
    Checkpoint,
    Goal,
    Countdown,
    Transition,
}

impl SoundCaption {
    fn label(self) -> &'static str {
        match self {
            Self::Jump => "JUMP",
            Self::Coin => "COIN PICKUP",
            Self::Impact => "IMPACT",
            Self::PowerUp => "POWER UP",
            Self::Checkpoint => "CHECKPOINT",
            Self::Goal => "GOAL",
            Self::Countdown => "TIMER ALERT",
            Self::Transition => "AREA CHANGE",
        }
    }
}

const CAPTION_TICKS: u8 = 120;
#[derive(Clone, Debug, Default)]
pub struct CaptionQueue(Vec<(SoundCaption, u8)>);

impl CaptionQueue {
    pub fn tick(&mut self) {
        self.0.retain_mut(|(_, ticks)| {
            *ticks -= 1;
            *ticks != 0
        });
    }

    pub fn push(&mut self, cue: SoundCaption) {
        self.0.retain(|(old, _)| *old != cue);
        self.0.push((cue, CAPTION_TICKS));
        if self.0.len() > 3 {
            self.0.remove(0);
        }
    }

    pub fn render(&self, frame: &mut UiFrame) {
        for (index, (cue, _)) in self.0.iter().enumerate() {
            let label = cue.label();
            let y = 300.0 + index as f32 * 22.0;
            let bounds = Rect {
                x: 12.0,
                y,
                width: 118.0,
                height: 20.0,
            };
            frame.quads.push(panel(
                format!("caption-bg-{index}"),
                bounds.x,
                y,
                bounds.width,
                bounds.height,
                [18, 22, 31, 238],
                None,
            ));
            frame
                .texts
                .push(line(format!("sound-caption-{index}"), label.into(), bounds));
        }
    }
}

pub fn speedrun_hud(
    course_ticks: u64,
    world_ticks: u64,
    reference: Option<u64>,
    finished: bool,
) -> UiText {
    let time = |ticks: u64| {
        format!(
            "{:02}:{:02}.{:02}",
            ticks / 3600,
            ticks / 60 % 60,
            ticks % 60 * 100 / 60
        )
    };
    let mut label = format!("COURSE {}  WORLD {}", time(course_ticks), time(world_ticks));
    if let Some(reference) = reference {
        if finished {
            let sign = if course_ticks >= reference { '+' } else { '-' };
            label.push_str(&format!(
                "  PB {sign}{}",
                time(course_ticks.abs_diff(reference))
            ));
        } else {
            label.push_str(&format!("  PB {}", time(reference)));
        }
    }
    line(
        "speedrun-split".into(),
        label,
        Rect {
            x: 16.0,
            y: 96.0,
            width: 590.0,
            height: 20.0,
        },
    )
}

fn line(pane: String, text: String, bounds: Rect) -> UiText {
    UiText {
        pane,
        text,
        bounds,
        colors: [[255; 4]; 2],
        font: 0,
        font_size: [13.0; 2],
        alignment: 0,
        alpha: 255,
        clip: None,
    }
}

fn panel(
    pane: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
    clip: Option<Rect>,
) -> UiQuad {
    UiQuad {
        pane,
        points: [
            Point { x, y },
            Point { x: x + width, y },
            Point { x, y: y + height },
            Point {
                x: x + width,
                y: y + height,
            },
        ],
        colors: [color; 4],
        material: None,
        alpha: 255,
        clip,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_palette_preserves_authored_commands() {
        let mut frame = UiFrame::default();
        frame.texts.push(speedrun_hud(0, 20, None, false));
        let before = frame.stable_hash();
        HudPalette::Standard.apply(&mut frame);
        assert_eq!(frame.stable_hash(), before);
    }

    #[test]
    fn high_contrast_adds_dark_backdrop_and_retains_text_geometry() {
        let mut frame = UiFrame::default();
        frame.texts.push(speedrun_hud(60, 60, None, false));
        let bounds = frame.texts[0].bounds;
        HudPalette::HighContrast.apply(&mut frame);
        assert_eq!(frame.texts[0].bounds, bounds);
        assert_eq!(frame.texts[0].colors, [[255; 4]; 2]);
        assert_eq!(frame.quads[0].colors, [[0, 0, 0, 240]; 4]);
    }

    #[test]
    fn colorblind_palette_distinguishes_amber_and_blue_without_touching_alpha() {
        let mut frame = UiFrame::default();
        let mut text = speedrun_hud(60, 60, None, false);
        text.colors = [[210, 10, 30, 100], [10, 210, 30, 200]];
        frame.texts.push(text);
        HudPalette::Colorblind.apply(&mut frame);
        assert_eq!(
            frame.texts[0].colors,
            [[210, 157, 26, 100], [52, 140, 210, 200]]
        );
    }

    #[test]
    fn repeated_captions_refresh_without_duplicating_the_row() {
        let mut queue = CaptionQueue::default();
        queue.push(SoundCaption::Coin);
        for _ in 0..119 {
            queue.tick();
        }
        queue.push(SoundCaption::Coin);
        queue.tick();
        let mut frame = UiFrame::default();
        queue.render(&mut frame);
        assert_eq!(frame.texts.len(), 1);
        assert_eq!(frame.texts[0].text, "COIN PICKUP");
    }

    #[test]
    fn captions_expire_at_120_ticks_and_bound_visible_event_count() {
        let mut queue = CaptionQueue::default();
        for cue in [
            SoundCaption::Jump,
            SoundCaption::Coin,
            SoundCaption::Impact,
            SoundCaption::Goal,
        ] {
            queue.push(cue);
        }
        let mut frame = UiFrame::default();
        queue.render(&mut frame);
        assert_eq!(frame.texts.len(), 3);
        assert!(!frame.texts.iter().any(|text| text.text == "JUMP"));
        for _ in 0..120 {
            queue.tick();
        }
        let mut empty = UiFrame::default();
        queue.render(&mut empty);
        assert!(empty.texts.is_empty());
    }

    #[test]
    fn split_shows_signed_delta_against_completed_reference() {
        let ahead = speedrun_hud(120, 3601, Some(180), true);
        let behind = speedrun_hud(240, 3601, Some(180), true);
        assert_eq!(ahead.text, "COURSE 00:02.00  WORLD 01:00.01  PB -00:01.00");
        assert!(behind.text.ends_with("PB +00:01.00"));
    }
}
