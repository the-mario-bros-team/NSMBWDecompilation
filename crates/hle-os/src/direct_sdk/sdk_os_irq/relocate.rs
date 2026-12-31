//! Checked E1 `OSSetStringTable` and REL `Relocate` (`0x801b_1950..0x801b_1c24`).

use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, byte, store, word, Cpu, Mem};

pub(super) fn set_string_table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, 0x8000_30d0, c.gpr[3])?;
    c.gpr[4] = 0x8000_0000;
    Some(c.lr & !3)
}

pub(super) fn check_lhs(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let lhs = c.gpr[3] as i32;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    branch(c, lhs.cmp(&0), lhs == 0, 0x801b_198c, 16)
}

pub(super) fn load_lhs_id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = word(m, c.gpr[3])?;
    Some(0x801b_1990)
}

pub(super) fn init_imp_loop<const ZERO_ID: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let imp = word(m, c.gpr[4].wrapping_add(0x28))?;
    let len = word(m, c.gpr[4].wrapping_add(0x2c))?;
    let end = imp.wrapping_add(len);
    let count = end.wrapping_add(7).wrapping_sub(imp) >> 3;
    if ZERO_ID {
        c.gpr[31] = 0;
    }
    c.gpr[24] = imp;
    c.gpr[3] = end;
    c.gpr[0] = count;
    c.ctr = count;
    branch(
        c,
        imp.cmp(&end),
        imp >= end,
        0x801b_19cc,
        if ZERO_ID { 40 } else { 36 },
    )
}

pub(super) fn check_imp<const NOP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = word(m, c.gpr[24])?;
    c.gpr[0] = id;
    branch(
        c,
        id.cmp(&c.gpr[31]),
        id == c.gpr[31],
        0x801b_19d4,
        if NOP { 16 } else { 12 },
    )
}

pub(super) fn next_imp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[24] = c.gpr[24].wrapping_add(8);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_19b8 } else { 0x801b_19cc })
}

pub(super) fn call_hook<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[27];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn enter_rel_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[30] = word(m, c.gpr[24].wrapping_add(4))?;
    c.gpr[29] = 0;
    c.gpr[25] = 0x8033_0000;
    Some(0x801b_1bc8)
}

pub(super) fn advance_target(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = u32::from(half(m, c.gpr[30])?);
    let id = c.gpr[31] as i32;
    c.gpr[0] = off;
    c.gpr[28] = c.gpr[28].wrapping_add(off);
    branch(c, id.cmp(&0), id == 0, 0x801b_1a18, 16)
}

pub(super) fn load_section(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sec = byte(m, c.gpr[30].wrapping_add(3))?;
    let table = word(m, c.gpr[26].wrapping_add(0x10))?;
    let entry = word(m, table.wrapping_add(sec << 3))?;
    c.gpr[0] = entry;
    c.gpr[3] = entry & !1;
    Some(0x801b_1a1c)
}

pub(super) fn check_kind_eq<const ZERO_R3: bool, const IMM: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    if ZERO_R3 {
        c.gpr[3] = 0;
    }
    let kind = c.gpr[4] as i32;
    branch(
        c,
        kind.cmp(&IMM),
        kind == IMM,
        TARGET,
        if ZERO_R3 { 12 } else { 8 },
    )
}

pub(super) fn check_kind_ge(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[4] as i32;
    branch(c, kind.cmp(&203), kind >= 203, 0x801b_1bb8, 8)
}

pub(super) fn apply_addr32(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = c.gpr[3].wrapping_add(word(m, c.gpr[30].wrapping_add(4))?);
    store(m, c.gpr[28], val)?;
    c.gpr[0] = val;
    Some(0x801b_1bc4)
}

pub(super) fn apply_addr16_lo(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = c.gpr[3].wrapping_add(word(m, c.gpr[30].wrapping_add(4))?);
    m.ram(c.gpr[28], 2)?;
    m.write_u16(c.gpr[28], val as u16).unwrap();
    c.gpr[0] = val;
    Some(0x801b_1bc4)
}

pub(super) fn apply_addr16_ha(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = c.gpr[3].wrapping_add(word(m, c.gpr[30].wrapping_add(4))?);
    m.ram(c.gpr[28], 2)?;
    let hi = val >> 16;
    let ha = hi.wrapping_add((val >> 15) & 1);
    m.write_u16(c.gpr[28], ha as u16).unwrap();
    c.gpr[3] = hi;
    c.gpr[0] = ha;
    Some(0x801b_1bc4)
}

pub(super) fn apply_rel24(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addend = word(m, c.gpr[30].wrapping_add(4))?;
    let insn = word(m, c.gpr[28])?;
    let delta = c.gpr[3].wrapping_add(addend).wrapping_sub(c.gpr[28]);
    let patched = (insn & 0xfc00_0003) | (delta & 0x03ff_fffc);
    m.write_u32(c.gpr[28], patched).unwrap();
    c.gpr[4] = insn;
    c.gpr[3] = delta;
    c.gpr[0] = patched;
    Some(0x801b_1bc4)
}

pub(super) fn select_section(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sec = byte(m, c.gpr[30].wrapping_add(3))?;
    let table = word(m, c.gpr[27].wrapping_add(0x10))?;
    let slot = table.wrapping_add(sec << 3);
    let entry = word(m, slot)?;
    let prev = c.gpr[29] as i32;
    c.gpr[3] = table;
    c.gpr[23] = slot;
    c.gpr[0] = entry;
    c.gpr[28] = entry & !1;
    branch(c, prev.cmp(&0), prev == 0, 0x801b_1b9c, 32)
}

pub(super) fn flush_section(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = word(m, c.gpr[29])?;
    let size = word(m, c.gpr[29].wrapping_add(4))?;
    let addr = off & !1;
    c.gpr[0] = off;
    c.gpr[4] = size;
    c.gpr[24] = addr;
    c.gpr[3] = addr;
    call(c, 0x801a_c470, 0x801b_1b90)
}

pub(super) fn invalidate_section(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = word(m, c.gpr[29].wrapping_add(4))?;
    c.gpr[3] = c.gpr[24];
    call(c, 0x801a_c560, 0x801b_1b9c)
}

pub(super) fn check_exec(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let exec = word(m, c.gpr[23])? & 1;
    c.gpr[0] = exec;
    branch(c, (exec as i32).cmp(&0), exec == 0, 0x801b_1bb0, 12)
}

pub(super) fn mark_exec<const SET: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = if SET { c.gpr[23] } else { 0 };
    Some(0x801b_1bc4)
}

pub(super) fn next_rel<const STEP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = if STEP {
        c.gpr[30].wrapping_add(8)
    } else {
        c.gpr[30]
    };
    let kind = byte(m, p.wrapping_add(2))?;
    c.gpr[30] = p;
    c.gpr[4] = kind;
    branch(
        c,
        kind.cmp(&0xcb),
        kind != 0xcb,
        0x801b_19f0,
        if STEP { 16 } else { 12 },
    )
}

pub(super) fn check_tail_flush(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let prev = c.gpr[29] as i32;
    branch(c, prev.cmp(&0), prev == 0, 0x801b_1bfc, 8)
}

pub(super) fn leave_ok(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb0, 0x801b_1c14)
}
