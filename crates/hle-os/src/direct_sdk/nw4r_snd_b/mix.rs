//! NW4R AxVoice mix volume comparison, delta ramp calculation and writeback
//! (`0x8026_2fe0..0x8026_3768`).

use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, byte, word, Cpu, Mem};
use super::compare_field;
use guest_cpu::XER_CA;
use std::cmp::Ordering;

pub(super) fn cmp_mix_half<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = u32::from(half(m, c.gpr[3].wrapping_add(0x1e + OFF))?);
    let b = u32::from(half(m, c.gpr[4].wrapping_add(OFF))?);
    c.gpr[5] = a;
    c.gpr[0] = b;
    branch(c, a.cmp(&b), a == b, c.pc + 24, 16)
}

pub(super) fn ret_one(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn cmp_mix_last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = u32::from(half(m, c.gpr[3].wrapping_add(0x34))?);
    let b = u32::from(half(m, c.gpr[4].wrapping_add(0x16))?);
    let or = b.wrapping_sub(a) | a.wrapping_sub(b);
    c.gpr[5] = a;
    c.gpr[0] = or;
    c.gpr[3] = or >> 31;
    Some(c.lr & !3)
}

pub(super) fn set_mix_enter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[17] = c.gpr[3];
    c.gpr[18] = c.gpr[4];
    call(c, 0x801b_1140, 0x8026_3210)
}

pub(super) fn set_mix_vpb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[17])?;
    c.gpr[4] = v;
    c.gpr[16] = c.gpr[3];
    compare_field::<1>(c, (v as i32).cmp(&0));
    Some(if v != 0 { 0x8026_322c } else { 0x8026_3220 })
}

pub(super) fn set_mix_pause_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[17].wrapping_add(0x1c))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x8026_3258, 12)
}

pub(super) fn set_mix_cr1_branch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(if c.cr & (1 << 25) != 0 {
        0x8026_3250
    } else {
        0x8026_3240
    })
}

pub(super) fn set_mix_state_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[4].wrapping_add(0x38))?);
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x8026_3250, 12)
}

pub(super) fn set_mix_playing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    branch(c, Ordering::Greater, true, 0x8026_32c0, 12)
}

pub(super) fn set_mix_call_cmp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[17];
    c.gpr[4] = c.gpr[18];
    call(c, 0x8026_2fe0, 0x8026_32cc)
}

pub(super) fn set_mix_copy_cur(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const REST: [(u32, u32); 11] = [
        (0x20, 0x0c),
        (0x22, 0x28),
        (0x24, 0x10),
        (0x26, 0x14),
        (0x28, 0x2c),
        (0x2a, 0x18),
        (0x2c, 0x1c),
        (0x2e, 0x30),
        (0x30, 0x20),
        (0x32, 0x24),
        (0x34, 0x34),
    ];
    let cur = c.gpr[17];
    let target = c.gpr[18];
    let sp = c.gpr[1];
    m.ram(cur.wrapping_add(0x1e), 2)?;
    m.ram(sp.wrapping_add(0x08), 2)?;
    m.ram(target, 2)?;
    for &(so, doff) in &REST {
        m.ram(cur.wrapping_add(so), 2)?;
        m.ram(sp.wrapping_add(doff), 2)?;
    }
    let r4 = u32::from(half(m, cur.wrapping_add(0x1e)).unwrap());
    m.write_u16(sp.wrapping_add(0x08), r4 as u16).unwrap();
    let r5 = u32::from(half(m, target).unwrap());
    let mut r0 = 0u32;
    for &(so, doff) in &REST {
        let v = half(m, cur.wrapping_add(so)).unwrap();
        m.write_u16(sp.wrapping_add(doff), v).unwrap();
        r0 = u32::from(v);
    }
    c.gpr[19] = c.gpr[3];
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    branch(c, r4.cmp(&r5), r4 != r5, 0x8026_3344, 112)
}

pub(super) fn zero_delta<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[REG] = 0;
    Some(c.pc + 0x24)
}

pub(super) fn ramp_delta<const A: usize, const B: usize, const DST: usize, const OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let next_dst = u32::from(half(m, c.gpr[18].wrapping_add(OFF))?);
    let next_cur = u32::from(half(m, c.gpr[17].wrapping_add(0x1e + OFF))?);
    let diff = c.gpr[B].wrapping_sub(c.gpr[A]) as i32;
    let prod = ((0x2aaa_aaabi64 * i64::from(diff)) >> 32) as u32;
    let neg = (prod as i32) < 0;
    let shifted = ((prod as i32) >> 4) as u32;
    let ca = neg && (prod & 0xf) != 0;
    let sign = shifted >> 31;
    c.xer = (c.xer & !XER_CA) | if ca { XER_CA } else { 0 };
    c.gpr[3] = sign;
    c.gpr[DST] = shifted.wrapping_add(sign);
    c.gpr[4] = next_dst;
    c.gpr[0] = next_cur;
    branch(
        c,
        next_cur.cmp(&next_dst),
        next_cur != next_dst,
        c.pc + 52,
        44,
    )
}

pub(super) fn cmp_channel<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = u32::from(half(m, c.gpr[18].wrapping_add(OFF))?);
    let cur = u32::from(half(m, c.gpr[17].wrapping_add(0x1e + OFF))?);
    c.gpr[4] = dst;
    c.gpr[0] = cur;
    branch(c, cur.cmp(&dst), cur != dst, c.pc + 24, 16)
}

pub(super) fn set_mix_store_deltas(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const SLOTS: [(usize, u32); 12] = [
        (31, 0x0a),
        (30, 0x0e),
        (29, 0x2a),
        (28, 0x12),
        (27, 0x16),
        (26, 0x2e),
        (25, 0x1a),
        (24, 0x1e),
        (23, 0x32),
        (22, 0x22),
        (21, 0x26),
        (20, 0x36),
    ];
    let sp = c.gpr[1];
    for &(_, off) in &SLOTS {
        m.ram(sp.wrapping_add(off), 2)?;
    }
    for &(reg, off) in &SLOTS {
        m.write_u16(sp.wrapping_add(off), c.gpr[reg] as u16)
            .unwrap();
    }
    c.gpr[3] = c.gpr[17];
    c.gpr[4] = sp.wrapping_add(8);
    c.gpr[5] = 0;
    call(c, 0x8026_4400, 0x8026_35dc)
}

pub(super) fn check_target_zero<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[18].wrapping_add(OFF))?);
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, c.pc + 20, 12)
}

pub(super) fn cmp_delta_ne<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), v != 0, c.pc + 16, 8)
}

pub(super) fn store_mix_half<const DST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[17].wrapping_add(DST);
    m.ram(addr, 2)?;
    m.write_u16(addr, c.gpr[0] as u16).unwrap();
    Some(c.pc + 24)
}
