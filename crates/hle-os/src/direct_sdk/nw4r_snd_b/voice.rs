//! NW4R AxVoice initialization, position/sample calculations and parameter
//! updates (`0x8026_1d20..0x8026_29ec`).

use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, pop, push, word, Cpu, Mem};

pub(super) fn init_sda_tables(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let vals = [
        0x8034_ea58u32,
        0x8034_ea48,
        0x8034_ea38,
        0x8034_ea28,
        0x8034_ea18,
    ];
    let base = c.gpr[13].wrapping_sub(0x49a8);
    for i in 0..5u32 {
        m.ram(base.wrapping_add(i * 4), 4)?;
    }
    for (i, &val) in vals.iter().enumerate() {
        m.write_u32(base.wrapping_add(i as u32 * 4), val).unwrap();
    }
    c.gpr[7] = vals[0];
    c.gpr[6] = vals[1];
    c.gpr[5] = vals[2];
    c.gpr[4] = vals[3];
    c.gpr[3] = vals[4];
    Some(c.lr & !3)
}

pub(super) fn ctor_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    for &(off, size) in &[
        (0x00u32, 4usize),
        (0x04, 4),
        (0x08, 2),
        (0x0a, 2),
        (0x0c, 1),
        (0x0e, 2),
        (0x10, 4),
        (0x1c, 1),
        (0x1d, 1),
        (0x38, 4),
        (0x3c, 4),
        (0x40, 4),
        (0x44, 4),
    ] {
        m.ram(base.wrapping_add(off), size)?;
    }
    m.write_u16(base.wrapping_add(0x08), 0x8000).unwrap();
    m.write_u32(base, 0).unwrap();
    m.write_u32(base.wrapping_add(0x04), 0).unwrap();
    m.write_u8(base.wrapping_add(0x0c), 0).unwrap();
    m.write_u16(base.wrapping_add(0x0e), 0x8000).unwrap();
    m.write_u16(base.wrapping_add(0x0a), 0).unwrap();
    m.write_u32(base.wrapping_add(0x10), 0).unwrap();
    m.write_u8(base.wrapping_add(0x1c), 0).unwrap();
    m.write_u8(base.wrapping_add(0x1d), 0).unwrap();
    m.write_u32(base.wrapping_add(0x38), 0).unwrap();
    m.write_u32(base.wrapping_add(0x3c), 0).unwrap();
    m.write_u32(base.wrapping_add(0x40), 0).unwrap();
    m.write_u32(base.wrapping_add(0x44), 0).unwrap();
    c.gpr[4] = 0x0001_0000;
    c.gpr[5] = 0;
    c.gpr[0] = 0x8000;
    Some(c.lr & !3)
}

pub(super) fn dtor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    let v = c.gpr[3];
    c.gpr[31] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8026_1dd8, 28)
}

pub(super) fn dtor_delete_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&0), v <= 0, 0x8026_1dd8, 8)
}

pub(super) fn pop_ret_reg<const SIZE: u32, const FIRST: usize, const SRC: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[SRC];
    let next = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = v;
    Some(next)
}

pub(super) fn pos_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    call(c, 0x801b_1140, 0x8026_1e90)
}

pub(super) fn pos_check_data(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[29].wrapping_add(0x10))?;
    c.gpr[0] = v;
    c.gpr[31] = c.gpr[3];
    branch(c, (v as i32).cmp(&0), v != 0, 0x8026_1eac, 16)
}

pub(super) fn combine_addr<const DST: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = c.gpr[4];
    let hi = u32::from(half(m, base.wrapping_add(0xa2))?);
    let lo = u32::from(half(m, base.wrapping_add(0xa4))?);
    let shifted = hi << 16;
    c.gpr[0] = lo;
    c.gpr[3] = shifted;
    c.gpr[DST] = shifted.wrapping_add(lo);
    Some(TARGET)
}

pub(super) fn pos_load_format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fmt = word(m, c.gpr[29].wrapping_add(0x14))?;
    c.gpr[0] = fmt;
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8026_1ee8, 12)
}

pub(super) fn addis_cmp3<const ADD_REG: usize, const ZERO_REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[ADD_REG] = c.gpr[ADD_REG].wrapping_add(0x8000_0000);
    c.gpr[ZERO_REG] = 0;
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&3), v == 3, TARGET, 16)
}

pub(super) fn pos_adpcm_start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let s = c.gpr[3] << 1;
    c.gpr[3] = s;
    c.gpr[4] = s.wrapping_add(2);
    Some(0x8026_1f20)
}

pub(super) fn pos_format_cmp3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[29].wrapping_add(0x14))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&3), v == 3, 0x8026_1f40, 12)
}

pub(super) fn pos_add_512(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[4].wrapping_add(512);
    Some(0x8026_1f68)
}

pub(super) fn pos_cmp_lo(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (a, b) = (c.gpr[4], c.gpr[30]);
    branch(c, a.cmp(&b), a > b, 0x8026_1f88, 8)
}

pub(super) fn pos_cmp_hi(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (a, b) = (c.gpr[30], c.gpr[0]);
    branch(c, a.cmp(&b), a >= b, 0x8026_1f88, 8)
}

pub(super) fn pos_ret_one(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x8026_1f94)
}

pub(super) fn pos_ret_zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = 0;
    Some(next)
}

pub(super) fn sample_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, 0x8026_255c)
}

pub(super) fn sample_check_vpb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[30])?;
    c.gpr[0] = v;
    c.gpr[31] = c.gpr[3];
    branch(c, (v as i32).cmp(&0), v != 0, 0x8026_2578, 16)
}

pub(super) fn sample_load_data(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let r4 = word(m, base.wrapping_add(0x10))?;
    let r0 = word(m, base.wrapping_add(0x14))?;
    c.gpr[4] = r4;
    c.gpr[0] = r0;
    branch(c, (r4 as i32).cmp(&0), r4 == 0, 0x8026_2674, 16)
}

pub(super) fn sample_adpcm_calc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let diff = c.gpr[3].wrapping_sub(c.gpr[4] << 1);
    let nibbles = diff & 0xf;
    let samples = (diff >> 4).wrapping_mul(14).wrapping_add(nibbles);
    c.gpr[4] = diff;
    c.gpr[0] = nibbles;
    c.gpr[3] = samples;
    c.gpr[30] = samples.wrapping_sub(2);
    Some(0x8026_26c4)
}

pub(super) fn check_vpb_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[3])?;
    c.gpr[3] = v;
    branch(c, (v as i32).cmp(&0), v == 0, c.lr & !3, 12)
}

pub(super) fn set_param_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, 0x8026_2860)
}

pub(super) fn set_param_commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let h_addr = c.gpr[4].wrapping_add(0xfe);
    let w_addr = c.gpr[30].wrapping_add(4);
    m.ram(h_addr, 2)?;
    m.ram(w_addr, 4)?;
    m.write_u16(h_addr, c.gpr[31] as u16).unwrap();
    let flags = word(m, w_addr).unwrap() | 0x0080_0000;
    m.write_u32(w_addr, flags).unwrap();
    c.gpr[0] = flags;
    call(c, 0x801b_1180, 0x8026_2888)
}

pub(super) fn update_mix_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<64, 30>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_1140, 0x8026_28bc)
}

pub(super) fn update_mix_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[31])?;
    c.gpr[0] = v;
    c.gpr[30] = c.gpr[3];
    branch(c, (v as i32).cmp(&0), v != 0, 0x8026_28d4, 16)
}

// Predict a 32-bit RAM reload after a sequence of pending writes before
// committing any of them, covering mirrors and partial byte overlap.
fn word_after(m: &Mem, addr: u32, writes: &[(u32, &[u8])]) -> Option<u32> {
    let src = m.ram(addr, 4)?;
    let mut bytes: [u8; 4] = src.try_into().ok()?;
    for &(dst, data) in writes {
        let target = m.ram(dst, data.len())?;
        for (i, b) in target.iter().enumerate() {
            if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
                bytes[j] = data[i];
            }
        }
    }
    Some(u32::from_be_bytes(bytes))
}

pub(super) fn update_mix_sync(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let delta = half(m, c.gpr[4].wrapping_add(0x94))? as i16 as i32;
    let cur = u32::from(half(m, base.wrapping_add(8))?);
    let p1 = word(m, base)?;
    let new_h = cur.wrapping_add(delta.wrapping_mul(96) as u32) as u16;
    let b1 = new_h.to_be_bytes();
    let b3 = 0u16.to_be_bytes();
    let a1 = base.wrapping_add(8);
    let a2 = p1.wrapping_add(0x92);
    let p2 = word_after(m, base, &[(a1, &b1), (a2, &b1)])?;
    let a3 = p2.wrapping_add(0x94);
    let p3 = word_after(m, base, &[(a1, &b1), (a2, &b1), (a3, &b3)])?;
    let a4 = p3.wrapping_add(0x1c);
    m.ram(a4, 4)?;
    m.write_u16(a1, new_h).unwrap();
    m.write_u16(a2, new_h).unwrap();
    m.write_u16(a3, 0).unwrap();
    let flags = word(m, a4).unwrap() | 0x100;
    m.write_u32(a4, flags).unwrap();
    c.gpr[6] = cur;
    c.gpr[5] = u32::from(new_h);
    c.gpr[4] = p3;
    c.gpr[0] = flags;
    call(c, 0x801b_1180, 0x8026_292c)
}

pub(super) fn update_mix_pack_lo(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const PAIRS: [(u32, u32); 9] = [
        (0x1e, 0x08),
        (0x20, 0x0c),
        (0x24, 0x10),
        (0x26, 0x14),
        (0x2a, 0x18),
        (0x2c, 0x1c),
        (0x30, 0x20),
        (0x32, 0x24),
        (0x22, 0x28),
    ];
    let src = c.gpr[31];
    let sp = c.gpr[1];
    for &(so, doff) in &PAIRS {
        m.ram(src.wrapping_add(so), 2)?;
        m.ram(sp.wrapping_add(doff), 2)?;
        m.ram(sp.wrapping_add(doff + 2), 2)?;
    }
    m.ram(src.wrapping_add(0x28), 2)?;
    for &(so, doff) in &PAIRS {
        let v = half(m, src.wrapping_add(so)).unwrap();
        m.write_u16(sp.wrapping_add(doff), v).unwrap();
        m.write_u16(sp.wrapping_add(doff + 2), 0).unwrap();
    }
    c.gpr[0] = u32::from(half(m, src.wrapping_add(0x28)).unwrap());
    c.gpr[3] = src;
    c.gpr[4] = sp.wrapping_add(8);
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    Some(0x8026_29ac)
}

pub(super) fn update_mix_pack_hi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[31];
    let sp = c.gpr[1];
    let delta = c.gpr[6] as u16;
    for off in [0x2c, 0x2e, 0x30, 0x32, 0x34, 0x36] {
        m.ram(sp.wrapping_add(off), 2)?;
    }
    m.ram(src.wrapping_add(0x2e), 2)?;
    m.ram(src.wrapping_add(0x34), 2)?;
    m.write_u16(sp.wrapping_add(0x2c), c.gpr[0] as u16).unwrap();
    m.write_u16(sp.wrapping_add(0x2e), delta).unwrap();
    let v1 = half(m, src.wrapping_add(0x2e)).unwrap();
    m.write_u16(sp.wrapping_add(0x30), v1).unwrap();
    m.write_u16(sp.wrapping_add(0x32), delta).unwrap();
    let v2 = half(m, src.wrapping_add(0x34)).unwrap();
    m.write_u16(sp.wrapping_add(0x34), v2).unwrap();
    m.write_u16(sp.wrapping_add(0x36), delta).unwrap();
    c.gpr[0] = u32::from(v2);
    call(c, 0x8026_4400, 0x8026_29d0)
}
