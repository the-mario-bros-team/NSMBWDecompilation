//! MSL `memchr`, `__memrchr` and `memcmp` (`0x802d_f040..0x802d_f0e4`).

use super::{branch, byte, Cpu, Mem};
use guest_cpu::XER_CA;

pub(super) fn memchr_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] &= 0xff;
    c.gpr[3] = c.gpr[3].wrapping_sub(1);
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    Some(0x802d_f05c)
}

pub(super) fn memrchr_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(c.gpr[5]);
    c.gpr[4] &= 0xff;
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    Some(0x802d_f088)
}

pub(super) fn memchr_step<const STEP: i32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3].wrapping_add_signed(STEP);
    let ch = byte(m, ptr)?;
    c.gpr[3] = ptr;
    c.gpr[0] = ch;
    branch(c, ch.cmp(&c.gpr[4]), ch == c.gpr[4], c.lr & !3, 12)
}

pub(super) fn dec_loop<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let old = c.gpr[REG];
    let next = old.wrapping_sub(1);
    c.gpr[REG] = next;
    c.xer = (c.xer & !XER_CA) | if old != 0 { XER_CA } else { 0 };
    branch(c, (next as i32).cmp(&0), next != 0, TARGET, 8)
}

pub(super) fn memcmp_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = c.gpr[4].wrapping_sub(1);
    c.gpr[6] = c.gpr[3].wrapping_sub(1);
    c.gpr[4] = c.gpr[5].wrapping_add(1);
    Some(0x802d_f0d4)
}

pub(super) fn memcmp_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p1 = c.gpr[6].wrapping_add(1);
    let p2 = c.gpr[7].wrapping_add(1);
    let a = byte(m, p1)?;
    let b = byte(m, p2)?;
    c.gpr[6] = p1;
    c.gpr[7] = p2;
    c.gpr[3] = a;
    c.gpr[0] = b;
    branch(c, a.cmp(&b), a == b, 0x802d_f0d4, 16)
}

pub(super) fn memcmp_diff(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = byte(m, c.gpr[6])?;
    let b = byte(m, c.gpr[7])?;
    c.gpr[4] = a;
    c.gpr[3] = 1;
    c.gpr[0] = b;
    let ord = a.cmp(&b);
    branch(c, ord, !ord.is_lt(), c.lr & !3, 20)
}
