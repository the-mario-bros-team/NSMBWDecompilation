//! Sample-clock start and stop events for the host PCM mixer.

use std::collections::VecDeque;

use super::polyphony::{PcmMixer, VoiceId};
use super::voice::PcmVoice;

/// Why an event or render block could not be accepted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimelineError {
    PastFrame,
    QueueFull,
    FinishedVoice,
    VoiceIdsExhausted,
    ClockOverflow,
}

struct Event<'a> {
    frame: u64,
    action: Action<'a>,
}

enum Action<'a> {
    Start {
        id: VoiceId,
        voice: PcmVoice<'a>,
        gains: [u16; 2],
    },
    Stop(VoiceId),
}

/// Renders host PCM with start and stop events on a zero-based output clock.
///
/// Events run before the PCM at their frame. Events at the same frame run in
/// submission order, and an event at the current frame waits for a nonempty
/// render. Events in the past and at `u64::MAX` are rejected.
pub struct TimedPcmMixer<'a> {
    mixer: PcmMixer<'a>,
    frame: u64,
    pending: VecDeque<Event<'a>>,
    max_events: u16,
}

impl<'a> TimedPcmMixer<'a> {
    /// Sets the maximum active voices and the separate pending-event limit.
    pub fn new(max_voices: u16, max_events: u16) -> Self {
        Self {
            mixer: PcmMixer::new(max_voices),
            frame: 0,
            pending: VecDeque::with_capacity(usize::from(max_events)),
            max_events,
        }
    }

    /// The next output frame to render.
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// Queues a voice at its current source cursor and reserves its ID.
    /// The start is dropped if the active-voice limit is full at that frame.
    pub fn schedule_start(
        &mut self,
        frame: u64,
        voice: PcmVoice<'a>,
        gains: [u16; 2],
    ) -> Result<VoiceId, TimelineError> {
        self.check_event(frame)?;
        if voice.is_finished() {
            return Err(TimelineError::FinishedVoice);
        }
        let id = self
            .mixer
            .reserve_voice_id()
            .ok_or(TimelineError::VoiceIdsExhausted)?;
        self.enqueue(Event {
            frame,
            action: Action::Start { id, voice, gains },
        });
        Ok(id)
    }

    /// Queues a stop. An ID that is inactive at that frame has no effect.
    pub fn schedule_stop(&mut self, frame: u64, id: VoiceId) -> Result<(), TimelineError> {
        self.check_event(frame)?;
        self.enqueue(Event {
            frame,
            action: Action::Stop(id),
        });
        Ok(())
    }

    /// Renders the requested frames and returns the number of dropped starts.
    /// Events at the block's exclusive end are left for the next render.
    /// A block that would overflow the clock leaves both state and output intact.
    pub fn render(&mut self, mut output: &mut [[i16; 2]]) -> Result<usize, TimelineError> {
        let end = self
            .frame
            .checked_add(output.len() as u64)
            .ok_or(TimelineError::ClockOverflow)?;
        let mut dropped = 0;
        while self.pending.front().is_some_and(|event| event.frame < end) {
            let event = self.pending.pop_front().unwrap();
            let (prefix, rest) = output.split_at_mut((event.frame - self.frame) as usize);
            self.mixer.render(prefix);
            output = rest;
            self.frame = event.frame;
            match event.action {
                Action::Start { id, voice, gains } => {
                    if !self.mixer.start_reserved(id, voice, gains) {
                        dropped += 1;
                    }
                }
                Action::Stop(id) => {
                    self.mixer.stop(id);
                }
            }
        }
        self.mixer.render(output);
        self.frame = end;
        Ok(dropped)
    }

    fn check_event(&self, frame: u64) -> Result<(), TimelineError> {
        if frame < self.frame {
            Err(TimelineError::PastFrame)
        } else if frame == u64::MAX {
            Err(TimelineError::ClockOverflow)
        } else if self.pending.len() == usize::from(self.max_events) {
            Err(TimelineError::QueueFull)
        } else {
            Ok(())
        }
    }

    fn enqueue(&mut self, event: Event<'a>) {
        let insert = self
            .pending
            .partition_point(|pending| pending.frame <= event.frame);
        self.pending.insert(insert, event);
    }
}

#[cfg(test)]
mod tests {
    use super::{PcmMixer, PcmVoice, TimedPcmMixer, TimelineError};

    #[test]
    fn scheduled_resampled_overlap_matches_explicit_event_boundaries() {
        let tone = [1000, -1000, 3000, -3000];
        let effect = [400, 800, -1200];
        let tone_voice = || PcmVoice::new(&tone).with_rates(20_000, 40_000).unwrap();

        let mut expected = [[0; 2]; 8];
        let mut explicit = PcmMixer::new(2);
        explicit.render(&mut expected[..1]);
        let id = explicit.start(tone_voice(), [0x8000, 0x4000]).unwrap();
        explicit.render(&mut expected[1..3]);
        explicit.start(PcmVoice::new(&effect), [0, 0x8000]).unwrap();
        explicit.render(&mut expected[3..5]);
        assert!(explicit.stop(id));
        explicit.render(&mut expected[5..]);
        assert_eq!(
            expected,
            [
                [0, 0],
                [1000, 500],
                [0, 0],
                [-1000, -100],
                [1000, 1300],
                [0, -1200],
                [0, 0],
                [0, 0]
            ]
        );

        let configure = || {
            let mut timed = TimedPcmMixer::new(2, 3);
            timed
                .schedule_start(3, PcmVoice::new(&effect), [0, 0x8000])
                .unwrap();
            let id = timed
                .schedule_start(1, tone_voice(), [0x8000, 0x4000])
                .unwrap();
            timed.schedule_stop(5, id).unwrap();
            timed
        };
        let mut whole = [[0; 2]; 8];
        let mut timed = configure();
        assert_eq!(timed.render(&mut whole), Ok(0));
        assert_eq!(whole, expected);
        assert_eq!(timed.frame(), 8);

        let mut split = [[0; 2]; 8];
        let mut timed = configure();
        assert_eq!(timed.render(&mut split[..2]), Ok(0));
        assert_eq!(timed.render(&mut split[2..5]), Ok(0));
        assert_eq!(timed.render(&mut split[5..]), Ok(0));
        assert_eq!(split, expected);
        assert_eq!(timed.frame(), 8);
    }

    #[test]
    fn same_frame_order_controls_capacity_and_dropped_ids_stay_stale() {
        let mut timed = TimedPcmMixer::new(1, 5);
        let first = timed
            .schedule_start(0, PcmVoice::new(&[101; 4]), [0x8000; 2])
            .unwrap();
        let dropped = timed
            .schedule_start(2, PcmVoice::new(&[909; 2]), [0x8000; 2])
            .unwrap();
        timed.schedule_stop(2, first).unwrap();
        let replacement = timed
            .schedule_start(2, PcmVoice::new(&[211; 2]), [0x8000; 2])
            .unwrap();
        assert_ne!(dropped, replacement);
        timed.schedule_stop(3, dropped).unwrap();

        let mut output = [[0; 2]; 4];
        assert_eq!(timed.render(&mut output), Ok(1));
        assert_eq!(output, [[101; 2], [101; 2], [211; 2], [211; 2]]);
    }

    #[test]
    fn current_frame_events_wait_for_pcm_and_the_pending_queue_is_bounded() {
        let mut timed = TimedPcmMixer::new(1, 1);
        assert_eq!(
            timed.schedule_start(0, PcmVoice::new(&[]), [0x8000; 2]),
            Err(TimelineError::FinishedVoice)
        );
        let id = timed
            .schedule_start(0, PcmVoice::new(&[77; 3]), [0x8000; 2])
            .unwrap();
        assert_eq!(timed.render(&mut []), Ok(0));
        assert_eq!(timed.frame(), 0);
        assert_eq!(timed.schedule_stop(0, id), Err(TimelineError::QueueFull));

        let mut frame = [[0; 2]; 1];
        assert_eq!(timed.render(&mut frame), Ok(0));
        assert_eq!(frame, [[77; 2]]);
        assert_eq!(timed.schedule_stop(0, id), Err(TimelineError::PastFrame));
        timed.schedule_stop(2, id).unwrap();
        assert_eq!(timed.render(&mut frame), Ok(0));
        assert_eq!(frame, [[77; 2]]);
        assert_eq!(timed.schedule_stop(2, id), Err(TimelineError::QueueFull));
        assert_eq!(timed.render(&mut frame), Ok(0));
        assert_eq!(frame, [[0; 2]]);
    }

    #[test]
    fn an_overflowing_block_leaves_the_output_and_timeline_available() {
        let mut timed = TimedPcmMixer::new(1, 2);
        timed.frame = u64::MAX - 1;
        assert_eq!(
            timed.schedule_start(u64::MAX, PcmVoice::new(&[5]), [0x8000; 2]),
            Err(TimelineError::ClockOverflow)
        );
        timed
            .schedule_start(u64::MAX - 1, PcmVoice::new(&[149]), [0x8000; 2])
            .unwrap();
        let mut output = [[17, 19]; 2];
        assert_eq!(timed.render(&mut output), Err(TimelineError::ClockOverflow));
        assert_eq!(timed.frame(), u64::MAX - 1);
        assert_eq!(output, [[17, 19]; 2]);

        assert_eq!(timed.render(&mut output[..1]), Ok(0));
        assert_eq!(output, [[149; 2], [17, 19]]);
        assert_eq!(timed.frame(), u64::MAX);
    }
}
