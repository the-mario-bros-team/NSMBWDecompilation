use std::ops::Range;

use super::mixer::{advance_ax_phase, interpolate_pcm_f32, mix_mono_q15};

/// Playback state for a borrowed mono PCM16 stream.
pub struct PcmVoice<'a> {
    samples: &'a [i16],
    cursor: usize,
    loop_range: Option<Range<usize>>,
    source_hz: u32,
    output_hz: u32,
    /// Fractional source position in units of `1 / output_hz`.
    phase: u32,
    ax_linear: bool,
}

impl<'a> PcmVoice<'a> {
    /// Starts a voice at the first sample and plays it once.
    pub fn new(samples: &'a [i16]) -> Self {
        Self {
            samples,
            cursor: 0,
            loop_range: None,
            source_hz: 1,
            output_hz: 1,
            phase: 0,
            ax_linear: false,
        }
    }

    /// Starts at the first sample and wraps from the exclusive end of `range`
    /// to its start. An empty or out-of-bounds loop range is rejected.
    pub fn with_loop(samples: &'a [i16], range: Range<usize>) -> Option<Self> {
        (range.start < range.end && range.end <= samples.len()).then_some(Self {
            loop_range: Some(range),
            ..Self::new(samples)
        })
    }

    /// Sets sample rates for rational linear interpolation. The default is
    /// one source sample per output frame. Both rates must be nonzero.
    /// Setting rates keeps the whole-sample cursor and resets its fraction.
    pub fn with_rates(mut self, source_hz: u32, output_hz: u32) -> Option<Self> {
        if source_hz == 0 || output_hz == 0 {
            return None;
        }
        self.source_hz = source_hz;
        self.output_hz = output_hz;
        self.phase = 0;
        self.ax_linear = false;
        Some(self)
    }

    /// Sets a nonzero 16.16 source step and uses AX linear SRC rounding.
    /// The whole-sample cursor is kept and the fraction resets to zero.
    pub fn with_ax_linear_src(self, step_q16: u32) -> Option<Self> {
        let mut voice = self.with_rates(step_q16, 1 << 16)?;
        voice.ax_linear = true;
        Some(voice)
    }

    /// Seeds dry PCM16 playback at a caller-resolved AX linear SRC position.
    /// `cursor` is the source index of AX history slot 1. The caller verifies
    /// that the accelerator's next read is three samples ahead.
    /// Returns `None` when the step is zero, the cursor is outside playback,
    /// or history slots 1 through 3 differ from the samples at that position.
    pub fn with_ax_linear_src_state(
        self,
        step_q16: u32,
        cursor: usize,
        fraction: u16,
        history: [i16; 3],
    ) -> Option<Self> {
        let mut voice = self.with_ax_linear_src(step_q16)?;
        if cursor >= voice.source_end() {
            return None;
        }
        voice.cursor = cursor;
        for (offset, sample) in history.into_iter().enumerate() {
            if voice.samples.get(voice.offset_cursor(offset)) != Some(&sample) {
                return None;
            }
        }
        voice.phase = u32::from(fraction);
        Some(voice)
    }

    /// Whole part of the next source position, or the source length at end of stream.
    pub fn position(&self) -> usize {
        self.cursor
    }

    pub(super) fn is_finished(&self) -> bool {
        self.cursor == self.samples.len()
    }

    /// Adds samples into a block of `[left, right]` accumulators with separate
    /// Q15 gains (`0x8000` is unity). The caller provides `i32` headroom for
    /// the sum. Frames after the source ends retain their previous values.
    /// Returns the number of output frames rendered for this voice.
    ///
    /// Interpolation truncates toward zero and includes the loop seam.
    /// A one-shot holds its last sample up to the end of the source duration.
    pub fn mix_into(&mut self, output: &mut [[i32; 2]], gains: [u16; 2]) -> usize {
        self.mix_with_gains(output, || gains)
    }

    pub(super) fn mix_with_gains(
        &mut self,
        output: &mut [[i32; 2]],
        mut next_gains: impl FnMut() -> [u16; 2],
    ) -> usize {
        let mut frames = 0;
        for [left, right] in output {
            let Some(sample) = self.next_sample() else {
                break;
            };
            let pcm = [sample];
            let [mut left_gain, mut right_gain] = next_gains();
            mix_mono_q15(std::array::from_mut(left), &pcm, &mut left_gain, 0);
            mix_mono_q15(std::array::from_mut(right), &pcm, &mut right_gain, 0);
            frames += 1;
        }
        frames
    }

    /// Advances the source and returns a sample before mixing or gain.
    pub(crate) fn next_sample(&mut self) -> Option<i32> {
        let sample = self.interpolated(*self.samples.get(self.cursor)?);
        let step = if self.ax_linear {
            advance_ax_phase(&mut self.phase, self.source_hz)
        } else if self.source_hz == self.output_hz {
            1
        } else {
            let next_phase = u64::from(self.phase) + u64::from(self.source_hz);
            let denominator = u64::from(self.output_hz);
            self.phase = (next_phase % denominator) as u32;
            (next_phase / denominator) as usize
        };
        self.cursor = self.offset_cursor(step);
        Some(sample)
    }

    fn interpolated(&self, sample: i16) -> i32 {
        if self.phase == 0 {
            return i32::from(sample);
        }
        let next = self
            .samples
            .get(self.offset_cursor(1))
            .copied()
            .unwrap_or(sample);
        if self.ax_linear {
            let fraction = self.phase as f32 / self.output_hz as f32;
            return i32::from(interpolate_pcm_f32(sample, next, fraction));
        }
        let phase = i64::from(self.phase);
        let denominator = i64::from(self.output_hz);
        ((i64::from(sample) * (denominator - phase) + i64::from(next) * phase) / denominator) as i32
    }

    fn source_end(&self) -> usize {
        self.loop_range
            .as_ref()
            .map_or(self.samples.len(), |range| range.end)
    }

    fn offset_cursor(&self, step: usize) -> usize {
        let end = self.source_end();
        let until_end = end - self.cursor;
        if step < until_end {
            self.cursor + step
        } else if let Some(range) = &self.loop_range {
            range.start + (step - until_end) % range.len()
        } else {
            end
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PcmVoice;

    #[test]
    fn overlapping_voices_keep_their_cursors_and_stop_at_end_of_stream() {
        let mut first = PcmVoice::new(&[1000, -1001, 30_000]);
        let mut second = PcmVoice::new(&[25_000, -25_001, 20_000, -19_999]);
        let mut initial = [[5, 10], [15, 20]];

        assert_eq!(first.mix_into(&mut initial, [0x8000, 0x4000]), 2);
        assert_eq!(second.mix_into(&mut initial, [0xC000, 0x2000]), 2);
        assert_eq!(initial, [[33_772, 6760], [-33_754, -6732]]);
        assert_eq!((first.position(), second.position()), (2, 2));

        let mut next = [[10, -20]; 3];
        assert_eq!(first.mix_into(&mut next, [0x8000, 0x4000]), 1);
        assert_eq!(second.mix_into(&mut next, [0xC000, 0x2000]), 2);
        assert_eq!(next, [[60_010, 19_980], [-29_989, -5020], [10, -20]]);
        assert_eq!((first.position(), second.position()), (3, 4));
        assert_eq!(first.mix_into(&mut next, [0x8000; 2]), 0);
        assert_eq!(next, [[60_010, 19_980], [-29_989, -5020], [10, -20]]);
    }

    #[test]
    fn a_loop_plays_the_intro_once_and_repeats_across_blocks() {
        let mut voice = PcmVoice::with_loop(&[9, 20, -30, 44, 700], 1..4).unwrap();

        assert_eq!(voice.mix_into(&mut [], [0x8000; 2]), 0);
        assert_eq!(voice.position(), 0);

        let mut first = [[0; 2]; 4];
        assert_eq!(voice.mix_into(&mut first, [0, 0x8000]), 4);
        assert_eq!(first, [[0, 9], [0, 20], [0, -30], [0, 44]]);
        assert_eq!(voice.position(), 1);

        let mut next = [[5, -5]; 7];
        assert_eq!(voice.mix_into(&mut next, [0x4000, 0]), 7);
        assert_eq!(
            next,
            [
                [15, -5],
                [-10, -5],
                [27, -5],
                [15, -5],
                [-10, -5],
                [27, -5],
                [15, -5]
            ]
        );
        assert_eq!(voice.position(), 2);
    }

    #[test]
    fn invalid_loops_are_rejected_and_an_empty_source_preserves_the_mix() {
        for (start, end) in [(0, 0), (3, 1), (2, 4)] {
            assert!(PcmVoice::with_loop(&[1, 2, 3], start..end).is_none());
        }
        assert!(PcmVoice::with_loop(&[], 0..1).is_none());

        let mut voice = PcmVoice::new(&[]);
        let mut out = [[1, -2]];
        assert_eq!(voice.mix_into(&mut out, [0x8000; 2]), 0);
        assert_eq!(out, [[1, -2]]);
        assert_eq!(voice.position(), 0);
    }

    #[test]
    fn fractional_positions_interpolate_across_the_loop_seam() {
        let mut voice = PcmVoice::with_loop(&[50, 100, -50, 250, 999], 1..4)
            .unwrap()
            .with_rates(2, 3)
            .unwrap();
        let mut block = [[0; 2]; 12];
        assert_eq!(voice.mix_into(&mut block, [0x8000, 0]), 12);
        assert_eq!(
            block.map(|[left, _]| left),
            [50, 83, 50, -50, 150, 200, 100, 0, 50, 250, 150, 50]
        );
        assert_eq!(voice.position(), 2);
    }

    #[test]
    fn a_single_step_can_wrap_the_loop_more_than_once() {
        let mut voice = PcmVoice::with_loop(&[90, 120, -150, 240, 999], 1..4)
            .unwrap()
            .with_rates(17, 3)
            .unwrap();
        let mut block = [[0; 2]; 4];
        assert_eq!(voice.mix_into(&mut block, [0x8000, 0]), 4);
        assert_eq!(block.map(|[left, _]| left), [90, 110, -20, -150]);
        assert_eq!(voice.position(), 1);
    }

    #[test]
    fn interpolation_truncates_negative_fractions_toward_zero() {
        let mut voice = PcmVoice::new(&[-5, 0]).with_rates(2, 3).unwrap();
        let mut block = [[0, 10]; 4];
        assert_eq!(voice.mix_into(&mut block, [0x8000; 2]), 3);
        assert_eq!(block, [[-5, 5], [-1, 9], [0, 10], [0, 10]]);
        assert_eq!(voice.position(), 2);
    }

    #[test]
    fn ax_linear_rounding_is_opt_in() {
        let samples = [-20_000, 30_000, 29_999];
        assert!(PcmVoice::new(&samples).with_ax_linear_src(0).is_none());
        let ax_voice = || PcmVoice::new(&samples).with_ax_linear_src(0x8001).unwrap();
        let mut ax = ax_voice();
        let mut rational = ax_voice().with_rates(0x8001, 1 << 16).unwrap();
        let mut ax_frames = [[0; 2]; 3];
        let mut rational_frames = [[0; 2]; 3];
        ax.mix_into(&mut ax_frames, [0x8000, 0]);
        rational.mix_into(&mut rational_frames, [0x8000, 0]);
        assert_eq!(ax_frames.map(|[left, _]| left), [-20_000, 5000, 30_000]);
        assert_eq!(
            rational_frames.map(|[left, _]| left),
            [-20_000, 5000, 29_999]
        );
    }

    #[test]
    fn ax_linear_state_checks_the_decoded_queue_across_the_loop_end() {
        let samples = [0, 1000, 3000, 7000];
        let looping = || PcmVoice::with_loop(&samples, 1..3).unwrap();
        let history = [3000, 1000, 3000];
        assert!(looping()
            .with_ax_linear_src_state(0, 2, 0x8000, history)
            .is_none());
        assert!(looping()
            .with_ax_linear_src_state(0x8000, 3, 0x8000, [7000, 1000, 3000])
            .is_none());
        assert!(looping()
            .with_ax_linear_src_state(0x8000, 2, 0x8000, [3000, 1000, 7000])
            .is_none());
        assert!(PcmVoice::new(&samples)
            .with_ax_linear_src_state(0x8000, 2, 0x8000, [3000, 7000, 0])
            .is_none());

        let mut voice = looping()
            .with_ax_linear_src_state(0x8000, 2, 0x8000, history)
            .unwrap();
        assert_eq!(voice.position(), 2);
        let mut output = [[0; 2]; 4];
        voice.mix_into(&mut output, [0x8000, 0]);
        assert_eq!(output.map(|[left, _]| left), [2000, 1000, 2000, 3000]);
    }

    #[test]
    fn equal_rates_match_legacy_playback_and_zero_rates_are_rejected() {
        let samples = [i16::MIN, -2001, 32767];
        assert!(PcmVoice::new(&samples).with_rates(0, 48_000).is_none());
        assert!(PcmVoice::new(&samples).with_rates(48_000, 0).is_none());

        let mut legacy = PcmVoice::new(&samples);
        let mut configured = PcmVoice::new(&samples).with_rates(48_000, 48_000).unwrap();
        let mut expected = [[7, -11]; 5];
        let mut actual = expected;
        let gains = [0x8000, 0x4000];
        assert_eq!(legacy.mix_into(&mut expected, gains), 3);
        assert_eq!(configured.mix_into(&mut actual, gains), 3);
        assert_eq!(actual, expected);
        assert_eq!(configured.position(), 3);
    }
}
