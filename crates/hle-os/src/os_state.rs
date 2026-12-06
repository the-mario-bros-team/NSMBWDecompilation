//! Standalone snapshots of host OS primitives.

use crate::{alarms::AlarmQueue, heap::HeapArena, ready_queue::ReadyQueue};
use guest_mem::snap::{Snap, Snapshot};
use std::hash::Hash;

const STATE_TAG: &[u8; 4] = b"HOS1";

/// The alarm queue, runnable IDs, and heap metadata needed to resume OS work.
pub struct OsState<A, Id> {
    pub alarms: AlarmQueue<A>,
    pub ready: ReadyQueue<Id>,
    pub heap: HeapArena,
}

impl<A, Id> OsState<A, Id> {
    /// Starts with empty queues and the supplied heap arena.
    pub fn new(heap: HeapArena) -> Self {
        Self {
            alarms: AlarmQueue::default(),
            ready: ReadyQueue::default(),
            heap,
        }
    }
}

impl<A: Clone + Snapshot, Id: Clone + Snapshot> OsState<A, Id> {
    /// Saves the OS state with the caller's payload and ID encodings.
    /// Restored state equals the original when those encodings are lossless.
    pub fn save(&self) -> Vec<u8> {
        let mut data = Snap::saver();
        data.tag(STATE_TAG);
        self.alarms.save(&mut data);
        self.ready.save(&mut data);
        self.heap.save(&mut data);
        data.into_bytes()
    }
}

impl<A: Snapshot + Default, Id: Snapshot + Default + Eq + Hash> OsState<A, Id> {
    /// Restores a snapshot written with the same payload and ID encodings.
    pub fn restore(bytes: Vec<u8>) -> Result<Self, String> {
        let byte_len = bytes.len();
        let mut data = Snap::loader(bytes);
        let mut tag = [0; 4];
        data.bytes(&mut tag);
        if &tag != STATE_TAG {
            return Err("unsupported OS snapshot".into());
        }
        let alarms = AlarmQueue::restore(&mut data, byte_len)?;
        let ready = ReadyQueue::restore(&mut data, byte_len)?;
        let heap = HeapArena::restore(&mut data, byte_len)?;
        data.finish()?;
        Ok(Self {
            alarms,
            ready,
            heap,
        })
    }
}

// Each caller derives an upper bound from the minimum size of its records.
pub(super) fn read_count(data: &mut Snap, max: usize) -> Result<usize, String> {
    let mut count = 0u64;
    count.snap(data);
    match usize::try_from(count) {
        Ok(count) if count <= max => Ok(count),
        _ => Err("invalid record count in OS snapshot".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestState = OsState<u32, u32>;

    #[test]
    fn resumes_pending_alarms_threads_and_heap_allocations() {
        let mut state = TestState::new(HeapArena::new(3, 45).unwrap());
        state.alarms.schedule_after(10, 2, 11).unwrap();
        let cancelled_after_restore = state.alarms.schedule_after(10, 2, 22).unwrap();
        state.alarms.schedule_after(10, 2, 33).unwrap();
        let cancelled_before_save = state.alarms.schedule_after(10, 2, 44).unwrap();
        assert_eq!(state.alarms.cancel(cancelled_before_save), Some(44));
        assert!(state.ready.enqueue(1, 3));
        assert!(state.ready.enqueue(2, 1));
        assert!(state.ready.enqueue(3, 3));
        assert_eq!(state.heap.allocate(4, 8), Some(8..12));
        assert_eq!(state.heap.allocate(4, 8), Some(16..20));

        let bytes = state.save();
        let mut restored = TestState::restore(bytes.clone()).unwrap();
        assert_eq!(restored.save(), bytes);

        assert_eq!(restored.alarms.cancel(cancelled_after_restore), Some(22));
        restored.alarms.schedule_after(11, 1, 55).unwrap();
        assert_eq!(restored.alarms.cancel(cancelled_before_save), None);
        assert_eq!(restored.alarms.pop_due(11), None);
        assert_eq!(restored.alarms.pop_due(12), Some(11));
        assert_eq!(restored.alarms.pop_due(12), Some(33));
        assert_eq!(restored.alarms.pop_due(12), Some(55));
        assert_eq!(restored.alarms.pop_due(12), None);

        assert!(!restored.ready.enqueue(1, 0));
        assert_eq!(restored.ready.pick(), Some(2));
        assert_eq!(restored.ready.pick(), Some(1));
        assert_eq!(restored.ready.pick(), Some(3));
        assert_eq!(restored.ready.pick(), None);

        assert_eq!(restored.heap.allocate(5, 1), Some(3..8));
        assert!(restored.heap.release(8));
        assert_eq!(restored.heap.allocate(8, 8), Some(8..16));
        assert!(restored.heap.release(3));
        assert!(restored.heap.release(8));
        assert!(restored.heap.release(16));
        assert_eq!(restored.heap.allocate(45, 1), Some(3..48));
    }

    #[test]
    fn rejects_unknown_version_truncation_trailing_bytes_and_oversized_count() {
        let state = TestState::new(HeapArena::new(16, 32).unwrap());
        let bytes = state.save();
        assert!(TestState::restore(bytes.clone()).is_ok());

        let mut wrong_version = bytes.clone();
        wrong_version[3] ^= 1;
        assert!(TestState::restore(wrong_version).is_err());
        assert!(TestState::restore(bytes[..bytes.len() - 1].to_vec()).is_err());
        let mut trailing_bytes = bytes.clone();
        trailing_bytes.push(0);
        assert!(TestState::restore(trailing_bytes).is_err());
        let mut bad_count = bytes;
        bad_count[12..20].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(TestState::restore(bad_count).is_err());
    }

    fn encode_records(
        next_sequence: u64,
        alarms: &[(u64, u64, u32)],
        ready: &[(u32, u32)],
        used: &[(u64, u64)],
    ) -> Vec<u8> {
        let mut data = Snap::saver();
        data.tag(STATE_TAG);
        (next_sequence, alarms.len() as u64).snap(&mut data);
        for mut alarm in alarms.iter().copied() {
            alarm.snap(&mut data);
        }
        (ready.len() as u64).snap(&mut data);
        for mut thread in ready.iter().copied() {
            thread.snap(&mut data);
        }
        (16u64, 48u64, used.len() as u64).snap(&mut data);
        for mut span in used.iter().copied() {
            span.snap(&mut data);
        }
        data.into_bytes()
    }

    #[test]
    fn rejects_inconsistent_alarm_queue_and_heap_records() {
        assert!(
            TestState::restore(encode_records(1, &[(4, 0, 1)], &[(1, 2)], &[(20, 24)])).is_ok()
        );
        for bad_state in [
            encode_records(1, &[(4, 1, 1)], &[], &[]),
            encode_records(2, &[(4, 0, 1), (5, 0, 2)], &[], &[]),
            encode_records(0, &[], &[(1, 2), (2, 2)], &[]),
            encode_records(0, &[], &[(2, 1), (1, 2)], &[]),
            encode_records(0, &[], &[], &[(20, 28), (24, 32)]),
            encode_records(0, &[], &[], &[(16, 49)]),
            encode_records(0, &[], &[], &[(15, 16)]),
            encode_records(0, &[], &[], &[(20, 20)]),
        ] {
            assert!(TestState::restore(bad_state).is_err());
        }
    }
}
