//! Compare buffer bounds and preserve the signed overlap checks.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, CPU_SET);
    m.ram(flag, 1)?;
    push::<16, 32>(c, m)?;
    let v = byte(m, flag).unwrap();
    c.gpr[7] = 0;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x801c_2d98, 28)
}

pub(super) fn second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, sda(c, GPU_SET))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x801c_2da0, 12)
}

pub(super) fn answer<const VALUE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE;
    Some(0x801c_2e58)
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gpu = word(m, GPU)?;
    let cpu = word(m, CPU)?;
    c.gpr[3] = BASE;
    c.gpr[4] = cpu;
    c.gpr[6] = gpu;
    branch(c, cpu.cmp(&gpu), cpu != gpu, 0x801c_2dbc, 24)
}

pub(super) fn end<const SAME_START: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gpu = word(m, GPU + 4)?;
    let cpu = word(m, CPU + 4)?;
    if SAME_START {
        c.gpr[7] = 1;
    }
    c.gpr[0] = gpu;
    c.gpr[3] = CPU;
    c.gpr[5] = cpu;
    branch(
        c,
        cpu.cmp(&gpu),
        cpu != gpu,
        0x801c_2de0,
        32 + 4 * u32::from(SAME_START),
    )
}

pub(super) fn matches<const SAME_END: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[7].wrapping_add(u32::from(SAME_END));
    c.gpr[7] = n;
    branch(
        c,
        n.cmp(&2),
        n != 2,
        0x801c_2df0,
        8 + 4 * u32::from(SAME_END),
    )
}

pub(super) fn distance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let d = c.gpr[5].wrapping_sub(c.gpr[6]) as i32;
    c.gpr[3] = d as u32;
    c.gpr[6] = c.gpr[0].wrapping_sub(c.gpr[4]);
    c.gpr[0] = 0;
    branch(c, d.cmp(&0), d <= 0, 0x801c_2e08, 16)
}

pub(super) fn nonnegative<const R: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&0), v >= 0, TARGET, 8)
}

pub(super) fn zero<const R: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&0), v == 0, TARGET, 8)
}

pub(super) fn failed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = finish::<16>(c, m)?;
    c.gpr[3] = 0;
    Some(target)
}
