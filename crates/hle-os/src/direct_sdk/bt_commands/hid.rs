//! HID device defaults and host pool operations.
use super::*;

use super::super::bt_reports::native;
pub(super) use super::super::bt_reports::{POOL, STRIDE};
const DEVICE: u32 = 0x803d_46f0;
const LOG_BASE: u32 = 0x8034_9cc0;

pub(super) fn clear<const OFFSET: u32, const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = 0x803d_0000;
    c.gpr[3..6].copy_from_slice(&[0x803d_0000 + OFFSET, 0, SIZE]);
    call(c, 0x8000_46b4, c.pc + 36)
}

struct DeviceDefaults {
    enabled: u8,
    size: u16,
    timeout_callback: u32,
}

pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x46f0);
    m.ram(base, 0x142)?;
    m.ram(c.gpr[1], 24)?;
    let config = DeviceDefaults {
        enabled: 1,
        size: 64,
        timeout_callback: 0x8020_f470,
    };
    for off in [0xca, 0x106] {
        m.write_u8(base + off, config.enabled).unwrap();
        m.write_u16(base + off + 2, config.size).unwrap();
    }
    m.write_u32(base + 44, config.timeout_callback).unwrap();
    m.write_u8(base + 0x141, 0).unwrap();
    c.gpr[3..7].copy_from_slice(&[
        config.timeout_callback,
        config.size.into(),
        base,
        config.enabled.into(),
    ]);
    pop::<16, 31>(c, m)
}

pub(super) fn power(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(DEVICE + 0x140, 1)?;
    push::<32, 29>(c, m)?;
    let flag = byte(m, DEVICE + 0x140).unwrap();
    m.write_u8(c.gpr[1] + 8, c.gpr[3] as u8).unwrap();
    m.write_u16(c.gpr[1] + 10, c.gpr[5] as u16).unwrap();
    c.gpr[0] = flag;
    c.gpr[30] = DEVICE;
    c.gpr[29] = c.gpr[4];
    branch(c, flag.cmp(&0), flag == 0, 0x8020_f84c, 56)
}

pub(super) fn quiet(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x4838);
    m.ram(c.gpr[1], 24)?;
    put(m, base.wrapping_add(0x401), 0)?;
    c.gpr[3] = base;
    pop::<16, 31>(c, m)
}

pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(POOL + 0x400, 1)?;
    push::<16, 30>(c, m)?;
    let flag = byte(m, POOL + 0x400).unwrap();
    c.gpr[0] = flag;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = POOL;
    branch(c, flag.cmp(&0), flag == 0, 0x8020_fe44, 44)
}

pub(super) fn status<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[3] & 255;
    c.gpr[0] = code;
    branch(c, code.cmp(&0), (code == 0) == ZERO, TARGET, 8)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    m.ram(base, 0x401)?;
    m.ram(c.gpr[1], 24)?;
    m.write_u32(base + 0x340, c.gpr[30]).unwrap();
    m.write_u8(base + 0x400, 1).unwrap();
    c.gpr[3] = 0;
    pop::<16, 30>(c, m)
}

pub(super) fn add(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, POOL + 0x400)?;
    c.gpr[31] = POOL;
    c.gpr.copy_within(3..6, 26);
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag != 0, 0x8020_ffac, 32)
}

pub(super) fn find<const FIRST: bool, const SLOT: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if FIRST {
        c.gpr[29] = 0;
    }
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[SLOT].wrapping_add(1);
    c.gpr[5] = 6;
    call(c, 0x802d_f098, c.pc + if FIRST { 20 } else { 16 })
}

pub(super) fn next<const INDEX: usize, const SLOT: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let i = c.gpr[INDEX].wrapping_add(1);
    c.gpr[INDEX] = i;
    c.gpr[SLOT] = c.gpr[SLOT].wrapping_add(STRIDE);
    branch(c, (i as i32).cmp(&16), (i as i32) < 16, TARGET, 16)
}

pub(super) fn limit<const INDEX: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let i = c.gpr[INDEX] as i32;
    branch(c, i.cmp(&16), i != 16, TARGET, 8)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = native::used(m, POOL)?;
    c.gpr[3] = POOL;
    c.gpr[0] = flag;
    c.gpr[29] = 0;
    c.ctr = 2;
    branch(c, flag.cmp(&0), flag == 0, 0x8021_007c, 32)
}

pub(super) fn vacant<const INDEX: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = native::used(m, c.gpr[3].wrapping_add(INDEX * STRIDE))?;
    c.gpr[0] = flag;
    c.gpr[29] = c.gpr[29].wrapping_add(1);
    branch(c, flag.cmp(&0), flag == 0, 0x8021_007c, 16)
}

pub(super) fn slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[29].wrapping_mul(STRIDE);
    let flag = native::used(m, POOL.wrapping_add(offset))?;
    c.gpr[30] = offset;
    c.gpr[31] = POOL;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag != 0, 0x8021_00d0, 24)
}

pub(super) fn claim(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[31].wrapping_add(c.gpr[30]);
    native::claim(m, dest)?;
    c.gpr[0] = 1;
    c.gpr[3] = dest + 1;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = 6;
    call(c, 0x8000_4364, c.pc + 28)
}

struct AddedDevice {
    handle: u16,
    slot: u8,
    output: u32,
}

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let device = AddedDevice {
        handle: c.gpr[27] as u16,
        slot: c.gpr[29] as u8,
        output: c.gpr[28],
    };
    let base = c.gpr[31].wrapping_add(c.gpr[30]);
    let record = POOL.wrapping_add(c.gpr[30]);
    m.ram(base, 13)?;
    m.ram(record, 10)?;
    m.ram(device.output, 1)?;
    native::set_connected(m, base, 0);
    m.write_u8(base + 12, 0).unwrap();
    m.write_u16(record + 8, device.handle).unwrap();
    m.write_u8(device.output, device.slot).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = 0;
    c.gpr[4] = record;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, c.pc + 48)
}

pub(super) fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, POOL + 0x400)?;
    c.gpr[9] = POOL;
    c.gpr[31] = LOG_BASE;
    c.gpr.copy_within(3..9, 25);
    c.gpr[0] = flag;
    c.gpr[24] = 0;
    branch(c, flag.cmp(&0), flag != 0, 0x8021_0294, 56)
}

pub(super) fn bounds(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let slot = c.gpr[25];
    branch(c, slot.cmp(&16), slot > 16, 0x8021_02b4, 8)
}

pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = native::used(m, POOL.wrapping_add(c.gpr[25].wrapping_mul(STRIDE)))?;
    c.gpr[0] = flag;
    c.gpr[3] = POOL;
    branch(c, flag.cmp(&0), flag != 0, 0x8021_02d8, 24)
}

pub(super) fn connected(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = POOL.wrapping_add(c.gpr[25].wrapping_mul(STRIDE));
    let flag = native::connected(m, base)?;
    c.gpr[0] = flag;
    c.gpr[4] = POOL;
    c.gpr[3] = base;
    branch(c, flag.cmp(&1), flag == 1, 0x8021_0314, 28)
}

pub(super) fn can_send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[24] as i32;
    branch(c, code.cmp(&0), code == 0, 0x8021_0330, 8)
}

pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(25..31, 3);
    call(c, 0x8021_22b0, c.pc + 28)
}

pub(super) fn sent(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[24] = c.gpr[3];
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb4, c.pc + 16)
}

pub(super) fn security<const OUT: u32, const SERVICE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let first = OUT == 0 && SERVICE == 32;
    if first {
        push::<32, 29>(c, m)?;
        c.gpr[31] = LOG_BASE;
        c.gpr[30] = c.gpr[4];
        c.gpr[29] = c.gpr[3];
    }
    let (level, psm, channel) = match SERVICE {
        32 => (c.gpr[30], 17, 1),
        33 => (0, 17, 2),
        _ => (0, 19, 0),
    };
    let name = c.gpr[29];
    c.gpr[3..10].copy_from_slice(&[OUT, name, SERVICE, level, psm, 6, channel]);
    call(c, 0x8020_78c8, c.pc + if first { 72 } else { 32 })
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = pop::<32, 29>(c, m)?;
    c.gpr[3] = 0;
    Some(dest)
}
