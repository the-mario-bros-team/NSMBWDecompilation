//! Device status, buffered input and directional button checks.
use super::*;

pub(super) fn probe(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    push::<16, 30>(c, m)?;
    c.gpr[0] = c.gpr[3] << 2;
    c.gpr[5] = TABLE;
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = word(m, addr).unwrap();
    call(c, DISABLE, c.pc + 44)
}
pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = byte(m, c.gpr[31].wrapping_add(DEVICE))?;
    let addr = c.gpr[31].wrapping_add(0x8bc);
    m.ram(addr, 4)?;
    store(m, c.gpr[30], kind)?;
    let result = word(m, addr).unwrap() as i32;
    c.gpr[0] = kind;
    c.gpr[30] = result as u32;
    branch(c, result.cmp(&-1), result == -1, 0x801e_0fac, 20)
}
pub(super) fn extension(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(DEVICE))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0xfd), v != 0xfd, 0x801e_0f9c, 12)
}
pub(super) fn lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    push::<16, 31>(c, m)?;
    c.gpr[0] = c.gpr[3] << 2;
    c.gpr[4] = TABLE;
    c.gpr[31] = word(m, addr).unwrap();
    call(c, DISABLE, c.pc + 36)
}
pub(super) fn value<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = word(m, c.gpr[31].wrapping_add(OFF))?;
    call(c, RESTORE, c.pc + 8)
}
pub(super) fn info(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    stable_slot(c, m, 0x988)?;
    push::<16, 31>(c, m)?;
    let control = word(m, slot(c)).unwrap();
    let callback = word(m, control.wrapping_add(0x988)).unwrap() as i32;
    c.gpr[0] = c.gpr[3] << 2;
    c.gpr[5] = TABLE;
    c.gpr[31] = control;
    c.gpr[12] = callback as u32;
    branch(c, callback.cmp(&0), callback == 0, 0x801e_1294, 44)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = c.gpr[31].wrapping_add(0x988);
    m.ram(c.gpr[1], 24)?;
    m.ram(cb, 5)?;
    m.write_u32(cb, 0).unwrap();
    m.write_u8(cb + 4, 0).unwrap();
    pop::<16, 31>(c, m)
}
pub(super) fn begin<const READ: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    push::<32, 29>(c, m)?;
    c.gpr[0] = c.gpr[3] << 2;
    c.gpr[29] = if READ { c.gpr[4] } else { c.gpr[3] };
    c.gpr[if READ { 5 } else { 4 }] = TABLE;
    c.gpr[31] = word(m, addr).unwrap();
    call(c, DISABLE, c.pc + 48)
}
pub(super) fn sample<const DEST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = SampleBuffer::read(m, c.gpr[31], false)?;
    let format = word(m, c.gpr[31].wrapping_add(FORMAT))?.wrapping_sub(3);
    c.gpr[0] = format;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = buffer.base;
    c.gpr[4] = buffer.data();
    branch(c, format.cmp(&12), format > 12, DEST, 44)
}
pub(super) fn length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let err = byte(m, c.gpr[4].wrapping_add(41))? as i8 as i32;
    c.gpr[5] = 42;
    c.gpr[0] = err as u32;
    branch(c, err.cmp(&0), err == 0, 0x801e_1988, 16)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, COPY, c.pc + 8)
}
fn buttons(c: &mut Cpu, m: &Mem, base: u32, mask: u32, target: u32, len: u32) -> Option<u32> {
    let value = u32::from(half(m, base.wrapping_add(REPORT))?);
    c.gpr[4] = value;
    c.gpr[0] = value & mask;
    c.gpr[6] = base;
    branch(
        c,
        (value & mask).cmp(&mask),
        value & mask != mask,
        target,
        len,
    )
}
pub(super) fn horizontal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = SampleBuffer::read(m, c.gpr[31], false)?;
    buttons(c, m, buffer.base, 3, 0x801e_1bc0, 36)
}
pub(super) fn vertical(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    buttons(c, m, c.gpr[6], 12, 0x801e_1bd8, 16)
}
pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[31].wrapping_add(FORMAT))?;
    let index = value.wrapping_sub(6);
    c.gpr[4] = value;
    c.gpr[0] = index;
    branch(c, index.cmp(&2), index <= 2, 0x801e_1bf8, 16)
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[31].wrapping_add(FORMAT))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&10), v != 10, 0x801e_1c6c, 12)
}
pub(super) fn ring(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[31].wrapping_add(0x8ac))? as i32;
    c.gpr[5] = 42;
    c.gpr[0] = addr as u32;
    branch(c, addr.cmp(&0), addr == 0, 0x801e_1d88, 16)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[31].wrapping_add(0x8a8))? as i32;
    c.gpr[12] = cb as u32;
    branch(c, cb.cmp(&0), cb == 0, 0x801e_1da0, 12)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[31].wrapping_add(0x984);
    let prior = half(m, addr)?;
    m.write_u16(addr, prior.wrapping_add(1)).unwrap();
    c.gpr[4] = prior.into();
    c.gpr[3] = c.gpr[30];
    c.gpr[0] = u32::from(prior) + 1;
    call(c, RESTORE, c.pc + 20)
}
