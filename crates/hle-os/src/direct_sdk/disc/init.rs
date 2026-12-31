//! Disc initialization and the automatic error callback.
use super::*;

const BOOT: u32 = 0x8000_0000;
const FATAL: u32 = 0x4cb8;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, 0x4d24);
    m.ram(addr, 4)?;
    push::<16, 30>(c, m)?;
    let value = word(m, addr).unwrap() as i32;
    c.gpr[0] = value as u32;
    branch(c, value.cmp(&0), value != 0, 0x801c_ae6c, 32)
}

pub(super) fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, sda(c, 0x6068))?;
    call(c, 0x801a_b1c0, c.pc + 8)
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, 0x4d24), 1)?;
    c.gpr[0] = 1;
    call(c, 0x801d_1230, c.pc + 12)
}

pub(super) fn boot_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BOOT + 0x3187)?;
    c.gpr[3] = BOOT;
    c.gpr[0] = v;
    branch(c, v.cmp(&128), v != 128, 0x801c_adcc, 16)
}

pub(super) fn waiters(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = sda(c, 0x4cd8);
    m.ram(ptr, 8)?;
    store(m, sda(c, 0x4cf0), 0)?;
    m.write_u32(ptr, BOOT).unwrap();
    m.write_u32(ptr + 4, BOOT).unwrap();
    c.gpr[0] = BOOT;
    c.gpr[3] = sda(c, WAITERS);
    call(c, 0x801b_4b20, c.pc + 28)
}

pub(super) fn disc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = word(m, sda(c, 0x4cd8))?;
    let magic = field(m, address, 32)?;
    let value = magic.wrapping_add(0x1ae0_0000);
    c.gpr[3] = magic;
    c.gpr[0] = value;
    branch(c, value.cmp(&0x7c22), value == 0x7c22, 0x801c_ae20, 20)
}

pub(super) fn legacy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3].wrapping_sub(0x0d15_0000);
    c.gpr[0] = v;
    branch(c, v.cmp(&0xea5e), v == 0xea5e, 0x801c_ae20, 12)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = HISTORY & 0xffff_0000;
    c.gpr[4] = 0;
    c.gpr[3] = HISTORY;
    c.gpr[5] = 128;
    call(c, 0x8000_46b4, c.pc + 20)
}

pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = BOOT;
    c.gpr[3] = c.gpr[31].wrapping_add(0x5a40);
    c.gpr[4] = BOOT;
    c.gpr[5] = 4;
    call(c, 0x8000_4364, c.pc + 20)
}

pub(super) fn id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let source = c.gpr[30].wrapping_add(6);
    let base = c.gpr[31].wrapping_add(0x5a40);
    let dst = base.wrapping_add(4);
    let shift = sda(c, 0x4d28);
    m.ram(source, 2)?;
    m.ram(dst, 2)?;
    m.ram(shift, 4)?;
    let first = byte(m, source)?;
    m.write_u8(dst, first as u8).unwrap();
    let second = byte(m, source + 1).unwrap();
    m.write_u8(dst + 1, second as u8).unwrap();
    m.write_u32(shift, 0).unwrap();
    c.gpr[5] = base;
    c.gpr[0] = 0;
    c.gpr[3] = 1;
    c.gpr[4] = second;
    call(c, 0x801d_08d0, c.pc + 36)
}

pub(super) fn fatal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, DISABLE, c.pc + 24)
}

pub(super) fn previous(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, sda(c, FATAL))?;
    let enable = c.gpr[31] as i32;
    c.gpr[5] = addr;
    c.gpr[4] = 0;
    c.gpr[0] = addr.wrapping_neg() | addr;
    c.gpr[31] = u32::from(addr != 0);
    branch(c, enable.cmp(&0), enable == 0, 0x801d_090c, 28)
}

pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, sda(c, FATAL), 0x801d_0800)?;
    c.gpr[4] = 0x801d_0800;
    call(c, RESTORE, c.pc + 16)
}
