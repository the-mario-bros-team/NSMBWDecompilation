//! Device registration, message construction and action selection.
use super::*;

pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0x104;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = DM;
    call(c, ZERO, c.pc + 40)
}
pub(super) fn register<const ID: u32, const FIELD: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = ID;
    c.gpr[4] = c.gpr[2].wrapping_sub(FIELD);
    call(c, 0x801f_a83c, c.pc + 12)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    m.ram(ptr, 12)?;
    m.write_u16(ptr, 0x100).unwrap();
    m.write_u32(ptr + 8, c.gpr[31]).unwrap();
    c.gpr[0] = 0x100;
    call(c, SEND, c.pc + 16)
}
pub(super) fn ok(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x801f_cee4)
}
pub(super) fn lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    call(c, 0x801f_8640, c.pc + 20)
}
pub(super) fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    call(c, 0x801f_8650, c.pc + 8)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[31];
    let target = pop::<16, 31>(c, m)?;
    c.gpr[3] = value;
    Some(target)
}
pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 40;
    call(c, ALLOC, c.pc + 32)
}
pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    m.ram(ptr, 2)?;
    m.write_u16(ptr, 0x102).unwrap();
    c.gpr[0] = 0x102;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = 32;
    c.gpr[3] = ptr.wrapping_add(8);
    call(c, 0x802e_19f8, c.pc + 24)
}
pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, SEND, c.pc + 8)
}
pub(super) fn flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 0x110;
    call(c, ALLOC, c.pc + 36)
}
pub(super) fn visibility(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    m.ram(ptr, 10)?;
    m.write_u16(ptr, 0x103).unwrap();
    m.write_u8(ptr + 8, c.gpr[30] as u8).unwrap();
    m.write_u8(ptr + 9, c.gpr[31] as u8).unwrap();
    c.gpr[0] = 0x103;
    call(c, SEND, c.pc + 20)
}
pub(super) fn new_device(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    c.gpr[27] = c.gpr[6];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[31] = 0;
    c.gpr[4] = 0;
    c.gpr[5] = 8;
    call(c, ZERO, c.pc + 36)
}
pub(super) fn optional(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[27] as i32;
    branch(c, ptr.cmp(&0), ptr == 0, 0x801f_d210, 8)
}
pub(super) fn add(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[8] = c.gpr[29];
    c.gpr[7] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    call(c, 0x8020_1fb4, c.pc + 28)
}
pub(super) fn added(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3];
    call(c, 0x801f_8650, c.pc + 8)
}
pub(super) fn convert(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[28] & 255;
    c.gpr[0] = status.leading_zeros();
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    c.gpr[3] = u32::from(status == 0);
    call(c, 0x802d_cdc0, c.pc + 20)
}

const ACTIONS: u32 = 0x802f_6ec4;
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[3], 2)?;
    // The frame can overlap the event. Check every possible first column
    // before observing the event in its post-save state.
    m.ram(ACTIONS, 256 * 3)?;
    push::<32, 28>(c, m)?;
    let index = u32::from(half(m, c.gpr[3]).unwrap() & 255);
    let offset = index * 3;
    let action = byte(m, ACTIONS + offset).unwrap();
    c.gpr[0] = action;
    c.gpr[31] = 0x802f_6e90;
    c.gpr[30] = ACTIONS;
    c.gpr[29] = 0;
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = offset;
    c.gpr[4] = index;
    branch(c, action.cmp(&13), action == 13, 0x801f_d350, 84)
}
pub(super) fn action(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = u32::from(half(m, c.gpr[28])? & 255);
    let offset = index * 3;
    let action = byte(m, c.gpr[30].wrapping_add(c.gpr[29]).wrapping_add(offset))?;
    c.gpr[3] = offset;
    c.gpr[0] = action;
    c.gpr[4] = index;
    branch(c, action.cmp(&13), action == 13, 0x801f_d350, 32)
}
pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[0] & 255) * 4;
    let target = word(m, c.gpr[31].wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[28];
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 20)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[29].wrapping_add(1);
    let col = c.gpr[29] as i32;
    branch(c, col.cmp(&2), col < 2, 0x801f_d310, 12)
}
pub(super) fn handled(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = pop::<32, 28>(c, m)?;
    c.gpr[3] = 1;
    Some(target)
}
pub(super) fn power(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[3] = 0x803d_1918;
    c.gpr[4] = 0;
    c.gpr[5] = 46;
    call(c, ZERO, c.pc + 32)
}
pub(super) fn profiles(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[13].wrapping_sub(0x5da0))?;
    let count = byte(m, ptr.wrapping_add(1))?;
    c.gpr[3] = ptr;
    c.gpr[0] = count;
    branch(c, count.cmp(&0), count == 0, 0x801f_d494, 16)
}
