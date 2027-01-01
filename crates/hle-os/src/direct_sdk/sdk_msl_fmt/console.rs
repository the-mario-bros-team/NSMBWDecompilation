//! Checked E1 MSL `fwide` and `__write_console` blocks
//! (`0x802e_44f8..0x802e_463c`).

use super::{branch, call, push, store, word, Cpu, Mem};

pub(super) fn fwide_kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[3].wrapping_add(4))?;
    let kind = (mode >> 22) & 7;
    c.gpr[5] = mode;
    c.gpr[0] = kind;
    branch(c, (kind as i32).cmp(&0), kind != 0, 0x802e_4514, 12)
}

pub(super) fn fwide_orient(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let orient = (c.gpr[5] >> 20) & 3;
    c.gpr[0] = orient;
    branch(c, (orient as i32).cmp(&0), orient == 0, 0x802e_4530, 8)
}

pub(super) fn fwide_mode_le(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&0), v <= 0, 0x802e_4548, 8)
}

pub(super) fn fwide_set_narrow(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = (c.gpr[5] & !0x0030_0000) | 0x0010_0000;
    store(m, c.gpr[3].wrapping_add(4), mode)?;
    c.gpr[0] = 1;
    c.gpr[5] = mode;
    Some(0x802e_4568)
}

pub(super) fn fwide_ret_neg1(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = u32::MAX;
    c.gpr[3] = u32::MAX;
    Some(c.lr & !3)
}

pub(super) fn fwide_ret_r4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[4];
    Some(c.lr & !3)
}

pub(super) fn write_console_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = c.gpr[6];
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    call(c, 0x801a_9ee0, 0x802e_45a0)
}

pub(super) fn write_console_flag(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3] & 0x2000_0000;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x802e_4608, 8)
}

pub(super) fn write_console_init_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(0x4690))?;
    c.gpr[0] = v;
    c.gpr[3] = 0;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802e_45d4, 16)
}

pub(super) fn write_console_init_uart(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0xe100;
    call(c, 0x8022_7c70, 0x802e_45c4)
}
