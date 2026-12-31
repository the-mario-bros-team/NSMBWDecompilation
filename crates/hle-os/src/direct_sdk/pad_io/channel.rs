//! Association, slot ownership and device callback entry points.
use super::*;

const PORTS: u32 = 0x8039_f340;

pub(super) fn quality(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ticks = u32::from(half(m, c.gpr[13].wrapping_sub(0x4c0e))?);
    let control = word(m, slot(c))?;
    c.gpr[0] = ticks;
    c.gpr[4] = TABLE;
    c.gpr[3] <<= 2;
    c.gpr[7] = control;
    branch(c, ticks.cmp(&10), ticks != 10, c.lr & !3, 28)
}
pub(super) fn fiber(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = PORTS;
    c.gpr[7] = 0x801d_eb70;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    Some(0x801a_cf50)
}
pub(super) fn accept(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let v = c.gpr[3];
    c.gpr[0] = v.wrapping_neg() | v;
    c.gpr[31] = u32::from(v != 0);
    c.gpr[30] = 0;
    call(c, 0x801f_3530, c.pc + 40)
}
pub(super) fn abort(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = slot(c);
    m.ram(addr, 4)?;
    push::<32, 28>(c, m)?;
    c.gpr[31] = TABLE;
    c.gpr[30] = c.gpr[3] << 2;
    c.gpr[28] = word(m, addr).unwrap();
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&0), v == 0, 0x801d_fdd8, 52)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(86);
    m.ram(addr, 1)?;
    push::<32, 28>(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[28] = u32::MAX;
    c.gpr[3] = byte(m, addr).unwrap();
    call(c, 0x801f_6160, c.pc + 44)
}
pub(super) fn identify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x8034_3c24;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = c.gpr[29];
    c.gpr[5] = 16;
    call(c, 0x802d_f098, c.pc + 24)
}
pub(super) fn first(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 0;
    c.gpr[31] = c.gpr[13].wrapping_sub(0x4bd0);
    c.gpr[3] = 0;
    c.gpr[4] = c.gpr[30];
    call(c, 0x801f_6350, c.pc + 20)
}
pub(super) fn lookup<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    c.gpr[4] = c.gpr[30];
    call(c, 0x801f_6350, c.pc + 12)
}
pub(super) fn occupied<const DEST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31])?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, DEST, 12)
}
pub(super) fn select_slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[29];
    Some(0x801e_07d0)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[29].wrapping_add(1) as i32;
    c.gpr[29] = n as u32;
    c.gpr[31] = c.gpr[31].wrapping_add(1);
    branch(c, n.cmp(&4), n < 4, 0x801e_0780, 16)
}
pub(super) fn claim(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    let n = c.gpr[28];
    put(m, c.gpr[13].wrapping_sub(0x4bd0).wrapping_add(n), 1)?;
    c.gpr[3] = n;
    pop::<32, 28>(c, m)
}
pub(super) fn receive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = PORTS.wrapping_add(c.gpr[3]);
    m.ram(addr, 1)?;
    push::<16, 32>(c, m)?;
    let port = byte(m, addr).unwrap();
    c.gpr[5] = PORTS;
    c.gpr[3] = port;
    branch(c, port.cmp(&4), port >= 4, 0x801e_0d20, 32)
}
pub(super) fn received(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3] as i32;
    c.gpr[4] = n as u32;
    branch(c, n.cmp(&0), n == 0, 0x801e_0d20, 12)
}
pub(super) fn sleep(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, DISABLE, c.pc + 24)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(0x4bc2), c.gpr[31])?;
    call(c, RESTORE, c.pc + 8)
}
