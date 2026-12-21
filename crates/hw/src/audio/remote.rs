use super::polyphase::{Bank, TAPS};
use super::{biquad_sample, low_pass_sample, pb, Pb, FRAME};

/// Six samples per millisecond for the four main/aux pairs.
pub(super) const FRAME_SAMPLES: usize = 18;
pub(super) type Buses = [[i32; FRAME_SAMPLES]; 8];

const STEP: u32 = 0x5_5555;

impl Bank {
    pub(super) fn mix_voice(&self, source: &[i32; FRAME], p: &mut Pb, buses: &mut Buses) -> bool {
        // AX has already mixed the main/aux buses; the remote IIR filters
        // all 96 samples before the remote sample rate converter reads them.
        let mut source = source.map(pcm16);
        match p.get(pb::REMOTE_FILTER) {
            0 => {}
            1 => low_pass(p, &mut source),
            2 => biquad(p, &mut source),
            _ => return false,
        }
        let mut phase = u32::from(p.get(pb::REMOTE_FRAC));
        let mut consumed = 0;
        let samples: [i16; FRAME_SAMPLES] = std::array::from_fn(|_| {
            phase += STEP;
            consumed += (phase >> 16) as usize;
            phase &= 0xffff;
            // Each output advances by five or six inputs, replacing all four
            // history taps before the dot product. The last output uses at
            // most all 96 source samples.
            let history = source[consumed - TAPS..consumed].try_into().unwrap();
            self.sample(history, phase)
        });
        p.set(pb::REMOTE_FRAC, phase as u16);
        for (i, &sample) in source[consumed - TAPS..consumed].iter().enumerate() {
            p.set(pb::REMOTE_FRAC + 2 * (i as u32 + 1), sample as u16);
        }

        let control = p.get(pb::REMOTE_CONTROL);
        for (i, plane) in buses.iter_mut().enumerate() {
            let mode = (control >> (2 * i)) & 3;
            // Depop stores all four main channels before all four aux channels.
            let tail_index = i / 2 + 4 * (i % 2);
            let tail = pb::REMOTE_DPOP + 2 * tail_index as u32;
            if mode == 0 {
                p.set(tail, 0);
                continue;
            }
            let gain = pb::REMOTE_MIXER + 4 * i as u32;
            let mut volume = p.get(gain);
            let delta = if mode & 2 != 0 { p.get(gain + 2) } else { 0 };
            let mut last = 0;
            for (out, sample) in plane.iter_mut().zip(samples) {
                last = pcm16((i32::from(sample) * i32::from(volume)) >> 15);
                *out = out.wrapping_add(i32::from(last));
                volume = volume.wrapping_add(delta);
            }
            p.set(gain, volume);
            p.set(tail, last as u16);
        }
        true
    }
}

fn low_pass(p: &mut Pb, samples: &mut [i16; FRAME]) {
    let base = pb::REMOTE_FILTER;
    let mut history = p.get_i(base + 2);
    let a0 = p.get(base + 4);
    let b0 = p.get_i(base + 6);
    for sample in samples {
        history = low_pass_sample(i32::from(*sample), history, a0, b0);
        *sample = history;
    }
    p.set(base + 2, history as u16);
}

fn biquad(p: &mut Pb, samples: &mut [i16; FRAME]) {
    let base = pb::REMOTE_FILTER;
    let [mut x1, mut x2, mut y1, mut y2] = [2, 4, 6, 8].map(|at| p.get_i(base + at));
    let [b0, b1, b2, a1, a2] = [10, 12, 14, 16, 18].map(|at| i64::from(p.get_i(base + at)));
    for sample in samples {
        let sum = b0 * i64::from(*sample)
            + b1 * i64::from(x1)
            + b2 * i64::from(x2)
            + a1 * i64::from(y1)
            + a2 * i64::from(y2);
        let result = biquad_sample(sum);
        (x2, x1, y2, y1) = (x1, *sample, y1, result);
        *sample = result;
    }
    for (at, value) in [2, 4, 6, 8].into_iter().zip([x1, x2, y1, y2]) {
        p.set(base + at, value as u16);
    }
}

fn pcm16(sample: i32) -> i16 {
    sample.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ax::polyphase::Coefficients;

    #[test]
    fn four_tap_accumulation_saturates_before_channel_gain() {
        let image = i16::MAX.to_be_bytes().repeat(2048);
        let coefficients = Coefficients::from_image(&image).unwrap();
        let bank = coefficients.bank(0).unwrap();
        for (sample, expected) in [(i16::MAX, 16_383), (i16::MIN, -16_384)] {
            let mut p = Pb([0; pb::SIZE / 2]);
            p.set(pb::REMOTE_CONTROL, 1);
            p.set(pb::REMOTE_MIXER, 0x4000);
            let mut buses = [[0; FRAME_SAMPLES]; 8];
            assert!(bank.mix_voice(&[i32::from(sample); FRAME], &mut p, &mut buses));
            assert_eq!(buses[0], [i32::from(expected); FRAME_SAMPLES]);
            assert_eq!(p.get_i(pb::REMOTE_DPOP), expected);
        }
    }

    #[test]
    fn unknown_late_filter_leaves_buses_and_parameter_block_intact() {
        let coefficients = Coefficients::from_image(&[0; 4096]).unwrap();
        let bank = coefficients.bank(0).unwrap();
        let mut p = Pb([0x5a5a; pb::SIZE / 2]);
        let words = p.0;
        let mut buses = [[123; FRAME_SAMPLES]; 8];

        assert!(!bank.mix_voice(&[0; FRAME], &mut p, &mut buses));
        assert_eq!(p.0, words);
        assert_eq!(buses, [[123; FRAME_SAMPLES]; 8]);
    }
}
