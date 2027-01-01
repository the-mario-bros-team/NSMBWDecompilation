//! MSL `parse_format` and printf default handler (`0x802d_f4a8..0x802d_fa74`).

use super::super::transport::half;
use super::{branch, byte, compare, put, store, word, Cpu, Mem};
use std::cmp::Ordering;

pub(super) fn set_default_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const HANDLER: u32 = 0x802d_d990;
    store(m, c.gpr[13].wrapping_add(0xffff_b978), HANDLER)?;
    c.gpr[3] = HANDLER;
    Some(c.lr & !3)
}

pub(super) fn parse_format_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x30);
    let src = c.gpr[3].wrapping_add(1);
    m.ram(sp, 0x38)?;
    m.ram(src, 1)?;
    // Perform stwu before lbz so stack/format overlap matches single steps.
    m.write_u32(sp, top).unwrap();
    let ch = byte(m, src).unwrap() as i8 as i32;
    m.write_u32(sp.wrapping_add(0x34), c.lr).unwrap();
    m.write_u32(sp.wrapping_add(0x2c), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(0x28), c.gpr[30]).unwrap();
    m.write_u32(sp.wrapping_add(0x24), c.gpr[29]).unwrap();
    m.write_u8(sp.wrapping_add(0x8), 1).unwrap();
    m.write_u8(sp.wrapping_add(0x9), 0).unwrap();
    m.write_u8(sp.wrapping_add(0xa), 0).unwrap();
    m.write_u8(sp.wrapping_add(0xb), 0).unwrap();
    m.write_u8(sp.wrapping_add(0xc), 0).unwrap();
    m.write_u32(sp.wrapping_add(0x10), 0).unwrap();
    m.write_u32(sp.wrapping_add(0x14), 0).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.gpr[7] = 0;
    c.gpr[8] = 1;
    c.gpr[6] = ch as u32;
    c.gpr[31] = src;
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    branch(c, ch.cmp(&37), ch != 37, 0x802d_f534, 88)
}

pub(super) fn flag_minus(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ch = c.gpr[6] as i32;
    c.gpr[0] = 2;
    c.gpr[4] = 1;
    branch(c, ch.cmp(&45), ch == 45, 0x802d_f568, 16)
}

pub(super) fn load_ctype_table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const LOCALE: u32 = 0x8035_0e30;
    let ctype = word(m, LOCALE + 0x38)?;
    c.gpr[3] = LOCALE;
    c.gpr[4] = ctype;
    Some(0x802d_f62c)
}

pub(super) fn check_ascii_range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ord = c.gpr[6].cmp(&0xff);
    c.gpr[0] = 1;
    branch(c, ord, ord.is_gt(), 0x802d_f63c, 12)
}

pub(super) fn ascii_in_range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    compare(c, Ordering::Equal);
    Some(0x802d_f64c)
}

pub(super) fn check_isdigit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = word(m, c.gpr[4].wrapping_add(8))?;
    let off = c.gpr[6].wrapping_shl(1);
    let bit = u32::from(half(m, table.wrapping_add(off))?) & 8;
    c.gpr[3] = table;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x802d_f610, 24)
}

pub(super) fn check_width_limit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let width = word(m, c.gpr[1].wrapping_add(0x10))?;
    c.gpr[7] = width;
    let ord = (width as i32).cmp(&509);
    branch(c, ord, !ord.is_gt(), 0x802d_f69c, 12)
}

pub(super) fn precision_dot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[31].wrapping_add(1);
    let ch = byte(m, next)? as i8 as i32;
    put(m, c.gpr[1].wrapping_add(0xa), 1)?;
    c.gpr[31] = next;
    c.gpr[6] = ch as u32;
    c.gpr[0] = 1;
    branch(c, ch.cmp(&42), ch != 42, 0x802d_f6ec, 24)
}

pub(super) fn store_star_precision(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prec = word(m, c.gpr[3])?;
    store(m, c.gpr[1].wrapping_add(0x14), prec)?;
    c.gpr[0] = prec;
    let ord = (prec as i32).cmp(&0);
    branch(c, ord, !ord.is_lt(), 0x802d_f6e0, 16)
}

pub(super) fn advance_after_star(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[31].wrapping_add(1);
    let ch = byte(m, next)? as i8 as i32 as u32;
    c.gpr[31] = next;
    c.gpr[6] = ch;
    Some(0x802d_f750)
}

pub(super) fn length_mod_h(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ch = c.gpr[6] as i32;
    c.gpr[4] = 1;
    branch(c, ch.cmp(&104), ch == 104, 0x802d_f788, 12)
}

pub(super) fn specifier_range(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = c.gpr[6];
    let idx = ch.wrapping_sub(65);
    put(m, c.gpr[1].wrapping_add(0xd), ch)?;
    c.gpr[0] = idx;
    let ord = idx.cmp(&0x37);
    branch(c, ord, ord.is_gt(), 0x802d_fa2c, 16)
}

pub(super) fn specifier_switch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const JUMP_TABLE: u32 = 0x8035_0e78;
    let off = c.gpr[0].wrapping_shl(2);
    let target = word(m, JUMP_TABLE.wrapping_add(off))?;
    c.gpr[0] = off;
    c.gpr[3] = target;
    c.ctr = target;
    Some(target & !3)
}

pub(super) fn default_precision_one(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[1].wrapping_add(0x14), 1)?;
    c.gpr[0] = 1;
    Some(0x802d_fa34)
}

pub(super) fn parse_format_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let dst = c.gpr[30];
    let w6 = word(m, sp.wrapping_add(0x8))?;
    let w5 = word(m, sp.wrapping_add(0xc))?;
    let w4 = word(m, sp.wrapping_add(0x10))?;
    let w0 = word(m, sp.wrapping_add(0x14))?;
    m.ram(dst, 4)?;
    m.ram(dst.wrapping_add(4), 4)?;
    m.ram(dst.wrapping_add(8), 4)?;
    m.ram(dst.wrapping_add(0xc), 4)?;
    m.ram(sp.wrapping_add(0x24), 4)?;
    m.ram(sp.wrapping_add(0x28), 4)?;
    m.ram(sp.wrapping_add(0x2c), 4)?;
    m.ram(sp.wrapping_add(0x34), 4)?;
    m.write_u32(dst, w6).unwrap();
    m.write_u32(dst.wrapping_add(4), w5).unwrap();
    m.write_u32(dst.wrapping_add(8), w4).unwrap();
    m.write_u32(dst.wrapping_add(0xc), w0).unwrap();
    let lr = word(m, sp.wrapping_add(0x34)).unwrap();
    let r31 = word(m, sp.wrapping_add(0x2c)).unwrap();
    let r30 = word(m, sp.wrapping_add(0x28)).unwrap();
    let r29 = word(m, sp.wrapping_add(0x24)).unwrap();
    c.gpr[3] = c.gpr[31].wrapping_add(1);
    c.gpr[6] = w6;
    c.gpr[5] = w5;
    c.gpr[4] = w4;
    c.gpr[0] = lr;
    c.gpr[31] = r31;
    c.gpr[30] = r30;
    c.gpr[29] = r29;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(48);
    Some(lr & !3)
}
