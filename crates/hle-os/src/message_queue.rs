//! Caller-owned, bounded message queues for cooperative guest tasks.

use crate::{
    os_state::read_count,
    threads::{Dispatch, GuestThreads, WaitQueueId},
};
use guest_cpu::Cpu;
use guest_mem::snap::{Snap, Snapshot};
use std::{collections::VecDeque, hash::Hash};

const MESSAGE_QUEUE_TAG: &[u8; 4] = b"MSG1";

#[derive(Debug, Eq, PartialEq)]
pub enum MessageResult<T, Id> {
    Complete(T),
    WouldBlock,
    /// Retry the operation when the parked task resumes.
    Parked(Dispatch<Id>),
}

/// A FIFO of guest words with separate wait queues for full and empty states.
pub struct MessageQueue {
    capacity: u32,
    senders: WaitQueueId,
    receivers: WaitQueueId,
    words: VecDeque<u32>,
}

impl MessageQueue {
    /// Creates an empty queue. The caller reserves two distinct wait queue IDs
    /// for this queue within its dispatcher.
    pub fn new(capacity: u32, senders: WaitQueueId, receivers: WaitQueueId) -> Option<Self> {
        if capacity == 0 || senders == receivers {
            return None;
        }
        Some(Self {
            capacity,
            senders,
            receivers,
            words: VecDeque::new(),
        })
    }

    // Direct SDK calls reach the wakeup instruction in a separate block.
    // Share the FIFO here without waking the same thread twice.
    pub(crate) fn try_push(&mut self, word: u32) -> bool {
        if self.words.len() >= self.capacity as usize {
            return false;
        }
        self.words.push_back(word);
        true
    }

    pub(crate) fn try_pop(&mut self) -> Option<u32> {
        self.words.pop_front()
    }

    pub(crate) fn words(&self) -> &VecDeque<u32> {
        &self.words
    }

    /// Appends a word and wakes waiting receivers when space is available.
    /// Returns `None` if parking is requested but there is no running task
    /// or the clock sample is rejected. The caller handles the result before
    /// any explicit reschedule of tasks made ready by the wake.
    pub fn send<Id: Clone + Eq + Hash>(
        &mut self,
        threads: &mut GuestThreads<Id>,
        cpu: &mut Cpu,
        word: u32,
        block: bool,
    ) -> Option<MessageResult<(), Id>> {
        if self.try_push(word) {
            threads.wake_all(self.receivers);
            Some(MessageResult::Complete(()))
        } else if block {
            threads
                .park_current_on(cpu, self.senders)
                .map(MessageResult::Parked)
        } else {
            Some(MessageResult::WouldBlock)
        }
    }

    /// Takes the oldest word and wakes waiting senders when a word is present.
    /// Blocking and reschedule behavior is the same as for [`Self::send`].
    pub fn receive<Id: Clone + Eq + Hash>(
        &mut self,
        threads: &mut GuestThreads<Id>,
        cpu: &mut Cpu,
        block: bool,
    ) -> Option<MessageResult<u32, Id>> {
        if let Some(word) = self.try_pop() {
            threads.wake_all(self.senders);
            Some(MessageResult::Complete(word))
        } else if block {
            threads
                .park_current_on(cpu, self.receivers)
                .map(MessageResult::Parked)
        } else {
            Some(MessageResult::WouldBlock)
        }
    }

    /// Saves queued words and wait queue IDs. The caller pairs this with the
    /// dispatcher checkpoint that owns the parked tasks.
    pub fn save(&self) -> Vec<u8> {
        let mut data = Snap::saver();
        data.tag(MESSAGE_QUEUE_TAG);
        (self.capacity, self.senders.0, self.receivers.0).snap(&mut data);
        (self.words.len() as u64).snap(&mut data);
        for mut word in self.words.iter().copied() {
            word.snap(&mut data);
        }
        data.into_bytes()
    }

    /// Restores the queue beside its dispatcher checkpoint.
    pub fn restore(bytes: Vec<u8>) -> Result<Self, String> {
        let byte_len = bytes.len();
        let mut data = Snap::loader(bytes);
        data.tag(MESSAGE_QUEUE_TAG);
        let mut config = (0u32, 0u32, 0u32);
        config.snap(&mut data);
        let (capacity, senders, receivers) = config;
        let mut queue = Self::new(capacity, WaitQueueId(senders), WaitQueueId(receivers))
            .ok_or("invalid message queue configuration")?;
        let count = read_count(&mut data, (capacity as usize).min(byte_len / 4))?;
        for _ in 0..count {
            let mut word = 0u32;
            word.snap(&mut data);
            queue.words.push_back(word);
        }
        data.finish()?;
        Ok(queue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_queue_snapshot_preserves_fifo_after_reusing_capacity() {
        let mut cpu = Cpu::new();
        let mut threads = GuestThreads::<u32>::new(&cpu);
        let mut queue = MessageQueue::new(2, WaitQueueId(1), WaitQueueId(2)).unwrap();
        for word in [15, 4] {
            assert_eq!(
                queue.send(&mut threads, &mut cpu, word, false),
                Some(MessageResult::Complete(()))
            );
        }
        assert_eq!(
            queue.receive(&mut threads, &mut cpu, false),
            Some(MessageResult::Complete(15))
        );
        assert_eq!(
            queue.send(&mut threads, &mut cpu, 8, false),
            Some(MessageResult::Complete(()))
        );
        let saved = queue.save();
        let mut restored = MessageQueue::restore(saved.clone()).unwrap();
        assert_eq!(restored.save(), saved);
        for word in [4, 8] {
            assert_eq!(
                restored.receive(&mut threads, &mut cpu, false),
                Some(MessageResult::Complete(word))
            );
        }
        assert_eq!(restored.receive(&mut threads, &mut cpu, true), None);
        let mut truncated = saved;
        truncated.pop();
        assert!(MessageQueue::restore(truncated).is_err());
    }

    #[test]
    fn message_queue_snapshot_rejects_invalid_configuration_and_count() {
        for ((capacity, senders, receivers), mut count) in
            [((0u32, 1u32, 2u32), 0u64), ((2, 1, 1), 0), ((1, 1, 2), 2)]
        {
            let mut data = Snap::saver();
            data.tag(MESSAGE_QUEUE_TAG);
            (capacity, senders, receivers).snap(&mut data);
            count.snap(&mut data);
            for _ in 0..count {
                0u32.snap(&mut data);
            }
            assert!(MessageQueue::restore(data.into_bytes()).is_err());
        }
    }
}
