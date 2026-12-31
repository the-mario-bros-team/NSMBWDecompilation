//! HID channel registration and incoming connection callbacks.
use super::hid::{POOL, STRIDE};
use super::*;

pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(POOL + 0x346, 0x22)?;
    push::<16, 30>(c, m)?;
    m.write_u8(POOL + 0x346, 1).unwrap();
    m.write_u16(POOL + 0x348, 640).unwrap();
    m.write_u8(POOL + 0x364, 1).unwrap();
    m.write_u16(POOL + 0x366, 65535).unwrap();
    c.gpr[0] = 65535;
    c.gpr[3..7].copy_from_slice(&[17, 0x802f_7070, 640, 1]);
    c.gpr[31] = 0x802f_0000;
    c.gpr[30] = POOL;
    call(c, 0x8021_2674, c.pc + 76)
}

pub(super) fn interrupt(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31].wrapping_add(0x7070);
    c.gpr[3] = 19;
    call(c, 0x8021_2674, c.pc + 12)
}

// The direct block ends before the final record. Preserve that boundary.
pub(super) fn clear_slots(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    m.ram(base, (14 * STRIDE + 17) as usize)?;
    for i in 0..15 {
        let p = base + i * STRIDE;
        m.write_u8(p, 0).unwrap();
        m.write_u8(p + 16, 0).unwrap();
    }
    c.gpr[0] = 0;
    c.gpr[3] = 0;
    Some(c.pc + 128)
}

pub(super) fn last_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30].wrapping_add(15 * STRIDE);
    m.ram(p, 17)?;
    m.ram(c.gpr[1], 24)?;
    m.write_u8(p, c.gpr[0] as u8).unwrap();
    m.write_u8(p + 16, c.gpr[0] as u8).unwrap();
    pop::<16, 30>(c, m)
}

pub(super) fn checked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let delta = c.gpr[4].wrapping_sub(POOL) as i32;
    // Division by the record stride leaves intermediate carry and sign bits.
    let high = ((delta as i64 * 0x4ec4_ec4f_i64) >> 32) as i32;
    let sign = (high as u32) >> 31;
    let index = ((high >> 4) as u32).wrapping_add(sign);
    c.xer &= !guest_cpu::XER_CA;
    if high < 0 && high & 15 != 0 {
        c.xer |= guest_cpu::XER_CA;
    }
    c.gpr[0] = index;
    c.gpr[3] = sign;
    c.gpr[31] = POOL;
    c.gpr[30] = c.gpr[4];
    c.gpr[6] = index & 255;
    let status = c.gpr[5] as i32;
    branch(c, status.cmp(&0), status != 0, 0x8021_08bc, 72)
}

pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[4].wrapping_add(16))?;
    c.gpr[0] = state;
    branch(c, state.cmp(&6), state != 6, 0x8021_08bc, 12)
}

struct Connection {
    channel: u16,
    setup: u8,
}

pub(super) fn accept(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4];
    let channel = c.gpr[30].wrapping_add(20);
    m.ram(p, 28)?;
    m.ram(channel, 2)?;
    // The saved channel pointer may alias the cleared MTU or the state.
    m.write_u16(p + 26, 0).unwrap();
    let cid = half(m, channel).unwrap();
    m.write_u8(p + 16, 2).unwrap();
    let request = Connection {
        channel: cid,
        setup: m.ram(p + 18, 1).unwrap()[0],
    };
    c.gpr[0] = 2;
    c.gpr[3..8].copy_from_slice(&[p + 1, request.setup.into(), request.channel.into(), 0, 0]);
    call(c, 0x8021_2ad4, c.pc + 40)
}

pub(super) fn config(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = half(m, c.gpr[30].wrapping_add(20))?.into();
    c.gpr[4] = c.gpr[31].wrapping_add(0x344);
    call(c, 0x8021_2c64, c.pc + 12)
}

pub(super) fn incoming(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, POOL + 0x401)?;
    c.gpr[7] = POOL;
    c.gpr[31] = 0x8034_9dd8;
    c.gpr.copy_within(3..7, 26);
    c.gpr[0] = level;
    c.gpr[25] = 1;
    branch(c, level.cmp(&4), level < 4, 0x8021_09b8, 48)
}

pub(super) fn search<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = byte(m, if FIRST { POOL } else { c.gpr[30] })?;
    if FIRST {
        c.gpr[30] = POOL;
        c.gpr[24] = 0;
    }
    c.gpr[0] = active;
    branch(
        c,
        active.cmp(&0),
        active == 0,
        0x8021_09e8,
        if FIRST { 24 } else { 12 },
    )
}

pub(super) fn channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let psm = c.gpr[28];
    c.gpr[0] = c.gpr[24].wrapping_mul(STRIDE);
    c.gpr[3] = POOL;
    c.gpr[30] = POOL.wrapping_add(c.gpr[0]);
    branch(c, psm.cmp(&19), psm != 19, 0x8021_0a98, 24)
}

pub(super) fn has_control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cid = half(m, c.gpr[30].wrapping_add(20))?;
    c.gpr[0] = cid.into();
    branch(c, cid.cmp(&0), cid != 0, 0x8021_0a60, 12)
}

pub(super) fn state<const EXPECTED: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[30].wrapping_add(16))?;
    c.gpr[5] = state;
    branch(c, state.cmp(&EXPECTED), state == EXPECTED, 0x8021_0ac4, 12)
}

pub(super) fn allowed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ok = c.gpr[25] as i32;
    branch(c, ok.cmp(&0), ok != 0, 0x8021_0ae8, 8)
}

pub(super) fn is_control(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let psm = c.gpr[28];
    branch(c, psm.cmp(&17), psm != 17, 0x8021_0b44, 8)
}

pub(super) fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    m.ram(p, 28)?;
    let request = Connection {
        channel: c.gpr[27] as u16,
        setup: c.gpr[29] as u8,
    };
    m.write_u8(p + 17, 0).unwrap();
    m.write_u16(p + 20, request.channel).unwrap();
    m.write_u8(p + 18, request.setup).unwrap();
    m.write_u16(p + 26, 256).unwrap();
    m.write_u8(p + 16, 6).unwrap();
    let flag = u32::from(half(m, p + 8).unwrap() >> 15);
    c.gpr[0] = flag;
    c.gpr[3..10].copy_from_slice(&[p + 1, 17, 0, 6, 2 - flag, 0x8021_0830, p]);
    call(c, 0x8020_85c0, c.pc + 80)
}

pub(super) fn data(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    m.ram(p, 24)?;
    m.write_u8(p + 16, 3).unwrap();
    m.write_u16(p + 22, c.gpr[27] as u16).unwrap();
    c.gpr[0] = 3;
    let args = [c.gpr[26], c.gpr[29], c.gpr[27], 0, 0];
    c.gpr[3..8].copy_from_slice(&args);
    call(c, 0x8021_2ad4, c.pc + 36)
}

pub(super) fn configure_data(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = POOL;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = POOL + 0x344;
    call(c, 0x8021_2c64, c.pc + 20)
}

pub(super) fn trace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, c.gpr[26].wrapping_add(0x401))?;
    c.gpr[0] = level;
    branch(c, level.cmp(&4), level < 4, 0x8021_0ba0, 12)
}
