//! Extension record checksum. Each entry resumes with live partial sums.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    stable_slot(c, m, 0x974)?;
    push::<16, 30>(c, m)?;
    let control = word(m, slot(c)).unwrap();
    let status = c.gpr[4] as i32;
    c.gpr[0] = c.gpr[3] << 2;
    c.gpr[6] = TABLE;
    c.gpr[9] = 0;
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = control;
    c.gpr[4] = crate::direct_sdk::wpad::output::destination(m, control).unwrap();
    branch(c, status.cmp(&0), status != 0, 0x801e_6bac, 56)
}
fn sum(bytes: &[u8]) -> u32 {
    bytes.iter().map(|&v| u32::from(v)).sum()
}

pub(super) fn pair<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = if FIRST { 0 } else { c.gpr[8] };
    let addr = c.gpr[4].wrapping_add(offset);
    let bytes = m.ram(addr, if FIRST { 13 } else { 14 })?;
    // The initial block ends with byte 12 still pending. Subsequent
    // iterations leave byte 13 for the following group instead.
    if FIRST {
        c.ctr = 2;
    }
    c.gpr[0] = bytes[if FIRST { 11 } else { 13 }].into();
    c.gpr[3] = bytes[12].into();
    c.gpr[6] = bytes[7].into();
    c.gpr[7] = addr + if FIRST { 7 } else { 14 };
    c.gpr[8] = offset.wrapping_add(14);
    c.gpr[9] = c.gpr[9].wrapping_add(sum(&bytes[..bytes.len() - 1]));
    Some(c.pc + 128)
}
pub(super) fn group<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[4].wrapping_add(c.gpr[8]);
    let tail = if FIRST { addr } else { c.gpr[7] };
    let prior = if FIRST {
        c.gpr[3].wrapping_add(byte(m, c.gpr[7].wrapping_add(6))?)
    } else {
        c.gpr[0]
    };
    let head = byte(m, addr)?;
    let bytes = m.ram(tail.wrapping_add(1), 6)?;
    c.gpr[9] = c.gpr[9].wrapping_add(prior).wrapping_add(head + sum(bytes));
    c.gpr[0] = bytes[5].into();
    c.gpr[3] = bytes[4].into();
    c.gpr[6] = head;
    c.gpr[7] = tail;
    c.gpr[8] = c.gpr[8].wrapping_add(7);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801e_6a74 } else { 0x801e_6b38 })
}
pub(super) fn checksum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[4].wrapping_add(c.gpr[8]);
    let total = c.gpr[9].wrapping_add(sum(m.ram(addr, 5)?));
    let expected = total.wrapping_add(0x55) & 255;
    let value = byte(m, c.gpr[4].wrapping_add(47))?;
    c.gpr[6] = addr;
    c.gpr[0] = expected;
    c.gpr[3] = value;
    c.gpr[9] = total;
    branch(c, value.cmp(&expected), value != expected, 0x801e_6b98, 64)
}
pub(super) fn error(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = (c.gpr[5] & 255) << 2;
    let addr = c.gpr[31].wrapping_add(off);
    store(m, addr.wrapping_add(56), (-4i32) as u32)?;
    c.gpr[0] = off;
    c.gpr[4] = (-4i32) as u32;
    c.gpr[3] = addr;
    Some(0x801e_6bbc)
}
