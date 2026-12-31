//! Controller storage requests and callback framing.
//! Payload bytes are opaque and stay in guest buffers.
use super::*;
const OWNER: u32 = BTM + 0x570;
pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(OWNER, 4)?;
    push::<32, 29>(c, m)?;
    let cb = word(m, OWNER).unwrap();
    c.gpr[0] = cb;
    c.gpr[5] = BTM;
    c.gpr[31] = 0;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_3ae4, 56)
}
pub(super) fn all(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, LEVEL)?;
    c.gpr[31] = 1;
    c.gpr[29] = c.gpr[1].wrapping_add(8);
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v < 4, 0x8020_3b2c, 28)
}
pub(super) fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, OWNER, c.gpr[30])?;
    c.gpr[6] = BTM;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[31];
    call(c, 0x8020_e33c, c.pc + 24)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(OWNER, 4)?;
    push::<16, 32>(c, m)?;
    let cb = word(m, OWNER).unwrap();
    m.write_u32(OWNER, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = BTM;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_3d88, 40)
}
pub(super) fn reply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(8);
    let src = c.gpr[3];
    m.ram(dst, 6)?;
    m.ram(src, 5)?;
    m.write_u8(dst, 2).unwrap();
    let status = byte(m, src).unwrap();
    m.write_u8(dst + 1, status as u8).unwrap();
    for off in [1, 3] {
        let high = byte(m, src + off + 1).unwrap();
        let low = byte(m, src + off).unwrap();
        let count = (high << 8) | low;
        m.write_u16(dst + off + 1, count as u16).unwrap();
        c.gpr[0] = count;
        c.gpr[4] = low;
    }
    c.gpr[3] = dst;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 68)
}
pub(super) fn event(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(OWNER, 4)?;
    push::<32, 32>(c, m)?;
    let cb = word(m, OWNER).unwrap();
    c.gpr[4] = BTM;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_3fd8, 32)
}
pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[3].wrapping_add(2);
    c.gpr[4] = 0;
    Some(0x8020_3fc0)
}
struct Entry {
    record: u32,
    scratch: u32,
}
impl Entry {
    fn at(c: &Cpu) -> Self {
        Self {
            record: c.gpr[5],
            scratch: c.gpr[1].wrapping_add(8),
        }
    }
}
// The original two block limits leave one byte live in r0 at each boundary.
// Preserve forward read/write order even when the frame overlaps the entry.
pub(super) fn stage(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let Entry { record, scratch } = Entry::at(c);
    m.ram(record, 19)?;
    m.ram(scratch.wrapping_add(4), 12)?;
    for i in 0..6 {
        c.gpr[11 - i] = byte(m, record + i as u32).unwrap();
    }
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    for i in 0..12 {
        let b = byte(m, record + 6 + i).unwrap();
        m.write_u8(scratch.wrapping_add(15 - i), b as u8).unwrap();
    }
    c.gpr[0] = byte(m, record + 18).unwrap();
    Some(c.pc + 128)
}
pub(super) fn reverse(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let Entry { record, scratch } = Entry::at(c);
    m.ram(record, 22)?;
    m.ram(scratch, 10)?;
    m.write_u8(scratch + 3, c.gpr[0] as u8).unwrap();
    for i in 0..3 {
        let b = byte(m, record + 19 + i).unwrap();
        m.write_u8(scratch + 2 - i, b as u8).unwrap();
    }
    for i in 0..6 {
        m.write_u8(record + i, c.gpr[6 + i as usize] as u8).unwrap();
    }
    for i in 0..9 {
        let b = byte(m, scratch + i).unwrap();
        m.write_u8(record + 6 + i, b as u8).unwrap();
    }
    c.gpr[0] = byte(m, scratch + 9).unwrap();
    Some(c.pc + 128)
}
pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = Entry::at(c);
    let dst = entry.record.wrapping_add(15);
    let src = entry.scratch.wrapping_add(10);
    let count = c.gpr[3].wrapping_add(1);
    m.ram(dst, 7)?;
    m.ram(src, 6)?;
    m.ram(count, 1)?;
    m.write_u8(dst, c.gpr[0] as u8).unwrap();
    for i in 0..6 {
        let b = byte(m, src + i).unwrap();
        m.write_u8(dst + 1 + i, b as u8).unwrap();
    }
    c.gpr[5] = dst + 7;
    test_count(c, byte(m, count).unwrap(), 72)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    test_count(c, byte(m, c.gpr[3].wrapping_add(1))?, 16)
}
fn test_count(c: &mut Cpu, n: u32, next: u32) -> Option<u32> {
    let i = c.gpr[4] & 255;
    c.gpr[0] = n;
    c.gpr[6] = i;
    branch(c, i.cmp(&n), i < n, 0x8020_3e88, next)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 8)
}
