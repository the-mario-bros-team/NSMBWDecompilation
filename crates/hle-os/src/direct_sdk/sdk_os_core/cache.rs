//! Data/instruction cache range operations and locked-cache setup/DMA (`0x801a_c4d0..0x801a_c770`).

use super::*;
use guest_cpu::{MSR_FP_FORCE, SPR_HID2};

const SPR_DMAU: usize = 922;
const SPR_DMAL: usize = 923;

pub(super) fn check_len(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[4];
    branch(c, n.cmp(&0), n == 0, c.lr & !3, 8)
}

pub(super) fn range_setup<const ZERO: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    if ZERO {
        m.ram_mut(addr & !31, 32)?.fill(0);
    }
    let align = addr & 31;
    let count = c.gpr[4].wrapping_add(align).wrapping_add(31) >> 5;
    let ctr = count.wrapping_sub(1);
    c.gpr[5] = align;
    c.gpr[4] = count;
    c.gpr[3] = addr.wrapping_add(32);
    c.ctr = ctr;
    Some(if ctr != 0 { c.pc + 20 } else { c.pc + 32 })
}

pub(super) fn range_step<const ZERO: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    if ZERO {
        m.ram_mut(addr & !31, 32)?.fill(0);
    }
    let ctr = c.ctr.wrapping_sub(1);
    c.gpr[3] = addr.wrapping_add(32);
    c.ctr = ctr;
    Some(if ctr != 0 { c.pc } else { c.pc + 12 })
}

pub(super) fn sync_isync(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    Some(c.pc + 8)
}

pub(super) fn lc_enable_flush_start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let msr = (c.msr & !MSR_FP_FORCE) | 0x1000;
    c.gpr[5] = msr;
    c.msr = msr;
    c.gpr[3] = 0x8000_0020;
    c.gpr[4] = 1024;
    c.ctr = 1023;
    Some(0x801a_c5e8)
}

pub(super) fn lc_enable_flush_step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(32);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801a_c5e8 } else { 0x801a_c5f8 })
}

pub(super) fn lc_enable_bat(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let hid2 = c.spr[SPR_HID2] | 0x100f_0000;
    c.gpr[4] = hid2;
    c.spr[SPR_HID2] = hid2;
    c.spr[543] = 0xe000_0002;
    c.spr[542] = 0xe000_01fe;
    c.gpr[3] = 0xe000_01fe;
    Some(0x801a_c64c)
}

pub(super) fn lc_zero_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram_mut(0xe000_0000, 32)?.fill(0);
    c.gpr[3] = 0xe000_0020;
    c.gpr[6] = 0;
    c.ctr = 511;
    Some(0x801a_c65c)
}

pub(super) fn lc_zero_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ea = c.gpr[6].wrapping_add(c.gpr[3]);
    m.ram_mut(ea & !31, 32)?.fill(0);
    let ctr = c.ctr.wrapping_sub(1);
    c.gpr[3] = c.gpr[3].wrapping_add(32);
    c.ctr = ctr;
    Some(if ctr != 0 { 0x801a_c65c } else { 0x801a_c668 })
}

pub(super) fn nops_return(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    Some(c.lr & !3)
}

pub(super) fn lc_enable_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    call(c, 0x801b_1140, c.pc + 20)
}

pub(super) fn lc_enable_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    call(c, 0x801a_c5d0, c.pc + 8)
}

pub(super) fn lc_blocks<const LOAD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = c.gpr[5];
    let (main_reg, cache_val, flags) = if LOAD {
        (c.gpr[4] & 0x1fff_ffff, c.gpr[3], 0x12)
    } else {
        (c.gpr[3] & 0x1fff_ffff, c.gpr[4], 0x02)
    };
    let dmau = ((count >> 2) & 0x1f) | main_reg;
    let dmal = ((count & 3) << 2) | cache_val | flags;
    let lines = match ((dmau & 0x1f) << 2) | ((dmal >> 2) & 3) {
        0 => 128,
        n => n,
    };
    let len = lines as usize * 32;
    let (main, cache) = (dmau & !0x1f, dmal & !0x1f);
    let (src, dst) = if dmal & 0x10 != 0 {
        (main, cache)
    } else {
        (cache, main)
    };
    // Validate both ranges before mutating registers or copying RAM.
    m.ram(src, len)?;
    m.ram(dst, len)?;
    let data = m.ram(src, len).unwrap().to_vec();
    m.ram_mut(dst, len).unwrap().copy_from_slice(&data);
    if LOAD {
        c.gpr[4] = main_reg;
    } else {
        c.gpr[3] = main_reg;
    }
    c.gpr[6] = dmal;
    c.spr[SPR_DMAU] = dmau;
    c.spr[SPR_DMAL] = dmal & !2;
    Some(c.lr & !3)
}
