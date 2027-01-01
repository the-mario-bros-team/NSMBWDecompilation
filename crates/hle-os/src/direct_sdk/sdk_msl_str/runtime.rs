//! C/C++ runtime helpers (`0x802d_c69c..0x802d_d388`): `strlen`, `__va_arg`,
//! global object registration, `__construct_array`, floating-point to unsigned
//! conversion, 64-bit left shift and C++ exception fragment registration.

use super::{branch, byte, call, set_cr, set_cr_raw, word, Cpu, Mem};
use guest_cpu::{fp, MSR_FP, MSR_FP_FORCE, XER_CA};

pub(super) fn strlen_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    let ch = byte(m, ptr)?;
    c.gpr[4] = ptr;
    c.gpr[0] = ch;
    c.gpr[3] = 0;
    branch(c, (ch as i32).cmp(&0), ch != 0, 0x802d_c6a4, 24)
}

pub(super) fn strlen_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[4].wrapping_add(1);
    let ch = byte(m, ptr)?;
    c.gpr[4] = ptr;
    c.gpr[0] = ch;
    c.gpr[3] = c.gpr[3].wrapping_add(1);
    branch(c, (ch as i32).cmp(&0), ch != 0, 0x802d_c6a4, 16)
}

pub(super) fn va_arg_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let reg = byte(m, base)? as i8 as i32 as u32;
    let kind = c.gpr[4] as i32;
    c.gpr[6] = base;
    c.gpr[0] = 8;
    c.gpr[7] = reg;
    c.gpr[8] = 4;
    c.gpr[9] = 1;
    c.gpr[5] = 0;
    c.gpr[10] = 0;
    c.gpr[11] = 4;
    branch(c, kind.cmp(&3), kind != 3, 0x802d_c6fc, 44)
}

pub(super) fn va_arg_cmp_limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ord = (c.gpr[7] as i32).cmp(&(c.gpr[0] as i32));
    branch(c, ord, !ord.is_lt(), 0x802d_c744, 8)
}

pub(super) fn va_arg_reg_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let reg_save = word(m, c.gpr[3].wrapping_add(8))?;
    let dst = c.gpr[6];
    m.ram(dst, 1)?;
    let idx = c.gpr[7].wrapping_add(c.gpr[5]);
    let off = idx.wrapping_mul(c.gpr[11]);
    let base = reg_save.wrapping_add(c.gpr[10]);
    let next = idx.wrapping_add(c.gpr[9]);
    m.write_u8(dst, next as u8).unwrap();
    c.gpr[7] = idx;
    c.gpr[3] = base;
    c.gpr[0] = next;
    c.gpr[5] = off.wrapping_add(base);
    Some(0x802d_c76c)
}

pub(super) fn register_global_object(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13].wrapping_add(0xffff_b958);
    let node = c.gpr[5];
    let prev = word(m, sda)?;
    m.ram(node, 4)?;
    m.ram(node.wrapping_add(4), 4)?;
    m.ram(node.wrapping_add(8), 4)?;
    m.write_u32(node, prev).unwrap();
    m.write_u32(node.wrapping_add(4), c.gpr[4]).unwrap();
    m.write_u32(node.wrapping_add(8), c.gpr[3]).unwrap();
    m.write_u32(sda, node).unwrap();
    c.gpr[0] = prev;
    Some(c.lr & !3)
}

pub(super) fn construct_array_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x30);
    m.ram(sp, 0x38)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x34), c.lr).unwrap();
    m.write_u32(sp.wrapping_add(0x2c), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(0x28), c.gpr[30]).unwrap();
    m.write_u32(sp.wrapping_add(0x24), c.gpr[29]).unwrap();
    m.write_u32(sp.wrapping_add(0x20), c.gpr[28]).unwrap();
    m.write_u32(sp.wrapping_add(0x8), c.gpr[3]).unwrap();
    m.write_u32(sp.wrapping_add(0xc), c.gpr[6]).unwrap();
    m.write_u32(sp.wrapping_add(0x10), c.gpr[7]).unwrap();
    m.write_u32(sp.wrapping_add(0x14), c.gpr[5]).unwrap();
    m.write_u32(sp.wrapping_add(0x18), 0).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = 0;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = c.gpr[7];
    c.gpr[29] = c.gpr[6];
    c.gpr[28] = c.gpr[4];
    Some(0x802d_ca0c)
}

pub(super) fn construct_array_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[28];
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 1;
    c.ctr = target;
    call(c, target & !3, 0x802d_c9fc)
}

pub(super) fn construct_array_next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(0x18);
    let idx = word(m, slot)?;
    let next = idx.wrapping_add(1);
    m.write_u32(slot, next).unwrap();
    c.gpr[3] = idx;
    c.gpr[31] = c.gpr[31].wrapping_add(c.gpr[29]);
    c.gpr[0] = next;
    c.gpr[4] = next;
    let ord = next.cmp(&c.gpr[30]);
    branch(c, ord, ord.is_lt(), 0x802d_c9e8, 28)
}

pub(super) fn construct_array_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let idx = word(m, c.gpr[1].wrapping_add(0x18))?;
    c.gpr[4] = idx;
    let ord = idx.cmp(&c.gpr[30]);
    branch(c, ord, ord.is_lt(), 0x802d_c9e8, 12)
}

pub(super) fn construct_array_done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = word(m, c.gpr[1].wrapping_add(0x10))?;
    c.gpr[0] = count;
    let ord = c.gpr[4].cmp(&count);
    branch(c, ord, !ord.is_lt(), 0x802d_ca78, 12)
}

pub(super) fn check_triple_zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let w0 = word(m, base)?;
    let w1 = word(m, base.wrapping_add(4))?;
    let w2 = word(m, base.wrapping_add(8))?;
    c.gpr[5] = w0;
    c.gpr[6] = w1;
    c.gpr[7] = w2;
    c.gpr[3] = 1;
    set_cr(c, 0, (w0 as i32).cmp(&0));
    set_cr(c, 6, (w1 as i32).cmp(&0));
    set_cr(c, 7, (w2 as i32).cmp(&0));
    Some(if w0 != 0 { c.lr & !3 } else { 0x802d_cbb0 })
}

fn fp_available(c: &Cpu) -> Option<()> {
    (c.msr & (MSR_FP | MSR_FP_FORCE) != 0).then_some(())
}

fn load_u64(m: &Mem, addr: u32) -> Option<u64> {
    Some(u64::from_be_bytes(m.ram(addr, 8)?.try_into().ok()?))
}

pub(super) fn cvt_fp2unsigned_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const TABLE: u32 = 0x802f_d338;
    fp_available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x10);
    m.ram(sp, 4)?;
    m.ram(TABLE, 24)?;
    // Perform stwu before the lfd loads so mirrors/overlaps match single steps.
    m.write_u32(sp, top).unwrap();
    let d0 = f64::from_bits(load_u64(m, TABLE).unwrap());
    let d3 = f64::from_bits(load_u64(m, TABLE + 8).unwrap());
    let d4 = f64::from_bits(load_u64(m, TABLE + 16).unwrap());
    c.gpr[1] = sp;
    c.gpr[4] = TABLE;
    c.gpr[3] = 0;
    c.fpr[0][0] = d0;
    c.fpr[3][0] = d3;
    c.fpr[4][0] = d4;
    let f1 = c.fpr[1][0];
    let cc0 = fp::compare(f1, d0);
    let cc6 = fp::compare(f1, d3);
    set_cr_raw(c, 0, cc0);
    set_cr_raw(c, 6, cc6);
    c.fpscr = (c.fpscr & !0xf000) | (cc6 << 12);
    Some(if cc0 == 8 { 0x802d_cca0 } else { 0x802d_cc74 })
}

pub(super) fn cvt_fp2unsigned_max(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_sub(1);
    Some(if !c.cr_bit(24) {
        0x802d_cca0
    } else {
        0x802d_cc7c
    })
}

pub(super) fn cvt_fp2unsigned_cmp_half(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    fp_available(c)?;
    let f1 = c.fpr[1][0];
    let cc7 = fp::compare(f1, c.fpr[4][0]);
    set_cr_raw(c, 7, cc7);
    c.fpscr = (c.fpscr & !0xf000) | (cc7 << 12);
    c.fpr[2][0] = f1;
    Some(if cc7 == 8 { 0x802d_cc8c } else { 0x802d_cc88 })
}

pub(super) fn cvt_fp2unsigned_trunc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    fp_available(c)?;
    let addr = c.gpr[1].wrapping_add(8);
    m.ram(addr, 8)?;
    let bits = fp::to_int_bits(c.fpr[2][0], 1);
    m.write_u64(addr, bits).unwrap();
    c.fpr[2][0] = f64::from_bits(bits);
    c.gpr[3] = bits as u32;
    Some(if c.cr_bit(28) {
        0x802d_cca0
    } else {
        0x802d_cc9c
    })
}

pub(super) fn leave_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}

pub(super) fn shl2i(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let shift = c.gpr[5];
    let r8 = 32u32.wrapping_sub(shift);
    let r9 = shift.wrapping_sub(32);
    c.xer = (c.xer & !XER_CA) | if shift >= 32 { XER_CA } else { 0 };
    let lo = c.gpr[4];
    let hi = c.gpr[3].checked_shl(shift & 63).unwrap_or(0);
    let cross_r = lo.checked_shr(r8 & 63).unwrap_or(0);
    let cross_l = lo.checked_shl(r9 & 63).unwrap_or(0);
    c.gpr[8] = r8;
    c.gpr[9] = r9;
    c.gpr[10] = cross_l;
    c.gpr[3] = hi | cross_r | cross_l;
    c.gpr[4] = lo.checked_shl(shift & 63).unwrap_or(0);
    Some(c.lr & !3)
}

pub(super) fn init_cpp_exc_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x10);
    let lr_slot = top.wrapping_add(4);
    let sda = c.gpr[13].wrapping_add(0xffff_a528);
    m.ram(sp, 4)?;
    m.ram(lr_slot, 4)?;
    m.ram(sda, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(lr_slot, c.lr).unwrap();
    let v = word(m, sda).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&-2), v as i32 != -2, 0x802d_d30c, 24)
}

pub(super) fn init_cpp_exc_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8000_675c;
    c.gpr[4] = c.gpr[2];
    call(c, 0x802d_d350, 0x802d_d308)
}

pub(super) fn init_cpp_exc_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13].wrapping_add(0xffff_a528);
    let lr_slot = c.gpr[1].wrapping_add(0x14);
    m.ram(sda, 4)?;
    m.ram(lr_slot, 4)?;
    m.write_u32(sda, c.gpr[3]).unwrap();
    let lr = word(m, lr_slot).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn register_fragment_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const TABLE: u32 = 0x8042_4cf8;
    let active = word(m, TABLE + 8)?;
    c.gpr[5] = TABLE;
    c.gpr[6] = 0;
    c.ctr = 32;
    c.gpr[0] = active;
    branch(c, (active as i32).cmp(&0), active != 0, 0x802d_d388, 32)
}

pub(super) fn register_fragment_store(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = c.gpr[5];
    m.ram(entry, 4)?;
    m.ram(entry.wrapping_add(4), 4)?;
    m.ram(entry.wrapping_add(8), 4)?;
    m.write_u32(entry, c.gpr[3]).unwrap();
    m.write_u32(entry.wrapping_add(4), c.gpr[4]).unwrap();
    m.write_u32(entry.wrapping_add(8), 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[6];
    Some(c.lr & !3)
}
