//! Device manager configuration and callback registration.
use super::*;
pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 30>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0x7c;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 0x803d_1798;
    call(c, 0x8000_46b4, c.pc + 44)
}
pub(super) fn clear<const DEST: u32, const LEN: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = DEST;
    c.gpr[4] = 0;
    c.gpr[5] = LEN;
    call(c, 0x8000_46b4, c.pc + 20)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x802f_0000;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 0x802f_6d48;
    c.gpr[5] = 3;
    call(c, 0x8000_4364, c.pc + 20)
}
pub(super) fn apply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_3714, c.pc + 8)
}
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handler = word(m, c.gpr[30].wrapping_add(8))?;
    store(m, 0x803d_1864, handler)?;
    c.gpr[4] = 0x803d_1814;
    c.gpr[0] = handler;
    c.gpr[3] = 0x802f_6e78;
    call(c, 0x8020_76fc, c.pc + 28)
}
pub(super) fn params(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x6d48);
    c.gpr[3] = half(m, base.wrapping_add(8))?.into();
    c.gpr[31] = base;
    call(c, 0x8020_1094, c.pc + 12)
}
pub(super) fn field<const OFFSET: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = half(m, c.gpr[31].wrapping_add(OFFSET))?.into();
    call(c, TARGET, c.pc + 8)
}
pub(super) fn hook<const ADDRESS: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = ADDRESS;
    call(c, TARGET, c.pc + 12)
}
pub(super) fn compression(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8020_0000;
    c.gpr[3] = 0x801f_ca3c;
    call(c, 0x801f_a488, c.pc + 12)
}
pub(super) fn reset(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_sub(0x35c4);
    call(c, 0x801f_a488, c.pc + 8)
}
pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x801f_c958;
    c.gpr[4] = 0;
    call(c, 0x8021_323c, c.pc + 16)
}
pub(super) fn name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(8);
    Some(0x8020_34fc)
}
pub(super) fn visible(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(8);
    m.ram(addr, 1)?;
    push::<16, 31>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = byte(m, addr).unwrap();
    call(c, 0x8020_413c, c.pc + 36)
}
pub(super) fn connectable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[31].wrapping_add(9))?;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x8020_45b8, c.pc + 16)
}
