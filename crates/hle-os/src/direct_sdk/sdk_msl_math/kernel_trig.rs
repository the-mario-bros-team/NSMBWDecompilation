//! Checked E1 `__kernel_cos` (`0x802e_613c..0x802e_624c`) and `__kernel_sin`
//! (`0x802e_7904..0x802e_79c4`) polynomial evaluation blocks.

use super::{available, branch, double, fadd, fmul, fp, fsub, Cpu, Mem};

pub(super) fn enter<const KEEP_R3: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x20);
    m.ram(sp, 16)?;
    let bits = c.fpr[1][0].to_bits();
    m.write_u32(sp, top).unwrap();
    m.write_u64(sp.wrapping_add(8), bits).unwrap();
    let hi = (bits >> 32) as u32;
    let ix = hi & 0x7fff_ffff;
    c.gpr[1] = sp;
    c.gpr[0] = 0x3e40_0000;
    if KEEP_R3 {
        c.gpr[3] = hi;
    }
    c.gpr[4] = ix;
    let order = (ix as i32).cmp(&0x3e40_0000);
    branch(c, order, !order.is_lt(), TARGET, 28)
}

pub(super) fn small_x<const OFF: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let slot = c.gpr[1].wrapping_add(OFF);
    m.ram(slot, 8)?;
    let bits = fp::to_int_bits(c.fpr[1][0], 1);
    m.write_u64(slot, bits).unwrap();
    c.fpr[0][0] = f64::from_bits(bits);
    let v = bits as u32;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, TARGET, 20)
}

pub(super) fn cos_one(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1][0] = double(m, c.gpr[2].wrapping_sub(0x3650))?;
    Some(0x802e_6244)
}

pub(super) fn cos_poly(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[2].wrapping_sub(0x3648);
    m.ram(base, 48)?;
    let c1 = double(m, base).unwrap();
    let c2 = double(m, base.wrapping_add(8)).unwrap();
    let c3 = double(m, base.wrapping_add(16)).unwrap();
    let c4 = double(m, base.wrapping_add(24)).unwrap();
    let c5 = double(m, base.wrapping_add(32)).unwrap();
    let c6 = double(m, base.wrapping_add(40)).unwrap();

    let x = c.fpr[1][0];
    let f8 = fmul(x, x);
    let f7 = fmul(c6, f8);
    let f6 = fmul(f8, fadd(c5, f7));
    let f5 = fmul(f8, fadd(c4, f6));
    let f4 = fmul(f8, fadd(c3, f5));
    let f3_mid = fmul(f8, fadd(c2, f4));
    let f0 = fadd(c1, f3_mid);
    let f3 = fmul(f8, f0);

    c.fpr[0][0] = f0;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    c.fpr[5][0] = f5;
    c.fpr[6][0] = f6;
    c.fpr[7][0] = f7;
    c.fpr[8][0] = f8;
    c.gpr[3] = 0x3fd3_0000;
    c.gpr[0] = 0x3fd3_3333;
    let ix = c.gpr[4] as i32;
    branch(c, ix.cmp(&0x3fd3_3333), ix >= 0x3fd3_3333, 0x802e_61f0, 88)
}

pub(super) fn cos_small_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f4 = double(m, c.gpr[2].wrapping_sub(0x3618))?;
    let f0 = double(m, c.gpr[2].wrapping_sub(0x3650))?;
    let f8 = c.fpr[8][0];
    let f3 = fmul(f8, c.fpr[3][0]);
    let xy = fmul(c.fpr[1][0], c.fpr[2][0]);
    let f2 = fmul(f4, f8);
    let f1 = fsub(f0, fsub(f2, fsub(f3, xy)));
    c.fpr[0][0] = f0;
    c.fpr[1][0] = f1;
    c.fpr[2][0] = f2;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    Some(0x802e_6244)
}

pub(super) fn cos_qx_branch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0x3fe9_0000;
    let ix = c.gpr[4] as i32;
    branch(c, ix.cmp(&0x3fe9_0000), ix <= 0x3fe9_0000, 0x802e_6208, 12)
}

pub(super) fn cos_qx_const(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let qx = double(m, c.gpr[2].wrapping_sub(0x3610))?;
    let slot = c.gpr[1].wrapping_add(0x10);
    m.ram(slot, 8)?;
    m.write_u64(slot, qx.to_bits()).unwrap();
    c.fpr[0][0] = qx;
    Some(0x802e_6218)
}

pub(super) fn cos_finish<const SET_QX: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let r2 = c.gpr[2];
    let slot = sp.wrapping_add(0x10);
    let a_half = r2.wrapping_sub(0x3618);
    let a_one = r2.wrapping_sub(0x3650);
    m.ram(slot, 8)?;
    m.ram(a_half, 8)?;
    m.ram(a_one, 8)?;

    if SET_QX {
        let r3 = c.gpr[4].wrapping_add(0xffe0_0000);
        m.write_u32(slot, r3).unwrap();
        m.write_u32(slot.wrapping_add(4), 0).unwrap();
        c.gpr[3] = r3;
        c.gpr[0] = 0;
    }

    // Reload after any `qx` stores so mirrored stack/SDA2 overlap matches.
    let half = double(m, a_half).unwrap();
    let f5 = double(m, slot).unwrap();
    let f4 = double(m, a_one).unwrap();

    let f8 = c.fpr[8][0];
    let f3 = fmul(f8, c.fpr[3][0]);
    let f6 = fmul(half, f8);
    let xy = fmul(c.fpr[1][0], c.fpr[2][0]);
    let f2 = fsub(f6, f5);
    let a = fsub(f4, f5);
    let f0 = fsub(f2, fsub(f3, xy));
    let f1 = fsub(a, f0);

    c.fpr[0][0] = f0;
    c.fpr[1][0] = f1;
    c.fpr[2][0] = f2;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    c.fpr[5][0] = f5;
    c.fpr[6][0] = f6;
    c.gpr[1] = sp.wrapping_add(32);
    Some(c.lr & !3)
}

pub(super) fn epilogue(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[1] = c.gpr[1].wrapping_add(32);
    Some(c.lr & !3)
}

pub(super) fn sin_poly(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[2].wrapping_sub(0x35c8);
    m.ram(base, 40)?;
    let s2 = double(m, base).unwrap();
    let s3 = double(m, base.wrapping_add(8)).unwrap();
    let s4 = double(m, base.wrapping_add(16)).unwrap();
    let s5 = double(m, base.wrapping_add(24)).unwrap();
    let s6 = double(m, base.wrapping_add(32)).unwrap();

    let x = c.fpr[1][0];
    let f7 = fmul(x, x);
    let f6 = fmul(s6, f7);
    let f8 = fmul(f7, x);
    let f5 = fmul(f7, fadd(s5, f6));
    let f4 = fmul(f7, fadd(s4, f5));
    let f3 = fmul(f7, fadd(s3, f4));
    let f0 = fadd(s2, f3);

    c.fpr[0][0] = f0;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    c.fpr[5][0] = f5;
    c.fpr[6][0] = f6;
    c.fpr[7][0] = f7;
    c.fpr[8][0] = f8;
    let iy = c.gpr[3] as i32;
    branch(c, iy.cmp(&0), iy != 0, 0x802e_7994, 68)
}

pub(super) fn sin_zero_y(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let s1 = double(m, c.gpr[2].wrapping_sub(0x35a0))?;
    let f2 = fmul(c.fpr[7][0], c.fpr[0][0]);
    let f0 = fmul(c.fpr[8][0], fadd(s1, f2));
    let f1 = fadd(c.fpr[1][0], f0);
    c.fpr[0][0] = f0;
    c.fpr[1][0] = f1;
    c.fpr[2][0] = f2;
    Some(0x802e_79bc)
}

pub(super) fn sin_with_y(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[2].wrapping_sub(0x35a0);
    m.ram(base, 16)?;
    let s1 = double(m, base).unwrap();
    let half = double(m, base.wrapping_add(8)).unwrap();

    let f8 = c.fpr[8][0];
    let f7 = c.fpr[7][0];
    let y = c.fpr[2][0];
    let vr = fmul(f8, c.fpr[0][0]);
    let f4 = fmul(half, y);
    let s1v = fmul(s1, f8);
    let f3 = fmul(f7, fsub(f4, vr));
    let f2 = fsub(f3, y);
    let f0 = fsub(f2, s1v);
    let f1 = fsub(c.fpr[1][0], f0);

    c.fpr[0][0] = f0;
    c.fpr[1][0] = f1;
    c.fpr[2][0] = f2;
    c.fpr[3][0] = f3;
    c.fpr[4][0] = f4;
    c.gpr[1] = c.gpr[1].wrapping_add(32);
    Some(c.lr & !3)
}
