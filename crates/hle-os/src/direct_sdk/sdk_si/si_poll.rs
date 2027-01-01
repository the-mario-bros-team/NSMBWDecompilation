//! Serial Interface type probing, sampling rate configuration and DB debug
//! helpers (`0x801b_b680..0x801b_ba30`).

use super::*;

pub(super) fn get_type_disable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    call(c, DISABLE_IRQ, c.pc + 8)
}

pub(super) fn get_type_setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = c.gpr[27];
    let r6 = chan.wrapping_shl(2);
    let r0 = chan.wrapping_shl(3);
    let r30 = SI_TYPE.wrapping_add(r6);
    let r28 = word(m, r30)?;
    c.gpr[5] = SI_TYPE;
    c.gpr[4] = 0x8038_f870;
    c.gpr[6] = r6;
    c.gpr[0] = r0;
    c.gpr[28] = r28;
    c.gpr[30] = r30;
    c.gpr[29] = c.gpr[3];
    c.gpr[31] = 0x8038_f870u32.wrapping_add(r0);
    call(c, 0x801b_5fb0, c.pc + 44)
}

pub(super) fn get_type_elapsed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let hi = word(m, base)?;
    let lo = word(m, base.wrapping_add(4))?;
    let poll = word(m, SI_CTRL + 4)?;
    let (r8, ca1) = add3(!lo, c.gpr[4], 1);
    let (r7, _) = add3(!hi, c.gpr[3], u32::from(ca1));
    let (shifted, ca) = sraw_calc(128, c.gpr[27]);
    let bit = poll & shifted;
    set_ca(c, ca);
    c.gpr[6] = lo;
    c.gpr[5] = SI_CTRL;
    c.gpr[4] = poll;
    c.gpr[8] = r8;
    c.gpr[7] = r7;
    c.gpr[3] = 128;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_b724, 44)
}

fn compare_ticks(c: &mut Cpu, limit: u32, target: u32, bytes: u32) -> Option<u32> {
    let hi_s = c.gpr[7] ^ 0x8000_0000;
    let r0 = 0x8000_0000u32;
    let (r3, ca1) = add3(!c.gpr[8], limit, 1);
    let (_, ca2) = add3(!hi_s, r0, u32::from(ca1));
    let (r4, ca3) = add3(!r0, r0, u32::from(ca2));
    let neg = r4.wrapping_neg();
    set_ca(c, ca3);
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    c.gpr[4] = neg;
    branch(c, (neg as i32).cmp(&0), neg != 0, target, bytes)
}

pub(super) fn get_type_check_50ms(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bus = word(m, 0x8000_00f8)?;
    let r6 = 0x1062_4dd3u32;
    let q = ((u64::from(r6) * u64::from(bus >> 2)) >> 32) as u32;
    let ms = q >> 6;
    let limit = (ms as i32).wrapping_mul(50) as u32;
    c.gpr[6] = r6;
    c.gpr[5] = ms;
    compare_ticks(c, limit, 0x801b_b77c, 64)
}

pub(super) fn get_type_check_err(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ty = c.gpr[28];
    branch(c, ty.cmp(&8), ty == 8, 0x801b_b77c, 8)
}

pub(super) fn get_type_check_75ms(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let limit = (c.gpr[5] as i32).wrapping_mul(75) as u32;
    compare_ticks(c, limit, 0x801b_b7ac, 36)
}

pub(super) fn get_type_mark_no_resp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30], 0x80)?;
    c.gpr[0] = 0x80;
    Some(0x801b_b7b8)
}

pub(super) fn get_type_start_xfer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31];
    m.ram(dst, 8)?;
    m.ram(0x8000_00f8, 4)?;
    m.write_u32(dst.wrapping_add(4), c.gpr[4]).unwrap();
    m.write_u32(dst, c.gpr[3]).unwrap();
    let bus = word(m, 0x8000_00f8).unwrap();
    let q = ((u64::from(0x431b_de83u32) * u64::from(bus >> 2)) >> 32) as u32;
    let r10_lo = q >> 15;
    let r0_hi = q.rotate_left(23) & mask(9, 25);
    let r0 = r0_hi.wrapping_add(r10_lo);
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[13].wrapping_sub(20184);
    c.gpr[5] = 1;
    c.gpr[6] = c.gpr[30];
    c.gpr[7] = 3;
    c.gpr[8] = 0x801b_b3c0;
    c.gpr[9] = 0;
    c.gpr[0] = r0;
    c.gpr[10] = r0 >> 3;
    call(c, 0x801b_b250, c.pc + 84)
}

pub(super) fn get_type_leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 12)
}

pub(super) fn set_rate_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let rate = c.gpr[3];
    push::<32, 29>(c, m)?;
    c.gpr[31] = 0x8033_ffb8;
    c.gpr[29] = rate;
    branch(c, rate.cmp(&11), rate <= 11, 0x801b_b870, 44)
}

pub(super) fn set_rate_store_and_tv(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4ed0), c.gpr[29])?;
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_e010, c.pc + 12)
}

pub(super) fn set_rate_select_ntsc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[31];
    Some(0x801b_b8c8)
}

pub(super) fn set_rate_apply_xy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = c.gpr[5].wrapping_add(c.gpr[29].wrapping_shl(2));
    let x = u32::from(half(m, entry)?);
    let y = byte(m, entry.wrapping_add(2))?;
    let vi = u32::from(m.read_u16(VI_DTV).ok()?);
    let prog = vi & 1;
    let scaled_x = (prog + 1).wrapping_mul(x);
    c.gpr[0] = x;
    c.gpr[5] = prog;
    c.gpr[4] = y;
    c.gpr[3] = scaled_x;
    call(c, 0x801b_b160, c.pc + 40)
}

pub(super) fn refresh_rate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x4ed0))?;
    Some(0x801b_b840)
}

pub(super) fn db_check_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = word(m, c.gpr[13].wrapping_sub(0x4ec8))?;
    let flags = word(m, table.wrapping_add(4))?;
    let bit = slw(1, c.gpr[3]);
    c.gpr[4] = table;
    c.gpr[0] = bit;
    c.gpr[3] = flags & bit;
    Some(c.lr & !3)
}

pub(super) fn db_printf_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(112);
    store(m, sp, top)?;
    c.gpr[1] = sp;
    Some(if !c.cr_bit(6) { 0x801b_ba08 } else { c.pc + 8 })
}

pub(super) fn db_printf_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(8), 32)?;
    for i in 0..8u32 {
        m.write_u32(sp.wrapping_add(8 + i * 4), c.gpr[3 + i as usize])
            .unwrap();
    }
    c.gpr[1] = sp.wrapping_add(112);
    Some(c.lr & !3)
}
