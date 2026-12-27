use crate::layout_tree::{Color, Point, Rect, UiFrame, UiQuad, UiText};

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PartyStatus {
    #[default]
    Active,
    Rescue,
    Carried,
    Finished,
    Out,
}

impl PartyStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Rescue => "BUBBLE",
            Self::Carried => "CARRIED",
            Self::Finished => "FINISHED",
            Self::Out => "OUT",
        }
    }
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
    pub stars: u8,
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

    pub fn party_badges(players: &[PlayerHud], statuses: [PartyStatus; 4]) -> UiFrame {
        let mut frame = UiFrame::default();
        let accents = [
            [132, 219, 255, 255],
            [255, 185, 128, 255],
            [184, 240, 158, 255],
            [225, 186, 255, 255],
        ];
        for (seat, (status, accent)) in statuses.into_iter().zip(accents).enumerate() {
            let Some(player) = players
                .iter()
                .find(|player| usize::from(player.player) == seat)
            else {
                continue;
            };
            let x = 10.0 + seat as f32 * 157.0;
            let y = 420.0;
            let pane = format!("party-{seat}");
            frame.quads.push(UiQuad {
                pane: format!("{pane}-card"),
                points: [
                    Point { x, y },
                    Point { x: x + 149.0, y },
                    Point { x, y: y + 50.0 },
                    Point {
                        x: x + 149.0,
                        y: y + 50.0,
                    },
                ],
                colors: [[18, 29, 41, 232]; 4],
                material: None,
                alpha: 255,
                clip: None,
            });
            for (index, (suffix, value, color)) in [
                (
                    "status",
                    format!("P{} {}", seat + 1, status.label()),
                    accent,
                ),
                (
                    "coins-lives",
                    format!("COIN {:02}   LIFE {:02}", player.coins, player.lives),
                    [240, 243, 248, 255],
                ),
                (
                    "points",
                    format!("SCORE {:08}", player.score),
                    [240, 243, 248, 255],
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let name = if suffix == "points" {
                    format!("player-{seat}-score")
                } else {
                    format!("{pane}-{suffix}")
                };
                add_text(
                    &mut frame,
                    &name,
                    value,
                    Point {
                        x: x + 6.0,
                        y: y + 4.0 + index as f32 * 14.0,
                    },
                    color,
                );
                let text = frame.texts.last_mut().unwrap();
                text.bounds.width = 137.0;
                text.bounds.height = 13.0;
                text.font_size = [12.0; 2];
                text.alignment = 0;
            }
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
                format!("{} C  {} S  {} P", player.coins, player.stars, player.score),
                Point { x, y: 442.0 },
                [244, 216, 126, 255],
            );
        }
        frame
    }

    pub fn demo_hint() -> UiFrame {
        let mut frame = UiFrame::default();
        add_text(
            &mut frame,
            "demo-hint",
            "DEMO   TAKE CONTROL TO PLAY".into(),
            Point { x: 16.0, y: 376.0 },
            [244, 216, 126, 255],
        );
        frame
    }

    pub fn battle_timer(seconds: u32) -> UiFrame {
        let mut frame = UiFrame::default();
        add_text(
            &mut frame,
            "battle-timer",
            format!("TIME {seconds:03}"),
            Point { x: 266.0, y: 12.0 },
            if seconds <= 3 {
                [255, 171, 116, 255]
            } else {
                [255; 4]
            },
        );
        frame
    }

    /// Players are in score order, with all shared winners first.
    pub fn battle_podium(players: &[MatchPlayer], winners: &[u8]) -> UiFrame {
        let mut frame = UiFrame::default();
        for (index, player) in players.iter().take(4).enumerate() {
            let won = winners.contains(&player.id);
            let x = 64.0 + index as f32 * 132.0;
            let rank = if won { 1 } else { index + 1 };
            let y = if won { 184.0 } else { 212.0 };
            let color = if won {
                [245, 204, 107, 255]
            } else {
                [157, 200, 232, 255]
            };
            frame.quads.push(UiQuad {
                pane: format!("podium-{}", player.id),
                points: [
                    Point { x, y },
                    Point { x: x + 112.0, y },
                    Point { x, y: 290.0 },
                    Point {
                        x: x + 112.0,
                        y: 290.0,
                    },
                ],
                colors: [color; 4],
                material: None,
                alpha: 255,
                clip: None,
            });
            add_text(
                &mut frame,
                &format!("battle-place-{}", player.id),
                format!("#{rank}  P{}", player.id + 1),
                Point {
                    x: x + 14.0,
                    y: y + 12.0,
                },
                [24, 32, 46, 255],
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

    pub fn party_splits(status: [PartyStatus; 4], arrivals: [Option<u64>; 4]) -> UiFrame {
        let mut frame = UiFrame::default();
        for (seat, (status, arrival)) in status.into_iter().zip(arrivals).enumerate() {
            let text = if let Some(tick) = arrival {
                format!(
                    "P{}  {:02}:{:02}.{:02}",
                    seat + 1,
                    tick / 3600,
                    tick / 60 % 60,
                    (tick % 60) * 100 / 60
                )
            } else if status == PartyStatus::Finished {
                format!("P{}  TEAM CLEAR", seat + 1)
            } else {
                format!("P{}  {}", seat + 1, status.label())
            };
            add_text(
                &mut frame,
                &format!("party-split-{seat}"),
                text,
                Point {
                    x: 16.0 + (seat % 2) as f32 * 320.0,
                    y: 246.0 + (seat / 2) as f32 * 21.0,
                },
                [248, 236, 175, 255],
            );
        }
        frame
    }

    pub fn boss_telegraph(health: u8, maximum: u8, phase: &str, remaining: u16) -> UiFrame {
        let mut frame = Self::arena_status(health, maximum, phase);
        if maximum != 0 {
            add_text(
                &mut frame,
                "arena-health-value",
                format!("HP {}/{}", health.min(maximum), maximum),
                Point { x: 184.0, y: 104.0 },
                [255; 4],
            );
        }
        if remaining != 0 {
            add_text(
                &mut frame,
                "arena-phase-timer",
                format!("{remaining}F LEFT"),
                Point { x: 370.0, y: 104.0 },
                [255, 222, 130, 255],
            );
        }
        frame
    }

    pub fn keybind_conflict(conflict: crate::keybinds::BindError) -> UiFrame {
        let text = match conflict {
            crate::keybinds::BindError::InvalidSeat => "Invalid player seat".into(),
            crate::keybinds::BindError::InvalidInput => "Invalid input".into(),
            crate::keybinds::BindError::Conflict { seat, control } => format!(
                "Already assigned to P{} / {}",
                u16::from(seat) + 1,
                control.label()
            ),
        };
        let mut frame = UiFrame::default();
        add_text(
            &mut frame,
            "binding-conflict",
            text,
            Point { x: 16.0, y: 346.0 },
            [255, 211, 141, 255],
        );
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

    pub fn map_course_status(star_mask: u8, cleared: bool) -> UiFrame {
        let mut frame = Self::course_progress(star_mask);
        if cleared {
            add_text(
                &mut frame,
                "map-clear-status",
                "CLEARED".into(),
                Point { x: 104.0, y: 129.0 },
                [184, 240, 158, 255],
            );
        }
        frame
    }

    pub fn rollback_status(delay_ticks: u64, corrections: u64, depth: usize) -> UiText {
        let mut frame = UiFrame::default();
        let milliseconds = delay_ticks.saturating_mul(1000) / 60;
        add_text(
            &mut frame,
            "rollback-status",
            format!("INPUT DELAY {milliseconds} MS  ROLLBACK {corrections} / {depth}F"),
            Point { x: 16.0, y: 116.0 },
            [255; 4],
        );
        frame.texts.pop().unwrap()
    }

    pub fn challenge_banner(low_gravity: bool, countdown: bool, ironman: bool) -> UiFrame {
        let mut frame = UiFrame::default();
        let rules: Vec<_> = [
            (low_gravity, "LOW GRAVITY"),
            (countdown, "TIME ATTACK"),
            (ironman, "IRONMAN"),
        ]
        .into_iter()
        .filter_map(|(enabled, name)| enabled.then_some(name))
        .collect();
        if !rules.is_empty() {
            add_text(
                &mut frame,
                "challenge-rules",
                rules.join(" / "),
                Point { x: 16.0, y: 141.0 },
                [252, 230, 157, 255],
            );
        }
        frame
    }

    pub fn profile_badges(badges: [bool; 5], shiny: bool) -> UiFrame {
        let mut frame = UiFrame::default();
        for (index, (earned, name)) in badges
            .into_iter()
            .zip([
                "FINALE",
                "COURSE CLEARS",
                "COURSE COINS",
                "BONUS COINS",
                "ALL EXITS",
            ])
            .enumerate()
        {
            add_text(
                &mut frame,
                &format!("profile-badge-{index}"),
                format!("{} {name}", if earned { "[*]" } else { "[ ]" }),
                Point {
                    x: 272.0,
                    y: 160.0 + 22.0 * index as f32,
                },
                if earned {
                    [255, 224, 123, 255]
                } else {
                    [206, 212, 220, 255]
                },
            );
        }
        if shiny {
            add_text(
                &mut frame,
                "profile-shiny",
                "SHINY FIVE STARS".into(),
                Point { x: 272.0, y: 279.0 },
                [255, 234, 143, 255],
            );
        }
        frame
    }

    pub fn victory_summary(score: u32, medals: u32, rank: Option<u8>) -> UiFrame {
        let mut frame = UiFrame::default();
        let stats = [
            ("victory-score", format!("SCORE {score:08}")),
            ("victory-medals", format!("MEDALS {medals:03}")),
        ];
        for (row, (pane, label)) in stats.into_iter().enumerate() {
            add_text(
                &mut frame,
                pane,
                label,
                Point {
                    x: 16.0,
                    y: 108.0 + row as f32 * 26.0,
                },
                [255; 4],
            );
        }
        if let Some(rank) = rank {
            add_text(
                &mut frame,
                "victory-rank",
                format!("PROFILE RANK {rank}/5"),
                Point { x: 16.0, y: 160.0 },
                [255, 220, 129, 255],
            );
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

#[cfg(test)]
mod party_overlay_tests {
    use super::*;

    fn player(seat: u8) -> PlayerHud {
        PlayerHud {
            player: seat,
            score: 1000 + u32::from(seat),
            coins: u16::from(seat) * 10 + 1,
            lives: seat + 2,
        }
    }

    fn four() -> [PlayerHud; 4] {
        std::array::from_fn(|seat| player(seat as u8))
    }

    fn badges(players: &[PlayerHud]) -> UiFrame {
        HudRenderer::party_badges(players, [PartyStatus::Active; 4])
    }

    fn status(frame: &UiFrame, seat: u8) -> &str {
        frame
            .texts
            .iter()
            .find(|text| text.pane == format!("party-{seat}-status"))
            .unwrap()
            .text
            .as_str()
    }

    #[test]
    fn empty_party_needs_no_hud_cards() {
        assert_eq!(badges(&[]), UiFrame::default());
    }

    #[test]
    fn all_four_seats_receive_distinct_cards_and_scores() {
        let frame = badges(&four());
        assert_eq!(frame.quads.len(), 4);
        assert_eq!(frame.texts.len(), 12);
        for seat in 0..4 {
            assert!(frame
                .texts
                .iter()
                .any(|t| t.pane == format!("player-{seat}-score")));
        }
    }

    #[test]
    fn caller_order_does_not_change_the_party_frame_digest() {
        let mut players = four();
        let digest = badges(&players).stable_hash();
        players.rotate_left(1);
        assert_eq!(badges(&players).stable_hash(), digest);
    }

    #[test]
    fn sparse_seats_preserve_their_card_positions() {
        assert_eq!(badges(&[player(3)]).quads[0], badges(&four()).quads[3]);
    }

    #[test]
    fn unsupported_seat_does_not_expand_the_overlay() {
        assert_eq!(badges(&[player(4)]), UiFrame::default());
    }

    #[test]
    fn parties_have_one_card_per_seat_when_the_source_repeats_a_seat() {
        assert_eq!(badges(&[player(1), player(1)]), badges(&[player(1)]));
    }

    #[test]
    fn party_cards_remain_inside_the_native_layout() {
        for quad in badges(&four()).quads {
            assert!(quad
                .points
                .iter()
                .all(|p| (0.0..=640.0).contains(&p.x) && (0.0..=480.0).contains(&p.y)));
        }
    }

    #[test]
    fn adjacent_cards_have_a_gap() {
        assert!(badges(&four())
            .quads
            .windows(2)
            .all(|pair| pair[0].points[1].x < pair[1].points[0].x));
    }

    #[test]
    fn badge_coins_lives_and_score_are_per_player() {
        let frame = badges(&four());
        let find = |pane| {
            frame
                .texts
                .iter()
                .find(|t| t.pane == pane)
                .unwrap()
                .text
                .as_str()
        };
        assert_eq!(find("party-2-coins-lives"), "COIN 21   LIFE 04");
        assert_eq!(find("player-2-score"), "SCORE 00001002");
    }

    #[test]
    fn card_stats_affect_the_digest() {
        let mut players = four();
        let before = badges(&players).stable_hash();
        players[1].coins += 1;
        assert_ne!(badges(&players).stable_hash(), before);
    }

    #[test]
    fn bubble_carried_out_and_finished_are_visible_per_seat() {
        let frame = HudRenderer::party_badges(
            &four(),
            [
                PartyStatus::Rescue,
                PartyStatus::Carried,
                PartyStatus::Out,
                PartyStatus::Finished,
            ],
        );
        assert_eq!(status(&frame, 0), "P1 BUBBLE");
        assert_eq!(status(&frame, 1), "P2 CARRIED");
        assert_eq!(status(&frame, 2), "P3 OUT");
        assert_eq!(status(&frame, 3), "P4 FINISHED");
    }

    #[test]
    fn changing_only_one_party_status_changes_its_own_label_and_frame_digest() {
        let original = badges(&four());
        let changed = HudRenderer::party_badges(
            &four(),
            [
                PartyStatus::Active,
                PartyStatus::Active,
                PartyStatus::Rescue,
                PartyStatus::Active,
            ],
        );
        assert_eq!(status(&changed, 1), status(&original, 1));
        assert_eq!(status(&changed, 2), "P3 BUBBLE");
        assert_ne!(original.stable_hash(), changed.stable_hash());
    }

    #[test]
    fn world_map_course_status_preserves_each_medal_slot() {
        let frame = HudRenderer::map_course_status(0b101, false);
        assert_eq!(
            frame
                .texts
                .iter()
                .map(|entry| entry.text.as_str())
                .collect::<Vec<_>>(),
            ["★", "☆", "★"]
        );
    }

    #[test]
    fn world_map_clear_indicator_is_saved_independently_of_medals() {
        let clear = HudRenderer::map_course_status(0, true);
        let pending = HudRenderer::map_course_status(0, false);
        assert_eq!(clear.texts.last().unwrap().text, "CLEARED");
        assert_eq!(&clear.texts[..3], &pending.texts);
        assert_ne!(clear.stable_hash(), pending.stable_hash());
    }
}

#[cfg(test)]
mod victory_tests {
    use super::*;

    #[test]
    fn victory_uses_saved_progress_values() {
        let ui = HudRenderer::victory_summary(20630, 24, Some(5));
        let text: Vec<_> = ui.texts.iter().map(|entry| entry.text.as_str()).collect();
        assert_eq!(text, ["SCORE 00020630", "MEDALS 024", "PROFILE RANK 5/5"]);
    }

    #[test]
    fn victory_without_rank_keeps_score_and_medals() {
        let ui = HudRenderer::victory_summary(0, 0, None);
        assert_eq!(ui.texts.len(), 2);
        assert!(ui.texts.iter().all(|text| text.pane != "victory-rank"));
    }

    #[test]
    fn victory_digest_distinguishes_medals_rank_and_score_independently() {
        let base = HudRenderer::victory_summary(111, 5, Some(2)).stable_hash();
        for other in [(112, 5, Some(2)), (111, 6, Some(2)), (111, 5, Some(3))] {
            assert_ne!(
                HudRenderer::victory_summary(other.0, other.1, other.2).stable_hash(),
                base
            );
        }
    }
}

#[cfg(test)]
mod challenge_tests {
    use super::*;
    #[test]
    fn latency_hud_shows_ticks_as_milliseconds_and_replay_depth() {
        assert_eq!(
            HudRenderer::rollback_status(3, 2, 8).text,
            "INPUT DELAY 50 MS  ROLLBACK 2 / 8F"
        );
    }
    #[test]
    fn challenge_banner_lists_only_enabled_rules() {
        let frame = HudRenderer::challenge_banner(true, false, true);
        assert_eq!(frame.texts[0].text, "LOW GRAVITY / IRONMAN");
        assert!(HudRenderer::challenge_banner(false, false, false)
            .texts
            .is_empty());
    }
    #[test]
    fn five_badges_and_shine_have_independent_labels() {
        let base = HudRenderer::profile_badges([true; 5], false);
        let shiny = HudRenderer::profile_badges([true; 5], true);
        assert_eq!(base.texts.len(), 5);
        assert_eq!(shiny.texts[5].text, "SHINY FIVE STARS");
        assert_ne!(base.stable_hash(), shiny.stable_hash());
    }
    #[test]
    fn a_missing_exit_remains_visible_without_color() {
        let base = HudRenderer::profile_badges([true, true, true, true, false], false);
        assert_eq!(base.texts[4].text, "[ ] ALL EXITS");
    }
}

#[cfg(test)]
mod polish_tests {
    use super::*;

    #[test]
    fn each_seat_has_a_distinct_split_and_status_line() {
        let hud = HudRenderer::party_splits(
            [
                PartyStatus::Finished,
                PartyStatus::Finished,
                PartyStatus::Rescue,
                PartyStatus::Out,
            ],
            [Some(90), None, None, None],
        );
        let labels: Vec<_> = hud.texts.iter().map(|row| row.text.as_str()).collect();
        assert_eq!(
            labels,
            ["P1  00:01.50", "P2  TEAM CLEAR", "P3  BUBBLE", "P4  OUT"]
        );
    }

    #[test]
    fn full_health_telegraph_prints_live_ticks() {
        let hud = HudRenderer::boss_telegraph(5, 5, "GUARDED", 17);
        assert!(hud.texts.iter().any(|row| row.text == "HP 5/5"));
        assert!(hud.texts.iter().any(|row| row.text == "17F LEFT"));
    }

    #[test]
    fn untimed_objectives_do_not_display_zero_tick_warning() {
        let hud = HudRenderer::boss_telegraph(0, 5, "COLLECT KEY", 0);
        assert!(hud.texts.iter().all(|row| row.pane != "arena-phase-timer"));
    }

    #[test]
    fn conflict_text_identifies_the_existing_player_and_control() {
        use crate::keybinds::{BindError, Control};
        let hud = HudRenderer::keybind_conflict(BindError::Conflict {
            seat: 2,
            control: Control::Jump,
        });
        assert_eq!(hud.texts[0].text, "Already assigned to P3 / Jump");
    }
}
