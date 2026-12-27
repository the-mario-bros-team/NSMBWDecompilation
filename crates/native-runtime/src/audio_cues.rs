//! Deterministic gameplay sound and music event queue.
use std::collections::BTreeMap;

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
    BattleCountdown,
    ArenaOpen,
    ArenaPhase,
    RushClear,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AudioCueQueue {
    next_sequence: u64,
    events: Vec<(u64, AudioCue)>,
    pub(crate) origins: BTreeMap<u64, i32>,
}

crate::snapshot::state_fields!(AudioCueQueue {
    next_sequence,
    events;
    default origins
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
    pub(crate) fn tag_since(&mut self, start: usize, world_x: f32) {
        if let Some(events) = self.events.get(start..) {
            for &(sequence, _) in events {
                self.origins
                    .entry(sequence)
                    .or_insert(world_x.round() as i32);
            }
        }
    }

    pub fn drain(&mut self) -> impl Iterator<Item = (u64, AudioCue)> + '_ {
        self.origins.clear();
        self.events.drain(..)
    }

    pub fn drain_with_origins(
        &mut self,
    ) -> impl Iterator<Item = (u64, AudioCue, Option<i32>)> + '_ {
        let origins = std::mem::take(&mut self.origins);
        self.events
            .drain(..)
            .map(move |(sequence, cue)| (sequence, cue, origins.get(&sequence).copied()))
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
