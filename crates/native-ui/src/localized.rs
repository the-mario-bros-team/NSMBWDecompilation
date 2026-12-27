//! Formatting for authored BMG text and explicitly registered escape tags.

use crate::{Color, Point, Rect, UiFrame, UiQuad, UiText};
use game_files::bmg::{Bmg, Message, Piece};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Language {
    #[default]
    En,
    Fr,
    Es,
    De,
    It,
    Jp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagAction {
    /// Four RGBA bytes in the tag payload.
    Color,
    ResetColor,
    Button(String),
    Icon(String),
    Newline,
}

#[derive(Clone, Debug, Default)]
pub struct LocalizedBmg {
    messages: BTreeMap<Language, Bmg>,
    tags: BTreeMap<(u8, u16), TagAction>,
}

impl LocalizedBmg {
    pub fn insert(&mut self, language: Language, messages: Bmg) {
        self.messages.insert(language, messages);
    }

    pub fn bind_tag(&mut self, group: u8, id: u16, action: TagAction) {
        self.tags.insert((group, id), action);
    }

    pub fn get(&self, language: Language, group: u32, index: u32) -> Option<&Message> {
        self.messages
            .get(&language)
            .and_then(|bmg| bmg.get(group, index))
            .or_else(|| {
                self.messages
                    .get(&Language::En)
                    .and_then(|bmg| bmg.get(group, index))
            })
    }

    pub fn layout(
        &self,
        language: Language,
        key: (u32, u32),
        bounds: Rect,
        font_size: f32,
        color: Color,
    ) -> Option<UiFrame> {
        let entry = self.get(language, key.0, key.1)?;
        let mut layout = Layout {
            frame: UiFrame::default(),
            bounds,
            size: font_size,
            font: u16::from(entry.font),
            x: 0.0,
            y: 0.0,
            color,
        };
        if ![bounds.x, bounds.y, bounds.width, bounds.height, font_size]
            .into_iter()
            .all(f32::is_finite)
            || bounds.width <= 0.0
            || bounds.height <= 0.0
            || font_size <= 0.0
        {
            return Some(layout.frame);
        }
        for piece in &entry.text {
            match piece {
                Piece::Text(text) => layout.text(text),
                Piece::Tag { group, id, data } => match self.tags.get(&(*group, *id)) {
                    Some(TagAction::Color) => {
                        if let Ok(value) = data.as_slice().try_into() {
                            layout.color = value;
                        }
                    }
                    Some(TagAction::ResetColor) => layout.color = color,
                    Some(TagAction::Button(name)) => layout.badge(name, true),
                    Some(TagAction::Icon(name)) => layout.badge(name, false),
                    Some(TagAction::Newline) => layout.newline(),
                    None => {}
                },
            }
        }
        Some(layout.frame)
    }
}

struct Layout {
    frame: UiFrame,
    bounds: Rect,
    size: f32,
    font: u16,
    x: f32,
    y: f32,
    color: Color,
}

impl Layout {
    fn newline(&mut self) {
        self.x = 0.0;
        self.y += self.size * 1.25;
    }

    fn text(&mut self, text: &str) {
        for word in text.split_inclusive(char::is_whitespace) {
            let width = word
                .trim_end_matches(char::is_whitespace)
                .chars()
                .map(advance)
                .sum::<f32>()
                * self.size;
            if self.x > 0.0 && width <= self.bounds.width && self.x + width > self.bounds.width {
                self.newline();
            }
            let mut run = String::new();
            let mut start = self.x;
            for ch in word.chars() {
                let step = advance(ch) * self.size;
                if ch == '\r' {
                    continue;
                }
                if ch == '\n' || (self.x > 0.0 && self.x + step > self.bounds.width) {
                    self.emit(std::mem::take(&mut run), start);
                    self.newline();
                    start = 0.0;
                }
                if ch == '\n' || (self.x == 0.0 && ch.is_whitespace()) {
                    continue;
                }
                if self.y >= self.bounds.height {
                    return;
                }
                run.push(ch);
                self.x += step;
            }
            self.emit(run, start);
        }
    }

    fn emit(&mut self, text: String, start: f32) {
        if text.is_empty() || self.y >= self.bounds.height {
            return;
        }
        self.frame.texts.push(UiText {
            pane: "bmg-text".into(),
            text,
            bounds: Rect {
                x: self.bounds.x + start,
                y: self.bounds.y + self.y,
                width: (self.bounds.width - start).min((self.x - start).max(self.size * 0.5)),
                height: self.size * 1.25,
            },
            colors: [self.color; 2],
            font: self.font,
            font_size: [self.size; 2],
            alignment: 0,
            alpha: 255,
            clip: Some(self.bounds),
        });
    }

    fn badge(&mut self, label: &str, button: bool) {
        let width = (label.chars().map(advance).sum::<f32>() + 0.7) * self.size;
        if self.x > 0.0 && self.x + width > self.bounds.width {
            self.newline();
        }
        if self.y >= self.bounds.height {
            return;
        }
        let (x, y) = (self.bounds.x + self.x, self.bounds.y + self.y);
        let (right, bottom) = (x + width, y + self.size * 1.15);
        self.frame.quads.push(UiQuad {
            pane: if button { "bmg-button" } else { "bmg-icon" }.into(),
            points: [
                Point { x, y },
                Point { x: right, y },
                Point { x, y: bottom },
                Point {
                    x: right,
                    y: bottom,
                },
            ],
            colors: [if button {
                [44, 70, 104, 255]
            } else {
                [82, 74, 38, 255]
            }; 4],
            material: None,
            alpha: 255,
            clip: Some(self.bounds),
        });
        let start = self.x + self.size * 0.35;
        self.x += width;
        self.emit(label.into(), start);
    }
}

/// Layout units before scaling. Combining accents share their base advance;
/// common Han, kana and full-width forms occupy a full cell.
fn advance(ch: char) -> f32 {
    match ch {
        '\u{0300}'..='\u{036f}' | '\u{3099}'..='\u{309a}' => 0.0,
        '\u{3000}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff01}'..='\u{ff60}' => 1.0,
        _ => 0.62,
    }
}
