//! WPAD sensor records use an eight-bit sum with a 0x55 bias.
//! Retain both loop counters, including the short tail on the second pass.
use super::{compare, word, Cpu, Mem};

pub(super) fn start<const FIRST: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if FIRST {
        c.gpr[15] = 0;
        c.gpr[20] = 0x8000_0000;
    }
    let attempt = c.gpr[15] & 255;
    let start = attempt * 11;
    c.gpr[0] = attempt;
    c.gpr[16] = start;
    c.gpr[3..6].copy_from_slice(&[0, start, start + 10]);
    compare(c, start.cmp(&(start + 10)));
    Some(0x801e_5728)
}

pub(super) fn axes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[28].wrapping_add(0x8e0))?;
    c.gpr[0] = flag;
    c.gpr[3] = 0;
    c.gpr[15] = 0;
    c.gpr[16] = 0;
    c.gpr[26] = 0x8000_0000;
    compare(c, (flag as i32).cmp(&0));
    Some(c.pc + if flag == 0 { 32 } else { 36 })
}

pub(super) fn axis_start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let start = c.gpr[15].wrapping_add(22);
    let end = start.wrapping_add(9);
    c.gpr[15] = start;
    c.gpr[4] = start;
    c.gpr[5] = end;
    let order = (start as i32).cmp(&(end as i32));
    compare(c, order);
    Some(c.pc + if order.is_lt() { 20 } else { 320 })
}

pub(super) fn range<const START: usize, const EXTRA: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = c.gpr[START].wrapping_add(EXTRA);
    c.gpr[7..11].fill(0);
    Some(c.pc + if c.cr_field(0) & 4 != 0 { 40 } else { 24 })
}

pub(super) fn bound<const VALUE: usize, const BASE: usize>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let limit = c.gpr[BASE].wrapping_sub(2);
    c.gpr[0] = limit;
    let order = (c.gpr[VALUE] as i32).cmp(&(limit as i32));
    compare(c, order);
    Some(c.pc + if order.is_gt() { 16 } else { 12 })
}

pub(super) fn flag<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[R] = 1;
    compare(c, 1.cmp(&0));
    Some(c.pc + 12)
}

pub(super) fn edge<const START: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[START].wrapping_add(0x8000_0000);
    c.gpr[0] = v;
    compare(c, v.cmp(&0));
    Some(c.pc + if v == 0 { 16 } else { 12 })
}

pub(super) fn sign<const START: usize, const LEN: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[START];
    let a = v.wrapping_add(LEN) & 0x8000_0000;
    let b = v.wrapping_neg() & 0x8000_0000;
    c.gpr[0] = b;
    c.gpr[5] = 1;
    c.gpr[8] = a;
    compare(c, (a as i32).cmp(&(b as i32)));
    Some(c.pc + if a != b { 40 } else { 28 })
}

pub(super) fn sign_test(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    test(c, 8)
}

pub(super) fn positive(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    test(c, 5)
}

fn test(c: &mut Cpu, reg: usize) -> Option<u32> {
    let v = c.gpr[reg] as i32;
    compare(c, v.cmp(&0));
    Some(c.pc + if v == 0 { 12 } else { 8 })
}

pub(super) fn groups<const START: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[6].wrapping_add(7).wrapping_sub(c.gpr[START]) >> 3;
    c.gpr[0] = count;
    c.ctr = count;
    let order = (c.gpr[START] as i32).cmp(&(c.gpr[6] as i32));
    compare(c, order);
    Some(c.pc + if order.is_lt() { 24 } else { 100 })
}

pub(super) fn eight(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[27].wrapping_add(c.gpr[4]);
    let data = m.ram(base, 8)?;
    let sum = data.iter().map(|&v| u32::from(v)).sum();
    c.gpr[0] = u32::from(data[7]);
    c.gpr[3] = c.gpr[3].wrapping_add(sum);
    c.gpr[4] = c.gpr[4].wrapping_add(8);
    c.gpr[5] = u32::from(data[6]);
    c.gpr[6] = base;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { c.pc + 76 } else { c.pc })
}

pub(super) fn tail<const START: usize, const LEN: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let end = c.gpr[START].wrapping_add(LEN);
    c.gpr[6] = end;
    c.gpr[5] = c.gpr[27].wrapping_add(c.gpr[4]);
    c.gpr[0] = end.wrapping_sub(c.gpr[4]);
    c.ctr = c.gpr[0];
    let order = (c.gpr[4] as i32).cmp(&(end as i32));
    compare(c, order);
    Some(c.pc + if order.is_lt() { 24 } else { 44 })
}

pub(super) fn byte(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = super::byte(m, c.gpr[5])?;
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[3].wrapping_add(v);
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { c.pc + 20 } else { c.pc })
}

pub(super) fn verify<const START: usize, const DEST: usize, const LEN: u32, const BAD: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let src = c.gpr[27].wrapping_add(c.gpr[START]);
    let expected = super::byte(m, src.wrapping_add(LEN))?;
    let sum = c.gpr[3].wrapping_add(0x55) & 255;
    c.gpr[0] = expected;
    c.gpr[3] = sum;
    c.gpr[DEST] = src;
    compare(c, sum.cmp(&expected));
    Some(if sum == expected { c.pc + 24 } else { BAD })
}

pub(super) fn retry(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let attempt = c.gpr[15].wrapping_add(1);
    c.gpr[15] = attempt;
    compare(c, attempt.cmp(&2));
    Some(if attempt < 2 { 0x801e_570c } else { c.pc + 12 })
}
