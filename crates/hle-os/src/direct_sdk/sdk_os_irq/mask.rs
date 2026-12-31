//! Checked E1 `SetInterruptMask`, `OSMaskInterrupts` and `OSUnmaskInterrupts`
//! (`0x801b_12b0..0x801b_1610`).

use super::super::wpad::call;
use super::super::{branch, pop, push, word, Cpu, Mem};

const MASK0: u32 = 0x8000_00c4;
const MASK1: u32 = 0x8000_00c8;

pub(super) fn select_group(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3].leading_zeros();
    c.gpr[0] = n;
    branch(c, (n as i32).cmp(&12), (n as i32) >= 12, 0x801b_12dc, 12)
}

pub(super) fn cmp_r0_eq<const IMM: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&IMM), v == IMM, TARGET, 8)
}

pub(super) fn cmp_r0_ge<const IMM: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&IMM), v >= IMM, TARGET, 8)
}

pub(super) fn cmp_r0_ret(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&28), v >= 28, c.lr & !3, 8)
}

// `rlwinm. r0, r4, 0, BIT, BIT` followed by `li r5, INIT; bne +8`.
pub(super) fn test_init<const BIT: u32, const INIT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = c.gpr[4] & (0x8000_0000 >> BIT);
    c.gpr[0] = bits;
    c.gpr[5] = INIT;
    branch(c, (bits as i32).cmp(&0), bits != 0, c.pc + 16, 12)
}

// Optional `ori r5, r5, ORI` followed by `rlwinm. r0, r4, 0, BIT, BIT; bne +8`.
pub(super) fn test_bit<const BIT: u32, const ORI: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if ORI != 0 {
        c.gpr[5] |= ORI;
    }
    let bits = c.gpr[4] & (0x8000_0000 >> BIT);
    c.gpr[0] = bits;
    let next = if ORI != 0 { 12 } else { 8 };
    branch(c, (bits as i32).cmp(&0), bits != 0, c.pc + next + 4, next)
}

// Halfword MMIO read-modify-start for DSP (`0xcc00_500a`).
pub(super) fn dsp_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = c.gpr[4] & (0x8000_0000 >> 5);
    let reg = u32::from(m.read_u16(0xcc00_500a).unwrap()) & 0xffff_fe07;
    c.gpr[0] = bits;
    c.gpr[5] = reg;
    branch(c, (bits as i32).cmp(&0), bits != 0, 0x801b_1364, 20)
}

// Word MMIO read-modify-start for AI (`0xcd00_6c00`), which also overwrites `r4` and `r0`.
pub(super) fn ai_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = c.gpr[4] & (0x8000_0000 >> 8);
    let reg = m.read_u32(0xcd00_6c00).unwrap() & 0xffff_ffd3;
    c.gpr[4] = 0xcd00_0000;
    c.gpr[0] = 0xffff_ffd3;
    c.gpr[5] = reg;
    branch(c, (bits as i32).cmp(&0), bits != 0, 0x801b_13a8, 24)
}

// Word MMIO read-modify-start for EXI0/EXI1 (`li r0, MASK; and r5, r5, r0`).
pub(super) fn exi_begin<const BIT: u32, const ADDR: u32, const MASK: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bits = c.gpr[4] & (0x8000_0000 >> BIT);
    let reg = m.read_u32(ADDR).unwrap() & MASK;
    c.gpr[0] = MASK;
    c.gpr[5] = reg;
    branch(c, (bits as i32).cmp(&0), bits != 0, c.pc + 28, 24)
}

// Word MMIO read-modify-start for EXI2 (`rlwinm r5, r5, 0, 0, 27`, preserves `r0`).
pub(super) fn exi2_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = c.gpr[4] & (0x8000_0000 >> 15);
    let reg = m.read_u32(0xcd00_6828).unwrap() & 0xffff_fff0;
    c.gpr[0] = bits;
    c.gpr[5] = reg;
    branch(c, (bits as i32).cmp(&0), bits != 0, 0x801b_1458, 20)
}

// Optional `ori r5, r5, ORI` + `lis r4, BASE` + `rlwinm r3, r3, 0, ...` + `sth` + `blr`.
pub(super) fn write_half<const ORI: u32, const ADDR: u32, const CLEAR: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    if ORI != 0 {
        c.gpr[5] |= ORI;
    }
    m.write_u16(ADDR, c.gpr[5] as u16).unwrap();
    c.gpr[4] = ADDR & 0xffff_0000;
    c.gpr[3] &= CLEAR;
    Some(c.lr & !3)
}

// Optional `ori r5, r5, ORI` + `lis r4, BASE` + `rlwinm r3, r3, 0, ...` + `stw` + `blr`.
pub(super) fn write_word<const ORI: u32, const ADDR: u32, const CLEAR: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    if ORI != 0 {
        c.gpr[5] |= ORI;
    }
    m.write_u32(ADDR, c.gpr[5]).unwrap();
    c.gpr[4] = ADDR & 0xffff_0000;
    c.gpr[3] &= CLEAR;
    Some(c.lr & !3)
}

pub(super) fn mask_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn update_mask<const MASK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let m0 = word(m, MASK0)?;
    let m1 = word(m, MASK1)?;
    let both = m0 | m1;
    let changed = if MASK {
        c.gpr[31] & !both
    } else {
        c.gpr[31] & both
    };
    let next = if MASK {
        c.gpr[31] | m0
    } else {
        m0 & !c.gpr[31]
    };
    m.write_u32(MASK0, next).unwrap();
    c.gpr[4] = 0x8000_0000;
    c.gpr[30] = c.gpr[3];
    c.gpr[29] = m0;
    c.gpr[5] = m1;
    c.gpr[0] = both;
    c.gpr[3] = changed;
    c.gpr[31] = next | m1;
    Some(if MASK { 0x801b_1560 } else { 0x801b_15e0 })
}

pub(super) fn unmask_apply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    call(c, 0x801b_12b0, 0x801b_15e0)
}

pub(super) fn mask_restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 8)
}

pub(super) fn mask_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    let prev = c.gpr[29];
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = prev;
    Some(next)
}
