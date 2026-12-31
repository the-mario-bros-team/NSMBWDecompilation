//! Remote name requests, completion records and manager initialization.
use super::*;

pub(super) fn request(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = BTM;
    c.gpr.copy_within(3..8, 23);
    c.gpr[28..31].fill(1);
    call(c, 0x8020_2914, c.pc + 44)
}
pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x8020_593c, 8)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = byte(m, c.gpr[31].wrapping_add(0x16ae))?;
    let overlap = flags & c.gpr[25];
    c.gpr[3] = flags;
    c.gpr[0] = overlap;
    branch(c, overlap.cmp(&0), overlap != 0, 0x8020_5a1c, 12)
}
pub(super) fn mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[25];
    branch(c, v.cmp(&1), v != 1, 0x8020_5988, 8)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[23];
    c.gpr[3] = c.gpr[31].wrapping_add(0x16a8);
    c.gpr[5] = 6;
    call(c, COPY, c.pc + 16)
}
pub(super) fn arm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[26];
    c.gpr[3] = c.gpr[31].wrapping_add(0x1680);
    c.gpr[4] = 10;
    call(c, 0x801f_a320, c.pc + 16)
}
pub(super) fn submit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[23];
    c.gpr[4] = 1;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    call(c, 0x8020_d700, c.pc + 20)
}
pub(super) fn queued(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[29] = c.gpr[3];
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_5a14, 12)
}
pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(0x16ae);
    let v = byte(m, p)? | c.gpr[25];
    put(m, p, v)?;
    c.gpr[0] = v;
    Some(0x8020_5a20)
}
pub(super) fn done<const BUSY: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if BUSY {
        c.gpr[28] = 2;
    }
    c.gpr[3] = c.gpr[28];
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb0, c.pc + if BUSY { 16 } else { 12 })
}
struct PendingName {
    callback: u32,
    flags: u32,
}
pub(super) fn cancel(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let request = PendingName {
        callback: word(m, BTM + 0x167c)?,
        flags: byte(m, BTM + 0x16ae)?,
    };
    c.gpr[31] = BTM;
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[30] = request.callback;
    c.gpr[28] = c.gpr[6];
    c.gpr[29] = request.flags;
    c.gpr[3] = BTM + 0x1680;
    call(c, 0x801f_a390, c.pc + 36)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(0x16ae), 0)?;
    c.gpr[3] = 0;
    let error = c.gpr[28] as i32;
    branch(c, error.cmp(&0), error != 0, 0x8020_5b34, 16)
}
pub(super) fn limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let length = c.gpr[27];
    c.gpr[4] = c.gpr[1].wrapping_add(12);
    c.gpr[3] = 248;
    branch(c, length.cmp(&248), length >= 248, 0x8020_5a98, 16)
}
pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(8);
    let len = c.gpr[3] & 0xffff;
    m.ram(dst, 4)?;
    m.write_u16(dst + 2, len as u16).unwrap();
    m.write_u16(dst, 0).unwrap();
    c.gpr[5] = len;
    c.gpr[0] = 0;
    c.gpr[3] = len;
    branch(c, len.cmp(&0), len == 0, 0x8020_5b44, 24)
}
pub(super) fn chunks(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[5] >> 3;
    c.gpr[0] = count;
    c.ctr = count;
    branch(c, count.cmp(&0), count == 0, 0x8020_5b14, 12)
}
pub(super) fn transfer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[26];
    let dst = c.gpr[4];
    m.ram(src, 8)?;
    m.ram(dst, 8)?;
    for i in 0..8 {
        let b = byte(m, src + i).unwrap();
        m.write_u8(dst + i, b as u8).unwrap();
        c.gpr[0] = b;
    }
    c.gpr[5] = c.gpr[5].wrapping_sub(8);
    c.gpr[26] = src + 8;
    c.gpr[4] = dst + 8;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8020_5abc } else { c.pc + 80 })
}
pub(super) fn tail(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3] & 7;
    c.gpr[3] = n;
    branch(c, n.cmp(&0), n == 0, 0x8020_5b44, 8)
}
pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0x16a8);
    c.gpr[4] = 0;
    c.gpr[5] = 6;
    call(c, CLEAR, c.pc + 16)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[29] & 1;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_5b7c, 8)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0x27c4;
    c.gpr[31] = 0x803d_0000;
    c.gpr[3] = BTM;
    call(c, CLEAR, c.pc + 36)
}
pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x1b78);
    put(m, base.wrapping_add(0x27c0), 0)?;
    c.gpr[3] = base;
    c.gpr[0] = 0;
    call(c, 0x8020_5088, c.pc + 16)
}
pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, 0x8020_8988, c.pc + 8)
}
