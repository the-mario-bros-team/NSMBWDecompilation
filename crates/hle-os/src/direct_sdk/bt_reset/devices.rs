//! Bluetooth device database lookup and publication.
use super::*;
const TABLE: u32 = BTM + 0x1f30;
const NEXT_ID: u32 = BTM + 0x1974;
const STRIDE: u32 = 0x88;
fn occupied(m: &Mem, p: u32) -> Option<u32> {
    Some(byte(m, p.wrapping_add(0x76))? & 0x80)
}
pub(super) fn search(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = occupied(m, TABLE)?;
    c.gpr[9] = BTM;
    c.gpr.copy_within(3..9, 24);
    c.gpr[30] = TABLE;
    c.gpr[31] = 0;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_2018, 52)
}
pub(super) fn check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = occupied(m, c.gpr[30])?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_2018, 12)
}
pub(super) fn compare_peer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[24];
    c.gpr[3] = c.gpr[30].wrapping_add(28);
    c.gpr[5] = 6;
    call(c, 0x802d_f098, c.pc + 16)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[31].wrapping_add(1);
    c.gpr[30] = c.gpr[30].wrapping_add(STRIDE);
    let i = c.gpr[31] as i32;
    branch(c, i.cmp(&16), i < 16, 0x8020_1ff0, 16)
}
pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0;
    compare(c, std::cmp::Ordering::Equal);
    Some(c.pc + 12)
}
pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[24];
    call(c, 0x8020_2288, c.pc + 8)
}
pub(super) fn allocated(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[3];
    branch(c, p.cmp(&0), p != 0, 0x8020_2068, 12)
}
pub(super) fn absent<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[REG] as i32;
    branch(c, p.cmp(&0), p == 0, TARGET, 8)
}
pub(super) fn clear<const REG: usize, const OFFSET: u32, const SIZE: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[4] = 0;
    c.gpr[5] = SIZE;
    call(c, 0x8000_46b4, c.pc + 16)
}
pub(super) fn values(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[28];
    let dst = c.gpr[30].wrapping_add(16);
    m.ram(src, 8)?;
    m.ram(dst, 8)?;
    let first = word(m, src)?;
    m.write_u32(dst, first).unwrap();
    let second = word(m, src + 4).unwrap();
    m.write_u32(dst + 4, second).unwrap();
    c.gpr[0] = second;
    let p = c.gpr[29] as i32;
    branch(c, p.cmp(&0), p == 0, 0x8020_2120, 24)
}
pub(super) fn payload(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = c.gpr[30].wrapping_add(0x76);
    let v = byte(m, flags)? | 16;
    put(m, flags, v)?;
    c.gpr[0] = v;
    c.gpr[4] = c.gpr[29];
    c.gpr[3] = c.gpr[30].wrapping_add(37);
    c.gpr[5] = 16;
    call(c, COPY, c.pc + 28)
}
pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb4, c.pc + 12)
}
pub(super) fn scan(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TABLE + 0x76, 1)?;
    push::<16, 30>(c, m)?;
    let v = occupied(m, TABLE).unwrap();
    c.gpr[0] = v;
    c.gpr[4] = BTM;
    c.gpr[31] = 0;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 0;
    c.ctr = 16;
    branch(c, v.cmp(&0), v != 0, 0x8020_22dc, 60)
}
pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = occupied(m, c.gpr[4].wrapping_add(0x1f30))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x8020_22dc, 12)
}
pub(super) fn slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let off = c.gpr[3].wrapping_mul(STRIDE);
    c.gpr[0] = off;
    c.gpr[3] = BTM.wrapping_add(off);
    c.gpr[31] = TABLE.wrapping_add(off);
    Some(0x8020_22e8)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(STRIDE);
    c.gpr[3] = c.gpr[3].wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8020_22b8 } else { c.pc + 12 })
}
pub(super) fn present(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[31] as i32;
    branch(c, p.cmp(&0), p != 0, 0x8020_22f8, 8)
}
pub(super) fn inquiry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 0x86)?;
    m.write_u8(p + 0x76, 0x80).unwrap();
    m.write_u8(p + 0x85, 0).unwrap();
    c.gpr[3] = c.gpr[30];
    c.gpr[0] = 0;
    call(c, 0x8020_4b6c, c.pc + 24)
}
pub(super) fn response(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3] as i32;
    c.gpr[4] = c.gpr[3];
    branch(c, p.cmp(&0), p == 0, 0x8020_2340, 12)
}
pub(super) fn class(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = BTM + 0x27ba;
    c.gpr[3] = c.gpr[31].wrapping_add(34);
    c.gpr[5] = 3;
    call(c, COPY, c.pc + 24)
}
pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30];
    c.gpr[3] = c.gpr[31].wrapping_add(28);
    c.gpr[5] = 6;
    call(c, COPY, c.pc + 16)
}
pub(super) fn handle(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x8020_11e8, c.pc + 8)
}
struct DeviceIdentity {
    record: u32,
    id: u32,
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 26)?;
    m.ram(NEXT_ID, 4)?;
    m.ram(c.gpr[1], 24)?;
    // Read the sequence after installing the handle. Either store can
    // overlap the saved registers, which are restored last.
    m.write_u16(p + 24, c.gpr[3] as u16).unwrap();
    let device = DeviceIdentity {
        record: p,
        id: word(m, NEXT_ID).unwrap(),
    };
    m.write_u32(device.record + 12, device.id).unwrap();
    m.write_u32(NEXT_ID, device.id.wrapping_add(1)).unwrap();
    c.gpr[5] = BTM;
    c.gpr[3] = device.record;
    c.gpr[4] = device.id;
    pop::<16, 30>(c, m)
}
