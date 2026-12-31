//! Sound static initializers, voice driver loop and channel update blocks.
use super::super::wpad::call;
use super::super::{branch, byte, push, word, Cpu, Mem};
use super::word_after;

pub(super) fn sinit_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(0x8037_8070, 1)?;
    push::<16, 30>(c, m)?;
    c.gpr[31] = 0x8038_0000;
    let v = byte(m, 0x8037_8070).unwrap() as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8019_0f50, 36)
}

pub(super) fn init_ctor<const REG: usize, const ADDR: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0x8038_0000;
    c.gpr[3] = ADDR;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn register_dtor<const BASE: usize, const OFF: u32, const DTOR: u32, const NODE: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[BASE].wrapping_sub(OFF);
    c.gpr[4] = DTOR;
    c.gpr[5] = NODE;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn sinit_second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31].wrapping_sub(0x7f90);
    m.ram(dst, 1)?;
    m.ram(0x8037_8071, 1)?;
    m.write_u8(dst, 1).unwrap();
    c.gpr[30] = 0x8038_0000;
    let v = byte(m, 0x8037_8071).unwrap() as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8019_0f8c, 24)
}

pub(super) fn sinit_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[30].wrapping_sub(0x7f8f);
    let sp = c.gpr[1];
    m.ram(dst, 1)?;
    m.ram(sp.wrapping_add(8), 8)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u8(dst, 1).unwrap();
    let saved = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(8)).unwrap();
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(saved & !3)
}

pub(super) fn voice_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    m.ram(sp, 4)?;
    m.ram(sp.wrapping_add(20), 12)?;
    m.ram(0x8037_8730, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(28), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(24), c.gpr[30]).unwrap();
    m.write_u32(sp.wrapping_add(20), c.gpr[29]).unwrap();
    c.gpr[1] = sp;
    c.gpr[6] = 0x8037_8078;
    let v = word(m, 0x8037_8730).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_2804, 36)
}

pub(super) fn voice_probe<const INIT: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r7 = if INIT { 0 } else { c.gpr[7] };
    let base = word(m, c.gpr[6].wrapping_add(0x74))?;
    let ea = base.wrapping_add(r7);
    let val = word(m, ea)?;
    if INIT {
        c.gpr[3] = 0x2aab_0000;
        c.gpr[4] = 0x8032_c940;
        c.gpr[5] = 0x0001_0000;
        c.gpr[7] = 0;
        c.gpr[0] = 0;
        c.ctr = 16;
    }
    c.gpr[10] = ea;
    c.gpr[9] = 0;
    c.gpr[11] = val;
    c.gpr[8] = 0;
    branch(
        c,
        (val as i32).cmp(&0),
        val == 0,
        0x8019_27fc,
        if INIT { 60 } else { 24 },
    )
}

pub(super) fn voice_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = c.gpr[7].wrapping_add(100);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8019_1d68 } else { 0x8019_2804 })
}

pub(super) fn voice_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(20), 12)?;
    c.gpr[31] = word(m, sp.wrapping_add(28)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(24)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[1] = sp.wrapping_add(32);
    Some(c.lr & !3)
}

pub(super) fn update_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(0x8037_8c00, 4)?;
    push::<16, 31>(c, m)?;
    c.gpr[3] = 0x8038_0000;
    let v = word(m, 0x8037_8c00).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_2ac8, 32)
}

pub(super) fn update_first(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0;
    c.gpr[3] = 0;
    call(c, 0x8019_3f00, 0x8019_2a9c)
}

pub(super) fn update_step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[31].wrapping_add(1);
    c.gpr[31] = v;
    branch(c, (v as i32).cmp(&16), (v as i32) < 16, 0x8019_2a94, 12)
}

pub(super) fn update_list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, 0x8037_8738)?;
    c.gpr[3] = 0x8038_0000;
    c.gpr[31] = v;
    Some(0x8019_2ac0)
}

pub(super) fn channel_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    m.ram(sp, 24)?;
    let t = top.to_be_bytes();
    let lr = c.lr.to_be_bytes();
    let r31 = c.gpr[31].to_be_bytes();
    let r30 = c.gpr[30].to_be_bytes();
    let writes = [
        (sp, &t[..]),
        (top.wrapping_add(4), &lr[..]),
        (top.wrapping_sub(4), &r31[..]),
        (top.wrapping_sub(8), &r30[..]),
    ];
    let off = (c.gpr[3] as i32).wrapping_mul(76) as u32;
    let base = word_after(m, 0x8037_873c, &writes)?;
    let entry = base.wrapping_add(off);
    m.ram(entry.wrapping_add(8), 4)?;
    push::<16, 30>(c, m)?;
    let v = word(m, entry.wrapping_add(8)).unwrap();
    c.gpr[4] = 0x8038_0000;
    c.gpr[0] = off;
    c.gpr[3] = base;
    c.gpr[30] = entry;
    c.gpr[31] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_3fd8, 48)
}

pub(super) fn list_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(0x8037_8c08, 8)?;
    push::<32, 28>(c, m)?;
    let r0 = word(m, 0x8037_8c0c).unwrap();
    let r30 = word(m, 0x8037_8c08).unwrap();
    c.gpr[3] = 0x8038_0000;
    c.gpr[4] = 0x8038_0000;
    c.gpr[0] = r0;
    c.gpr[30] = r30;
    branch(c, (r0 as i32).cmp(&0), r0 != 0, 0x8019_4600, 52)
}
