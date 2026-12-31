//! Checked E1 OS interrupt enable/disable/restore, handler table and init
//! (`0x801b_1140..0x801b_12b0`).

use super::super::wpad::call;
use super::super::{branch, push, store, word, Cpu, Mem};
use guest_cpu::{MSR_EE, MSR_FP_FORCE};

const HANDLERS_SDA: u32 = 0x4fa8;

pub(super) fn msr_ee<const ENABLE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let msr = c.msr & !MSR_FP_FORCE;
    let next = if ENABLE { msr | MSR_EE } else { msr & !MSR_EE };
    c.msr = next;
    c.gpr[4] = next;
    c.gpr[3] = (msr >> 15) & 1;
    Some(c.lr & !3)
}

pub(super) fn restore_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let enable = c.gpr[3] as i32;
    c.gpr[4] = c.msr & !MSR_FP_FORCE;
    branch(c, enable.cmp(&0), enable == 0, 0x801b_1194, 12)
}

pub(super) fn restore_set(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[4] | MSR_EE;
    Some(0x801b_1198)
}

pub(super) fn restore_apply<const CLEAR: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if CLEAR {
        c.gpr[5] = c.gpr[4] & !MSR_EE;
    }
    c.msr = c.gpr[5];
    c.gpr[3] = (c.gpr[4] >> 15) & 1;
    Some(c.lr & !3)
}

pub(super) fn set_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = word(m, c.gpr[13].wrapping_sub(HANDLERS_SDA))?;
    let off = c.gpr[3] << 2;
    let slot = table.wrapping_add(off);
    let old = word(m, slot)?;
    store(m, slot, c.gpr[4])?;
    c.gpr[5] = table;
    c.gpr[0] = off;
    c.gpr[3] = old;
    Some(c.lr & !3)
}

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13].wrapping_sub(HANDLERS_SDA);
    m.ram(sda, 4)?;
    push::<32, 29>(c, m)?;
    m.write_u32(sda, 0x8000_3040).unwrap();
    c.gpr[31] = 0x8000_0000;
    c.gpr[3] = 0x8000_3040;
    c.gpr[4] = 0;
    c.gpr[5] = 128;
    call(c, 0x8000_46b4, 0x801b_1210)
}

pub(super) fn init_hw(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a0 = c.gpr[31].wrapping_add(0xc4);
    let a1 = c.gpr[31].wrapping_add(0xc8);
    m.ram(a0, 4)?;
    m.ram(a1, 4)?;
    m.write_u32(a0, 0).unwrap();
    m.write_u32(a1, 0).unwrap();
    m.write_u32(0xcc00_3004, 0xf0).unwrap();
    m.write_u32(0xcd00_0034, 0x4000_0000).unwrap();
    c.gpr[0] = 0x4000_0000;
    c.gpr[3] = 0xcd00_0000;
    c.gpr[4] = 0xcc00_0000;
    c.gpr[5] = 0xf0;
    c.gpr[30] = 0xffff_fff0;
    call(c, 0x801b_1140, 0x801b_123c)
}

pub(super) fn init_masks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a0 = c.gpr[31].wrapping_add(0xc4);
    let a1 = c.gpr[31].wrapping_add(0xc8);
    let m0 = word(m, a0)?;
    let m1 = word(m, a1)?;
    let merged = c.gpr[30] | m0;
    let inv = !(m0 | m1);
    m.write_u32(a0, merged).unwrap();
    c.gpr[29] = c.gpr[3];
    c.gpr[4] = m1;
    c.gpr[0] = inv;
    c.gpr[3] = inv & 0xffff_fff0;
    c.gpr[30] = merged | m1;
    Some(0x801b_1268)
}

pub(super) fn init_apply_mask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30];
    call(c, 0x801b_12b0, 0x801b_1268)
}

pub(super) fn init_restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, 0x801b_1180, 0x801b_1278)
}

pub(super) fn init_exception(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 4;
    c.gpr[4] = 0x801b_18c0;
    call(c, 0x801a_b020, 0x801b_1288)
}
