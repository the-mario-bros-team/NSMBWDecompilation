//! Queue checks, transmit arguments, and completion accounting.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = byte(m, STATE + 41)?;
    c.gpr[29] = HIGH;
    c.gpr[25] = c.gpr[4];
    c.gpr[30] = STATE;
    c.gpr[31] = c.gpr[5];
    c.gpr[0] = status;
    c.gpr[28] = 0;
    branch(c, status.cmp(&2), status == 2, 0x801f_987c, 32)
}
pub(super) fn channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let channel = c.gpr[3] as i32;
    branch(c, channel.cmp(&2), channel == 2, 0x801f_9968, 8)
}
pub(super) fn copy<const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = Buffer::at(c.gpr[3]);
    buffer.initialize(m, None, c.gpr[31] as u16)?;
    c.gpr[0] = buffer.offset;
    c.gpr[REG] = buffer.data;
    c.gpr[4] = c.gpr[25];
    c.gpr[5] = c.gpr[31];
    c.gpr[3] = buffer.data;
    call(c, COPY, c.pc + 40)
}
pub(super) fn busy<const FIELD: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = byte(m, c.gpr[30].wrapping_add(FIELD))?;
    c.gpr[0] = active;
    branch(c, active.cmp(&5), active >= 5, TARGET, 12)
}
pub(super) fn queued<const FIELD: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = half(m, c.gpr[30].wrapping_add(FIELD))?;
    c.gpr[0] = count.into();
    branch(c, count.cmp(&0), count != 0, TARGET, 12)
}
pub(super) fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let device = c.gpr[29].wrapping_sub(0x2220);
    m.ram(device, 4)?;
    store(m, c.gpr[1].wrapping_add(8), c.gpr[26])?;
    c.gpr[10] = 0x801f_92c0;
    c.gpr[8] = c.gpr[31];
    c.gpr[9] = c.gpr[27];
    c.gpr[3] = word(m, device).unwrap();
    c.gpr[4] = 32;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, 0x801e_fe60, c.pc + 44)
}
pub(super) fn status<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3];
    Some(TARGET)
}
pub(super) fn increment<const FIELD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = c.gpr[30].wrapping_add(FIELD);
    let count = byte(m, address)?;
    put(m, address, count + 1)?;
    c.gpr[3] = count;
    c.gpr[0] = count + 1;
    call(c, ENABLE, c.pc + 16)
}
pub(super) fn bulk(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let device = word(m, c.gpr[29].wrapping_sub(0x2220))?;
    let endpoint = byte(m, c.gpr[30].wrapping_add(16))?;
    c.gpr[7] = 0x801f_93b0;
    c.gpr[3] = device;
    c.gpr[4] = endpoint;
    c.gpr[5] = c.gpr[31];
    c.gpr[6] = c.gpr[28];
    c.gpr[8] = c.gpr[27];
    call(c, 0x801e_f810, c.pc + 32)
}
pub(super) fn leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28] & 0xffff;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb8, c.pc + 12)
}
pub(super) fn finish<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let buffer = c.gpr[4] as i32;
    branch(c, buffer.cmp(&0), buffer == 0, TARGET, 32)
}
pub(super) fn decrement<const FIELD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = STATE + FIELD;
    let count = byte(m, address)?;
    let next = count.wrapping_sub(1);
    put(m, address, next)?;
    c.gpr[4] = STATE;
    c.gpr[3] = count;
    c.gpr[0] = next;
    call(c, ENABLE, c.pc + 24)
}
pub(super) fn capacity<const FIELD: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let active = byte(m, STATE + FIELD)?;
    c.gpr[30] = HIGH;
    c.gpr[31] = STATE;
    c.gpr[0] = active;
    branch(c, active.cmp(&5), active >= 5, TARGET, 20)
}
pub(super) fn empty<const FIELD: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = half(m, c.gpr[31].wrapping_add(FIELD))?;
    c.gpr[0] = count.into();
    branch(c, count.cmp(&0), count == 0, TARGET, 12)
}
