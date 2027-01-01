//! Checked E1 `__ieee754_rem_pio2` range-reduction blocks (`0x802e_5db8..0x802e_613c`).

use super::{available, branch, double, fabs, fadd, fmul, fp, fsub, word, Cpu, Mem, XER_CA};

pub(super) fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x60);
    m.ram(sp, 0x68)?;
    let bits = c.fpr[1][0].to_bits();
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x64), c.lr).unwrap();
    m.write_u32(sp.wrapping_add(0x5c), c.gpr[31]).unwrap();
    m.write_u64(sp.wrapping_add(0x08), bits).unwrap();
    m.write_u32(sp.wrapping_add(0x58), c.gpr[30]).unwrap();
    let hi = (bits >> 32) as u32;
    let ix = hi & 0x7fff_ffff;
    c.gpr[1] = sp;
    c.gpr[4] = 0x3fe9_0000;
    c.gpr[0] = 0x3fe9_21fb;
    c.gpr[31] = hi;
    c.gpr[30] = c.gpr[3];
    c.gpr[6] = ix;
    let order = (ix as i32).cmp(&0x3fe9_21fb);
    branch(c, order, order.is_gt(), 0x802e_5e00, 52)
}

pub(super) fn range_check<const HI: u32, const LO: i32, const GT: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let limit = HI.wrapping_add(LO as u32);
    c.gpr[4] = HI;
    c.gpr[0] = limit;
    let order = (c.gpr[6] as i32).cmp(&(limit as i32));
    let taken = if GT { order.is_gt() } else { !order.is_lt() };
    branch(c, order, taken, TARGET, 16)
}

pub(super) fn sign_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let hx = c.gpr[31] as i32;
    branch(c, hx.cmp(&0), hx <= 0, 0x802e_5e70, 8)
}

pub(super) fn small_pos_sub(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let pio2_1 = double(m, c.gpr[2].wrapping_sub(0x36a0))?;
    let r0 = c.gpr[6].wrapping_add(0xc007_0000);
    c.gpr[0] = r0;
    c.fpr[0][0] = pio2_1;
    c.fpr[2][0] = fsub(c.fpr[1][0], pio2_1);
    let order = r0.cmp(&0x21fb);
    branch(c, order, order.is_eq(), 0x802e_5e48, 20)
}

pub(super) fn small_pos_fast(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let pio2_1t = double(m, c.gpr[2].wrapping_sub(0x3698))?;
    let out = c.gpr[3];
    m.ram(out, 16)?;
    let z = c.fpr[2][0];
    let y0 = fsub(z, pio2_1t);
    let y1 = fsub(fsub(z, y0), pio2_1t);
    m.write_u64(out, y0.to_bits()).unwrap();
    m.write_u64(out.wrapping_add(8), y1.to_bits()).unwrap();
    c.fpr[1][0] = pio2_1t;
    c.fpr[0][0] = y1;
    Some(0x802e_5e68)
}

pub(super) fn small_pos_extra(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[2].wrapping_sub(0x3690);
    let pio2_2 = double(m, base)?;
    let pio2_2t = double(m, base.wrapping_add(8))?;
    let out = c.gpr[3];
    m.ram(out, 16)?;
    let z = fsub(c.fpr[2][0], pio2_2);
    let y0 = fsub(z, pio2_2t);
    let y1 = fsub(fsub(z, y0), pio2_2t);
    m.write_u64(out, y0.to_bits()).unwrap();
    m.write_u64(out.wrapping_add(8), y1.to_bits()).unwrap();
    c.fpr[2][0] = z;
    c.fpr[1][0] = pio2_2t;
    c.fpr[0][0] = y1;
    c.gpr[3] = 1;
    Some(0x802e_6124)
}

pub(super) fn return_one(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x802e_6124)
}

pub(super) fn medium_reduce(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let r2 = c.gpr[2];
    let slot = sp.wrapping_add(0x30);
    let a_inv = r2.wrapping_sub(0x3678);
    let a_half = r2.wrapping_sub(0x3680);
    let a_magic = r2.wrapping_sub(0x3658);
    let a_p1 = r2.wrapping_sub(0x36a0);
    let a_p1t = r2.wrapping_sub(0x3698);
    m.ram(slot, 16)?;
    let inv_pio2 = double(m, a_inv)?;
    let half = double(m, a_half)?;
    m.ram(a_magic, 8)?;
    m.ram(a_p1, 8)?;
    m.ram(a_p1t, 8)?;

    let f5 = fabs(c.fpr[1][0]);
    // Keep the first stack store ahead of the later SDA2 loads in case they alias.
    m.write_u32(sp.wrapping_add(0x38), 0x4330_0000).unwrap();
    let f4_init = fmul(inv_pio2, f5);
    let f3 = double(m, a_magic).unwrap();
    let f1_c = double(m, a_p1).unwrap();
    let f0 = double(m, a_p1t).unwrap();
    let f2_int = f64::from_bits(fp::to_int_bits(fadd(half, f4_init), 1));
    m.write_u64(slot, f2_int.to_bits()).unwrap();
    let r5 = word(m, sp.wrapping_add(0x34)).unwrap();
    let r0 = r5 ^ 0x8000_0000;
    m.write_u32(sp.wrapping_add(0x3c), r0).unwrap();
    let f2_flt = double(m, sp.wrapping_add(0x38)).unwrap();
    let f6 = fsub(f2_flt, f3);
    let f1 = fmul(f1_c, f6);
    let f2 = fmul(f0, f6);
    let f4 = fsub(f5, f1);

    c.gpr[0] = r0;
    c.gpr[5] = r5;
    c.fpr[0][0] = f0;
    c.fpr[1][0] = f1;
    c.fpr[2][0] = f2;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    c.fpr[5][0] = f5;
    c.fpr[6][0] = f6;
    let n = r5 as i32;
    branch(c, n.cmp(&32), n >= 32, 0x802e_5f58, 88)
}

pub(super) fn npio2_table_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[5].wrapping_sub(1).wrapping_shl(2);
    let table = 0x802f_e138u32;
    let val = word(m, table.wrapping_add(off))?;
    c.gpr[4] = table;
    c.gpr[0] = val;
    let order = (c.gpr[6] as i32).cmp(&(val as i32));
    branch(c, order, order.is_eq(), 0x802e_5f58, 28)
}

pub(super) fn medium_store_fast(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let out = c.gpr[3];
    m.ram(out, 8)?;
    let f0 = fsub(c.fpr[4][0], c.fpr[2][0]);
    m.write_u64(out, f0.to_bits()).unwrap();
    c.fpr[0][0] = f0;
    Some(0x802e_5fe4)
}

pub(super) fn medium_cancel_1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let out = c.gpr[3];
    m.ram(out, 8)?;
    let f0 = fsub(c.fpr[4][0], c.fpr[2][0]);
    let r6 = c.gpr[6];
    let r4 = ((r6 as i32) >> 20) as u32;
    let ca = (r6 as i32) < 0 && (r6 << 12) != 0;
    m.write_u64(out, f0.to_bits()).unwrap();
    let hi = (f0.to_bits() >> 32) as u32;
    let diff = r4.wrapping_sub((hi >> 20) & 0x7ff);
    c.fpr[0][0] = f0;
    c.gpr[4] = r4;
    c.gpr[0] = diff;
    c.xer = (c.xer & !XER_CA) | if ca { XER_CA } else { 0 };
    let d = diff as i32;
    branch(c, d.cmp(&16), d <= 16, 0x802e_5fe4, 32)
}

pub(super) fn medium_cancel_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[2].wrapping_sub(0x3690);
    let pio2_2 = double(m, base)?;
    let pio2_2t = double(m, base.wrapping_add(8))?;
    let out = c.gpr[3];
    m.ram(out, 8)?;
    let f2_old = c.fpr[4][0];
    let f6 = c.fpr[6][0];
    let f3 = fmul(pio2_2, f6);
    let f1 = fmul(pio2_2t, f6);
    let f4 = fsub(f2_old, f3);
    let err = fsub(fsub(f2_old, f4), f3);
    let f2 = fsub(f1, err);
    let f0 = fsub(f4, f2);
    m.write_u64(out, f0.to_bits()).unwrap();
    let hi = (f0.to_bits() >> 32) as u32;
    let diff = c.gpr[4].wrapping_sub((hi >> 20) & 0x7ff);
    c.fpr[0][0] = f0;
    c.fpr[1][0] = f1;
    c.fpr[2][0] = f2;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    c.gpr[0] = diff;
    let d = diff as i32;
    branch(c, d.cmp(&49), d <= 49, 0x802e_5fe4, 64)
}

pub(super) fn medium_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let out = c.gpr[3];
    m.ram(out, 16)?;
    let f1 = double(m, out).unwrap();
    let f0 = fsub(fsub(c.fpr[4][0], f1), c.fpr[2][0]);
    m.write_u64(out.wrapping_add(8), f0.to_bits()).unwrap();
    c.fpr[1][0] = f1;
    c.fpr[0][0] = f0;
    let hx = c.gpr[31] as i32;
    branch(c, hx.cmp(&0), hx >= 0, 0x802e_6014, 24)
}

pub(super) fn return_n(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[5];
    Some(0x802e_6124)
}

pub(super) fn epilogue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let lr = word(m, sp.wrapping_add(0x64))?;
    let r31 = word(m, sp.wrapping_add(0x5c))?;
    let r30 = word(m, sp.wrapping_add(0x58))?;
    c.gpr[0] = lr;
    c.gpr[31] = r31;
    c.gpr[30] = r30;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(96);
    Some(lr & !3)
}
