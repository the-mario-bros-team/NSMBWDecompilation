use crate::EngineState;
use native_runtime::GameSession;
use native_ui::{
    hud::{HudRenderer, HudState, PlayerHud},
    layout_tree::{evaluate, Rect, UiFrame, UiText},
    screens::{GameMode, Screen},
};

pub(crate) fn render(state: &EngineState, session: &GameSession) -> UiFrame {
    let screen = state.screen.screen;
    let mut frame = state
        .layouts
        .iter()
        .find(|(key, _)| *key == screen)
        .map_or_else(UiFrame::default, |(_, layout)| evaluate(layout, None));
    let hud = hud_state(state, session);
    let mut overlay = match screen {
        Screen::WorldMap if state.selected.is_some() => HudRenderer::world_map(&hud),
        Screen::Stage | Screen::PauseMenu | Screen::CourseClear | Screen::GameOver => {
            HudRenderer::stage(&hud)
        }
        _ => UiFrame::default(),
    };
    frame.quads.append(&mut overlay.quads);
    frame.texts.append(&mut overlay.texts);

    let label = match screen {
        Screen::Title => "Press Confirm".into(),
        Screen::SaveSelect => format!("Save slot {}", state.screen.save_slot + 1),
        Screen::PlayerCount => format!("Players {}", state.screen.player_count),
        Screen::ModeSelect => match state.screen.mode {
            GameMode::Story => "Story",
            GameMode::CoinBattle => "Coin Battle",
            GameMode::FreeForAll => "Free for All",
        }
        .into(),
        Screen::WorldMap => match state.selected {
            None => "No courses registered".into(),
            Some(id) if !session.can_enter(id).unwrap_or(false) => "Course locked".into(),
            Some(_) => return frame,
        },
        Screen::Stage => return frame,
        Screen::PauseMenu => {
            ["Resume", "World map", "Options", "Title"][usize::from(state.screen.selected)].into()
        }
        Screen::CourseClear => "Course clear".into(),
        Screen::GameOver => "Game over".into(),
        Screen::Options => "Options".into(),
    };
    frame.texts.push(UiText {
        pane: "engine-status".into(),
        text: label,
        bounds: Rect {
            x: 16.0,
            y: 72.0,
            width: 320.0,
            height: 24.0,
        },
        colors: [[255; 4]; 2],
        font: 0,
        font_size: [18.0; 2],
        alignment: 0,
        alpha: 255,
        clip: None,
    });
    frame
}

fn hud_state(state: &EngineState, session: &GameSession) -> HudState {
    let slot = session.save_slot();
    let world_map = state.screen.screen == Screen::WorldMap;
    let mut hud = HudState {
        lives: if world_map {
            slot.lives[0]
        } else {
            session.hud.lives
        },
        coins: if world_map {
            u16::from(slot.coins[0])
        } else {
            session.hud.coins
        },
        score: if world_map {
            slot.score
        } else {
            session.hud.score
        },
        timer_seconds: session.hud.timer_seconds.min(u32::from(u16::MAX)) as u16,
        star_coins: state.star_mask,
        ..HudState::default()
    };
    if let Some(id) = state.selected {
        hud.world = id.world + 1;
        hud.course = id.course + 1;
    }
    if let Some(multiplayer) = &session.multiplayer {
        hud.players = multiplayer
            .players
            .iter()
            .zip(&session.players)
            .map(|(mp, p)| PlayerHud {
                player: mp.id,
                score: mp.score.saturating_add(u32::from(p.coins) * 100),
                coins: mp.coins.saturating_add(p.coins),
                lives: slot.lives.get(usize::from(mp.id)).copied().unwrap_or(0),
            })
            .collect();
    }
    hud
}
