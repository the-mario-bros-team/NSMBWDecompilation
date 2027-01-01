//! Checked E1 MSL byte strings and 16-bit `wcscmp` and `wcsncpy` steps.

use super::super::transport::half;
use super::{branch, byte, put, word, Cpu, Mem};
use guest_cpu::XER_CA;

fn addic_dot_neg1<const REG: usize>(c: &mut Cpu) -> u32 {
    let old = c.gpr[REG];
    let next = old.wrapping_sub(1);
    c.gpr[REG] = next;
    if old != 0 {
        c.xer |= XER_CA;
    } else {
        c.xer &= !XER_CA;
    }
    next
}

pub(super) fn strcpy_align(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[3] & 3;
    let b = c.gpr[4] & 3;
    c.gpr[0] = a;
    c.gpr[5] = b;
    c.gpr[7] = c.gpr[3];
    branch(c, a.cmp(&b), a != b, 0x802e_19d4, 20)
}

pub(super) fn strcpy_word_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let w = word(m, c.gpr[4])?;
    let r6 = w.wrapping_sub(0x0101_0101) & !w;
    let r0 = r6 & 0x8080_8080;
    c.gpr[8] = w;
    c.gpr[5] = 0x8080_8080;
    c.gpr[6] = r6;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 != 0, 0x802e_19d4, 32)
}

pub(super) fn strcpy_word_loop<const PRE_SUB: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = if PRE_SUB {
        c.gpr[7]
    } else {
        c.gpr[7].wrapping_add(4)
    };
    let src = c.gpr[4].wrapping_add(4);
    m.ram(dst, 4)?;
    m.ram(src, 4)?;
    m.write_u32(dst, c.gpr[8]).unwrap();
    let w = word(m, src).unwrap();
    let r6 = w.wrapping_sub(0x0101_0101) & !w;
    let r0 = r6 & c.gpr[5];
    c.gpr[7] = dst;
    c.gpr[4] = src;
    c.gpr[8] = w;
    c.gpr[6] = r6;
    c.gpr[0] = r0;
    let next = if PRE_SUB { 32 } else { 28 };
    branch(c, (r0 as i32).cmp(&0), r0 == 0, 0x802e_19b4, next)
}

pub(super) fn strcpy_tail_first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[7].wrapping_add(4);
    strcpy_byte(c, m, dst, 20)
}

pub(super) fn strcpy_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    strcpy_byte(c, m, c.gpr[7], 16)
}

fn strcpy_byte(c: &mut Cpu, m: &mut Mem, dst: u32, next: u32) -> Option<u32> {
    let b = byte(m, c.gpr[4])?;
    put(m, dst, b)?;
    c.gpr[7] = dst;
    c.gpr[0] = b;
    branch(c, (b as i32).cmp(&0), b == 0, c.lr & !3, next)
}

pub(super) fn copy_byte_loop<const DST_REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let src = c.gpr[4].wrapping_add(1);
    let dst = c.gpr[DST_REG].wrapping_add(1);
    copy_byte::<DST_REG, TARGET>(c, m, src, dst, 16)
}

fn copy_byte<const DST_REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
    src: u32,
    dst: u32,
    next: u32,
) -> Option<u32> {
    let b = byte(m, src)?;
    put(m, dst, b)?;
    c.gpr[4] = src;
    c.gpr[DST_REG] = dst;
    c.gpr[0] = b;
    branch(c, (b as i32).cmp(&0), b != 0, TARGET, next)
}

pub(super) fn strcat_scan<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = if FIRST {
        c.gpr[3]
    } else {
        c.gpr[5].wrapping_add(1)
    };
    let b = byte(m, dst)?;
    if FIRST {
        c.gpr[4] = c.gpr[4].wrapping_sub(1);
    }
    c.gpr[0] = b;
    c.gpr[5] = dst;
    branch(
        c,
        b.cmp(&0),
        b != 0,
        0x802e_1a44,
        if FIRST { 20 } else { 12 },
    )
}

pub(super) fn strcat_append(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    copy_byte::<5, 0x802e_1a54>(c, m, c.gpr[4].wrapping_add(1), c.gpr[5], 20)
}

pub(super) fn strncpy_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_sub(1);
    c.gpr[6] = c.gpr[3].wrapping_sub(1);
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    Some(0x802e_1a30)
}

pub(super) fn strncpy_zero_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    Some(0x802e_1a24)
}

pub(super) fn strncpy_zero_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[6].wrapping_add(1);
    put(m, dst, c.gpr[0])?;
    c.gpr[6] = dst;
    let next = addic_dot_neg1::<5>(c);
    branch(c, (next as i32).cmp(&0), next != 0, 0x802e_1a20, 12)
}

pub(super) fn dec_loop<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let next = addic_dot_neg1::<REG>(c);
    branch(c, (next as i32).cmp(&0), next != 0, TARGET, 8)
}

pub(super) fn strcmp_byte_at(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = byte(m, c.gpr[3])?;
    let b = byte(m, c.gpr[4])?;
    let diff = a.wrapping_sub(b);
    c.gpr[5] = a;
    c.gpr[0] = diff;
    branch(c, (diff as i32).cmp(&0), diff == 0, c.pc + 24, 16)
}

pub(super) fn ret_r0(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[0];
    Some(c.lr & !3)
}

pub(super) fn strcmp_align(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[4] & 3;
    let b = c.gpr[3] & 3;
    c.gpr[0] = a;
    c.gpr[6] = b;
    branch(c, a.cmp(&b), a != b, 0x802e_1b98, 16)
}

pub(super) fn strcmp_align_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rem = 3u32.wrapping_sub(c.gpr[6]);
    if c.gpr[6] <= 3 {
        c.xer |= XER_CA;
    } else {
        c.xer &= !XER_CA;
    }
    c.gpr[0] = rem;
    c.ctr = rem;
    branch(c, (rem as i32).cmp(&0), rem == 0, 0x802e_1b30, 16)
}

pub(super) fn strcmp_byte_inc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p3 = c.gpr[3].wrapping_add(1);
    let p4 = c.gpr[4].wrapping_add(1);
    let a = byte(m, p3)?;
    let b = byte(m, p4)?;
    let diff = a.wrapping_sub(b);
    c.gpr[3] = p3;
    c.gpr[4] = p4;
    c.gpr[5] = a;
    c.gpr[0] = diff;
    branch(c, (diff as i32).cmp(&0), diff == 0, c.pc + 24, 16)
}

pub(super) fn strcmp_word_head<const STEP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p3 = if STEP {
        c.gpr[3].wrapping_add(1)
    } else {
        c.gpr[3]
    };
    let p4 = if STEP {
        c.gpr[4].wrapping_add(1)
    } else {
        c.gpr[4]
    };
    let w7 = word(m, p3)?;
    let w8 = word(m, p4)?;
    let r5 = w7.wrapping_sub(0x0101_0101) & !w7;
    let r0 = r5 & 0x8080_8080;
    c.gpr[3] = p3;
    c.gpr[4] = p4;
    c.gpr[7] = w7;
    c.gpr[8] = w8;
    c.gpr[6] = 0x8080_8080;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    let next = if STEP { 44 } else { 36 };
    branch(c, (r0 as i32).cmp(&0), r0 != 0, 0x802e_1b80, next)
}

pub(super) fn strcmp_word_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p3 = c.gpr[3].wrapping_add(4);
    let p4 = c.gpr[4].wrapping_add(4);
    let w7 = word(m, p3)?;
    let w8 = word(m, p4)?;
    let r5 = w7.wrapping_add(0xfeff_0000);
    let r0 = r5.wrapping_sub(257) & c.gpr[6];
    c.gpr[3] = p3;
    c.gpr[4] = p4;
    c.gpr[7] = w7;
    c.gpr[8] = w8;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 != 0, 0x802e_1b80, 24)
}

pub(super) fn strcmp_word_eq(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[7];
    let b = c.gpr[8];
    branch(c, a.cmp(&b), a == b, 0x802e_1b60, 8)
}

pub(super) fn strncmp_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_sub(1);
    c.gpr[4] = c.gpr[4].wrapping_sub(1);
    c.gpr[6] = c.gpr[5].wrapping_add(1);
    Some(0x802e_1c00)
}

pub(super) fn strncmp_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p3 = c.gpr[3].wrapping_add(1);
    let p4 = c.gpr[4].wrapping_add(1);
    let a = byte(m, p3)?;
    let b = byte(m, p4)?;
    c.gpr[3] = p3;
    c.gpr[4] = p4;
    c.gpr[0] = a;
    c.gpr[5] = b;
    branch(c, a.cmp(&b), a == b, 0x802e_1bf8, 16)
}

pub(super) fn strncmp_diff_ret(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[0].wrapping_sub(c.gpr[5]);
    Some(c.lr & !3)
}

pub(super) fn strchr_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_sub(1);
    c.gpr[0] = c.gpr[4] & 0xff;
    Some(0x802e_1c24)
}

pub(super) fn strchr_match(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let a = c.gpr[4];
    let b = c.gpr[0];
    branch(c, a.cmp(&b), a == b, c.lr & !3, 8)
}

pub(super) fn strchr_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3].wrapping_add(1);
    let b = byte(m, p)?;
    c.gpr[3] = p;
    c.gpr[4] = b;
    branch(c, (b as i32).cmp(&0), b != 0, 0x802e_1c1c, 12)
}

pub(super) fn strchr_nul_ret(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&0), v == 0, c.lr & !3, 8)
}

pub(super) fn wide_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_sub(2);
    c.gpr[6] = c.gpr[3].wrapping_sub(2);
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    Some(0x802e_448c)
}

// Only one code unit is committed before the loop can be interrupted.
fn wide_store(c: &mut Cpu, m: &mut Mem, unit: u16) -> Option<()> {
    let dst = c.gpr[6].wrapping_add(2);
    m.ram(dst, 2)?;
    m.write_u16(dst, unit).ok()?;
    c.gpr[6] = dst;
    Some(())
}

pub(super) fn wide_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4].wrapping_add(2);
    let unit = half(m, src)?;
    wide_store(c, m, unit)?;
    c.gpr[0] = unit.into();
    c.gpr[4] = src;
    branch(c, unit.cmp(&0), unit != 0, 0x802e_448c, 16)
}

pub(super) fn wide_zero(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    Some(0x802e_4480)
}

pub(super) fn wide_pad(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    wide_store(c, m, c.gpr[0] as u16)?;
    let n = addic_dot_neg1::<5>(c);
    branch(c, (n as i32).cmp(&0), n != 0, 0x802e_447c, 12)
}

pub(super) fn wide_compare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[3].wrapping_sub(2);
    c.gpr[4] = c.gpr[4].wrapping_sub(2);
    Some(0x802e_44b4)
}

pub(super) fn wide_pair(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let lhs = c.gpr[5].wrapping_add(2);
    let rhs = c.gpr[4].wrapping_add(2);
    let a = half(m, lhs)?;
    let b = half(m, rhs)?;
    c.gpr[5] = lhs;
    c.gpr[4] = rhs;
    c.gpr[3] = a.into();
    c.gpr[0] = b.into();
    branch(c, a.cmp(&b), a == b, 0x802e_44a4, 16)
}

pub(super) fn wide_diff(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_sub(c.gpr[0]);
    Some(c.lr & !3)
}
