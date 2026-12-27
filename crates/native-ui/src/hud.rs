use crate::layout_tree::{Color, Point, Rect, UiFrame, UiText};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockItem {
    Mushroom,
    FireFlower,
    MiniMushroom,
    PropellerSuit,
    PenguinSuit,
    IceFlower,
    Star,
}

impl StockItem {
    pub const ALL: [Self; 7] = [
        Self::Mushroom,
        Self::FireFlower,
        Self::MiniMushroom,
        Self::PropellerSuit,
        Self::PenguinSuit,
        Self::IceFlower,
        Self::Star,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mushroom => "MUSHROOM",
            Self::FireFlower => "FIRE",
            Self::MiniMushroom => "MINI",
            Self::PropellerSuit => "PROPELLER",
            Self::PenguinSuit => "PENGUIN",
            Self::IceFlower => "ICE",
            Self::Star => "STAR",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerHud {
    pub player: u8,
    pub score: u32,
    pub coins: u16,
    pub lives: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudState {
    pub lives: u8,
    pub coins: u16,
    pub score: u32,
    pub timer_seconds: u16,
    pub star_coins: u8,
    pub stock: Vec<StockItem>,
    pub players: Vec<PlayerHud>,
    pub world: u8,
    pub course: u8,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            lives: 5,
            coins: 0,
            score: 0,
            timer_seconds: 300,
            star_coins: 0,
            stock: Vec::new(),
            players: Vec::new(),
            world: 1,
            course: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HudRenderer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchMode {
    CoinBattle,
    FreeForAll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchPlayer {
    pub id: u8,
    pub coins: u16,
    pub score: u32,
    pub bubbled: bool,
    pub alive: bool,
}

impl HudRenderer {
    pub fn stage(state: &HudState) -> UiFrame {
        let mut frame = UiFrame::default();
        let white = [255, 255, 255, 255];
        add_text(
            &mut frame,
            "lives",
            format!("MARIO x{:02}", state.lives),
            Point { x: 16.0, y: 12.0 },
            white,
        );
        add_text(
            &mut frame,
            "coins",
            format!("COIN {:02}", state.coins),
            Point { x: 16.0, y: 36.0 },
            white,
        );
        add_text(
            &mut frame,
            "score",
            format!("SCORE {:08}", state.score),
            Point { x: 420.0, y: 12.0 },
            white,
        );
        add_text(
            &mut frame,
            "timer",
            format!("TIME {:03}", state.timer_seconds),
            Point { x: 520.0, y: 36.0 },
            white,
        );
        for index in 0..3 {
            let filled = state.star_coins & (1 << index) != 0;
            add_text(
                &mut frame,
                &format!("star-coin-{index}"),
                if filled { "★" } else { "☆" }.into(),
                Point {
                    x: 260.0 + index as f32 * 28.0,
                    y: 12.0,
                },
                [255, 220, 32, 255],
            );
        }
        for (index, item) in state.stock.iter().take(7).enumerate() {
            add_text(
                &mut frame,
                &format!("stock-{index}"),
                item.label().into(),
                Point {
                    x: 16.0 + index as f32 * 86.0,
                    y: 430.0,
                },
                [160, 232, 255, 255],
            );
        }
        for (index, player) in state.players.iter().take(4).enumerate() {
            let y = 390.0 - index as f32 * 24.0;
            add_text(
                &mut frame,
                &format!("player-{}-score", player.player),
                format!("P{} {:08}", player.player + 1, player.score),
                Point { x: 450.0, y },
                white,
            );
        }
        frame
    }

    pub fn competitive(mode: MatchMode, players: &[MatchPlayer], winners: &[u8]) -> UiFrame {
        let mut frame = UiFrame::default();
        let white = [255; 4];
        let mode = match mode {
            MatchMode::CoinBattle => "COIN BATTLE",
            MatchMode::FreeForAll => "FREE FOR ALL",
        };
        add_text(
            &mut frame,
            "match-mode",
            mode.into(),
            Point { x: 235.0, y: 390.0 },
            white,
        );
        for (row, player) in players.iter().take(4).enumerate() {
            let x = 4.0 + row as f32 * 158.0;
            let status = if winners.contains(&player.id) {
                " WIN"
            } else if !player.alive {
                " OUT"
            } else if player.bubbled {
                " BUBBLE"
            } else {
                ""
            };
            let header = format!("P{}{status}", u16::from(player.id) + 1);
            add_text(
                &mut frame,
                &format!("match-player-{}", player.id),
                header,
                Point { x, y: 416.0 },
                white,
            );
            add_text(
                &mut frame,
                &format!("match-stats-{}", player.id),
                format!("{} C / {} P", player.coins, player.score),
                Point { x, y: 442.0 },
                [244, 216, 126, 255],
            );
        }
        frame
    }

    pub fn team_bubbles(players: impl IntoIterator<Item = u8>) -> UiFrame {
        let mut frame = UiFrame::default();
        for player in players.into_iter().filter(|&id| id < 4) {
            add_text(
                &mut frame,
                &format!("team-bubble-{player}"),
                format!("P{} BUBBLE", player + 1),
                Point {
                    x: 8.0 + f32::from(player) * 154.0,
                    y: 442.0,
                },
                [171, 225, 255, 255],
            );
        }
        frame
    }

    pub fn arena_status(health: u8, maximum: u8, phase: &str) -> UiFrame {
        let mut frame = UiFrame::default();
        add_text(
            &mut frame,
            "arena-phase",
            phase.into(),
            Point { x: 235.0, y: 62.0 },
            [255; 4],
        );
        if maximum != 0 {
            let left = 184.0;
            let top = 92.0;
            for (index, width, color) in [
                (0, 272.0, [45, 36, 55, 255]),
                (
                    1,
                    272.0 * f32::from(health.min(maximum)) / f32::from(maximum),
                    [235, 116, 109, 255],
                ),
            ] {
                let right = left + width;
                frame.quads.push(crate::UiQuad {
                    pane: format!("arena-health-{index}"),
                    points: [
                        Point { x: left, y: top },
                        Point { x: right, y: top },
                        Point {
                            x: left,
                            y: top + 9.0,
                        },
                        Point {
                            x: right,
                            y: top + 9.0,
                        },
                    ],
                    colors: [color; 4],
                    material: None,
                    alpha: 255,
                    clip: None,
                });
            }
        }
        frame
    }

    pub fn map_inventory(stock: [u8; 7], last_gift: Option<usize>) -> UiFrame {
        let mut frame = UiFrame::default();
        for (index, (item, count)) in StockItem::ALL.into_iter().zip(stock).enumerate() {
            add_text(
                &mut frame,
                &format!("map-stock-{index}"),
                format!("{} {count}", item.label()),
                Point {
                    x: 12.0 + (index % 3) as f32 * 205.0,
                    y: 168.0 + (index / 3) as f32 * 23.0,
                },
                [239, 233, 220, 255],
            );
        }
        if let Some(item) = last_gift.and_then(|index| StockItem::ALL.get(index)) {
            add_text(
                &mut frame,
                "gift-reward",
                format!("GIFT {}", item.label()),
                Point { x: 240.0, y: 245.0 },
                [246, 217, 128, 255],
            );
        }
        frame
    }

    pub fn save_picker(selected: u8, slots: [(bool, bool); 3]) -> UiFrame {
        let mut frame = UiFrame::default();
        for (index, (occupied, quick)) in slots.into_iter().enumerate() {
            let label = match (occupied, quick) {
                (true, true) => "SAVED + QUICK",
                (true, false) => "SAVED",
                (false, true) => "QUICK SAVE",
                (false, false) => "EMPTY",
            };
            add_text(
                &mut frame,
                &format!("save-slot-{index}"),
                format!("{} {label}", index + 1),
                Point {
                    x: 225.0,
                    y: 117.0 + index as f32 * 34.0,
                },
                if usize::from(selected) == index {
                    [255, 217, 110, 255]
                } else {
                    [240; 4]
                },
            );
        }
        frame
    }

    pub fn star_road_unlocked(mask: u8) -> UiFrame {
        let mut frame = UiFrame::default();
        let names: Vec<_> = (0..8)
            .filter(|index| mask & (1 << index) != 0)
            .map(|index| format!("9-{}", index + 1))
            .collect();
        if !names.is_empty() {
            add_text(
                &mut frame,
                "star-road-unlocked",
                format!("UNLOCKED {}", names.join(" ")),
                Point { x: 16.0, y: 103.0 },
                [255, 219, 120, 255],
            );
            let label = frame.texts.last_mut().unwrap();
            label.bounds.width = 608.0;
            label.alignment = 0;
        }
        frame
    }

    pub fn course_progress(star_mask: u8) -> UiFrame {
        let mut frame = UiFrame::default();
        for index in 0..3 {
            let earned = star_mask & (1 << index) != 0;
            add_text(
                &mut frame,
                &format!("map-star-coin-{index}"),
                if earned { "★" } else { "☆" }.into(),
                Point {
                    x: 12.0 + f32::from(index as u8) * 30.0,
                    y: 129.0,
                },
                if earned {
                    [255, 218, 93, 255]
                } else {
                    [220, 228, 237, 255]
                },
            );
            // The shared HUD helper uses wide centered labels. Star cells are narrow.
            frame.texts.last_mut().unwrap().bounds.width = 28.0;
        }
        frame
    }

    pub fn world_map(state: &HudState) -> UiFrame {
        let mut frame = UiFrame::default();
        add_text(
            &mut frame,
            "world",
            format!("WORLD {:02}", state.world),
            Point { x: 18.0, y: 16.0 },
            [255, 255, 255, 255],
        );
        add_text(
            &mut frame,
            "course",
            format!("COURSE {:02}", state.course),
            Point { x: 18.0, y: 42.0 },
            [255, 255, 255, 255],
        );
        add_text(
            &mut frame,
            "lives",
            format!("LIVES {:02}", state.lives),
            Point { x: 500.0, y: 16.0 },
            [255, 255, 255, 255],
        );
        frame
    }
}

fn add_text(frame: &mut UiFrame, pane: &str, text: String, at: Point, color: Color) {
    frame.texts.push(UiText {
        pane: pane.into(),
        text,
        bounds: Rect {
            x: at.x,
            y: at.y,
            width: 160.0,
            height: 24.0,
        },
        colors: [color; 2],
        font: 0,
        font_size: [18.0, 18.0],
        alignment: 1,
        alpha: 255,
        clip: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_hud_shows_lives_coins_score_and_timer() {
        let state = HudState {
            lives: 9,
            coins: 42,
            score: 12345,
            timer_seconds: 88,
            ..HudState::default()
        };
        let frame = HudRenderer::stage(&state);
        let labels: Vec<_> = frame.texts.iter().map(|text| text.text.as_str()).collect();
        assert!(labels.contains(&"MARIO x09"));
        assert!(labels.contains(&"COIN 42"));
        assert!(labels.contains(&"SCORE 00012345"));
        assert!(labels.contains(&"TIME 088"));
    }

    #[test]
    fn three_star_coin_slots_reflect_mask() {
        let state = HudState {
            star_coins: 0b101,
            ..HudState::default()
        };
        let frame = HudRenderer::stage(&state);
        let coins: Vec<_> = frame
            .texts
            .iter()
            .filter(|text| text.pane.starts_with("star-coin"))
            .map(|text| text.text.as_str())
            .collect();
        assert_eq!(coins, vec!["★", "☆", "★"]);
    }

    #[test]
    fn stock_inventory_is_limited_to_seven_slots() {
        let state = HudState {
            stock: vec![StockItem::Star; 9],
            ..HudState::default()
        };
        let frame = HudRenderer::stage(&state);
        assert_eq!(
            frame
                .texts
                .iter()
                .filter(|text| text.pane.starts_with("stock-"))
                .count(),
            7
        );
    }

    #[test]
    fn multiplayer_scoreboards_show_each_player_in_order() {
        let state = HudState {
            players: vec![
                PlayerHud {
                    player: 0,
                    score: 12,
                    coins: 2,
                    lives: 4,
                },
                PlayerHud {
                    player: 1,
                    score: 99,
                    coins: 5,
                    lives: 3,
                },
            ],
            ..HudState::default()
        };
        let frame = HudRenderer::stage(&state);
        assert_eq!(
            frame
                .texts
                .iter()
                .filter(|text| text.pane.contains("-score"))
                .count(),
            2
        );
        assert_eq!(frame.texts.last().unwrap().text, "P2 00000099");
    }

    #[test]
    fn world_map_hud_binds_world_course_and_lives() {
        let state = HudState {
            world: 8,
            course: 3,
            lives: 6,
            ..HudState::default()
        };
        let frame = HudRenderer::world_map(&state);
        assert_eq!(
            frame
                .texts
                .iter()
                .map(|text| text.text.as_str())
                .collect::<Vec<_>>(),
            vec!["WORLD 08", "COURSE 03", "LIVES 06"]
        );
    }

    #[test]
    fn hud_frame_hash_is_deterministic() {
        let state = HudState::default();
        assert_eq!(
            HudRenderer::stage(&state).stable_hash(),
            HudRenderer::stage(&state).stable_hash()
        );
    }

    #[test]
    fn score_changes_frame_hash() {
        let a = HudRenderer::stage(&HudState::default());
        let b = HudRenderer::stage(&HudState {
            score: 1,
            ..HudState::default()
        });
        assert_ne!(a.stable_hash(), b.stable_hash());
    }
}
