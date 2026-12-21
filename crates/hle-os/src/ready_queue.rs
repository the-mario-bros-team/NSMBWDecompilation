//! Runnable IDs for a cooperative dispatcher.

use crate::os_state::read_count;
use guest_mem::snap::{Snap, Snapshot};
use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

/// A ready queue in which lower priority numbers run first.
/// Entries with the same priority run in enqueue order.
pub struct ReadyQueue<Id> {
    entries: VecDeque<(u32, Id)>,
}

impl<Id> Default for ReadyQueue<Id> {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
        }
    }
}

impl<Id: Eq> ReadyQueue<Id> {
    /// Adds an ID unless it is already runnable. Returns whether it was added.
    pub fn enqueue(&mut self, id: Id, priority: u32) -> bool {
        if self.entries.iter().any(|(_, queued)| queued == &id) {
            return false;
        }
        let index = self
            .entries
            .partition_point(|(queued_priority, _)| *queued_priority <= priority);
        self.entries.insert(index, (priority, id));
        true
    }

    /// Removes and returns the next runnable ID.
    pub fn pick(&mut self) -> Option<Id> {
        self.entries.pop_front().map(|(_, id)| id)
    }

    /// Removes an ID from the queue. Returns whether it was runnable.
    pub fn remove(&mut self, id: &Id) -> bool {
        let Some(index) = self.entries.iter().position(|(_, queued)| queued == id) else {
            return false;
        };
        self.entries.remove(index);
        true
    }

    pub(super) fn ids(&self) -> impl Iterator<Item = &Id> {
        self.entries().map(|(id, _)| id)
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = (&Id, u32)> {
        self.entries.iter().map(|(priority, id)| (id, *priority))
    }
}

impl<Id: Clone + Snapshot> ReadyQueue<Id> {
    pub(super) fn save(&self, data: &mut Snap) {
        (self.entries.len() as u64).snap(data);
        for entry in &self.entries {
            entry.clone().snap(data);
        }
    }
}

impl<Id: Snapshot + Default + Eq + Hash> ReadyQueue<Id> {
    pub(super) fn restore(data: &mut Snap, byte_len: usize) -> Result<Self, String> {
        let count = read_count(data, byte_len / 4)?;
        let mut queue = Self::default();
        for _ in 0..count {
            let mut entry = (0, Id::default());
            entry.snap(data);
            if queue
                .entries
                .back()
                .is_some_and(|(priority, _)| *priority > entry.0)
            {
                return Err("invalid ready queue order in OS snapshot".into());
            }
            queue.entries.push_back(entry);
        }
        let ids: HashSet<_> = queue.ids().collect();
        if ids.len() != count {
            return Err("duplicate ready queue ID in OS snapshot".into());
        }
        Ok(queue)
    }
}

#[cfg(test)]
mod tests {
    use super::ReadyQueue;

    #[test]
    fn picks_lower_priority_numbers_first_and_keeps_fifo_order_at_each_priority() {
        let mut ready = ReadyQueue::default();
        assert_eq!(ready.pick(), None);

        assert!(ready.enqueue("first middle", 3));
        assert!(ready.enqueue("last", u32::MAX));
        assert!(ready.enqueue("second middle", 3));
        assert!(ready.enqueue("first", 0));

        assert_eq!(ready.pick(), Some("first"));
        assert_eq!(ready.pick(), Some("first middle"));
        assert_eq!(ready.pick(), Some("second middle"));
        assert_eq!(ready.pick(), Some("last"));
        assert_eq!(ready.pick(), None);
    }

    #[test]
    fn duplicate_enqueue_preserves_priority_and_fifo_position() {
        let mut ready = ReadyQueue::default();
        assert!(ready.enqueue("yielding", 5));
        assert!(ready.enqueue("same priority", 5));
        assert!(ready.enqueue("higher priority", 1));
        assert!(!ready.enqueue("yielding", 0));
        assert!(!ready.enqueue("yielding", 5));

        assert_eq!(ready.pick(), Some("higher priority"));
        assert_eq!(ready.pick(), Some("yielding"));
        assert!(ready.enqueue("yielding", 5));
        assert_eq!(ready.pick(), Some("same priority"));
        assert_eq!(ready.pick(), Some("yielding"));
        assert_eq!(ready.pick(), None);
    }

    #[test]
    fn removes_one_id_and_allows_it_to_rejoin_at_the_tail() {
        let mut ready = ReadyQueue::default();
        assert!(ready.enqueue(1, 5));
        assert!(ready.enqueue(2, 5));
        assert!(ready.enqueue(3, 5));

        assert!(ready.remove(&2));
        assert!(!ready.remove(&2));
        assert!(!ready.remove(&4));
        assert!(ready.enqueue(2, 5));
        assert_eq!(ready.pick(), Some(1));
        assert_eq!(ready.pick(), Some(3));
        assert_eq!(ready.pick(), Some(2));
        assert_eq!(ready.pick(), None);
    }
}
