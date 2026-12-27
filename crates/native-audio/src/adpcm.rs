//! Nintendo DSP ADPCM and signed PCM byte readers.

#[derive(Clone, Debug)]
pub struct DspAdpcmDecoder {
    coefficients: [i16; 16],
    predictor_scale: u8,
    history_1: i16,
    history_2: i16,
}

impl DspAdpcmDecoder {
    pub fn new(coefficients: [i16; 16], history_1: i16, history_2: i16) -> Self {
        Self {
            coefficients,
            predictor_scale: 0,
            history_1,
            history_2,
        }
    }

    pub fn history(&self) -> (i16, i16) {
        (self.history_1, self.history_2)
    }
    pub fn set_history(&mut self, history_1: i16, history_2: i16) {
        self.history_1 = history_1;
        self.history_2 = history_2;
    }
    pub fn set_predictor_scale(&mut self, predictor_scale: u8) {
        self.predictor_scale = predictor_scale;
    }

    /// Decode complete eight-byte DSP frames into caller-owned storage.
    /// Returns the number of samples written; trailing partial frames are ignored.
    pub fn decode_frames(&mut self, encoded: &[u8], output: &mut [i16]) -> usize {
        self.decode_frames_from(encoded, 0, None, output)
    }

    /// Decode beginning at a sample within the first encoded frame. When a
    /// predictor is supplied, that frame header is skipped (BRSTM loop state).
    pub fn decode_frames_from(
        &mut self,
        encoded: &[u8],
        first_sample: usize,
        predictor: Option<u8>,
        output: &mut [i16],
    ) -> usize {
        let frames = encoded.len() / 8;
        let mut written = 0;
        let first_frame = first_sample / 14;
        let first_in_frame = first_sample % 14;
        for (frame_index, frame) in encoded
            .as_chunks::<8>()
            .0
            .iter()
            .take(frames)
            .enumerate()
            .skip(first_frame)
        {
            let in_frame = if frame_index == first_frame {
                if let Some(scale) = predictor {
                    self.predictor_scale = scale;
                } else {
                    self.predictor_scale = frame[0];
                }
                first_in_frame
            } else {
                self.predictor_scale = frame[0];
                0
            };
            for sample_index in in_frame..14 {
                let byte = frame[1 + sample_index / 2];
                let nibble = if sample_index % 2 == 0 {
                    byte >> 4
                } else {
                    byte & 0x0f
                };
                if written == output.len() {
                    return written;
                }
                output[written] = self.decode_nibble(nibble);
                written += 1;
            }
        }
        written
    }

    fn decode_nibble(&mut self, nibble: u8) -> i16 {
        let signed = if nibble & 8 != 0 {
            i32::from(nibble) - 16
        } else {
            i32::from(nibble)
        };
        let predictor = usize::from((self.predictor_scale >> 4) & 7);
        let scale = 1i32 << (self.predictor_scale & 0x0f);
        let prediction = (0x400i64
            + i64::from(self.coefficients[predictor * 2]) * i64::from(self.history_1)
            + i64::from(self.coefficients[predictor * 2 + 1]) * i64::from(self.history_2))
            >> 11;
        let sample = (scale * signed + prediction as i32)
            .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        self.history_2 = self.history_1;
        self.history_1 = sample;
        sample
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcmFormat {
    Pcm8,
    Pcm16Be,
}

/// Looping interleaved PCM reader. PCM8 is signed, as in BRSTM DATA blocks.
#[derive(Clone, Debug)]
pub struct PcmReader<'a> {
    bytes: &'a [u8],
    format: PcmFormat,
    cursor: usize,
    loop_range: Option<std::ops::Range<usize>>,
}

impl<'a> PcmReader<'a> {
    pub fn new(
        bytes: &'a [u8],
        format: PcmFormat,
        loop_range: Option<std::ops::Range<usize>>,
    ) -> Option<Self> {
        let samples = bytes.len() / format.bytes_per_sample();
        if loop_range
            .as_ref()
            .is_some_and(|r| r.start >= r.end || r.end > samples)
        {
            return None;
        }
        Some(Self {
            bytes,
            format,
            cursor: 0,
            loop_range,
        })
    }

    pub fn position(&self) -> usize {
        self.cursor
    }

    pub fn next_sample(&mut self) -> Option<i16> {
        let count = self.bytes.len() / self.format.bytes_per_sample();
        if count == 0 {
            return None;
        }
        if self.cursor >= count {
            if let Some(range) = &self.loop_range {
                self.cursor = range.start;
            } else {
                return None;
            }
        }
        if let Some(range) = &self.loop_range {
            if self.cursor == range.end {
                self.cursor = range.start;
            }
        }
        let at = self.cursor * self.format.bytes_per_sample();
        self.cursor += 1;
        Some(match self.format {
            PcmFormat::Pcm8 => i16::from(self.bytes[at] as i8) << 8,
            PcmFormat::Pcm16Be => i16::from_be_bytes([self.bytes[at], self.bytes[at + 1]]),
        })
    }
}

impl PcmFormat {
    const fn bytes_per_sample(self) -> usize {
        match self {
            Self::Pcm8 => 1,
            Self::Pcm16Be => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn decoder() -> DspAdpcmDecoder {
        DspAdpcmDecoder::new([0; 16], 0, 0)
    }

    #[test]
    fn adpcm_zero_nibbles_decode_to_silence() {
        let mut d = decoder();
        let mut out = [1; 14];
        assert_eq!(d.decode_frames(&[0; 8], &mut out), 14);
        assert_eq!(out, [0; 14]);
    }
    #[test]
    fn adpcm_positive_and_negative_nibbles_are_signed() {
        let mut d = decoder();
        let mut out = [0; 14];
        let mut f = [0; 8];
        f[1] = 0x7f;
        d.decode_frames(&f, &mut out);
        assert_eq!(&out[..2], &[7, -1]);
    }
    #[test]
    fn adpcm_predictor_coefficients_use_q11_rounding() {
        let mut c = [0; 16];
        c[0] = 2048;
        let mut d = DspAdpcmDecoder::new(c, 9, 0);
        let mut out = [0; 14];
        let mut f = [0; 8];
        f[1] = 0;
        d.decode_frames(&f, &mut out);
        assert_eq!(out[0], 9);
    }
    #[test]
    fn adpcm_clamps_positive_rail() {
        let mut c = [0; 16];
        c[0] = i16::MAX;
        let mut d = DspAdpcmDecoder::new(c, i16::MAX, 0);
        let mut out = [0; 14];
        d.decode_frames(&[0x0f, 0x77, 0, 0, 0, 0, 0, 0], &mut out);
        assert!(out[0] > 0);
    }
    #[test]
    fn adpcm_clamps_negative_rail() {
        let mut c = [0; 16];
        c[0] = i16::MAX;
        let mut d = DspAdpcmDecoder::new(c, i16::MIN, 0);
        let mut out = [0; 14];
        d.decode_frames(&[0x0f, 0x88, 0, 0, 0, 0, 0, 0], &mut out);
        assert!(out[0] < 0);
    }
    #[test]
    fn adpcm_tracks_history_across_frames() {
        let mut d = decoder();
        let mut f = [0; 16];
        f[1] = 0x11;
        f[9] = 0x11;
        let mut out = [0; 28];
        assert_eq!(d.decode_frames(&f, &mut out), 28);
        assert_eq!(d.history(), (0, 0));
    }
    #[test]
    fn adpcm_output_capacity_truncates_without_overwrite() {
        let mut d = decoder();
        let mut out = [5; 3];
        assert_eq!(d.decode_frames(&[0; 8], &mut out), 3);
        assert_eq!(out, [0; 3]);
    }
    #[test]
    fn adpcm_ignores_partial_encoded_frame() {
        let mut d = decoder();
        let mut out = [5; 14];
        assert_eq!(d.decode_frames(&[0; 7], &mut out), 0);
        assert_eq!(out, [5; 14]);
    }
    #[test]
    fn adpcm_can_restore_explicit_history() {
        let mut d = decoder();
        d.set_history(-9, 12);
        assert_eq!(d.history(), (-9, 12));
    }
    #[test]
    fn pcm8_is_signed_and_scaled() {
        let mut p = PcmReader::new(&[0x80, 0xff, 0, 0x7f], PcmFormat::Pcm8, None).unwrap();
        assert_eq!(
            (0..4).map(|_| p.next_sample().unwrap()).collect::<Vec<_>>(),
            [i16::MIN, -256, 0, 32512]
        );
    }
    #[test]
    fn pcm16_is_big_endian() {
        let mut p = PcmReader::new(&[0x12, 0x34, 0xff, 0xfe], PcmFormat::Pcm16Be, None).unwrap();
        assert_eq!(p.next_sample(), Some(0x1234));
        assert_eq!(p.next_sample(), Some(-2));
    }
    #[test]
    fn pcm_reader_stops_without_loop() {
        let mut p = PcmReader::new(&[0, 1], PcmFormat::Pcm8, None).unwrap();
        assert_eq!(p.next_sample(), Some(0));
        assert_eq!(p.next_sample(), Some(256));
        assert_eq!(p.next_sample(), None);
    }
    #[test]
    fn pcm_reader_wraps_exact_loop_interval() {
        let mut p = PcmReader::new(&[1, 2, 3, 4], PcmFormat::Pcm8, Some(1..3)).unwrap();
        assert_eq!(
            (0..7).map(|_| p.next_sample().unwrap()).collect::<Vec<_>>(),
            [256, 512, 768, 512, 768, 512, 768]
        );
    }
    #[test]
    fn pcm_loop_must_be_nonempty_and_in_range() {
        assert!(PcmReader::new(&[1, 2], PcmFormat::Pcm8, Some(1..1)).is_none());
        assert!(PcmReader::new(&[1, 2], PcmFormat::Pcm8, Some(0..3)).is_none());
    }
    #[test]
    fn empty_pcm_reader_is_silent_end() {
        let mut p = PcmReader::new(&[], PcmFormat::Pcm16Be, None).unwrap();
        assert_eq!(p.next_sample(), None);
    }
}
