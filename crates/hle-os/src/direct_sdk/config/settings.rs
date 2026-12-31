//! Setting-specific bounds and result widths. The lookup result lives
//! on the guest stack and must be read again after the callback.
use super::*;

pub(super) fn request<const KEY: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let lookup = match KEY {
        0 | 30 => 0x801d_ca70,
        5 => 0x801d_c990,
        _ => 0x801d_c8b0,
    };
    c.gpr[4] = KEY;
    c.gpr[3] = c.gpr[1] + 8;
    call(c, lookup, c.pc + 24)
}

pub(super) fn check<const MAX: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = v;
    let valid = if MAX == 1 { v == 1 } else { v <= MAX };
    branch(c, v.cmp(&MAX), valid, c.pc + 20, 12)
}

pub(super) fn value<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(8);
    let saved = word(m, c.gpr[1].wrapping_add(20))?;
    let v = if CLEAR {
        put(m, slot, 0)?;
        0
    } else {
        byte(m, slot)?
    };
    c.gpr[3] = v;
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(saved & !3)
}

pub(super) fn lower(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[1].wrapping_add(8))? as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&-32), v >= -32, 0x801d_d278, 16)
}

pub(super) fn upper(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&32), v <= 32, 0x801d_d288, 8)
}

pub(super) fn offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[1].wrapping_add(8))?;
    let target = finish::<16>(c, m)?;
    c.gpr[3] = (v & !1) as i8 as i32 as u32;
    Some(target)
}

pub(super) fn word_result(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[1].wrapping_add(8))?;
    let target = finish::<16>(c, m)?;
    c.gpr[3] = v;
    Some(target)
}

pub(super) fn devices<const KEY: u32, const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = SIZE;
    c.gpr[5] = KEY;
    Some(0x801d_c6a0)
}

pub(super) fn minimum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v >= 1, 0x801d_d574, 12)
}

pub(super) fn maximum(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    branch(c, v.cmp(&5), v <= 5, 0x801d_d584, 8)
}
