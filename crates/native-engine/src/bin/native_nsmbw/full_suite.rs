//! Scripted verification over the original native campaign and authored stages.
use super::demo;
use game_files::save::{CourseFlags, Powerup, Save};
use native_engine::{
    retail_bridge::boot_from_save, ArenaSpec, BridgeSpan, Command, EngineFrame, NativeEngine,
};
use native_runtime::{
    encounter::{ArenaKind, ArenaPhase},
    inventory::StockItem,
    AudioCue, Campaign, CampaignCourse, CourseId, CourseRole, Input, UnlockEdge,
};
use native_ui::screens::{MenuAction, Screen};
use std::error::Error;

pub(super) const DEFAULT_TICKS: usize = 2800;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exit {
    Normal,
    Secret,
    Cannon,
    Gift,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Visit {
    id: CourseId,
    exit: Exit,
}

pub(super) struct Smoke {
    route: Vec<Visit>,
    visit: usize,
    stage_ticks: usize,
    reload: bool,
    worlds: u16,
    secrets: usize,
    cannons: usize,
    ambushes: usize,
    saw_bubble: bool,
    rescued: bool,
    spatial: bool,
    boss_cleared: bool,
    gift_claimed: bool,
    credits_seen: bool,
    closing_save: Option<Vec<u8>>,
    pub cleared: usize,
    pub reloads: u32,
    pub gameplay_ticks: u64,
}

fn node(world: u8, course: u8) -> CourseId {
    CourseId { world, course }
}

fn visits() -> Vec<Visit> {
    let mut route = Vec::new();
    for world in 0..8 {
        for course in [0, 1, 2, 9, 3, 4, 5, 6, 7] {
            route.push(Visit {
                id: node(world, course),
                exit: Exit::Normal,
            });
            if world == 0 && course == 0 {
                route.push(Visit {
                    id: node(0, 10),
                    exit: Exit::Gift,
                });
            }
            if world < 6 && course == 1 {
                route.push(Visit {
                    id: node(world, course),
                    exit: Exit::Secret,
                });
                route.push(Visit {
                    id: node(world, 8),
                    exit: Exit::Cannon,
                });
            }
        }
    }
    route.extend((0..8).map(|course| Visit {
        id: node(8, course),
        exit: Exit::Normal,
    }));
    route
}

impl Smoke {
    pub(super) fn boot(
        slot: Option<u8>,
        players: u8,
    ) -> Result<(NativeEngine, Self), Box<dyn Error>> {
        if players < 2 {
            return Err("full suite requires at least two players for bubble rescue".into());
        }
        let slot = slot.unwrap_or(2);
        let mut save = Save::parse(&demo::blank_save())?;
        save.regular[usize::from(slot)]
            .player_modes
            .fill(Powerup::Fire as u8);
        let route = visits();
        let engine = Self::load(&save.to_bytes(), slot, players, &route)?;
        Ok((
            engine,
            Self {
                route,
                visit: 0,
                stage_ticks: 0,
                reload: false,
                worlds: 0,
                secrets: 0,
                cannons: 0,
                ambushes: 0,
                saw_bubble: false,
                rescued: false,
                spatial: false,
                boss_cleared: false,
                gift_claimed: false,
                credits_seen: false,
                closing_save: None,
                cleared: 0,
                reloads: 0,
                gameplay_ticks: 0,
            },
        ))
    }

    fn load(
        save: &[u8],
        slot: u8,
        players: u8,
        route: &[Visit],
    ) -> Result<NativeEngine, Box<dyn Error>> {
        let (campaign, mut graph) = Campaign::original();
        let gift = node(0, 10);
        graph.add(UnlockEdge {
            from: node(0, 0),
            to: gift,
            requires_secret: false,
        });
        let campaign = Campaign::new(campaign.courses().chain([CampaignCourse {
            id: gift,
            role: CourseRole::Regular,
            secret_exit: false,
            star_coins: 0,
        }]))?;
        let mut engine = boot_from_save(save, graph, Some(campaign))?;
        engine.configure_start(Some(slot), players)?;
        for visit in route.iter().filter(|visit| visit.exit == Exit::Normal) {
            let id = visit.id;
            let mut stage = demo::training_course();
            stage.normal_goal = demo::zone(60.0, 0.0, 16.0, 128.0);
            let coin = Some(demo::zone(60.0, 0.0, 16.0, 120.0));
            stage.star_coins = if id.course == 9 { [None; 3] } else { [coin; 3] };
            let arena = if id == node(7, 7) {
                stage.normal_goal = demo::zone(186.0, 0.0, 25.0, 120.0);
                Some(ArenaSpec {
                    kind: ArenaKind::BridgeKeeper,
                    body: demo::zone(102.0, 12.0, 22.0, 38.0),
                    objective: demo::zone(143.0, 0.0, 18.0, 80.0),
                    bridge: Some(BridgeSpan {
                        row: 0,
                        first: 6,
                        last: 7,
                    }),
                })
            } else if id.world < 8 && id.course == 9 {
                stage.normal_goal = demo::zone(158.0, 0.0, 22.0, 120.0);
                Some(ArenaSpec {
                    kind: ArenaKind::Sentinel,
                    body: demo::zone(98.0, 10.0, 20.0, 40.0),
                    objective: demo::zone(136.0, 0.0, 16.0, 80.0),
                    bridge: None,
                })
            } else {
                None
            };
            if id == node(0, 0) {
                stage.normal_goal = demo::zone(122.0, 0.0, 20.0, 128.0);
                stage.stage.course.areas[0].width = 42;
            } else if id.world < 6 && id.course == 1 {
                stage.normal_goal = demo::zone(36.0, 0.0, 14.0, 128.0);
                stage.secret_goal = Some(demo::zone(86.0, 0.0, 18.0, 128.0));
            }
            engine.register_course(id, stage)?;
            if let Some(arena) = arena {
                engine.register_arena(id, arena)?;
            }
        }
        engine.register_gift_house(gift, StockItem::Propeller)?;
        demo::add_effects(&mut engine);
        Ok(engine)
    }

    pub(super) fn inputs(&self, engine: &NativeEngine) -> [Input; 4] {
        let mut input = [Input::default(); 4];
        if engine.screen().screen != Screen::Stage {
            return input;
        }
        let Some(step) = self.route.get(self.visit) else {
            return input;
        };
        if step.id == node(0, 0) {
            if self.rescued {
                input[0].right = true;
            } else if self.stage_ticks == 0 {
                input[0].bubble = true;
            } else if self.stage_ticks >= 13 {
                let jump = (self.stage_ticks - 13) % 24;
                input[1].jump = jump == 0;
                input[1].jump_held = jump < 5;
            }
        } else if let Some(arena) = engine.encounter() {
            let exit = matches!(arena.phase(), ArenaPhase::Objective | ArenaPhase::Cleared);
            input[0].right = exit;
            input[0].spin = !exit && self.stage_ticks.is_multiple_of(7);
        } else if step.id.world < 6 && step.id.course == 1 {
            input[0].left = step.exit == Exit::Normal;
            input[0].right = step.exit == Exit::Secret;
        }
        input
    }

    pub(super) fn tick(
        &mut self,
        engine: &mut NativeEngine,
        inputs: &[Input],
    ) -> Result<EngineFrame, Box<dyn Error>> {
        if self.reload {
            let slot = engine.screen().save_slot;
            let players = engine.screen().player_count;
            let mut next = Self::load(&engine.save_bytes(), slot, players, &self.route)?;
            next.continue_run_after_reload(engine);
            *engine = next;
            self.reload = false;
            self.reloads += 1;
        }
        let before = engine.screen().screen;
        let Some(step) = self.route.get(self.visit).copied() else {
            let command = match before {
                Screen::CourseClear => Some(Command::Menu(MenuAction::Confirm)),
                Screen::WorldMap if !self.credits_seen => Some(Command::Menu(MenuAction::Credits)),
                _ => None,
            };
            let frame = engine.tick(command, &[])?;
            self.credits_seen |= frame.screen == Screen::Credits;
            return Ok(frame);
        };
        let confirm = Some(Command::Menu(MenuAction::Confirm));
        let command = match before {
            Screen::Title
            | Screen::SaveSelect
            | Screen::PlayerCount
            | Screen::ModeSelect
            | Screen::CourseClear => confirm,
            Screen::WorldMap => {
                if engine.selected_course() == Some(step.id) {
                    confirm
                } else {
                    Some(Command::SelectCourse(step.id))
                }
            }
            Screen::GameOver => return Err("full suite reached Game Over".into()),
            _ => None,
        };
        let start = engine.session().tick_count();
        let frame = engine.tick(command, inputs)?;
        self.gameplay_ticks += engine.session().tick_count().wrapping_sub(start);
        if before == Screen::Stage {
            self.stage_ticks += 1;
        }
        if step.id == node(0, 0) && frame.screen == Screen::Stage {
            let party = engine
                .session()
                .multiplayer
                .as_ref()
                .ok_or("full suite lost its party")?;
            let bubbled = party.players[0].bubble;
            self.rescued |= self.saw_bubble && !bubbled && party.players[0].alive;
            self.saw_bubble |= bubbled;
            self.spatial |= frame.cues.iter().any(|(_, cue)| *cue == AudioCue::Jump)
                && frame.pcm.iter().any(|sample| sample[0] != sample[1]);
            if !self.rescued && self.stage_ticks > 60 {
                return Err("full suite bubble rescue did not complete".into());
            }
        }
        if step.exit == Exit::Gift && before == Screen::WorldMap && frame.committed_save.is_some() {
            self.gift_claimed =
                engine.session().save_slot().stock[StockItem::Propeller.index()] == 1;
            self.visit += 1;
        }
        if step.exit == Exit::Cannon && before == Screen::WorldMap && frame.committed_save.is_some()
        {
            if engine.selected_course() != Some(node(step.id.world + 2, 0)) {
                return Err("full suite cannon landed on the wrong course".into());
            }
            self.visit += 1;
            self.cannons += 1;
        }
        if frame.screen == Screen::CourseClear && before != Screen::CourseClear {
            if frame.committed_save.is_none() {
                return Err("full suite clear did not commit save bytes".into());
            }
            let slot = engine.session().save_slot();
            let expected = if step.exit == Exit::Secret {
                CourseFlags::SECRET_EXIT
            } else {
                CourseFlags::NORMAL_EXIT
            };
            if slot.courses[usize::from(step.id.world)][usize::from(step.id.course)].0 & expected
                == 0
            {
                return Err("full suite course used the wrong exit".into());
            }
            self.worlds |= 1 << step.id.world;
            self.secrets += usize::from(step.exit == Exit::Secret);
            self.ambushes += usize::from(step.id.world < 8 && step.id.course == 9);
            self.boss_cleared |= step.id == node(7, 7)
                && engine
                    .encounter()
                    .is_some_and(|arena| arena.phase() == ArenaPhase::Cleared);
            self.visit += 1;
            self.cleared += 1;
            if self.visit == self.route.len() {
                self.closing_save = frame.committed_save.clone();
            }
            self.stage_ticks = 0;
            self.reload = step.id == node(3, 7);
        }
        Ok(frame)
    }

    pub(super) fn finish(&self, engine: &NativeEngine) -> Result<String, Box<dyn Error>> {
        let star_road = engine.session().star_road_mask();
        let rank = engine.session().completion_rank().unwrap_or(0);
        if self.visit != self.route.len() {
            return Err(format!(
                "full suite tick budget exhausted at route step {}/{}",
                self.visit,
                self.route.len()
            )
            .into());
        }
        let slot = usize::from(engine.screen().save_slot);
        let other_slots_empty = (0..3).filter(|&i| i != slot).all(|i| {
            engine
                .session()
                .save_profile(i)
                .is_some_and(|(profile, _)| profile.is_empty())
        });
        if self.worlds != 0x1ff
            || self.secrets != 6
            || self.cannons != 6
            || self.ambushes != 8
            || !self.rescued
            || !self.spatial
            || !self.boss_cleared
            || !self.gift_claimed
            || !self.credits_seen
            || self.closing_save.as_deref() != Some(engine.save_bytes().as_slice())
            || engine.session().save_slot().stock[StockItem::Propeller.index()] != 1
            || self.reloads != 1
            || star_road != 0xff
            || rank != 5
            || !other_slots_empty
        {
            return Err(
                "full suite did not verify every campaign, rescue, audio, and save milestone"
                    .into(),
            );
        }
        Ok(format!(
            ",\"smoke\":{{\"world_mask\":{},\"secret_exits\":{},\"cannon_warps\":{},\"ambushes\":{},\"star_road_mask\":{star_road},\"profile_rank\":{rank},\"boss_cleared\":true,\"bubble_rescued\":true,\"spatial_audio\":true,\"other_slots_empty\":true,\"gift_claimed\":true,\"credits_seen\":true,\"closing_save_preserved\":true}}",
            self.worlds, self.secrets, self.cannons, self.ambushes
        ))
    }
}
