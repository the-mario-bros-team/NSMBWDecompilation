use super::voice::PcmVoice;

/// Identifies a voice within the mixer that assigned it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VoiceId(u64);

struct PlayingVoice<'a> {
    id: VoiceId,
    voice: PcmVoice<'a>,
    gains: [u16; 2],
    ramp: Option<GainRamp>,
}

struct GainRamp {
    from: [u16; 2],
    frames: u32,
    elapsed: u32,
}

impl GainRamp {
    fn current(&self, target: [u16; 2]) -> [u16; 2] {
        std::array::from_fn(|ch| {
            let from = i64::from(self.from[ch]);
            let change = i64::from(target[ch]) - from;
            (from + change * i64::from(self.elapsed) / i64::from(self.frames)) as u16
        })
    }
}

/// Mixes independent host PCM voices into stereo blocks.
///
/// Each voice plays at the output rate by default. For a source at a different
/// rate, set its rates with [`PcmVoice::with_rates`] using the same output rate
/// for all sources. Starts and stops between calls take effect on the next frame.
pub struct PcmMixer<'a> {
    voices: Vec<PlayingVoice<'a>>,
    max_voices: u16,
    next_id: u64,
}

impl<'a> PcmMixer<'a> {
    /// Allocates room for the requested number of voices. The `u16` limit
    /// keeps the sum of their signed 16-bit contributions within `i32`.
    pub fn new(max_voices: u16) -> Self {
        Self {
            voices: Vec::with_capacity(usize::from(max_voices)),
            max_voices,
            next_id: 0,
        }
    }

    /// Adds a voice at its current cursor with separate left and right Q15
    /// gains (`0x8000` is unity). Returns `None` if the mixer cannot add it.
    pub fn start(&mut self, voice: PcmVoice<'a>, gains: [u16; 2]) -> Option<VoiceId> {
        if self.voices.len() == usize::from(self.max_voices) || voice.is_finished() {
            return None;
        }
        let id = self.reserve_voice_id()?;
        self.start_reserved(id, voice, gains).then_some(id)
    }

    pub(super) fn reserve_voice_id(&mut self) -> Option<VoiceId> {
        let id = VoiceId(self.next_id);
        self.next_id = self.next_id.checked_add(1)?;
        Some(id)
    }

    pub(super) fn start_reserved(
        &mut self,
        id: VoiceId,
        voice: PcmVoice<'a>,
        gains: [u16; 2],
    ) -> bool {
        if self.voices.len() == usize::from(self.max_voices) {
            return false;
        }
        self.voices.push(PlayingVoice {
            id,
            voice,
            gains,
            ramp: None,
        });
        true
    }

    /// Stops a voice and returns whether it was still running.
    pub fn stop(&mut self, id: VoiceId) -> bool {
        let Some(slot) = self.voices.iter().position(|voice| voice.id == id) else {
            return false;
        };
        self.voices.swap_remove(slot);
        true
    }

    /// Sets per-channel Q15 gains. Returns `false` if the voice has stopped or ended.
    ///
    /// With zero `frames`, the target applies to the next output frame. A ramp
    /// starts at the gain due on the next frame and reaches its target after
    /// `frames` output frames, rounding intermediate gains toward the start.
    pub fn set_gains(&mut self, id: VoiceId, gains: [u16; 2], frames: u32) -> bool {
        let Some(playing) = self.voices.iter_mut().find(|voice| voice.id == id) else {
            return false;
        };
        let from = playing
            .ramp
            .as_ref()
            .map_or(playing.gains, |ramp| ramp.current(playing.gains));
        playing.gains = gains;
        playing.ramp = (frames != 0 && from != gains).then_some(GainRamp {
            from,
            frames,
            elapsed: 0,
        });
        true
    }

    /// Overwrites the output with `[left, right]` PCM16. Each channel is clipped
    /// to the signed 16-bit range after mixing. Completed one-shots are retired.
    pub fn render(&mut self, output: &mut [[i16; 2]]) {
        let mut accumulators = [[0; 2]; 128];
        for block in output.chunks_mut(accumulators.len()) {
            let mix = &mut accumulators[..block.len()];
            mix.fill([0; 2]);
            self.voices.retain_mut(|playing| {
                let target = playing.gains;
                if let Some(ramp) = &mut playing.ramp {
                    playing.voice.mix_with_gains(mix, || {
                        if ramp.elapsed == ramp.frames {
                            return target;
                        }
                        let gains = ramp.current(target);
                        ramp.elapsed += 1;
                        gains
                    });
                    if ramp.elapsed == ramp.frames {
                        playing.ramp = None;
                    }
                } else {
                    playing.voice.mix_into(mix, target);
                }
                !playing.voice.is_finished()
            });
            for (frame, sum) in block.iter_mut().zip(mix) {
                *frame =
                    sum.map(|sample| sample.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PcmMixer, PcmVoice};

    #[test]
    fn starts_and_stops_voices_between_stereo_blocks() {
        let mut mixer = PcmMixer::new(2);
        let first = mixer
            .start(
                PcmVoice::new(&[1000, 30_000, -30_000, 555]),
                [0x8000, 0x4000],
            )
            .unwrap();
        let mut initial = [[0; 2]; 1];
        mixer.render(&mut initial);
        assert_eq!(initial, [[1000, 500]]);

        mixer
            .start(
                PcmVoice::new(&[25_000, -25_001, 20_000, -20_000]),
                [0xC000, 0x2000],
            )
            .unwrap();
        assert!(mixer.start(PcmVoice::new(&[321]), [0x8000; 2]).is_none());
        let mut overlap = [[0; 2]; 2];
        mixer.render(&mut overlap);
        assert_eq!(overlap, [[32767, 21_250], [i16::MIN, -21_251]]);

        assert!(mixer.stop(first));
        let mut tail = [[7, 9]; 3];
        mixer.render(&mut tail);
        assert_eq!(tail, [[30_000, 5000], [-30_000, -5000], [0, 0]]);
    }

    #[test]
    fn clips_final_output_after_accumulating_every_voice() {
        let mut mixer = PcmMixer::new(3);
        for direction in [1, 1, -1] {
            let source = if direction > 0 {
                &[30_000, -30_000]
            } else {
                &[-30_000, 30_000]
            };
            mixer.start(PcmVoice::new(source), [0x8000; 2]).unwrap();
        }
        let mut block = [[0; 2]; 2];
        mixer.render(&mut block);
        assert_eq!(block, [[30_000, 30_000], [-30_000, -30_000]]);
    }

    #[test]
    fn retires_at_the_exact_boundary_and_preserves_a_loop_across_chunks() {
        let mut mixer = PcmMixer::new(1);
        assert!(mixer.start(PcmVoice::new(&[]), [0x8000; 2]).is_none());
        let ended = mixer.start(PcmVoice::new(&[321]), [0x8000; 2]).unwrap();
        let mut first = [[0; 2]; 1];
        mixer.render(&mut first);
        assert_eq!(first, [[321, 321]]);

        let looping = PcmVoice::with_loop(&[7, -5, 12], 0..3).unwrap();
        mixer.start(looping, [0x8000, 0]).unwrap();
        assert!(!mixer.stop(ended));
        mixer.render(&mut []);
        let mut block = [[0; 2]; 130];
        mixer.render(&mut block);
        let (cycles, remainder) = block.as_chunks::<3>();
        for cycle in cycles {
            assert_eq!(*cycle, [[7, 0], [-5, 0], [12, 0]]);
        }
        assert_eq!(remainder, [[7, 0]]);
        mixer.render(&mut first);
        assert_eq!(first, [[-5, 0]]);
    }

    #[test]
    fn rate_conversion_preserves_pitch_and_duration_across_block_splits() {
        let periodic = [0, 900, -900];
        let one_shot = [0, 1000, -1000, 500];
        let configure = || {
            let mut mixer = PcmMixer::new(2);
            let tone = PcmVoice::with_loop(&periodic, 0..3)
                .unwrap()
                .with_rates(24_000, 40_000)
                .unwrap();
            mixer.start(tone, [0x8000, 0]).unwrap();
            let finite = PcmVoice::new(&one_shot).with_rates(20_000, 40_000).unwrap();
            mixer.start(finite, [0, 0x8000]).unwrap();
            mixer
        };
        let mut whole = [[0; 2]; 11];
        configure().render(&mut whole);

        let mut split = [[0; 2]; 11];
        let mut mixer = configure();
        mixer.render(&mut split[..3]);
        mixer.render(&mut split[3..5]);
        mixer.render(&mut split[5..]);

        // The three-sample input tone has one period every five output frames.
        let expected = [
            [0, 0],
            [540, 500],
            [540, 1000],
            [-540, 0],
            [-540, -1000],
            [0, -250],
            [540, 500],
            [540, 500],
            [-540, 0],
            [-540, 0],
            [0, 0],
        ];
        assert_eq!(whole, expected);
        assert_eq!(split, expected);
    }

    #[test]
    fn stereo_gain_ramp_is_sample_exact_across_resampled_mix_blocks() {
        let source = [1200, -1200, 2400, 0];
        let overlap = [100, -200, 300, 400, 500, -600, 700];
        let configure = || {
            let mut mixer = PcmMixer::new(2);
            let voice = PcmVoice::new(&source).with_rates(20_000, 40_000).unwrap();
            let id = mixer.start(voice, [0, 0x8000]).unwrap();
            mixer
                .start(PcmVoice::new(&overlap), [0x8000, 0x4000])
                .unwrap();
            assert!(mixer.set_gains(id, [0x8000, 0], 4));
            mixer
        };
        let expected = [
            [100, 1250],
            [-200, -100],
            [-300, -450],
            [850, 350],
            [2900, 250],
            [600, -300],
            [700, 350],
            [0, 0],
            [0, 0],
        ];
        let mut whole = [[0; 2]; 9];
        configure().render(&mut whole);
        assert_eq!(whole, expected);

        let mut split = [[0; 2]; 9];
        let mut mixer = configure();
        let (during, settled) = split.split_at_mut(4);
        mixer.render(&mut during[..1]);
        mixer.render(&mut during[1..]);
        mixer.render(&mut []);
        mixer.render(settled);
        assert_eq!(split, expected);
    }

    #[test]
    fn retargeting_starts_from_the_gain_due_on_the_next_frame() {
        let mut mixer = PcmMixer::new(1);
        let voice = PcmVoice::with_loop(&[16_384], 0..1).unwrap();
        let id = mixer.start(voice, [0, 0x8000]).unwrap();
        assert!(mixer.set_gains(id, [0x8000, 0], 3));
        let mut first = [[0; 2]; 1];
        mixer.render(&mut first);
        assert_eq!(first, [[0, 16_384]]);

        assert!(mixer.set_gains(id, [0x4000; 2], 2));
        let mut restarted = [[0; 2]; 3];
        mixer.render(&mut restarted);
        assert_eq!(restarted, [[5461, 10_923], [6826, 9557], [8192, 8192]]);
    }

    #[test]
    fn a_zero_frame_change_cancels_the_ramp_and_stale_ids_are_rejected() {
        let mut mixer = PcmMixer::new(1);
        let stopped = mixer.start(PcmVoice::new(&[400]), [0x8000; 2]).unwrap();
        assert!(mixer.stop(stopped));
        let id = mixer
            .start(PcmVoice::new(&[800, 1600]), [0x8000; 2])
            .unwrap();
        assert!(!mixer.set_gains(stopped, [0; 2], 0));
        assert!(mixer.set_gains(id, [0x8000, 0], 4));
        let mut frame = [[0; 2]; 1];
        mixer.render(&mut frame);
        assert_eq!(frame, [[800, 800]]);

        assert!(mixer.set_gains(id, [0, 0x4000], 0));
        mixer.render(&mut frame);
        assert_eq!(frame, [[0, 800]]);
        assert!(!mixer.set_gains(id, [0; 2], 3));
    }
}
