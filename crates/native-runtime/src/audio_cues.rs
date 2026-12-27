//! Deterministic gameplay sound and music event queue.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioCue {
    Jump,
    Coin,
    Stomp,
    PowerUp,
    Checkpoint,
    Goal,
    HurryUp,
    AreaChange,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AudioCueQueue {
    next_sequence: u64,
    events: Vec<(u64, AudioCue)>,
}

crate::snapshot::state_fields!(AudioCueQueue {
    next_sequence,
    events
});

impl AudioCueQueue {
    pub fn emit(&mut self, cue: AudioCue) -> u64 {
        self.next_sequence = self.next_sequence.wrapping_add(1);
        self.events.push((self.next_sequence, cue));
        self.next_sequence
    }

    pub fn events(&self) -> &[(u64, AudioCue)] {
        &self.events
    }
    pub fn drain(&mut self) -> impl Iterator<Item = (u64, AudioCue)> + '_ {
        self.events.drain(..)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cue_order_is_stable_and_drain_keeps_sequence() {
        let mut q = AudioCueQueue::default();
        assert_eq!(q.emit(AudioCue::Jump), 1);
        assert_eq!(q.emit(AudioCue::Coin), 2);
        assert_eq!(
            q.drain().collect::<Vec<_>>(),
            vec![(1, AudioCue::Jump), (2, AudioCue::Coin)]
        );
        assert_eq!(q.emit(AudioCue::Goal), 3);
    }
}
