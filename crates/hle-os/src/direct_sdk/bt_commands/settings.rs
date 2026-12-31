//! Controller settings, local information and vendor payloads.
use super::link::{reverse, signed_high, Command, SEND};
use super::*;

pub(super) fn empty<const CODE: u32, const GROUP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Command {
        opcode: (GROUP << 8 | CODE) as u16,
        length: 0,
    }
    .emit(m, c.gpr[3], &[])?;
    c.gpr[0] = GROUP;
    if CODE == 3 {
        c.gpr[4] = 0;
        c.gpr[5] = 3;
        call(c, SEND, c.pc + 36)
    } else {
        c.gpr[4] = CODE;
        c.gpr[5] = 0;
        call(c, SEND, c.pc + 40)
    }
}

pub(super) fn buffer_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Command {
        opcode: 0x1005,
        length: 0,
    }
    .emit(m, c.gpr[3], &[])?;
    c.gpr[0] = 16;
    c.gpr[4..7].copy_from_slice(&[5, 0, 3]);
    Some(SEND)
}

pub(super) fn pin_type(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Command {
        opcode: 0xc0a,
        length: 1,
    }
    .emit(m, c.gpr[3], &[c.gpr[31] as u8])?;
    c.gpr[0] = 1;
    c.gpr[4..7].copy_from_slice(&[12, 10, 0]);
    call(c, SEND, c.pc + 48)
}

pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bytes = (c.gpr[4] as u16).to_le_bytes();
    Command {
        opcode: 0xc18,
        length: 2,
    }
    .emit(m, c.gpr[3], &bytes)?;
    c.gpr[0] = bytes[1].into();
    c.gpr[5..10].copy_from_slice(&[2, 12, 24, 0, 5]);
    Some(SEND)
}

pub(super) fn scan<const CODE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Command {
        opcode: 0xc00 | CODE as u16,
        length: 1,
    }
    .emit(m, c.gpr[3], &[c.gpr[4] as u8])?;
    c.gpr[0] = 1;
    c.gpr[5..9].copy_from_slice(&[12, CODE, 0, 4]);
    Some(SEND)
}

pub(super) fn class(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4];
    m.ram(src, 3)?;
    let out = Command {
        opcode: 0xc24,
        length: 3,
    }
    .start(m, c.gpr[3], 3)?;
    c.gpr[0] = reverse(m, src, out, 3);
    c.gpr[5..9].copy_from_slice(&[12, 36, 0, 6]);
    Some(SEND)
}

pub(super) fn host_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let [a, b] = (c.gpr[28] as u16).to_le_bytes();
    let [d, e] = (c.gpr[30] as u16).to_le_bytes();
    let [f, g] = (c.gpr[31] as u16).to_le_bytes();
    Command {
        opcode: 0xc33,
        length: 7,
    }
    .emit(m, c.gpr[3], &[a, b, c.gpr[29] as u8, d, e, f, g])?;
    c.gpr[0] = g.into();
    c.gpr[5] = signed_high(c, c.gpr[28]);
    c.gpr[4] = signed_high(c, c.gpr[30]);
    c.gpr[6..9].copy_from_slice(&[7, 12, 51]);
    call(c, SEND, c.pc + 84)
}

pub(super) fn name_length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[3] = c.gpr[4];
    call(c, 0x802d_c69c, c.pc + 36)
}

// Both copy loops leave the initial length comparison in CR1.
fn compare_length(c: &mut Cpu, len: i32) {
    let field = if len < 0 {
        8
    } else if len == 0 {
        2
    } else {
        4
    };
    c.cr = (c.cr & !0x0f00_0000) | ((field | (c.xer >> 31)) << 24);
}

pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out = Command {
        opcode: 0xc13,
        length: 248,
    }
    .start(m, c.gpr[31], 0)?;
    let n = c.gpr[3].wrapping_add(1) & 0xffff;
    c.gpr[0] = 248;
    c.gpr[3..9].copy_from_slice(&[12, 19, 0, out, n, 0]);
    compare_length(c, n as i32);
    Some(if n == 0 { 0x8020_e72c } else { c.pc + 64 })
}

pub(super) fn send_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, SEND, c.pc + 8)
}

pub(super) fn vendor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 11)?;
    let opcode = c.gpr[4] | 0xfc00;
    let length = c.gpr[5];
    let total = length.wrapping_add(3);
    // The outer length is a halfword even if the HCI length byte wraps.
    m.write_u16(p + 2, total as u16).unwrap();
    m.write_u16(p + 4, 0).unwrap();
    m.write_u8(p + 8, opcode as u8).unwrap();
    m.write_u8(p + 9, (opcode >> 8) as u8).unwrap();
    m.write_u8(p + 10, length as u8).unwrap();
    c.gpr[0] = signed_high(c, opcode);
    c.gpr[4] = 0;
    c.gpr[7..11].copy_from_slice(&[total, opcode, p + 11, 0]);
    compare_length(c, length as i32);
    Some(if length as i32 > 0 {
        c.pc + 52
    } else {
        0x8020_f344
    })
}

pub(super) fn groups<const N: usize, const LEFT: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let n = c.gpr[N];
    c.gpr[LEFT] = n.wrapping_sub(8);
    branch(c, (n as i32).cmp(&8), n as i32 <= 8, TARGET, 12)
}

pub(super) fn check_sign(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = 0;
    Some(if c.cr_bit(4) { 0x8020_f2b0 } else { c.pc + 8 })
}

pub(super) fn check_limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x8000_0000;
    c.gpr[0] = 0x7fff_fffe;
    let n = c.gpr[5] as i32;
    branch(c, n.cmp(&0x7fff_fffe), n > 0x7fff_fffe, 0x8020_f2b0, 16)
}

pub(super) fn enable_batch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = 1;
    compare(c, std::cmp::Ordering::Greater);
    Some(c.pc + 12)
}

pub(super) fn count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[7];
    c.gpr[0] = n.wrapping_add(7) >> 3;
    c.ctr = c.gpr[0];
    branch(c, (n as i32).cmp(&0), n as i32 <= 0, 0x8020_f31c, 20)
}

pub(super) fn batch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[6].wrapping_add(c.gpr[10]);
    let out = c.gpr[9];
    m.ram(src, 8)?;
    m.ram(out, 8)?;
    for i in 0..8 {
        let b = byte(m, src + i).unwrap();
        m.write_u8(out + i, b as u8).unwrap();
        c.gpr[0] = b;
    }
    c.gpr[4] = src;
    c.gpr[10] = c.gpr[10].wrapping_add(8);
    c.gpr[9] = out + 8;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { c.pc } else { c.pc + 80 })
}

pub(super) fn tail<
    const LEN: usize,
    const POS: usize,
    const BASE: usize,
    const SRC: usize,
    const DONE: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let (n, i) = (c.gpr[LEN], c.gpr[POS]);
    c.gpr[0] = n.wrapping_sub(i);
    c.ctr = c.gpr[0];
    c.gpr[SRC] = c.gpr[BASE].wrapping_add(i);
    let order = (i as i32).cmp(&(n as i32));
    branch(c, order, !order.is_lt(), DONE, 20)
}

pub(super) fn copy_byte<const SRC: usize, const OUT: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let b = byte(m, c.gpr[SRC])?;
    put(m, c.gpr[OUT], b)?;
    c.gpr[0] = b;
    c.gpr[SRC] += 1;
    c.gpr[OUT] += 1;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { c.pc } else { c.pc + 20 })
}
