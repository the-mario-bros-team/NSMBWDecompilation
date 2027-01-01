//! Checked E1 `__pformatter` format-string dispatch, conversion and padding
//! blocks (`0x802e_0bf0..0x802e_1498`).

use super::{branch, byte, call, pop, push, word, Cpu, Mem};

pub(super) fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<0x2d0, 15>(c, m)?;
    let sp = c.gpr[1];
    m.write_u8(sp.wrapping_add(9), 32).unwrap();
    let (r3, r4, r5, r6, r7) = (c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6], c.gpr[7]);
    c.gpr[15] = r5;
    c.gpr[17] = 0;
    c.gpr[20] = 0x8035_0000;
    c.gpr[21] = sp.wrapping_add(0x27f);
    c.gpr[22] = 0x802f_d9c0;
    c.gpr[23] = 37;
    c.gpr[24] = 32;
    c.gpr[25] = r3;
    c.gpr[26] = r4;
    c.gpr[27] = r6;
    c.gpr[28] = r7;
    Some(0x802e_1478)
}

pub(super) fn find_percent(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[15];
    c.gpr[4] = 37;
    call(c, 0x802e_1c10, 0x802e_0c44)
}

pub(super) fn check_percent(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[16] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802e_0c8c, 12)
}

pub(super) fn tail_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[5] = v;
    c.gpr[17] = c.gpr[17].wrapping_add(v);
    branch(c, (v as i32).cmp(&0), v == 0, 0x802e_1484, 16)
}

pub(super) fn write_literal(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[25];
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[15];
    c.ctr = target;
    call(c, target & !3, c.pc + 20)
}

pub(super) fn prefix_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let diff = c.gpr[3].wrapping_sub(c.gpr[15]);
    c.gpr[5] = diff;
    c.gpr[17] = c.gpr[17].wrapping_add(diff);
    branch(c, (diff as i32).cmp(&0), diff == 0, 0x802e_0cbc, 12)
}

pub(super) fn parse_format(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[16];
    c.gpr[4] = c.gpr[27];
    c.gpr[5] = c.gpr[1].wrapping_add(0x70);
    call(c, 0x802d_f4b8, 0x802e_0ccc)
}

pub(super) fn check_spec(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[1].wrapping_add(0x75))?;
    let idx = ch.wrapping_sub(37);
    c.gpr[4] = ch;
    c.gpr[15] = c.gpr[3];
    c.gpr[0] = idx;
    branch(c, idx.cmp(&0x53), idx > 0x53, 0x802e_1298, 20)
}

pub(super) fn switch_spec(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = c.gpr[20].wrapping_add(0xf58);
    let off = c.gpr[0].wrapping_shl(2);
    let target = word(m, table.wrapping_add(off))?;
    c.gpr[0] = off;
    c.gpr[3] = target;
    c.ctr = target;
    Some(target & !3)
}

pub(super) fn va_arg_word(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = 1;
    call(c, 0x802d_c6b8, c.pc + 12)
}

pub(super) fn load_int_arg(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = word(m, c.gpr[3])?;
    let mod_kind = byte(m, c.gpr[1].wrapping_add(0x74))?;
    c.gpr[31] = val;
    c.gpr[0] = mod_kind;
    branch(c, mod_kind.cmp(&2), mod_kind != 2, c.pc + 20, 16)
}

pub(super) fn format_int<const DST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let src = sp.wrapping_add(0x70);
    let dst = sp.wrapping_add(DST);
    m.ram(src, 16)?;
    m.ram(dst, 16)?;
    let w0 = word(m, src).unwrap();
    let w1 = word(m, src.wrapping_add(4)).unwrap();
    let w2 = word(m, src.wrapping_add(8)).unwrap();
    let w3 = word(m, src.wrapping_add(12)).unwrap();
    m.write_u32(dst, w0).unwrap();
    m.write_u32(dst.wrapping_add(4), w1).unwrap();
    m.write_u32(dst.wrapping_add(8), w2).unwrap();
    m.write_u32(dst.wrapping_add(12), w3).unwrap();
    c.gpr[8] = w0;
    c.gpr[7] = w1;
    c.gpr[6] = w2;
    c.gpr[0] = w3;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = sp.wrapping_add(0x280);
    c.gpr[5] = dst;
    call(c, 0x802d_fa74, c.pc + 48)
}

pub(super) fn check_formatted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[18] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x802e_1298, 12)
}

pub(super) fn finish_int_len(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[19] = c.gpr[21].wrapping_sub(c.gpr[18]);
    Some(0x802e_12dc)
}

pub(super) fn load_str_arg(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let s = word(m, c.gpr[3])?;
    c.gpr[18] = s;
    let alt = c.gpr[28] as i32;
    branch(c, alt.cmp(&0), alt == 0, 0x802e_1130, 12)
}

pub(super) fn str_memchr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = word(m, c.gpr[1].wrapping_add(0x7c))?;
    c.gpr[19] = n;
    c.gpr[3] = c.gpr[18];
    c.gpr[4] = 0;
    c.gpr[5] = n;
    call(c, 0x802d_f040, 0x802e_1190)
}

pub(super) fn set_str_len(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[19] = c.gpr[3];
    Some(0x802e_12dc)
}

pub(super) fn check_justify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let just = byte(m, c.gpr[1].wrapping_add(0x70))?;
    c.gpr[0] = just;
    c.gpr[16] = c.gpr[19];
    branch(c, (just as i32).cmp(&0), just == 0, 0x802e_13f8, 16)
}

pub(super) fn check_zero_pad(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    c.gpr[3] = 32;
    branch(c, v.cmp(&2), v != 2, 0x802e_12fc, 12)
}

pub(super) fn store_pad_check_plus(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(9);
    let src = c.gpr[18];
    m.ram(dst, 1)?;
    m.ram(src, 1)?;
    m.write_u8(dst, c.gpr[3] as u8).unwrap();
    let ch = m.ram(src, 1).unwrap()[0] as i8 as i32;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&43), ch == 43, 0x802e_1320, 20)
}

pub(super) fn check_width(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let width = word(m, c.gpr[1].wrapping_add(0x78))?;
    c.gpr[0] = width;
    let a = c.gpr[16] as i32;
    let b = width as i32;
    branch(c, a.cmp(&b), a < b, 0x802e_13c0, 12)
}

pub(super) fn write_formatted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[25];
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[18];
    c.gpr[5] = c.gpr[19];
    c.ctr = target;
    call(c, target & !3, 0x802e_1418)
}

pub(super) fn next_char<const ADD_LEN: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[15])? as i8 as i32;
    if ADD_LEN {
        c.gpr[17] = c.gpr[17].wrapping_add(c.gpr[16]);
    }
    c.gpr[0] = ch as u32;
    let next = if ADD_LEN { 16 } else { 12 };
    branch(c, ch.cmp(&0), ch != 0, 0x802e_0c38, next)
}

pub(super) fn exit<const RET_R17: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ret = c.gpr[17];
    let next = pop::<0x2d0, 15>(c, m)?;
    if RET_R17 {
        c.gpr[3] = ret;
    }
    Some(next)
}
