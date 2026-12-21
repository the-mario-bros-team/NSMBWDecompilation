//! Cooperative task readiness driven by a caller-supplied wrapping clock.

use crate::{
    alarms::{AlarmId, AlarmQueue},
    ready_queue::ReadyQueue,
};
use guest_mem::snap::{Snap, Snapshot};
use std::collections::HashMap;
use std::hash::Hash;

const SCHEDULER_TAG: &[u8; 4] = b"SLP1";

/// Converts a wrapping `u64` counter into elapsed ticks from an initial sample.
#[derive(Clone, Copy)]
pub struct WrappingTicks {
    raw: u64,
    elapsed: u64,
}

impl WrappingTicks {
    /// Starts an elapsed timeline at zero using `raw` as its first sample.
    pub fn new(raw: u64) -> Self {
        Self { raw, elapsed: 0 }
    }

    /// Elapsed ticks since the initial sample.
    pub fn elapsed(&self) -> u64 {
        self.elapsed
    }

    /// Advances to a sample fewer than `2^63` ticks after the previous one.
    /// Returns `None` for a stale or ambiguous sample, or elapsed overflow.
    pub fn advance_to(&mut self, raw: u64) -> Option<u64> {
        let delta = raw.wrapping_sub(self.raw);
        if delta >= 1 << 63 {
            return None;
        }
        let elapsed = self.elapsed.checked_add(delta)?;
        self.raw = raw;
        self.elapsed = elapsed;
        Some(elapsed)
    }
}

/// Advances sleeping tasks into a priority-ordered cooperative ready queue.
pub struct SleepScheduler<Id> {
    clock: WrappingTicks,
    alarms: AlarmQueue<(Id, u32)>,
    sleeping: HashMap<Id, AlarmId>,
    ready: ReadyQueue<Id>,
}

impl<Id> SleepScheduler<Id> {
    /// Creates an empty scheduler using `raw` as its initial clock sample.
    pub fn new(raw: u64) -> Self {
        Self {
            clock: WrappingTicks::new(raw),
            alarms: AlarmQueue::default(),
            sleeping: HashMap::new(),
            ready: ReadyQueue::default(),
        }
    }

    pub(super) fn accepts_clock(&self, raw: u64) -> bool {
        let mut clock = self.clock;
        clock.advance_to(raw).is_some()
    }
}

impl<Id: Clone + Eq + Hash> SleepScheduler<Id> {
    /// Queues a task that is neither ready nor sleeping.
    pub fn enqueue_ready(&mut self, id: Id, priority: u32) -> bool {
        !self.sleeping.contains_key(&id) && self.ready.enqueue(id, priority)
    }

    /// Schedules a wake `delay` ticks after the last clock sample.
    /// Moves an existing ready entry to sleep only after scheduling succeeds.
    /// A zero delay is eligible on the next call to [`Self::advance_to`].
    pub fn sleep_after(&mut self, id: Id, delay: u64, priority: u32) -> bool {
        self.schedule_sleep(id, self.clock.elapsed(), delay, priority)
    }

    // Sample the clock and schedule as one operation, then promote due tasks.
    pub(super) fn sleep_at(&mut self, raw: u64, id: Id, delay: u64, priority: u32) -> bool {
        let mut clock = self.clock;
        let Some(now) = clock.advance_to(raw) else {
            return false;
        };
        if !self.schedule_sleep(id, now, delay, priority) {
            return false;
        }
        self.clock = clock;
        self.wake_due(now);
        true
    }

    fn schedule_sleep(&mut self, id: Id, now: u64, delay: u64, priority: u32) -> bool {
        if self.sleeping.contains_key(&id) {
            return false;
        }
        let Ok(alarm) = self
            .alarms
            .schedule_after(now, delay, (id.clone(), priority))
        else {
            return false;
        };
        self.ready.remove(&id);
        self.sleeping.insert(id, alarm);
        true
    }

    /// Cancels the task's pending wake and removes its sleep entry.
    pub fn cancel_sleep(&mut self, id: &Id) -> bool {
        let Some(alarm) = self.sleeping.remove(id) else {
            return false;
        };
        self.alarms.cancel(alarm).is_some()
    }

    /// Queues due tasks in deadline order and returns the number woken.
    /// A sample rejected by [`WrappingTicks::advance_to`] leaves both queues intact.
    pub fn advance_to(&mut self, raw: u64) -> Option<usize> {
        let now = self.clock.advance_to(raw)?;
        Some(self.wake_due(now))
    }

    fn wake_due(&mut self, now: u64) -> usize {
        let mut woken = 0;
        while let Some((id, priority)) = self.alarms.pop_due(now) {
            self.sleeping.remove(&id);
            woken += usize::from(self.ready.enqueue(id, priority));
        }
        woken
    }

    /// Takes the next ready task. Lower priority numbers run first, with FIFO ties.
    pub fn pick_ready(&mut self) -> Option<Id> {
        self.ready.pick()
    }

    pub(super) fn next_ready_priority(&self) -> Option<u32> {
        self.ready.entries().next().map(|(_, priority)| priority)
    }

    pub(super) fn queued(&self) -> impl Iterator<Item = (&Id, u32)> {
        self.ready.entries().chain(
            self.alarms
                .entries()
                .map(|(_, (id, priority))| (id, *priority)),
        )
    }
}

impl<Id: Clone + Snapshot> SleepScheduler<Id> {
    /// Saves the last raw and elapsed clock samples, pending alarms and ready
    /// queue. The caller saves task context separately and supplies a lossless
    /// ID encoding to preserve task identity after restore.
    pub fn save(&self) -> Vec<u8> {
        let mut data = Snap::saver();
        data.tag(SCHEDULER_TAG);
        (self.clock.raw, self.clock.elapsed).snap(&mut data);
        self.alarms.save(&mut data);
        self.ready.save(&mut data);
        data.into_bytes()
    }
}

impl<Id: Clone + Default + Eq + Hash + Snapshot> SleepScheduler<Id> {
    /// Restores wake deadlines and ready order using the same ID encoding.
    pub fn restore(bytes: Vec<u8>) -> Result<Self, String> {
        let byte_len = bytes.len();
        let mut data = Snap::loader(bytes);
        let mut tag = [0; 4];
        data.bytes(&mut tag);
        if &tag != SCHEDULER_TAG {
            return Err("unsupported sleep scheduler snapshot".into());
        }
        let mut clock = WrappingTicks::new(0);
        clock.raw.snap(&mut data);
        clock.elapsed.snap(&mut data);
        let alarms = AlarmQueue::<(Id, u32)>::restore(&mut data, byte_len)?;
        let ready = ReadyQueue::<Id>::restore(&mut data, byte_len)?;
        data.finish()?;
        if alarms
            .next_deadline()
            .is_some_and(|deadline| deadline < clock.elapsed())
        {
            return Err("wake deadline precedes the scheduler clock".into());
        }

        let mut sleeping = HashMap::new();
        for (&alarm, (id, _)) in alarms.entries() {
            if sleeping.insert(id.clone(), alarm).is_some() {
                return Err("duplicate sleeping task in scheduler snapshot".into());
            }
        }
        if ready.ids().any(|id| sleeping.contains_key(id)) {
            return Err("task is both ready and sleeping in scheduler snapshot".into());
        }
        Ok(Self {
            clock,
            alarms,
            sleeping,
            ready,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{SleepScheduler, WrappingTicks};
    use guest_mem::snap::{Snap, Snapshot};

    #[test]
    fn normalizes_wrap_and_rejects_stale_or_ambiguous_samples() {
        let mut ticks = WrappingTicks::new(u64::MAX - 1);
        assert_eq!(ticks.elapsed(), 0);
        assert_eq!(ticks.advance_to(u64::MAX - 2), None);
        assert_eq!(ticks.advance_to((u64::MAX - 1).wrapping_add(1 << 63)), None);
        assert_eq!(ticks.advance_to(0), Some(2));
        assert_eq!(ticks.advance_to(0), Some(2));
        assert_eq!(ticks.advance_to(1), Some(3));
    }

    #[test]
    fn rejects_elapsed_overflow_without_moving_the_clock() {
        let mut ticks = WrappingTicks {
            raw: 5,
            elapsed: u64::MAX - 1,
        };
        assert_eq!(ticks.advance_to(7), None);
        assert_eq!(ticks.elapsed(), u64::MAX - 1);
        assert_eq!(ticks.advance_to(6), Some(u64::MAX));
    }

    #[test]
    fn wakes_at_deadlines_across_wrap_and_picks_priority_then_fifo() {
        let mut scheduler = SleepScheduler::new(u64::MAX - 2);
        assert!(scheduler.enqueue_ready("already ready", 5));
        assert!(scheduler.sleep_after("earlier", 1, 5));
        assert!(scheduler.sleep_after("first tie", 3, 5));
        assert!(scheduler.sleep_after("second tie", 3, 5));
        assert!(scheduler.sleep_after("higher priority", 3, 1));
        assert!(scheduler.sleep_after("later", 4, 5));

        assert_eq!(scheduler.advance_to(u64::MAX - 3), None);
        assert_eq!(scheduler.advance_to(u64::MAX - 2), Some(0));
        assert_eq!(scheduler.advance_to(u64::MAX - 1), Some(1));
        assert_eq!(scheduler.advance_to(u64::MAX), Some(0));
        assert_eq!(scheduler.advance_to(0), Some(3));
        assert_eq!(scheduler.advance_to(0), Some(0));

        assert_eq!(scheduler.pick_ready(), Some("higher priority"));
        assert_eq!(scheduler.pick_ready(), Some("already ready"));
        assert_eq!(scheduler.pick_ready(), Some("earlier"));
        assert_eq!(scheduler.pick_ready(), Some("first tie"));
        assert_eq!(scheduler.pick_ready(), Some("second tie"));
        assert_eq!(scheduler.pick_ready(), None);
        assert_eq!(scheduler.advance_to(1), Some(1));
        assert_eq!(scheduler.pick_ready(), Some("later"));
    }

    #[test]
    fn cancelled_sleeper_never_wakes_and_its_id_can_sleep_again() {
        let mut scheduler = SleepScheduler::new(20);
        assert!(scheduler.sleep_after(7, 2, 1));
        assert!(!scheduler.sleep_after(7, 0, 0));
        assert!(!scheduler.enqueue_ready(7, 0));
        assert!(scheduler.cancel_sleep(&7));
        assert!(!scheduler.cancel_sleep(&7));
        assert!(scheduler.sleep_after(7, 4, 1));

        assert_eq!(scheduler.advance_to(22), Some(0));
        assert_eq!(scheduler.pick_ready(), None);
        assert_eq!(scheduler.advance_to(24), Some(1));
        assert_eq!(scheduler.advance_to(24), Some(0));
        assert_eq!(scheduler.pick_ready(), Some(7));
        assert_eq!(scheduler.pick_ready(), None);
    }

    #[test]
    fn moving_ready_task_to_sleep_requires_a_valid_deadline() {
        let mut scheduler = SleepScheduler::new(20);
        assert_eq!(scheduler.advance_to(21), Some(0));
        assert!(scheduler.enqueue_ready(3, 1));
        assert!(!scheduler.sleep_after(3, u64::MAX, 1));
        assert_eq!(scheduler.pick_ready(), Some(3));

        assert!(scheduler.enqueue_ready(3, 1));
        assert!(scheduler.sleep_after(3, 0, 1));
        assert_eq!(scheduler.pick_ready(), None);
        assert_eq!(scheduler.advance_to(21), Some(1));
        assert_eq!(scheduler.pick_ready(), Some(3));
        assert_eq!(scheduler.pick_ready(), None);
    }

    #[test]
    fn checkpoint_keeps_pending_wakes_and_fifo_order_across_wrap() {
        let mut scheduler = SleepScheduler::new(u64::MAX - 2);
        assert!(scheduler.enqueue_ready(1u32, 4));
        assert!(scheduler.sleep_after(2, 3, 4));
        assert!(scheduler.sleep_after(3, 3, 4));
        assert!(scheduler.sleep_after(4, 3, 1));
        assert!(scheduler.sleep_after(5, 4, 2));
        assert_eq!(scheduler.advance_to(u64::MAX), Some(0));

        let checkpoint = scheduler.save();
        let mut resumed = SleepScheduler::<u32>::restore(checkpoint.clone()).unwrap();
        assert_eq!(resumed.save(), checkpoint);
        for branch in [&mut scheduler, &mut resumed] {
            assert_eq!(branch.advance_to(u64::MAX - 1), None);
            assert!(branch.cancel_sleep(&5));
            assert!(!branch.enqueue_ready(2, 0));
            assert_eq!(branch.advance_to(0), Some(3));
            assert_eq!(branch.advance_to(0), Some(0));
            assert_eq!(branch.pick_ready(), Some(4));
            assert_eq!(branch.pick_ready(), Some(1));
            assert_eq!(branch.pick_ready(), Some(2));
            assert_eq!(branch.pick_ready(), Some(3));
            assert_eq!(branch.pick_ready(), None);
            assert_eq!(branch.advance_to(1), Some(0));
        }
        assert_eq!(resumed.save(), scheduler.save());
    }

    #[test]
    fn checkpoint_does_not_change_live_ready_or_sleeping_ids() {
        #[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
        struct TaskId(u32);

        impl Snapshot for TaskId {
            fn snap(&mut self, data: &mut Snap) {
                self.0.snap(data);
                if !data.loading() {
                    self.0 = u32::MAX;
                }
            }
        }

        let mut scheduler = SleepScheduler::new(0);
        assert!(scheduler.enqueue_ready(TaskId(7), 2));
        assert!(scheduler.sleep_after(TaskId(11), 1, 3));
        let mut resumed = SleepScheduler::<TaskId>::restore(scheduler.save()).unwrap();

        for branch in [&mut scheduler, &mut resumed] {
            let ready = branch.pick_ready();
            let woke = branch.advance_to(1);
            let sleeper = branch.pick_ready();
            let can_enqueue_again = branch.enqueue_ready(TaskId(11), 0);
            assert_eq!(
                (ready, woke, sleeper, can_enqueue_again),
                (Some(TaskId(7)), Some(1), Some(TaskId(11)), true),
            );
        }
    }

    #[test]
    fn checkpoint_rejects_conflicting_task_states_and_truncation() {
        let mut scheduler = SleepScheduler::new(10);
        assert!(scheduler.sleep_after(7u32, 5, 1));
        let mut truncated = scheduler.save();
        truncated.pop();
        assert!(SleepScheduler::<u32>::restore(truncated).is_err());

        assert!(scheduler.ready.enqueue(7, 2));
        let error = SleepScheduler::<u32>::restore(scheduler.save())
            .err()
            .unwrap();
        assert!(error.contains("ready and sleeping"));
        assert!(scheduler.ready.remove(&7));

        scheduler.alarms.schedule_after(0, 3, (7, 9)).unwrap();
        let error = SleepScheduler::<u32>::restore(scheduler.save())
            .err()
            .unwrap();
        assert!(error.contains("duplicate sleeping task"));
    }
}
