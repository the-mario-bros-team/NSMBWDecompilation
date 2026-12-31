//! Time samples remain separate guest calls even inside a serial bit period.
use super::*;

pub(super) const NOW: u32 = 0x801b_5fb0;

struct Ticks {
    high: u32,
    low: u32,
}

impl Ticks {
    fn read(c: &Cpu, high: usize, low: usize) -> Self {
        Self {
            high: c.gpr[high],
            low: c.gpr[low],
        }
    }
    fn value(&self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    call(c, NOW, c.pc + 32)
}

pub(super) fn sample<const HIGH: usize, const LOW: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[HIGH] = c.gpr[3];
    c.gpr[LOW] = c.gpr[4];
    call(c, NOW, c.pc + 12)
}

pub(super) fn two<const HIGH: usize, const LOW: usize, const LIMIT: usize>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[HIGH] = c.gpr[3];
    c.gpr[LOW] = c.gpr[4];
    c.gpr[LIMIT] = 2;
    c.gpr[LIMIT - 1] = 0;
    call(c, NOW, c.pc + 20)
}

pub(super) fn elapsed<const HIGH: usize, const LOW: usize>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let start = Ticks::read(c, HIGH, LOW).value();
    let now = Ticks::read(c, 3, 4).value();
    let delta = now.wrapping_sub(start);
    carry(c, now >= start);
    c.gpr[7] = delta as u32;
    c.gpr[0] = (delta >> 32) as u32;
    c.gpr[3] = (delta >> 29) as u32;
    c.gpr[4] = (delta << 3) as u32;
    c.gpr[5] = 0;
    c.gpr[6] = 486;
    call(c, 0x802d_cec4, c.pc + 32)
}

// The standalone helper takes a signed word. Inlined waits keep a full pair.
pub(super) fn check<const HIGH: usize, const LOW: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = Ticks::read(c, 3, 4);
    let limit = if HIGH == 0 {
        c.gpr[LOW] as i32 as i64
    } else {
        Ticks::read(c, HIGH, LOW).value() as i64
    };
    let early = (result.value() as i64) < limit;
    carry(c, !early);
    c.gpr[0] = result.high ^ 0x8000_0000;
    c.gpr[3] = result.low.wrapping_sub(limit as u32);
    c.gpr[5] = early.into();
    branch(
        c,
        c.gpr[5].cmp(&0),
        early,
        c.pc - 36,
        if HIGH == 0 { 32 } else { 28 },
    )
}
