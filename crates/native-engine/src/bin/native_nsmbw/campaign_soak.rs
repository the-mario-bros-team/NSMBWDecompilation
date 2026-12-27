use super::demo;
use native_engine::{
    replay::InputScript, retail_bridge::boot_from_save, Command, EngineFrame, NativeEngine,
};
use native_runtime::{CourseId, CourseUnlockGraph, Environment, Input, UnlockEdge, Wind};
use native_ui::screens::{MenuAction, Screen};
use std::error::Error;

// These are five original training courses. The first four lead to a
// checkpoint on disk format before the opening course of the next world.
const ROUTE: [CourseId; 5] = [
    CourseId {
        world: 0,
        course: 0,
    },
    CourseId {
        world: 0,
        course: 1,
    },
    CourseId {
        world: 0,
        course: 2,
    },
    CourseId {
        world: 0,
        course: 3,
    },
    CourseId {
        world: 1,
        course: 0,
    },
];
const RELOAD_AFTER: usize = 4;

#[derive(Default)]
pub(super) struct Soak {
    pub cleared: usize,
    pub reloads: u32,
    pub gameplay_ticks: u64,
    course_ticks: usize,
}

impl Soak {
    pub(super) fn boot(
        save: &[u8],
        slot: Option<u8>,
        players: u8,
    ) -> Result<NativeEngine, Box<dyn Error>> {
        let mut graph = CourseUnlockGraph::default();
        for pair in ROUTE.windows(2) {
            graph.add(UnlockEdge {
                from: pair[0],
                to: pair[1],
                requires_secret: false,
            });
        }
        let mut engine = boot_from_save(save, graph, None)?;
        engine.configure_start(slot, players)?;
        for (i, id) in ROUTE.into_iter().enumerate() {
            let mut spec = demo::training_course();
            let span = i as f32 * 32.0;
            spec.normal_goal = demo::zone(200.0 + span, 0.0, 20.0, 128.0);
            spec.star_coins = [
                Some(demo::zone(112.0 + span * 0.25, 0.0, 22.0, 160.0)),
                None,
                None,
            ];
            spec.stage.course.objects.rotate_left(i % 3);
            spec.environment = Environment {
                gravity_scale: [1.0, 0.8, 0.6, 1.0, 0.9][i],
                wind: (i == 3).then_some(Wind {
                    acceleration: -0.05,
                    period: 7,
                    active_ticks: 4,
                }),
                ..Environment::default()
            };
            engine.register_course(id, spec)?;
        }
        demo::add_effects(&mut engine);
        Ok(engine)
    }

    pub(super) fn tick(
        &mut self,
        engine: &mut NativeEngine,
        index: usize,
        script: Option<&InputScript>,
    ) -> Result<EngineFrame, Box<dyn Error>> {
        if self.cleared == RELOAD_AFTER && self.reloads == 0 {
            let bytes = engine.save_bytes();
            *engine = Self::boot(
                &bytes,
                Some(engine.screen().save_slot),
                engine.screen().player_count,
            )?;
            self.reloads = 1;
        }
        let before = engine.screen().screen;
        let menu = |action| Some(Command::Menu(action));
        let command = match before {
            Screen::Title | Screen::SaveSelect | Screen::PlayerCount | Screen::ModeSelect => {
                menu(MenuAction::Confirm)
            }
            Screen::CourseClear if self.cleared < ROUTE.len() => menu(MenuAction::Confirm),
            Screen::WorldMap => {
                let target = ROUTE[self.cleared];
                if engine.selected_course() == Some(target) {
                    menu(MenuAction::Confirm)
                } else {
                    Some(Command::SelectCourse(target))
                }
            }
            Screen::GameOver => return Err("campaign soak reached Game Over".into()),
            _ => None,
        };
        let input = if before == Screen::Stage {
            let action = script.map_or_else(
                || demo::default_input(self.course_ticks),
                |script| script.input_at(index),
            );
            self.course_ticks += 1;
            action
        } else {
            Input::default()
        };
        let start = engine.session().tick_count();
        let frame = engine.tick(command, &[input])?;
        self.gameplay_ticks += engine.session().tick_count().wrapping_sub(start);
        if frame.screen == Screen::CourseClear && before != Screen::CourseClear {
            if frame.committed_save.is_none() {
                return Err("clear did not commit save bytes".into());
            }
            self.cleared += 1;
            self.course_ticks = 0;
        }
        Ok(frame)
    }
}
