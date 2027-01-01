//! Checked E1 `cos` (`0x802e_7fbc..0x802e_8084`) and `sin`
//! (`0x802e_84c4..0x802e_8590`) wrapper and quadrant-dispatch blocks.

use super::{available, branch, call, double, fneg, word, Cpu, Mem};

pub(super) fn enter<const ZERO_OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x20);
    let a_zero = c.gpr[2].wrapping_sub(ZERO_OFF);
    m.ram(sp, 0x28)?;
    m.ram(a_zero, 8)?;

    // `stwu` executes before `lfd f2, -ZERO_OFF(r2)`.
    m.write_u32(sp, top).unwrap();
    let f2 = double(m, a_zero).unwrap();
    let bits = c.fpr[1][0].to_bits();
    m.write_u64(sp.wrapping_add(8), bits).unwrap();
    m.write_u32(sp.wrapping_add(0x24), c.lr).unwrap();

    let ix = ((bits >> 32) as u32) & 0x7fff_ffff;
    c.gpr[1] = sp;
    c.gpr[0] = 0x3fe9_21fb;
    c.gpr[3] = ix;
    c.fpr[2][0] = f2;
    let order = (ix as i32).cmp(&0x3fe9_21fb);
    branch(c, order, order.is_gt(), TARGET, 44)
}

pub(super) fn sin_small_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x802e_7904, c.pc + 8)
}

pub(super) fn finite_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0x7ff0_0000;
    let ix = c.gpr[3] as i32;
    branch(c, ix.cmp(&0x7ff0_0000), ix < 0x7ff0_0000, c.pc + 20, 12)
}

pub(super) fn call_rem_pio2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    call(c, 0x802e_5db8, c.pc + 8)
}

pub(super) fn quadrant_mask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let q = c.gpr[3] & 3;
    c.gpr[0] = q;
    branch(c, (q as i32).cmp(&0), q == 0, c.pc + 28, 8)
}

pub(super) fn quadrant_eq<const VAL: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let q = c.gpr[0] as i32;
    branch(c, q.cmp(&VAL), q == VAL, TARGET, 8)
}

pub(super) fn call_kernel_cos(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let slot = c.gpr[1].wrapping_add(0x10);
    m.ram(slot, 16)?;
    c.fpr[1][0] = double(m, slot).unwrap();
    c.fpr[2][0] = double(m, slot.wrapping_add(8)).unwrap();
    call(c, 0x802e_613c, c.pc + 12)
}

pub(super) fn call_kernel_sin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let slot = c.gpr[1].wrapping_add(0x10);
    m.ram(slot, 16)?;
    c.fpr[1][0] = double(m, slot).unwrap();
    c.fpr[2][0] = double(m, slot.wrapping_add(8)).unwrap();
    c.gpr[3] = 1;
    call(c, 0x802e_7904, c.pc + 16)
}

pub(super) fn neg_jump<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1][0] = fneg(c.fpr[1][0]);
    Some(TARGET)
}

pub(super) fn neg_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1].wrapping_add(32);
    let saved = word(m, top.wrapping_add(4))?;
    c.fpr[1][0] = fneg(c.fpr[1][0]);
    c.gpr[0] = saved;
    c.gpr[1] = top;
    c.lr = saved;
    Some(saved & !3)
}
