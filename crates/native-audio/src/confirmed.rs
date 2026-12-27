//! Delivery guard for audio blocks from a confirmed rollback timeline.
#[derive(Clone, Debug, Default)]
pub struct ConfirmedAudio {
    last_tick: Option<u64>,
}
impl ConfirmedAudio {
    /// Confirmed blocks arrive in order. Ignore re-delivery of old blocks.
    pub fn accept(&mut self, tick: u64) -> bool {
        if self.last_tick.is_some_and(|last| tick <= last) {
            return false;
        }
        self.last_tick = Some(tick);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_confirmation_is_delivered_once() {
        let mut audio = ConfirmedAudio::default();
        assert!(audio.accept(0));
        assert!(!audio.accept(0));
    }
    #[test]
    fn a_replayed_suffix_cannot_republish_older_audio() {
        let mut audio = ConfirmedAudio::default();
        assert!(audio.accept(54));
        for tick in 48..=54 {
            assert!(!audio.accept(tick));
        }
        assert!(audio.accept(55));
    }
    #[test]
    fn restored_delivery_watermark_keeps_duplicates_suppressed() {
        let mut audio = ConfirmedAudio::default();
        assert!(audio.accept(u64::MAX));
        let mut restored = audio.clone();
        assert!(!restored.accept(u64::MAX));
        assert!(!restored.accept(0));
    }
}
