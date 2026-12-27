use crate::EngineState;
use native_runtime::{
    multiplayer::{Multiplayer, MultiplayerMode},
    GameSession,
};
use native_ui::{
    hud::{HudRenderer, HudState, MatchMode, MatchPlayer, PartyStatus, PlayerHud},
    layout_tree::{evaluate, Rect, UiFrame, UiText},
    navigation::{render_navigation, CourseChoice, CourseKind},
    screens::{GameMode, Screen},
};

pub(crate) fn render(state: &EngineState, session: &GameSession) -> UiFrame {
    let screen = state.screen.screen;
    if screen == Screen::HintShop {
        return native_ui::navigation::render_hint_shop(&state.screen, profile_medals(session));
    }
    let mut frame = state
        .layouts
        .iter()
        .find(|(key, _)| *key == screen)
        .map_or_else(UiFrame::default, |(_, layout)| evaluate(layout, None));
    let mut hud = hud_state(state, session);
    let party = std::mem::take(&mut hud.players);
    let competing = session
        .multiplayer
        .as_ref()
        .is_some_and(Multiplayer::is_competitive);
    let mut overlay = match screen {
        Screen::WorldMap if state.selected.is_some() => HudRenderer::world_map(&hud),
        Screen::Stage | Screen::PauseMenu | Screen::CourseClear | Screen::GameOver
            if !competing =>
        {
            HudRenderer::stage(&hud)
        }
        _ => UiFrame::default(),
    };
    if !party.is_empty() {
        overlay.texts.retain(|text| text.pane != "lives");
    }
    frame.quads.append(&mut overlay.quads);
    frame.texts.append(&mut overlay.texts);
    if state.demo.is_some() && screen == Screen::Stage {
        frame.texts.extend(HudRenderer::demo_hint().texts);
    }
    if screen == Screen::SaveSelect {
        let slots = std::array::from_fn(|i| {
            session
                .save_profile(i)
                .map_or((false, false), |(profile, quick)| {
                    (!profile.is_empty(), quick)
                })
        });
        frame
            .texts
            .extend(HudRenderer::save_picker(state.screen.save_slot, slots).texts);
        if let Some(badges) = session.profile_badges_for(usize::from(state.screen.save_slot)) {
            frame.texts.extend(
                HudRenderer::profile_badges(
                    [
                        badges.finale,
                        badges.regular_exits,
                        badges.regular_coins,
                        badges.bonus_coins,
                        badges.all_exits,
                    ],
                    badges.shiny,
                )
                .texts,
            );
        }
    }
    if matches!(
        screen,
        Screen::SaveSelect | Screen::Stage | Screen::PauseMenu
    ) {
        let rules = state.challenges;
        frame.texts.extend(
            HudRenderer::challenge_banner(rules.low_gravity, rules.countdown, rules.ironman).texts,
        );
    }
    if matches!(
        screen,
        Screen::Stage | Screen::CourseClear | Screen::PauseMenu
    ) {
        if let Some(arena) = &state.arena {
            use native_runtime::encounter::{ArenaObjective, ArenaPhase};
            let round = arena.encounter;
            let label = match round.phase() {
                ArenaPhase::Intro => "ARENA READY",
                ArenaPhase::Guarded => "GUARDED",
                ArenaPhase::Exposed => "EXPOSED",
                ArenaPhase::Recovery => "RECOVERING",
                ArenaPhase::Objective if round.objective() == ArenaObjective::Key => {
                    "COLLECT THE KEY"
                }
                ArenaPhase::Objective => "REACH THE BRIDGE SWITCH",
                ArenaPhase::Cleared => "ARENA CLEAR",
            };
            let rush = state
                .rush_round
                .map(|number| format!("ROUND {number}/9  {label}"));
            let label = rush.as_deref().unwrap_or(label);
            let (health, max) = round.health();
            let panel = HudRenderer::boss_telegraph(health, max, label, round.phase_ticks());
            frame.quads.extend(panel.quads);
            frame.texts.extend(panel.texts);
        }
    }
    if matches!(screen, Screen::WorldMap | Screen::CourseClear) {
        frame
            .texts
            .extend(HudRenderer::star_road_unlocked(state.opened_star_road).texts);
    }

    if screen == Screen::Credits {
        let slot = session.save_slot();
        let medals = slot
            .courses
            .iter()
            .flatten()
            .map(|flags| flags.star_coins().count_ones())
            .sum();
        frame.texts.extend(
            HudRenderer::victory_summary(slot.score, medals, session.completion_rank()).texts,
        );
    }

    if screen == Screen::WorldMap {
        if session.save_slot().completion.0 & game_files::save::Completion::FINAL_BOSS != 0 {
            frame.texts.push(UiText {
                pane: "world-map-credits".into(),
                text: "Credits".into(),
                bounds: Rect {
                    x: 500.0,
                    y: 62.0,
                    width: 130.0,
                    height: 20.0,
                },
                colors: [[240, 243, 248, 255]; 2],
                font: 0,
                font_size: [14.0; 2],
                alignment: 0,
                alpha: 255,
                clip: None,
            });
        }
        frame.texts.extend(
            HudRenderer::map_inventory(
                session.save_slot().stock,
                state
                    .last_gift
                    .map(native_runtime::inventory::StockItem::index),
            )
            .texts,
        );
        if let Some(course) = state.selected {
            let slot = session.save_slot();
            use game_files::save::CourseFlags;
            let flags = slot.courses[usize::from(course.world)][usize::from(course.course)];
            let cleared = flags.0 & (CourseFlags::NORMAL_EXIT | CourseFlags::SECRET_EXIT) != 0;
            frame
                .texts
                .extend(HudRenderer::map_course_status(flags.star_coins(), cleared).texts);
            if let Some((catalog, key)) = state
                .catalog
                .as_ref()
                .zip(state.course_banners.get(&course))
            {
                let bounds = Rect {
                    x: 16.0,
                    y: 94.0,
                    width: 600.0,
                    height: 35.0,
                };
                if let Some(banner) = catalog.layout(state.language, *key, bounds, 15.0, [255; 4]) {
                    frame.quads.extend(banner.quads);
                    frame.texts.extend(banner.texts);
                }
            }
        }
    }
    if matches!(
        screen,
        Screen::Stage | Screen::PauseMenu | Screen::CourseClear | Screen::GameOver
    ) {
        if let Some(m) = session.multiplayer.as_ref().filter(|m| m.is_competitive()) {
            let mode = if m.mode == MultiplayerMode::CoinBattle {
                MatchMode::CoinBattle
            } else {
                MatchMode::FreeForAll
            };
            let players: Vec<_> = m
                .players
                .iter()
                .map(|p| MatchPlayer {
                    id: p.id,
                    coins: p.coins,
                    stars: p.stars,
                    score: p.score,
                    bubbled: p.bubble,
                    alive: p.alive,
                })
                .collect();
            let winners = state
                .match_result
                .as_ref()
                .map_or(&[][..], |result| result.winners.as_slice());
            frame
                .texts
                .extend(HudRenderer::competitive(mode, &players, winners).texts);
            if let Some(result) = &state.match_result {
                let ranked: Vec<_> = result
                    .standings
                    .iter()
                    .filter_map(|standing| {
                        players
                            .iter()
                            .find(|player| player.id == standing.player)
                            .copied()
                    })
                    .collect();
                let podium = HudRenderer::battle_podium(&ranked, winners);
                frame.quads.extend(podium.quads);
                frame.texts.extend(podium.texts);
            } else {
                frame
                    .texts
                    .extend(HudRenderer::battle_timer(session.hud.timer_seconds).texts);
            }
        } else if let Some(team) = &session.multiplayer {
            let statuses = std::array::from_fn(|seat| {
                let Some(mate) = team.players.get(seat) else {
                    return PartyStatus::Out;
                };
                if !mate.alive {
                    PartyStatus::Out
                } else if mate.bubble {
                    PartyStatus::Rescue
                } else if mate.carried_by.is_some() {
                    PartyStatus::Carried
                } else if session
                    .players
                    .get(seat)
                    .is_some_and(|player| player.goal_capture)
                {
                    PartyStatus::Finished
                } else {
                    PartyStatus::Active
                }
            });
            let badges = HudRenderer::party_badges(&party, statuses);
            frame.quads.extend(badges.quads);
            frame.texts.extend(badges.texts);
            if team.players.len() == 4 && state.speedrun.is_some() {
                frame
                    .texts
                    .extend(HudRenderer::party_splits(statuses, state.split_arrivals).texts);
            }
        }
    }

    if screen == Screen::Stage {
        use native_runtime::course_play::AssistStatus;
        for (index, status) in [
            session.assist_status().map(|status| match status {
                AssistStatus::Ready => "COURSE ASSIST READY",
                AssistStatus::Active => "COURSE ASSIST ACTIVE",
            }),
            session.checkpoint_active().then_some("CHECKPOINT REACHED"),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(text) = status {
                frame.texts.push(UiText {
                    pane: format!("course-feature-{index}"),
                    text: text.into(),
                    bounds: Rect {
                        x: 16.0,
                        y: 60.0 + 17.0 * index as f32,
                        width: 300.0,
                        height: 17.0,
                    },
                    colors: [[244, 233, 183, 255]; 2],
                    font: 0,
                    font_size: [14.0; 2],
                    alignment: 0,
                    alpha: 255,
                    clip: None,
                });
            }
        }
    }

    if matches!(
        screen,
        Screen::Stage | Screen::PauseMenu | Screen::CourseClear
    ) {
        if let Some(split) = state.speedrun.as_ref().and_then(|clock| clock.current()) {
            let reference = state
                .ghost
                .as_ref()
                .and_then(|ghost| ghost.finish_for(split.course));
            frame.texts.push(native_ui::accessibility::speedrun_hud(
                split.course_ticks,
                split.world_ticks,
                reference,
                screen == Screen::CourseClear,
            ));
        }
    }
    if let Some(captions) = &state.captions {
        captions.render(&mut frame);
    }

    let choices = if screen == Screen::CourseSelect {
        state
            .course_order(session)
            .into_iter()
            .map(|id| {
                let kind = match session.campaign_course(id).map(|course| course.role) {
                    Some(native_runtime::CourseRole::Cannon) => CourseKind::Cannon,
                    Some(native_runtime::CourseRole::Ambush) => CourseKind::Ambush,
                    _ if state.gift_houses.contains_key(&id) => CourseKind::Gift,
                    _ => CourseKind::Course,
                };
                CourseChoice {
                    world: id.world,
                    course: id.course,
                    kind,
                    unlocked: session.can_enter(id).unwrap_or(false),
                    selected: state.selected == Some(id),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut navigation = render_navigation(&state.screen, &choices);
    frame.quads.append(&mut navigation.quads);
    frame.texts.append(&mut navigation.texts);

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
            Some(id)
                if session
                    .campaign_course(id)
                    .is_some_and(|course| course.role == native_runtime::CourseRole::Cannon) =>
            {
                "Warp cannon".into()
            }
            Some(id)
                if session
                    .campaign_course(id)
                    .is_some_and(|course| course.role == native_runtime::CourseRole::Ambush) =>
            {
                "Ambush arena".into()
            }
            Some(_) => return frame,
        },
        Screen::Stage
        | Screen::PauseMenu
        | Screen::CourseSelect
        | Screen::CharacterSelect
        | Screen::Controls
        | Screen::HintShop => return frame,
        Screen::CourseClear if state.match_result.is_some() => "Match complete".into(),
        Screen::CourseClear => "Course clear".into(),
        Screen::GameOver => "Game over".into(),
        Screen::Options => "Options".into(),
        Screen::Credits => "Campaign complete".into(),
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

pub(crate) fn profile_medals(session: &GameSession) -> u16 {
    session
        .save_slot()
        .courses
        .iter()
        .flatten()
        .map(|entry| entry.star_coins().count_ones() as u16)
        .sum()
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
    if let Some(multiplayer) = session
        .multiplayer
        .as_ref()
        .filter(|m| !Multiplayer::is_competitive(m))
    {
        hud.players = multiplayer
            .players
            .iter()
            .zip(&session.players)
            .map(|(mp, p)| PlayerHud {
                player: mp.id,
                score: mp.score.saturating_add(u32::from(p.coins) * 100),
                coins: mp.coins.saturating_add(p.coins),
                lives: if session.ironman_enabled() {
                    session.hud.lives
                } else {
                    slot.lives.get(usize::from(mp.id)).copied().unwrap_or(0)
                },
            })
            .collect();
    }
    hud
}
