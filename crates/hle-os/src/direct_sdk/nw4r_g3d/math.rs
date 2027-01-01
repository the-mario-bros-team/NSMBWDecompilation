//! Checked E1 `nw4r::math` reciprocal square root, table trig and matrix blocks.

use super::super::gx_transform::{available, emit, paired, single};
use super::super::transport::half;
use super::super::{word, Cpu, Mem};
use super::{fadds, fmuls, fsubs, SIGN};
use guest_cpu::fp;

const TRIG_TABLE: u32 = 0x802f_74a0;

fn sext6(v: u32) -> i32 {
    ((v & 0x3f) as i32 ^ 0x20) - 0x20
}

fn pow2(n: i32) -> f64 {
    f64::from_bits(((1023 + n) as u64) << 52)
}

fn q_size(ty: u32) -> usize {
    if ty < 4 {
        4
    } else if ty & 1 == 0 {
        1
    } else {
        2
    }
}

fn psq_st_single(m: &mut Mem, addr: u32, gqr: u32, x: f64) {
    let ty = gqr & 7;
    if ty < 4 {
        m.write_u32(addr, fp::double_to_single(x.to_bits()))
            .unwrap();
    } else {
        let q = x * pow2(sext6(gqr >> 8));
        match ty {
            4 => m.write_u8(addr, q as u8).unwrap(),
            5 => m.write_u16(addr, q as u16).unwrap(),
            6 => m.write_u8(addr, q as i8 as u8).unwrap(),
            _ => m.write_u16(addr, q as i16 as u16).unwrap(),
        }
    }
}

fn psq_l_single(m: &Mem, addr: u32, gqr: u32) -> [f64; 2] {
    let ty = (gqr >> 16) & 7;
    let x = if ty < 4 {
        single(word(m, addr).unwrap())
    } else {
        let scale = pow2(-sext6(gqr >> 24));
        match ty {
            4 => m.ram(addr, 1).unwrap()[0] as f64 * scale,
            5 => half(m, addr).unwrap() as f64 * scale,
            6 => m.ram(addr, 1).unwrap()[0] as i8 as f64 * scale,
            _ => half(m, addr).unwrap() as i16 as f64 * scale,
        }
    };
    [x, 1.0]
}

fn fcmpo_cr0(c: &mut Cpu, a: f64, b: f64) -> u32 {
    let cc = fp::compare(a, b);
    c.cr = (c.cr & 0x0fff_ffff) | (cc << 28);
    c.fpscr = (c.fpscr & !0xf000) | (cc << 12);
    cc
}

pub(super) fn fr_sqrt(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let r2 = c.gpr[2];
    let f2 = single(word(m, r2.wrapping_sub(0x4bec))?);
    let f3 = single(word(m, r2.wrapping_sub(0x4be8))?);
    let x = c.fpr[1][0];
    let est = fp::rsqrt_estimate(x);
    let f4 = fmuls(est, est);
    let f0 = fmuls(est, f2);
    let f4 = fp::round_single(if !f4.is_nan() && !x.is_nan() && f3.is_nan() {
        -f64::from_bits(f3.to_bits() | (1 << 51))
    } else {
        -fp::fma(f4, fp::force25(x), -f3)
    });
    let f0 = fmuls(f4, f0);
    c.fpr[2] = [f2; 2];
    c.fpr[3] = [f3; 2];
    c.fpr[4] = [f4; 2];
    c.fpr[0] = [f0; 2];
    c.fpr[1][0] = f0;
    Some(c.lr & !3)
}

pub(super) fn trig_enter<const DST: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let const_addr = c.gpr[2].wrapping_sub(0x4be0);
    m.ram(sp, 4)?;
    m.ram(const_addr, 4)?;
    c.fpr[DST][0] = f64::from_bits(c.fpr[1][0].to_bits() & !SIGN);
    m.write_u32(sp, top).unwrap();
    let f0 = single(word(m, const_addr).unwrap());
    c.gpr[1] = sp;
    c.fpr[0] = [f0; 2];
    Some(TARGET)
}

pub(super) fn fcmpo_gt<const FA: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let cc = fcmpo_cr0(c, c.fpr[FA][0], c.fpr[0][0]);
    Some(if cc == 4 { TARGET } else { c.pc + 8 })
}

pub(super) fn sin_fidx_body(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let gqr = c.gqr(3);
    let st_size = q_size(gqr & 7);
    let ld_size = q_size((gqr >> 16) & 7);
    let slot12 = sp.wrapping_add(12);
    let slot8 = sp.wrapping_add(8);
    let zero_addr = c.gpr[2].wrapping_sub(0x4bdc);
    m.ram(slot12, st_size.max(2))?;
    m.ram(slot8, ld_size.max(2))?;
    m.ram(zero_addr, 4)?;
    m.ram(TRIG_TABLE, 0x1000)?;

    let f3_in = c.fpr[3][0];
    let f1_in = c.fpr[1][0];
    psq_st_single(m, slot12, gqr, f3_in);
    let h = half(m, slot12).unwrap();
    m.write_u16(slot8, h).unwrap();
    let f2_q = psq_l_single(m, slot8, gqr);
    let idx = (u32::from(h) << 4) & 0xff0;
    let f0_zero = single(word(m, zero_addr).unwrap());
    let f4 = fsubs(f3_in, f2_q[0]);
    let entry = TRIG_TABLE.wrapping_add(idx);
    let cc = fcmpo_cr0(c, f1_in, f0_zero);
    let f3_tab = single(word(m, entry.wrapping_add(8)).unwrap());
    let f2_tab = single(word(m, entry).unwrap());
    let f0_prod = fmuls(f4, f3_tab);
    let f1_res = fadds(f2_tab, f0_prod);

    c.gpr[4] = TRIG_TABLE;
    c.gpr[0] = idx;
    c.gpr[3] = entry;
    c.fpr[4] = [f4; 2];
    c.fpr[3] = [f3_tab; 2];
    c.fpr[2] = [f2_tab; 2];
    c.fpr[0] = [f0_prod; 2];
    c.fpr[1] = [f1_res; 2];
    Some(if cc != 8 { 0x8023_7c38 } else { 0x8023_7c34 })
}

pub(super) fn sin_fidx_neg_exit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1][0] = f64::from_bits(c.fpr[1][0].to_bits() ^ SIGN);
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}

pub(super) fn sin_fidx_exit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}

pub(super) fn cos_fidx_body(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sp = c.gpr[1];
    let gqr = c.gqr(3);
    let st_size = q_size(gqr & 7);
    let ld_size = q_size((gqr >> 16) & 7);
    let slot12 = sp.wrapping_add(12);
    let slot8 = sp.wrapping_add(8);
    m.ram(slot12, st_size.max(2))?;
    m.ram(slot8, ld_size.max(2))?;
    m.ram(TRIG_TABLE, 0x1000)?;

    let f1_in = c.fpr[1][0];
    psq_st_single(m, slot12, gqr, f1_in);
    let h = half(m, slot12).unwrap();
    m.write_u16(slot8, h).unwrap();
    let f0_q = psq_l_single(m, slot8, gqr);
    let idx = (u32::from(h) << 4) & 0xff0;
    let f2 = fsubs(f1_in, f0_q[0]);
    let entry = TRIG_TABLE.wrapping_add(idx);
    let f1_tab = single(word(m, entry.wrapping_add(12)).unwrap());
    let f0_tab = single(word(m, entry.wrapping_add(4)).unwrap());
    let f1_prod = fmuls(f2, f1_tab);
    let f1_res = fadds(f0_tab, f1_prod);

    c.gpr[0] = idx;
    c.gpr[3] = entry;
    c.gpr[1] = sp.wrapping_add(16);
    c.fpr[2] = [f2; 2];
    c.fpr[0] = [f0_tab; 2];
    c.fpr[1] = [f1_res; 2];
    Some(c.lr & !3)
}

pub(super) fn mtx34_zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let dst = c.gpr[3];
    let f0 = single(word(m, c.gpr[2].wrapping_sub(0x4bb8))?);
    m.ram(dst, 48)?;
    for off in (0..48u32).step_by(4) {
        emit(m, dst.wrapping_add(off), f0);
    }
    c.fpr[0] = [f0; 2];
    Some(c.lr & !3)
}

pub(super) fn mtx44_identity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let dst = c.gpr[3];
    let r2 = c.gpr[2];
    let f0 = single(word(m, r2.wrapping_sub(0x4bb8))?);
    let f1 = single(word(m, r2.wrapping_sub(0x4bb4))?);
    m.ram(dst, 64)?;
    let p0 = [f0, f0];
    let p2 = [f0, f1];
    let p1 = [f1, f0];
    for (off, pair) in [
        (0x08u32, p0),
        (0x18, p0),
        (0x20, p0),
        (0x10, p2),
        (0x00, p1),
        (0x28, p1),
        (0x30, p0),
        (0x38, p2),
    ] {
        emit(m, dst.wrapping_add(off), pair[0]);
        emit(m, dst.wrapping_add(off + 4), pair[1]);
    }
    c.fpr[0] = p0;
    c.fpr[1] = p1;
    c.fpr[2] = p2;
    Some(c.lr & !3)
}
