//! Checked E1 OS font ROM reading and encoding checks (`0x801b_0170..0x801b_0f40`).

use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, byte, push, store, Cpu, Mem};
use std::cmp::Ordering;

pub(super) fn read_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = kind;
    c.gpr[30] = c.gpr[5];
    branch(c, kind.cmp(&1), kind != 1, 0x801b_01f0, 20)
}

pub(super) fn setup_rom(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x0020_0000;
    c.gpr[26] = c.gpr[28];
    c.gpr[31] = 0x001f_cf00;
    c.gpr[27] = 0x3000;
    Some(0x801b_0238)
}

pub(super) fn chunk_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rem = c.gpr[27] as i32;
    c.gpr[25] = 256;
    branch(c, rem.cmp(&256), rem > 256, 0x801b_0214, 12)
}

pub(super) fn read_chunk<const CLAMP: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if CLAMP {
        c.gpr[25] = c.gpr[27];
    }
    let len = c.gpr[25];
    c.gpr[27] = c.gpr[27].wrapping_sub(len);
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = len;
    c.gpr[5] = c.gpr[31];
    call(c, 0x801b_4310, 0x801b_0228)
}

pub(super) fn next_chunk<const STEP: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if STEP {
        let len = c.gpr[25];
        c.gpr[31] = c.gpr[31].wrapping_add(len);
        c.gpr[26] = c.gpr[26].wrapping_add(len);
    }
    let rem = c.gpr[27] as i32;
    branch(
        c,
        rem.cmp(&0),
        rem > 0,
        0x801b_0204,
        if STEP { 16 } else { 8 },
    )
}

pub(super) fn check_magic(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = byte(m, c.gpr[28])?;
    c.gpr[0] = first;
    branch(c, first.cmp(&0x59), first != 0x59, 0x801b_026c, 12)
}

pub(super) fn clear_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0;
    branch(c, Ordering::Equal, false, 0x801b_0280, 12)
}

pub(super) fn return_zero<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(TARGET)
}

pub(super) fn load_encoding(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let enc_addr = c.gpr[13].wrapping_sub(0x6158);
    m.ram(enc_addr, 2)?;
    push::<16, 31>(c, m)?;
    // Reload after stack stores in case `enc_addr` aliases the frame.
    let enc = u32::from(half(m, enc_addr).unwrap());
    c.gpr[5] = c.gpr[3];
    c.gpr[0] = enc;
    branch(c, enc.cmp(&0xffff), enc == 0xffff, 0x801b_0d84, 32)
}

pub(super) fn check_encoding(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let enc = c.gpr[0] & 0xffff;
    let shifted = enc.wrapping_sub(3);
    c.gpr[4] = enc;
    c.gpr[0] = shifted;
    branch(c, shifted.cmp(&2), shifted <= 2, 0x801b_0e84, 16)
}

pub(super) fn is_ansi(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let enc = c.gpr[4] as i32;
    branch(c, enc.cmp(&0), enc == 0, 0x801b_0de4, 8)
}

pub(super) fn load_ansi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4fbc), c.gpr[3])?;
    c.gpr[3] = c.gpr[3].wrapping_add(0x0001_d120);
    c.gpr[4] = 0;
    call(c, 0x801b_0170, 0x801b_0df8)
}
