/// Blends PCM16 samples with the single-precision rounding used by AX linear SRC.
#[inline]
pub(crate) fn interpolate_pcm_f32(from: i16, to: i16, fraction: f32) -> i16 {
    let from = f32::from(from);
    (from + (f32::from(to) - from) * fraction) as i16
}

/// Advances a 16.16 AX source step and returns the number of source reads.
#[inline]
pub(crate) fn advance_ax_phase(fraction: &mut u32, step: u32) -> usize {
    let next = u64::from(*fraction) + u64::from(step);
    *fraction = (next & 0xFFFF) as u32;
    (next >> 16) as usize
}

/// Mixes a mono PCM voice into one bus channel, returning its last contribution.
///
/// The Q15 gain advances with wrapping addition after each sample. Each
/// contribution saturates to signed 16-bit PCM. The sum keeps headroom in
/// the `i32` bus for other voices and is clipped at output.
#[inline]
pub(crate) fn mix_mono_q15<const N: usize>(
    bus: &mut [i32; N],
    samples: &[i32; N],
    gain: &mut u16,
    step: u16,
) -> i32 {
    let mut volume = *gain;
    let mut last = 0;
    for (out, &sample) in bus.iter_mut().zip(samples) {
        last = ((sample * i32::from(volume)) >> 15).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        *out += last;
        volume = volume.wrapping_add(step);
    }
    *gain = volume;
    last
}

#[cfg(test)]
mod tests {
    #[test]
    fn clips_each_voice_before_adding_it_to_the_bus() {
        let samples = [30000, -30000, 1000, -1000];
        let mut bus = [20000, -20000, -2000, 2000];
        let mut gain = 0xC000;

        super::mix_mono_q15(&mut bus, &samples, &mut gain, 0);

        assert_eq!(bus, [52767, -52768, -500, 500]);
    }

    #[test]
    fn wraps_gain_after_each_sample_and_returns_last_contribution() {
        let samples = [1024, 1024, -3];
        let mut bus = [0, 0, 100];
        let mut gain = 0x4000;

        let last = super::mix_mono_q15(&mut bus, &samples, &mut gain, 0xC000);

        assert_eq!(bus, [512, 0, 95]);
        assert_eq!(gain, 0x8000);
        assert_eq!(last, -5);
    }
}
