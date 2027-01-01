//! WPADiRadioSensitivity. A native sample feeds the ogws average. E1
//! clamps it and updates the radio state at separate branch boundaries.
use super::*;

#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Clone, Copy)]
struct RadioSample {
    sensitivity: u8,
    copies: u16,
}

unsafe extern "C" {
    fn ogws_radio_average(sample: RadioSample) -> u16;
}

impl RadioSample {
    fn read(m: &Mem, base: u32) -> Option<Self> {
        let (sensitivity, copies) = input::sample(m, base)?;
        Some(Self {
            sensitivity,
            copies,
        })
    }

    fn average(self) -> u32 {
        // SAFETY: RadioSample matches the C u8 and u16 by-value record.
        // Neither side passes pointers or retains any state.
        unsafe { ogws_radio_average(self).into() }
    }
}

/// Average two separately sampled radio fields, retaining the E1 halfword wrap.
///
/// # Original
/// ogws WPAD.c WPADiRadioSensitivity, E1 0x801DDF00.
/// # Confidence
/// This is the same sample and operation used by the direct SDK entry.
pub fn average(sensitivity: u8, copies: u16) -> u32 {
    RadioSample {
        sensitivity,
        copies,
    }
    .average()
}

pub(super) fn sensitivity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sample = RadioSample::read(m, c.gpr[7])?;
    let average = sample.average();
    c.gpr[0] = 100;
    c.gpr[3] = average;
    c.gpr[4] = 0;
    c.gpr[5] = average;
    c.gpr[6] = sample.sensitivity.into();
    // The signed division sequence shifts a nonnegative intermediate.
    c.xer &= !XER_CA;
    branch(c, average.cmp(&100), average > 100, 0x801d_df6c, 76)
}

pub(super) fn publish<const CLAMPED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[7];
    let value = c.gpr[if CLAMPED { 0 } else { 5 }];
    let quality = input::publish(m, base, value as u16)?;
    c.gpr[0] = quality;
    c.gpr[3] = value & 0xffff;
    c.gpr[4] = 0;
    branch(
        c,
        quality.cmp(&0),
        quality == 0,
        0x801d_dfc8,
        if CLAMPED { 28 } else { 32 },
    )
}

// The two directions use different thresholds and dwell times.
pub(super) fn improved(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[3];
    branch(c, a.cmp(&85), a <= 85, 0x801d_df9c, 8)
}

pub(super) fn recover(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[3];
    branch(c, a.cmp(&80), a <= 80, c.lr & !3, 8)
}

pub(super) fn stable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[3];
    branch(c, a.cmp(&75), a >= 75, 0x801d_dfe0, 8)
}

pub(super) fn weaker(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[3];
    branch(c, a.cmp(&80), a >= 80, c.lr & !3, 8)
}

pub(super) fn count<const LIMIT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (old, next) = input::dwell(m, c.gpr[7])?;
    c.gpr[3] = old;
    c.gpr[0] = next;
    branch(c, next.cmp(&LIMIT), next < LIMIT, c.lr & !3, 24)
}

pub(super) fn quality<const GOOD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    input::quality(m, c.gpr[7], GOOD, c.gpr[4] as u8)?;
    if !GOOD {
        c.gpr[0] = 1;
    }
    Some(c.lr & !3)
}
