/// State for a four-bit DSP ADPCM voice. The caller supplies packed data and
/// updates `predictor_scale` when it reads a new frame header.
#[derive(Clone)]
pub(crate) struct AdpcmDecoder {
    pub(crate) predictor_scale: u16,
    pub(crate) recent: i16,
    pub(crate) previous: i16,
}

impl AdpcmDecoder {
    /// Decodes one nibble with the selected predictor and advances the history.
    /// `coefficients` holds eight pairs of signed Q11 filter taps.
    #[inline]
    pub(crate) fn decode(&mut self, coefficients: &[i16; 16], byte: u8, low_nibble: bool) -> i16 {
        let nibble = i32::from(if low_nibble { byte & 0xF } else { byte >> 4 });
        let signed = if nibble >= 8 { nibble - 16 } else { nibble };
        let scale = 1 << (self.predictor_scale & 0xF);

        let predictor = usize::from((self.predictor_scale >> 4) & 7);
        let recent_weight = i32::from(coefficients[2 * predictor]);
        let previous_weight = i32::from(coefficients[2 * predictor + 1]);
        let recent = recent_weight * i32::from(self.recent);
        let previous = previous_weight * i32::from(self.previous);
        let prediction = ((0x400 + i64::from(recent) + i64::from(previous)) >> 11) as i32;

        let sample =
            (scale * signed + prediction).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        self.previous = self.recent;
        self.recent = sample;
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::AdpcmDecoder;

    #[test]
    fn decodes_signed_nibbles_with_rounded_two_tap_prediction() {
        let mut coefficients = [0; 16];
        coefficients[4..6].copy_from_slice(&[2048, -1024]);
        let mut decoder = AdpcmDecoder {
            predictor_scale: 0x21,
            recent: 9,
            previous: 3,
        };

        // The first predictions are 7.5 (9 - 3/2) and 7.5 (12 - 9/2).
        let samples = [(0x2F, false), (0x2F, true), (0x81, false), (0x81, true)]
            .map(|(byte, low)| decoder.decode(&coefficients, byte, low));

        assert_eq!(samples, [12, 6, -16, -17]);
        assert_eq!((decoder.recent, decoder.previous), (-17, -16));
    }

    #[test]
    fn uses_the_clipped_sample_for_the_next_prediction() {
        let mut coefficients = [0; 16];
        coefficients[0] = 2048;
        let mut decoder = AdpcmDecoder {
            predictor_scale: 0x0F,
            recent: 0,
            previous: 0,
        };

        assert_eq!(decoder.decode(&coefficients, 0x78, false), 32767);
        assert_eq!((decoder.recent, decoder.previous), (32767, 0));
        assert_eq!(decoder.decode(&coefficients, 0x78, true), i16::MIN);
        assert_eq!((decoder.recent, decoder.previous), (i16::MIN, 32767));
        assert_eq!(decoder.decode(&coefficients, 0, false), i16::MIN);
        assert_eq!((decoder.recent, decoder.previous), (i16::MIN, i16::MIN));
    }

    #[test]
    fn prediction_from_two_negative_rails_saturates_after_accumulation() {
        let mut coefficients = [0; 16];
        coefficients[2..4].fill(i16::MIN);
        let mut decoder = AdpcmDecoder {
            predictor_scale: 0x0c,
            recent: 0,
            previous: 0,
        };
        assert_eq!(decoder.decode(&coefficients, 0x88, false), i16::MIN);
        assert_eq!(decoder.decode(&coefficients, 0x88, true), i16::MIN);
        decoder.predictor_scale = 0x10;
        // Two Q11 taps each contribute +524288 before final saturation.
        assert_eq!(decoder.decode(&coefficients, 0, false), i16::MAX);
        assert_eq!((decoder.recent, decoder.previous), (i16::MAX, i16::MIN));
    }
}
