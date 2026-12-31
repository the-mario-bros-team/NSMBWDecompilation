//! Discovery service registration and the twelve-entry inquiry database.
use super::*;
const TABLE: u32 = BTM + 0x16e4;
const POINTER: u32 = BTM + 0x1678;
const CANCEL: u32 = 0x801f_a390;
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(POINTER, 4)?;
    push::<16, 31>(c, m)?;
    clear_service(c, m, 48)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(POINTER, 4)?;
    clear_service(c, m, 32)
}
fn clear_service(c: &mut Cpu, m: &mut Mem, next: u32) -> Option<u32> {
    let data = BTM + 0x6d4;
    m.write_u32(POINTER, data).unwrap();
    c.gpr[0] = data;
    c.gpr[4] = 0;
    c.gpr[5] = 0x1020;
    c.gpr[31] = BTM;
    c.gpr[3] = BTM + 0x658;
    call(c, CLEAR, c.pc + next)
}
struct Service {
    buffer: u32,
    attributes: u32,
    capacity: u32,
}
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let fields = base.wrapping_add(0x670);
    let ptr = base.wrapping_add(0x1678);
    m.ram(fields, 10)?;
    m.ram(ptr, 4)?;
    m.write_u16(fields, 1).unwrap();
    let svc = Service {
        buffer: word(m, ptr).unwrap(),
        attributes: fields + 4,
        capacity: 4000,
    };
    m.write_u16(svc.attributes, 2).unwrap();
    m.write_u16(fields + 8, 0x1002).unwrap();
    c.gpr[3] = svc.buffer;
    c.gpr[4] = svc.capacity;
    c.gpr[0] = 0x1002;
    c.gpr[6] = svc.attributes;
    c.gpr[5] = 1;
    c.gpr[7] = 0;
    c.gpr[8] = 0;
    call(c, 0x8021_ec2c, c.pc + 52)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = BTM;
    c.gpr[3] = BTM + 0x658;
    call(c, CANCEL, c.pc + 32)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x1674))?;
    masked(c, v, false, 0x8020_40d0, 12)
}
pub(super) fn find(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(LEVEL, 1)?;
    push::<32, 29>(c, m)?;
    let v = byte(m, LEVEL).unwrap();
    c.gpr[0] = v;
    c.gpr[4] = BTM;
    c.gpr[30] = TABLE;
    c.gpr[29] = c.gpr[3];
    branch(c, v.cmp(&3), v < 3, 0x8020_4bcc, 52)
}
pub(super) fn slot<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(26))?;
    if FIRST {
        c.gpr[31] = 0;
    }
    masked(c, v, false, 0x8020_4bfc, if FIRST { 16 } else { 12 })
}
pub(super) fn advance<const INDEX: usize, const SLOT: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let i = c.gpr[INDEX].wrapping_add(1);
    c.gpr[INDEX] = i;
    c.gpr[SLOT] = c.gpr[SLOT].wrapping_add(28);
    branch(c, i.cmp(&12), i < 12, TARGET, 16)
}
pub(super) fn cancel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = BTM;
    c.gpr[3] = BTM + 0x16c4;
    call(c, CANCEL, c.pc + 16)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[29].wrapping_add(0x1848))?;
    c.gpr[3] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_4f54, 12)
}
pub(super) fn remote(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[29].wrapping_add(0x16ae))?;
    masked(c, v & 1, false, 0x8020_4fa4, 12)
}
pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[29].wrapping_add(0x1844))?;
    masked(c, v, false, 0x8020_4fd8, 12)
}
pub(super) fn clear_flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[29];
    let flags = base.wrapping_add(0x1845);
    let state = base.wrapping_add(0x16b4);
    m.ram(flags, 3)?;
    m.ram(state, 4)?;
    m.ram(TABLE + 26, 1)?;
    m.write_u8(flags + 2, 0).unwrap();
    m.write_u8(flags, 0).unwrap();
    m.write_u32(state, 0).unwrap();
    let v = byte(m, TABLE + 26).unwrap();
    c.gpr[30] = 0;
    c.gpr[31] = BTM;
    c.gpr[28] = 0;
    c.gpr[27] = TABLE;
    masked(c, v, false, 0x8020_5024, 44)
}
pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[27].wrapping_add(26))?;
    masked(c, v, false, 0x8020_5024, 12)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, BTM + 0x16dc)?;
    c.gpr[31] = BTM;
    c.gpr[3] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_5054, 20)
}
pub(super) fn finish_reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = c.gpr[31].wrapping_add(0x16e0);
    let modes = c.gpr[29].wrapping_add(0x1698);
    m.ram(head, 4)?;
    m.ram(modes, 16)?;
    for p in [head, head + 2, modes, modes + 2, modes + 14, modes + 12] {
        m.write_u16(p, 0).unwrap();
    }
    c.gpr[0] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(288);
    call(c, 0x802d_cdc0, c.pc + 36)
}
