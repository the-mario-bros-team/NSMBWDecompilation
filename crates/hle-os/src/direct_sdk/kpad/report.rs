//! WPAD status packets. The packet and the control record may overlap.
use super::{byte, call, compare, half, word, Cpu, Mem, TABLE};
use crate::direct_sdk::wpad::output;
use guest_cpu::XER_CA;

const COPY: u32 = 0x8000_4364;

struct Channel {
    slot: u32,
    control: u32,
    previous: u32,
}

impl Channel {
    fn capture(m: &Mem, channel: u32) -> Option<Self> {
        let slot = (channel & 255) * 4;
        let control = word(m, TABLE + slot)?;
        let previous = word(m, control.wrapping_add(0x840))?;
        Some(Self {
            slot,
            control,
            previous,
        })
    }
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = Channel::capture(m, c.gpr[3])?;
    let args = [c.gpr[3], c.gpr[4], c.gpr[5]];
    c.gpr[24..27].copy_from_slice(&args);
    c.gpr[27] = channel.previous;
    c.gpr[29..].copy_from_slice(&[channel.control, channel.slot, TABLE]);
    c.gpr[6] = 0x8034_0000;
    c.gpr[3] = 0x8034_42c8;
    c.cr &= !(1 << 25);
    Some(c.pc + 44)
}

pub(super) fn enabled(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[29].wrapping_add(0x8dc))?;
    c.gpr[0] = v;
    c.gpr[28] = c.gpr[3];
    compare(c, (v as i32).cmp(&0));
    Some(if v != 0 { 0x801e_6d70 } else { c.pc + 16 })
}

pub(super) fn decode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = c.gpr[29].wrapping_add(0x838);
    let packet = c.gpr[25].wrapping_add(1);
    m.ram(status, 0x8c2 - 0x838)?;
    m.ram(packet, 5)?;
    // Fetch each source byte at its original point, even through RAM mirrors.
    for (offset, shift) in [(8, 1), (12, 0)] {
        let bit = (byte(m, packet + 2).unwrap() >> shift) & 1;
        m.write_u32(status + offset, bit).unwrap();
    }
    let leds = byte(m, packet + 2).unwrap() >> 4;
    m.write_u8(status + 21, leds as u8).unwrap();
    m.write_u8(status + 22, 0).unwrap();
    let level = byte(m, packet + 4).unwrap() & 0xf0;
    m.write_u8(status + 23, level as u8).unwrap();
    let flag = byte(m, packet).unwrap() >> 7;
    m.write_u32(status + 16, flag).unwrap();
    for (offset, shift) in [(0, 3), (4, 2)] {
        let bit = (byte(m, packet + 2).unwrap() >> shift) & 1;
        m.write_u32(status + offset, bit).unwrap();
    }
    let kind = byte(m, status + 0x89).unwrap();
    c.xer &= !XER_CA;
    c.gpr[0] = kind;
    c.gpr[3] = 0;
    compare(c, kind.cmp(&3));
    Some(if kind != 3 { 0x801e_6de8 } else { c.pc + 108 })
}

pub(super) fn extension(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = byte(m, c.gpr[25].wrapping_add(6))?;
    c.gpr[0] = code;
    compare(c, code.cmp(&0x55));
    Some(if code < 0x55 { 0x801e_6e00 } else { c.pc + 12 })
}

pub(super) fn set_kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = c.gpr[29].wrapping_add(0x84c);
    m.ram(kind, 1)?;
    m.write_u8(kind, 4).unwrap();
    c.gpr[0] = 4;
    Some(0x801e_6e40)
}

pub(super) fn connected(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = word(m, c.gpr[29].wrapping_add(0x840))?;
    c.gpr[0] = active;
    compare(c, (active as i32).cmp(&0));
    Some(if active == 0 { 0x801e_6f1c } else { c.pc + 12 })
}

pub(super) fn detach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = c.gpr[29].wrapping_add(0x8c1);
    m.ram(kind, 2)?;
    m.write_u8(kind, 0).unwrap();
    m.write_u8(kind + 1, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[29].wrapping_add(0x5ec);
    call(c, 0x801e_53f0, c.pc + 20)
}

pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[29];
    let format = word(m, control.wrapping_add(0x8b8))?;
    let mode = byte(m, control.wrapping_add(0x98e))?;
    c.gpr[3..7].copy_from_slice(&[control.wrapping_add(0x5ec), format, mode, 0]);
    call(c, 0x801e_4c50, c.pc + 20)
}

pub(super) fn previous(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[27] as i32).cmp(&0));
    Some(if c.gpr[27] == 0 {
        0x801e_6f78
    } else {
        c.pc + 8
    })
}

pub(super) fn destination(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = output::info(m, c.gpr[29])?;
    c.gpr[3] = dst;
    compare(c, (dst as i32).cmp(&0));
    Some(if dst == 0 { 0x801e_6f98 } else { c.pc + 12 })
}

pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[29].wrapping_add(0x838);
    c.gpr[5] = 24;
    call(c, COPY, c.pc + 12)
}

pub(super) fn snapshot<const RELEASE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[31].wrapping_add(c.gpr[30]);
    let control = word(m, slot)?;
    let selector = control.wrapping_add(crate::direct_sdk::wpad::input::SELECTOR);
    m.ram(selector, 1)?;
    if RELEASE {
        let addr = c.gpr[29].wrapping_add(0x850);
        let range = m.ram(addr, 4)?.as_ptr_range();
        let table = m.ram(slot, 4)?.as_ptr_range();
        // Clearing the destination must not invalidate the checked pointer.
        if range.start < table.end && table.start < range.end {
            return None;
        }
        output::clear_info(m, c.gpr[29]);
    }
    let offset = crate::direct_sdk::wpad::input::index(m, control, false).unwrap() * 96;
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = control.wrapping_add(0xa0 + offset);
    c.gpr[5] = 96;
    call(c, COPY, 0x801e_6fc0)
}

pub(super) fn buttons(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let keys = half(m, c.gpr[25].wrapping_add(1))?.swap_bytes();
    let out = c.gpr[26];
    let kind = c.gpr[29].wrapping_add(0x8c1);
    let saved = half(m, out)?;
    let device = byte(m, out.wrapping_add(40))?;
    m.ram(kind, 1)?;
    m.write_u16(out, (keys & 0x9f1f) | (saved & 0x6000))
        .unwrap();
    let current = byte(m, kind).unwrap();
    c.gpr[0] = device;
    c.gpr[3] = current;
    c.gpr[4] = u32::from(saved);
    compare(c, device.cmp(&current));
    Some(if device == current {
        0x801e_6ff8
    } else {
        c.pc + 44
    })
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = output::callback(m, c.gpr[29])?;
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(if target == 0 { 0x801e_7028 } else { c.pc + 12 })
}

pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pending = output::busy(m, c.gpr[29])?;
    c.gpr[0] = pending;
    compare(c, pending.cmp(&0));
    Some(if pending == 0 { 0x801e_7028 } else { c.pc + 12 })
}

pub(super) fn invoke(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[24];
    c.gpr[4] = 0;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 16)
}

pub(super) fn unlock<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pending = c.gpr[29].wrapping_add(0x8c0);
    m.ram(pending, 1)?;
    if CLEAR {
        output::clear_callback(m, c.gpr[29])?;
    }
    output::clear_busy(m, c.gpr[29]);
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[28];
    call(c, 0x801b_1180, 0x801e_7038)
}
