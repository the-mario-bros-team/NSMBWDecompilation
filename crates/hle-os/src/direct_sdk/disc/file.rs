//! Synchronous and asynchronous file reads share bounds and offset rules.
use super::records::{Command, File};
use super::*;

pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801c_f3d0, c.pc + 16)
}

pub(super) fn begin<const ASYNC: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[6] as i32;
    if ASYNC {
        c.gpr.copy_within(3..9, 26);
    } else {
        c.gpr.copy_within(3..6, 27);
        c.gpr[31] = c.gpr[6];
        c.gpr[30] = c.gpr[7];
    }
    let bytes = if ASYNC { 32 } else { 28 };
    branch(c, offset.cmp(&0), offset < 0, c.pc + bytes + 12, bytes)
}

pub(super) fn offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = File::field(m, c.gpr[3], 52)?;
    c.gpr[0] = len;
    branch(c, c.gpr[6].cmp(&len), c.gpr[6] <= len, c.pc + 36, 12)
}

pub(super) fn end<const OFFSET: usize, const SIZE: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let end = c.gpr[OFFSET].wrapping_add(c.gpr[SIZE]);
    c.gpr[4] = end;
    branch(c, (end as i32).cmp(&0), (end as i32) < 0, c.pc + 24, 8)
}

pub(super) fn limit<const FILE: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = File::field(m, c.gpr[FILE], 52)?;
    let bound = len.wrapping_add(32);
    c.gpr[3] = len;
    c.gpr[0] = bound;
    branch(c, c.gpr[4].cmp(&bound), c.gpr[4] < bound, c.pc + 40, 16)
}

struct Read {
    file: u32,
    destination: u32,
    bytes: u32,
    offset: u32,
    priority: u32,
}

pub(super) fn submit<const ASYNC: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = if ASYNC { 26 } else { 27 };
    let read = Read {
        file: c.gpr[first],
        destination: c.gpr[first + 1],
        bytes: c.gpr[first + 2],
        offset: c.gpr[if ASYNC { 29 } else { 31 }],
        priority: c.gpr[if ASYNC { 31 } else { 30 }],
    };
    let base = File::field(m, read.file, 48)?;
    if ASYNC {
        store(m, read.file.wrapping_add(56), c.gpr[30])?;
    }
    let words = ((read.offset as i32) >> 2) as u32;
    // Arithmetic shift records discarded one bits only for negative input.
    let carry = (read.offset as i32) < 0 && read.offset & 3 != 0;
    c.xer = (c.xer & !(1 << 29)) | (u32::from(carry) << 29);
    c.gpr[6] = base.wrapping_add(words);
    c.gpr[0] = words;
    c.gpr[7] = if ASYNC { 0x801c_ab00 } else { 0x801c_ac50 };
    c.gpr[3] = read.file;
    c.gpr[4] = read.destination;
    c.gpr[5] = read.bytes;
    c.gpr[8] = read.priority;
    call(c, 0x801c_ecc0, c.pc + if ASYNC { 44 } else { 40 })
}

pub(super) fn accepted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = 1;
    call(c, 0x802d_cdbc, c.pc + 12)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = File::field(m, c.gpr[4], 56)?;
    c.gpr[12] = addr;
    branch(c, (addr as i32).cmp(&0), addr == 0, c.lr & !3, 12)
}

pub(super) fn invoke(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    Some(c.ctr & !3)
}

pub(super) fn wait<const SAVE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = Command::field(m, c.gpr[27], 12)?;
    if SAVE {
        c.gpr[31] = c.gpr[3];
    }
    c.gpr[0] = state;
    compare(c, (state as i32).cmp(&0));
    Some(if state == 0 { 0x801c_abf0 } else { 0x801c_abf8 })
}

pub(super) fn transferred(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[30] = Command::field(m, c.gpr[27], 32)?;
    Some(0x801c_ac24)
}

pub(super) fn sleep(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = sda(c, WAITERS);
    call(c, 0x801b_5c90, c.pc + 8)
}

pub(super) fn resume(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 12)
}

pub(super) fn wake(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = sda(c, WAITERS);
    Some(0x801b_5d80)
}
