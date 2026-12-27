//! Tick-only split timing for authored courses and campaign worlds.
use crate::CourseId;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Split {
    pub course: CourseId,
    pub course_ticks: u64,
    pub world_ticks: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RaceClock {
    course: Option<CourseId>,
    attempt_ticks: u64,
    worlds: [u64; 10],
    last_split: Option<Split>,
    completed: BTreeMap<CourseId, Split>,
}

impl RaceClock {
    pub fn start(&mut self, course: CourseId) {
        self.course = CourseId::new(course.world, course.course);
        self.attempt_ticks = 0;
    }
    pub fn leave(&mut self) {
        self.course = None;
        self.attempt_ticks = 0;
    }
    pub fn advance(&mut self) {
        if let Some(course) = self.course {
            self.attempt_ticks = self.attempt_ticks.saturating_add(1);
            let world = &mut self.worlds[usize::from(course.world)];
            *world = world.saturating_add(1);
        }
    }
    pub fn current(&self) -> Option<Split> {
        let course = self.course?;
        Some(Split {
            course,
            course_ticks: self.attempt_ticks,
            world_ticks: self.worlds[usize::from(course.world)],
        })
    }
    pub fn last_split(&self) -> Option<Split> {
        self.last_split
    }
    pub fn split_for(&self, course: CourseId) -> Option<Split> {
        self.completed.get(&course).copied()
    }
    pub fn world_ticks(&self, world: u8) -> Option<u64> {
        self.worlds.get(usize::from(world)).copied()
    }
    pub fn clear(&mut self) {
        if let Some(split) = self.current() {
            self.completed.insert(split.course, split);
            self.last_split = Some(split);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retry_resets_attempt_but_keeps_world_time() {
        let course = CourseId::new(1, 2).unwrap();
        let mut clock = RaceClock::default();
        clock.start(course);
        clock.advance();
        clock.leave();
        clock.start(course);
        clock.advance();
        assert_eq!(
            clock.current(),
            Some(Split {
                course,
                course_ticks: 1,
                world_ticks: 2
            })
        );
    }

    #[test]
    fn split_is_retained_when_moving_to_a_new_world() {
        let one = CourseId::new(0, 1).unwrap();
        let two = CourseId::new(1, 1).unwrap();
        let mut clock = RaceClock::default();
        clock.start(one);
        clock.advance();
        clock.clear();
        clock.start(two);
        clock.advance();
        assert_eq!(clock.last_split().unwrap().course, one);
        assert_eq!(clock.split_for(one).unwrap().course_ticks, 1);
        assert_eq!(clock.world_ticks(0), Some(1));
        assert_eq!(clock.current().unwrap().world_ticks, 1);
    }

    #[test]
    fn invalid_course_never_advances_or_indexes_world_time() {
        let mut clock = RaceClock::default();
        clock.start(CourseId {
            world: 255,
            course: 0,
        });
        clock.advance();
        clock.clear();
        assert_eq!(clock.last_split(), None);
    }
}
