//! Nine original arenas using the regular stage, encounter and save paths.
use super::demo;
use native_audio::PcmVoice;
use native_engine::{ArenaSpec, BridgeSpan, Command, EngineFrame, NativeEngine};
use native_runtime::{encounter::ArenaKind, AudioCue, CourseId, CourseUnlockGraph, Input};
use native_ui::screens::{MenuAction, Screen};
use std::error::Error;

pub(super) const TICKS: usize = 3600;
const ROUNDS: u8 = 9;

#[derive(Default)]
pub(super) struct Rush {
    pub cleared: u8,
    pub gameplay_ticks: u64,
}

impl Rush {
    pub(super) fn boot(slot: Option<u8>, players: u8) -> Result<NativeEngine, Box<dyn Error>> {
        let mut save = game_files::save::Save::parse(&demo::blank_save())?;
        for profile in &mut save.regular {
            profile
                .player_modes
                .fill(game_files::save::Powerup::Fire as u8);
            for world in &mut profile.worlds[..usize::from(ROUNDS)] {
                world.set_unlocked(true);
            }
        }
        let mut engine = NativeEngine::boot(&save.to_bytes(), CourseUnlockGraph::default(), None)?;
        engine.configure_start(slot, players)?;
        demo::add_effects(&mut engine);
        for (cue, volume, duration) in [
            (AudioCue::ArenaOpen, 3900, 3600),
            (AudioCue::ArenaPhase, 3400, 1200),
            (AudioCue::RushClear, 5100, 7200),
        ] {
            engine.set_sound(
                cue,
                PcmVoice::new(demo::pulse(volume, duration), 48_000, false, 10, 64),
            );
        }

        for world in 0..ROUNDS {
            let mut spec = demo::training_course();
            let kind = match world {
                8 => ArenaKind::BridgeKeeper,
                w if w % 3 == 1 => ArenaKind::Duelist,
                w if w % 3 == 2 => ArenaKind::BridgeKeeper,
                _ => ArenaKind::Sentinel,
            };
            let bridge = (kind == ArenaKind::BridgeKeeper).then_some(BridgeSpan {
                row: 0,
                first: 6,
                last: 7,
            });
            spec.normal_goal = demo::zone(186.0, 0.0, 25.0, 100.0);
            let id = CourseId { world, course: 0 };
            engine.register_course(id, spec)?;
            let x = 94.0 + f32::from(world % 3) * 4.0;
            engine.register_arena(
                id,
                ArenaSpec {
                    kind,
                    body: demo::zone(x, 10.0, 22.0, 40.0),
                    objective: demo::zone(143.0, 0.0, 18.0, 80.0),
                    bridge,
                },
            )?;
        }
        Ok(engine)
    }

    pub(super) fn tick(
        &mut self,
        engine: &mut NativeEngine,
        inputs: &[Input],
    ) -> Result<EngineFrame, Box<dyn Error>> {
        let before = engine.screen().screen;
        let id = CourseId {
            world: self.cleared,
            course: 0,
        };
        let command = match before {
            Screen::Title | Screen::SaveSelect | Screen::PlayerCount | Screen::ModeSelect => {
                Some(Command::Menu(MenuAction::Confirm))
            }
            Screen::WorldMap if self.cleared < ROUNDS => {
                engine.set_boss_rush_round(self.cleared + 1)?;
                Some(if engine.selected_course() == Some(id) {
                    Command::Menu(MenuAction::Confirm)
                } else {
                    Command::SelectCourse(id)
                })
            }
            Screen::CourseClear if self.cleared < ROUNDS => {
                Some(Command::Menu(MenuAction::Confirm))
            }
            _ => None,
        };
        let tick = engine.session().tick_count();
        let output = engine.tick(command, inputs)?;
        self.gameplay_ticks += engine.session().tick_count().wrapping_sub(tick);
        if before == Screen::Stage && output.screen == Screen::CourseClear {
            self.cleared += 1;
        }
        Ok(output)
    }
}
