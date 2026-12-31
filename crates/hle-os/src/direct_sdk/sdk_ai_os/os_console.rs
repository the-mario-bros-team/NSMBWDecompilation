//! OS console type, IOS build date, arena clear and startup banner report blocks.
use super::*;

const CR6_BIT: u32 = 1 << (31 - 6);

pub(super) fn decode_ios_date(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[3];
    m.ram(dst, 8)?;
    let r10 = word(m, 0xc000_3144)?;
    let r9 = word(m, 0xc000_3140)?;

    let b0 = (r9 >> 24) & 0xff;
    let b1 = (r9 >> 16) & 0xff;
    let b2 = (r9 >> 8) & 0xff;

    let r0 = (((r10 >> 4) & 0xf) * 10 + (r10 & 0xf)).wrapping_add(2000);
    let r5 = (r10 >> 8) & 0xf;
    let r4 = ((r10 >> 12) & 0xf) * 10 + r5;
    let r7 = (r10 >> 16) & 0xf;
    let r6 = ((r10 >> 20) & 0xf) * 10 + r7;

    m.write_u8(dst, b0 as u8).unwrap();
    m.write_u8(dst.wrapping_add(1), b1 as u8).unwrap();
    m.write_u8(dst.wrapping_add(2), b2 as u8).unwrap();
    m.write_u8(dst.wrapping_add(3), r9 as u8).unwrap();
    m.write_u8(dst.wrapping_add(4), r6 as u8).unwrap();
    m.write_u8(dst.wrapping_add(5), r4 as u8).unwrap();
    m.write_u16(dst.wrapping_add(6), r0 as u16).unwrap();

    c.gpr[0] = r0;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = r7;
    c.gpr[8] = b2;
    c.gpr[9] = r9;
    c.gpr[10] = r10;
    Some(c.lr & !3)
}

pub(super) fn type_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[13].wrapping_sub(0x5010);
    m.ram(slot, 4)?;
    push::<16, 31>(c, m)?;
    let v = word(m, slot).unwrap();
    c.gpr[3] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_9f08, 28)
}

pub(super) fn type_check_field(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[3].wrapping_add(0x2c))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x801a_9f14, 12)
}

pub(super) fn type_check_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bit = u32::from(half(m, 0x8000_30e6)?) & 0x8000;
    let rev = word(m, 0x8000_3138)?;
    c.gpr[0] = bit;
    c.gpr[3] = 0x8000_0000;
    c.gpr[31] = rev;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801a_a03c, 20)
}

pub(super) fn type_rev_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3].wrapping_add(0xfc00_0000);
    c.gpr[0] = v;
    c.gpr[3] = 0x1000_0021;
    branch(c, v.cmp(&0), v != 0, 0x801a_a120, 20)
}

pub(super) fn type_rev_33(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 33;
    Some(0x801a_a120)
}

pub(super) fn arena_sign_bit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3] >> 31;
    c.gpr[0] = bit;
    branch(c, bit.cmp(&0), bit != 0, c.pc + 0x50, 8)
}

pub(super) fn arena_sub<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[31].wrapping_sub(c.gpr[3]);
    call(c, TARGET, c.pc + 8)
}

pub(super) fn arena_cap_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    const LIMIT: u32 = 0x0004_0000;
    c.gpr[0] = LIMIT;
    let ord = c.gpr[31].cmp(&LIMIT);
    branch(c, ord, !ord.is_gt(), c.pc + 0x18, 12)
}

pub(super) fn arena_tail_ptr(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3].wrapping_add(c.gpr[31].wrapping_add(0xfffc_0000));
    Some(c.pc + 0x10)
}

pub(super) fn arena_flush(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0x0004_0000;
    call(c, 0x801a_c470, c.pc + 12)
}

pub(super) fn app_flag_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[4].wrapping_add(0xc))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_a520, 12)
}

pub(super) fn set_sim_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, 0x8038_e542)?) | 0x8000;
    m.ram(0x8000_30e6, 2)?;
    m.write_u16(0x8000_30e6, v as u16).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = 0x8000_0000;
    c.gpr[4] = 0x8038_e540;
    Some(c.lr & !3)
}

pub(super) fn banner_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = 0x8033_22b8;
    c.gpr[3] = 0x8033_2300;
    c.cr &= !CR6_BIT;
    Some(c.pc + 36)
}

pub(super) fn banner_header(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    c.gpr[3] = base.wrapping_add(88);
    c.gpr[4] = base.wrapping_add(112);
    c.gpr[5] = base.wrapping_add(124);
    c.cr &= !CR6_BIT;
    Some(c.pc + 16)
}

pub(super) fn report_str<const REG: usize, const OFF: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[REG].wrapping_add(OFF);
    c.cr &= !CR6_BIT;
    Some(c.pc + 8)
}

pub(super) fn banner_top_nibble(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 0xf000_0000;
    c.gpr[4] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_a5c0, 8)
}

pub(super) fn banner_type_arg(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = c.gpr[31].wrapping_add(232);
    c.cr &= !CR6_BIT;
    Some(c.pc + 12)
}

pub(super) fn banner_ios_ver(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, 0xc000_3140)?;
    let r30 = word(m, 0xc000_3144)?;
    c.gpr[0] = r0;
    c.gpr[3] = c.gpr[31].wrapping_add(384);
    c.gpr[4] = (r0 >> 16) & 0xff;
    c.gpr[5] = (r0 >> 8) & 0xff;
    c.gpr[6] = r0 & 0xff;
    c.gpr[30] = r30;
    c.cr &= !CR6_BIT;
    Some(c.pc + 32)
}

pub(super) fn banner_ios_date(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let x = c.gpr[30];
    let y = (((x >> 4) & 0xf) * 10 + (x & 0xf)).wrapping_add(2000);
    let r8 = (x >> 16) & 0xf;
    let r7 = (x >> 8) & 0xf;
    let r4 = (((x >> 20) & 0xf) * 10 + r8) & 0xff;
    let r0 = ((x >> 12) & 0xf) * 10 + r7;
    c.gpr[0] = r0;
    c.gpr[3] = c.gpr[31].wrapping_add(412);
    c.gpr[4] = r4;
    c.gpr[5] = r0 & 0xff;
    c.gpr[6] = y & 0xffff;
    c.gpr[7] = r7;
    c.gpr[8] = r8;
    c.cr &= !CR6_BIT;
    Some(c.pc + 72)
}

pub(super) fn banner_mem_mb(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sum = c.gpr[3].wrapping_add(c.gpr[30]);
    c.gpr[0] = sum;
    c.gpr[3] = c.gpr[31].wrapping_add(424);
    c.gpr[4] = sum >> 20;
    c.cr &= !CR6_BIT;
    Some(c.pc + 16)
}

pub(super) fn banner_arena<const OFF: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[5] = c.gpr[30];
    c.gpr[3] = c.gpr[31].wrapping_add(OFF);
    c.cr &= !CR6_BIT;
    Some(c.pc + 16)
}
