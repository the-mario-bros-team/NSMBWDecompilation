//! HID host API requests. Allocation, clearing, payload copies and queue posts
//! each return to their own caller boundary.
use super::*;

const ALLOC: u32 = 0x801f_6fb0;
const SEND: u32 = 0x801f_a850;
fn save_pair(c: &mut Cpu, m: &mut Mem) -> Option<()> {
    push::<32, 29>(c, m)?;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    Some(())
}
pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save_pair(c, m)?;
    call(c, 0x801f_8640, c.pc + 36)
}
pub(super) fn register(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 23;
    c.gpr[4] = c.gpr[2].wrapping_sub(0x4c90);
    call(c, 0x801f_a83c, c.pc + 12)
}
pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 52;
    call(c, ALLOC, c.pc + 8)
}
pub(super) fn allocated<const END: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[31] = p;
    branch(c, (p as i32).cmp(&0), p == 0, END, 12)
}
pub(super) fn clear<const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    c.gpr[5] = SIZE;
    call(c, ZERO, c.pc + 12)
}
pub(super) fn post_enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 52)?;
    m.write_u16(p, 0x170c).unwrap();
    m.write_u32(p + 48, c.gpr[30]).unwrap();
    m.write_u8(p + 8, c.gpr[29] as u8).unwrap();
    c.gpr[0] = 0x170c;
    c.gpr[3] = p;
    call(c, SEND, c.pc + 24)
}
pub(super) fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save_pair(c, m)?;
    c.gpr[3] = 20;
    call(c, ALLOC, c.pc + 40)
}
struct WriteRequest {
    handle: u16,
    payload: u32,
}
pub(super) fn post_write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 20)?;
    let data = WriteRequest {
        handle: c.gpr[29] as u16,
        payload: c.gpr[30],
    };
    m.write_u16(p, 0x1708).unwrap();
    m.write_u16(p + 6, data.handle).unwrap();
    m.write_u8(p + 8, 10).unwrap();
    m.write_u16(p + 12, 0).unwrap();
    m.write_u8(p + 9, 2).unwrap();
    m.write_u32(p + 16, data.payload).unwrap();
    m.write_u8(p + 10, 0).unwrap();
    c.gpr[0] = 2;
    c.gpr[5] = 10;
    c.gpr[4] = 0;
    c.gpr[3] = p;
    call(c, SEND, c.pc + 52)
}
pub(super) fn maintenance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..8, 26);
    c.gpr[3] = 28;
    call(c, ALLOC, c.pc + 28)
}
struct Maintenance {
    attributes: u16,
    subclass: u8,
    application: u8,
    descriptor: u32,
}
pub(super) fn fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 20)?;
    let data = Maintenance {
        attributes: c.gpr[27] as u16,
        subclass: c.gpr[28] as u8,
        application: c.gpr[29] as u8,
        descriptor: c.gpr[30],
    };
    m.write_u16(p, 0x170a).unwrap();
    m.write_u16(p + 16, 11).unwrap();
    m.write_u16(p + 6, 255).unwrap();
    m.write_u16(p + 14, data.attributes).unwrap();
    m.write_u8(p + 18, data.subclass).unwrap();
    m.write_u8(p + 19, data.application).unwrap();
    c.gpr[0] = 255;
    c.gpr[5] = 8;
    c.gpr[4] = data.descriptor;
    c.gpr[3] = p + 20;
    call(c, COPY, c.pc + 52)
}
pub(super) fn peer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[26];
    c.gpr[3] = c.gpr[31].wrapping_add(8);
    call(c, COPY_ADDRESS, c.pc + 12)
}
pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, SEND, c.pc + 8)
}
pub(super) fn queue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[3] = 8;
    call(c, ALLOC, c.pc + 24)
}
pub(super) fn post_queue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 2)?;
    m.write_u16(p, 0x170e).unwrap();
    c.gpr[0] = 0x170e;
    c.gpr[3] = p;
    call(c, SEND, c.pc + 16)
}
