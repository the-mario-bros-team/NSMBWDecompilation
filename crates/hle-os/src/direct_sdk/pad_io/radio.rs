//! WPADiRadioSensitivity. A native sample feeds the ogws average. E1
//! clamps it and updates the radio state at separate branch boundaries.
use super::*;

#[cfg(test)]
mod tests;

const QUALITY: u32 = 0x8cd;
const DURATION: u32 = 0x8ce;
const SENSITIVITY: u32 = 0x983;
const COPIES: u32 = 0x984;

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
        Some(Self {
            copies: half(m, base.wrapping_add(COPIES))?,
            sensitivity: byte(m, base.wrapping_add(SENSITIVITY))? as u8,
        })
    }

    fn average(self) -> u32 {
        // SAFETY: RadioSample matches the C u8 and u16 by-value record.
        // Neither side passes pointers or retains any state.
        unsafe { ogws_radio_average(self).into() }
    }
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
    let quality = byte(m, base.wrapping_add(QUALITY))?;
    let copies = base.wrapping_add(COPIES);
    m.ram(copies, 2)?;
    put(m, base.wrapping_add(SENSITIVITY), value)?;
    m.write_u16(copies, 0).unwrap();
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
    let timer = c.gpr[7].wrapping_add(DURATION);
    let old = byte(m, timer)?;
    let next = (old + 1) & 0xff;
    put(m, timer, next)?;
    c.gpr[3] = old;
    c.gpr[0] = next;
    branch(c, next.cmp(&LIMIT), next < LIMIT, c.lr & !3, 24)
}

pub(super) fn quality<const GOOD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[7].wrapping_add(QUALITY);
    m.ram(state, 2)?;
    let value = if GOOD { c.gpr[4] } else { 1 };
    m.write_u8(state, value as u8).unwrap();
    m.write_u8(state + 1, c.gpr[4] as u8).unwrap();
    if !GOOD {
        c.gpr[0] = 1;
    }
    Some(c.lr & !3)
}
