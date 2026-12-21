//! One-shot alarms ordered by caller-supplied guest ticks.

use crate::os_state::read_count;
use guest_cpu::{GuestCallResult, GuestRuntime};
use guest_mem::snap::{Snap, Snapshot};
use std::collections::{BTreeMap, BTreeSet};

/// Identifies one pending alarm within the queue that scheduled it.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AlarmId {
    deadline: u64,
    sequence: u64,
}

/// A queue driven by a single, non-wrapping tick timeline.
/// Alarms with the same deadline expire in scheduling order.
pub struct AlarmQueue<T> {
    pending: BTreeMap<AlarmId, T>,
    next_sequence: u64,
}

impl<T> Default for AlarmQueue<T> {
    fn default() -> Self {
        Self {
            pending: BTreeMap::new(),
            next_sequence: 0,
        }
    }
}

impl<T> AlarmQueue<T> {
    /// Schedules an alarm for `now + delay`. A zero delay is due immediately.
    /// Returns the payload on deadline overflow or ID exhaustion.
    pub fn schedule_after(&mut self, now: u64, delay: u64, value: T) -> Result<AlarmId, T> {
        let Some(deadline) = now.checked_add(delay) else {
            return Err(value);
        };
        self.enqueue_at(deadline, value)
    }

    /// Queues one firing of a caller-owned periodic alarm on this timeline.
    /// The deadline is `start` when it is at or after `now`; otherwise it is
    /// the first phase strictly after `now` in `start + n * period`.
    ///
    /// After delivery, the caller chooses whether and when to rearm using the
    /// same start and period. A zero period, overflow or ID exhaustion returns
    /// the payload and leaves the queue intact.
    pub fn schedule_phase(
        &mut self,
        now: u64,
        start: u64,
        period: u64,
        value: T,
    ) -> Result<AlarmId, T> {
        match periodic_deadline(now, start, period) {
            Some(deadline) => self.enqueue_at(deadline, value),
            None => Err(value),
        }
    }

    fn enqueue_at(&mut self, deadline: u64, value: T) -> Result<AlarmId, T> {
        let Some(next_sequence) = self.next_sequence.checked_add(1) else {
            return Err(value);
        };
        let alarm = AlarmId {
            deadline,
            sequence: self.next_sequence,
        };
        self.pending.insert(alarm, value);
        self.next_sequence = next_sequence;
        Ok(alarm)
    }

    /// Removes a pending alarm from this queue and returns its payload.
    pub fn cancel(&mut self, alarm: AlarmId) -> Option<T> {
        self.pending.remove(&alarm)
    }

    /// The earliest pending deadline, if any.
    pub fn next_deadline(&self) -> Option<u64> {
        self.pending
            .first_key_value()
            .map(|(alarm, _)| alarm.deadline)
    }

    /// Removes the first alarm whose deadline has arrived and returns its payload.
    pub fn pop_due(&mut self, now: u64) -> Option<T> {
        if self.next_deadline()? > now {
            return None;
        }
        self.pending.pop_first().map(|(_, value)| value)
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = (&AlarmId, &T)> {
        self.pending.iter()
    }
}

pub(super) fn periodic_deadline(now: u64, start: u64, period: u64) -> Option<u64> {
    if period == 0 {
        return None;
    }
    if now <= start {
        return Some(start);
    }
    let phase = ((now - start) / period).checked_add(1)?;
    start.checked_add(phase.checked_mul(period)?)
}

/// A returning guest callback with arguments laid out by the caller.
/// General-purpose words start at r3 and scalar floating-point values at f1,
/// within the eight argument registers of each kind.
#[derive(Clone, Debug)]
pub struct GuestAlarm<const G: usize, const F: usize = 0> {
    pub entry: u32,
    pub gprs: [u32; G],
    pub fprs: [f64; F],
}

impl<const G: usize, const F: usize> Default for GuestAlarm<G, F> {
    fn default() -> Self {
        Self {
            entry: 0,
            gprs: [0; G],
            fprs: [0.0; F],
        }
    }
}

impl<const G: usize, const F: usize> Snapshot for GuestAlarm<G, F> {
    fn snap(&mut self, data: &mut Snap) {
        guest_mem::snap!(data; self.entry, self.gprs, self.fprs);
    }
}

impl<const G: usize, const F: usize> AlarmQueue<GuestAlarm<G, F>> {
    /// Attempts the first callback due at the caller's normalized tick sample.
    /// The caller chooses a safe instruction boundary and a callback that can
    /// return synchronously without waiting or switching guest threads. On
    /// `System`, the register call runs with interrupts initially masked and
    /// restores the active CPU state apart from elapsed cycles.
    ///
    /// An absent or future callback returns `None`. An unsupported register
    /// layout returns an error and leaves the callback queued. Once attempted,
    /// the callback is consumed even on error, as it may have written guest RAM.
    /// Each poll handles at most one callback in deadline and FIFO order.
    pub fn deliver_due(
        &mut self,
        now: u64,
        runtime: &mut (impl GuestRuntime + ?Sized),
    ) -> Option<Result<GuestCallResult, String>> {
        if G > 8 || F > 8 {
            return self
                .next_deadline()
                .filter(|&deadline| deadline <= now)
                .map(|_| Err("guest alarm exceeds the argument registers".into()));
        }
        let call = self.pop_due(now)?;
        Some(runtime.call_registers(call.entry, &call.gprs, &call.fprs))
    }
}

impl<T: Clone + Snapshot> AlarmQueue<T> {
    pub(super) fn save(&self, data: &mut Snap) {
        (self.next_sequence, self.pending.len() as u64).snap(data);
        for (&alarm, value) in &self.pending {
            (alarm.deadline, alarm.sequence).snap(data);
            value.clone().snap(data);
        }
    }
}

impl<T: Snapshot + Default> AlarmQueue<T> {
    pub(super) fn restore(data: &mut Snap, byte_len: usize) -> Result<Self, String> {
        let mut queue = Self::default();
        queue.next_sequence.snap(data);
        let count = read_count(data, byte_len / 16)?;
        let mut sequences = BTreeSet::new();
        for _ in 0..count {
            let (mut deadline, mut sequence) = (0, 0);
            guest_mem::snap!(data; deadline, sequence);
            if sequence >= queue.next_sequence || !sequences.insert(sequence) {
                return Err("invalid alarm sequence in OS snapshot".into());
            }
            let mut value = T::default();
            value.snap(data);
            queue.pending.insert(AlarmId { deadline, sequence }, value);
        }
        Ok(queue)
    }
}

#[cfg(test)]
mod tests {
    use super::AlarmQueue;

    #[test]
    fn periodic_phase_insertion_uses_nominal_start_then_skips_missed_phases() {
        let mut alarms = AlarmQueue::default();
        alarms.schedule_phase(5, 6, 3, "before start").unwrap();
        alarms.schedule_phase(6, 6, 3, "at start").unwrap();
        alarms.schedule_phase(7, 6, 3, "late insertion").unwrap();
        alarms.schedule_after(8, 1, "one-shot tie").unwrap();
        alarms.schedule_phase(9, 6, 3, "delayed at phase").unwrap();
        alarms
            .schedule_phase(16, 6, 3, "delayed past phases")
            .unwrap();
        assert_eq!(alarms.pop_due(5), None);
        assert_eq!(alarms.pop_due(6), Some("before start"));
        assert_eq!(alarms.pop_due(6), Some("at start"));
        assert_eq!(alarms.pop_due(6), None);
        assert_eq!(alarms.pop_due(9), Some("late insertion"));
        assert_eq!(alarms.pop_due(9), Some("one-shot tie"));
        assert_eq!(alarms.pop_due(9), None);
        assert_eq!(alarms.pop_due(12), Some("delayed at phase"));
        assert_eq!(alarms.pop_due(17), None);
        assert_eq!(alarms.pop_due(18), Some("delayed past phases"));
        assert_eq!(alarms.next_deadline(), None);
    }

    #[test]
    fn invalid_periodic_phase_preserves_existing_entries_and_alarm_ids() {
        let mut alarms = AlarmQueue::default();
        let pending = alarms.schedule_after(2, 3, "one-shot").unwrap();
        for (now, start, period) in [
            (0, 5, 0),                       // zero period, even before start
            (u64::MAX, 0, 1),                // phase index plus one overflows
            (u64::MAX, 0, 2),                // phase offset overflows
            (u64::MAX - 1, u64::MAX - 2, 3), // absolute deadline overflows
        ] {
            assert_eq!(
                alarms.schedule_phase(now, start, period, "invalid"),
                Err("invalid")
            );
            assert_eq!(alarms.next_deadline(), Some(5));
            assert_eq!(alarms.pending.len(), 1);
            assert_eq!(alarms.next_sequence, 1);
        }
        let last = alarms
            .schedule_phase(u64::MAX - 1, 0, 1, "last tick")
            .unwrap();
        assert_eq!(last.sequence, 1);
        assert_eq!(alarms.cancel(pending), Some("one-shot"));
        assert_eq!(alarms.next_deadline(), Some(u64::MAX));
        assert_eq!(alarms.pop_due(u64::MAX), Some("last tick"));
    }

    #[test]
    fn expires_by_deadline_then_in_scheduling_order() {
        let mut alarms = AlarmQueue::default();
        alarms.schedule_after(4, 5, "later").unwrap();
        alarms.schedule_after(4, 2, "first tie").unwrap();
        alarms.schedule_after(5, 0, "earliest").unwrap();
        alarms.schedule_after(5, 1, "second tie").unwrap();

        assert_eq!(alarms.next_deadline(), Some(5));
        assert_eq!(alarms.pop_due(4), None);
        assert_eq!(alarms.pop_due(5), Some("earliest"));
        assert_eq!(alarms.next_deadline(), Some(6));
        assert_eq!(alarms.pop_due(8), Some("first tie"));
        assert_eq!(alarms.pop_due(8), Some("second tie"));
        assert_eq!(alarms.pop_due(8), None);
        assert_eq!(alarms.pop_due(9), Some("later"));
        assert_eq!(alarms.pop_due(10), None);
        assert_eq!(alarms.next_deadline(), None);
    }

    #[test]
    fn cancelling_an_alarm_does_not_cancel_its_replacement() {
        let mut alarms = AlarmQueue::default();
        let alarm = alarms.schedule_after(3, 2, "cancelled").unwrap();
        alarms.schedule_after(4, 1, "same deadline").unwrap();
        assert_eq!(alarms.cancel(alarm), Some("cancelled"));
        assert_eq!(alarms.next_deadline(), Some(5));

        let replacement = alarms.schedule_after(4, 1, "replacement").unwrap();
        assert_eq!(alarms.cancel(alarm), None);
        assert_eq!(alarms.pop_due(5), Some("same deadline"));
        assert_eq!(alarms.pop_due(5), Some("replacement"));
        assert_eq!(alarms.cancel(replacement), None);
    }

    #[test]
    fn rejects_deadline_overflow_without_queuing_an_alarm() {
        let mut alarms = AlarmQueue::default();
        alarms.schedule_after(u64::MAX - 1, 1, 42).unwrap();

        assert!(matches!(alarms.schedule_after(u64::MAX, 1, 7), Err(7)));
        assert_eq!(alarms.next_deadline(), Some(u64::MAX));
        assert_eq!(alarms.pop_due(u64::MAX - 1), None);
        assert_eq!(alarms.pop_due(u64::MAX), Some(42));
        assert_eq!(alarms.next_deadline(), None);
    }

    #[test]
    fn rejects_id_exhaustion_without_overwriting_pending_alarms() {
        let mut alarms = AlarmQueue {
            next_sequence: u64::MAX - 1,
            ..AlarmQueue::default()
        };
        alarms.schedule_after(3, 1, 42).unwrap();

        assert!(matches!(alarms.schedule_after(3, 1, 7), Err(7)));
        assert_eq!(alarms.schedule_phase(3, 4, 1, 9), Err(9));
        assert_eq!(alarms.pop_due(4), Some(42));
        assert_eq!(alarms.pop_due(4), None);
    }
}
