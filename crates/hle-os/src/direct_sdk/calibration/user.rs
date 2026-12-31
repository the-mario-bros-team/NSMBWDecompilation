//! Controller register reply. Reload the active address after calls because
//! the callback may start a new read on the same channel.
use super::{byte, call, compare, half, word, Cpu, Mem, TABLE};
use guest_cpu::XER_CA;

const COPY: u32 = 0x8000_4364;
const RANGE_ERROR: u32 = 0x801e_72ec;
const SNAPSHOT: u32 = 0x801e_72f8;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = (c.gpr[3] & 255) * 4;
    let control = word(m, TABLE + slot)?;
    let args = [c.gpr[3], c.gpr[4], c.gpr[5]];
    c.gpr[20..23].copy_from_slice(&args);
    c.gpr[27..31].copy_from_slice(&[control, slot, 0x8034_3e90, TABLE]);
    call(c, 0x801b_1140, c.pc + 40)
}

pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let error = byte(m, c.gpr[21].wrapping_add(3))? & 15;
    c.gpr[0] = error;
    c.gpr[26] = c.gpr[3];
    compare(c, error.cmp(&0));
    Some(if error == 0 { 0x801e_70f0 } else { c.pc + 16 })
}

fn log(c: &mut Cpu, offset: u32, bytes: u32) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(offset);
    c.cr &= !(1 << 25);
    Some(c.pc + bytes)
}

pub(super) fn error(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    log(c, 0x464, 8)
}

pub(super) fn failed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    m.ram(control, 0x980)?;
    m.write_u32(control + 0x97c, u32::MAX).unwrap();
    c.gpr[0] = u32::MAX;
    let target = word(m, control + 0x89c).unwrap();
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(c.pc + if target == 0 { 64 } else { 20 })
}

pub(super) fn extension(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[27].wrapping_add(0x8a0))?;
    c.gpr[0] = target;
    compare(c, (target as i32).cmp(&0));
    Some(c.pc + if target == 0 { 20 } else { 12 })
}

pub(super) fn invoke<const ERROR: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = if ERROR { (-3i32) as u32 } else { c.gpr[25] };
    call(c, c.ctr & !3, c.pc + 16)
}

struct Reply {
    base: u32,
    address: u32,
    size: u32,
}

impl Reply {
    fn read(m: &Mem, control: u32, packet: u32) -> Option<Self> {
        Some(Self {
            base: word(m, control.wrapping_add(0x978))?,
            size: (byte(m, packet.wrapping_add(3))? >> 4) + 1,
            address: u32::from(half(m, packet.wrapping_add(4))?),
        })
    }
}

pub(super) fn header<const FAILED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    let packet = c.gpr[21];
    m.ram(packet.wrapping_add(3), 3)?;
    m.ram(control.wrapping_add(0x978), 4)?;
    if FAILED {
        m.ram(control, 0x8c0)?;
        m.write_u32(control + 0x89c, 0).unwrap();
        m.write_u32(control + 0x8bc, 0).unwrap();
    }
    let reply = Reply::read(m, control, packet).unwrap();
    let low = reply.base & 0xffff;
    let diff = reply.address.wrapping_sub(low);
    c.gpr[0] = diff;
    c.gpr[3] = reply.size;
    c.gpr[4] = reply.base;
    c.gpr[6] = diff as i16 as i32 as u32;
    c.gpr[23..26].copy_from_slice(&[reply.size, low, reply.address]);
    c.gpr[31] = reply.base >> 16;
    c.xer &= !XER_CA;
    compare(c, reply.address.cmp(&low));
    Some(if reply.address < low {
        RANGE_ERROR
    } else {
        0x801e_7128
    })
}

pub(super) fn limit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let window = half(m, c.gpr[27].wrapping_add(0x980))?;
    let end = c.gpr[24].wrapping_add(u32::from(window));
    let current = c.gpr[25] & 0xffff;
    c.gpr[0] = end;
    c.gpr[3] = current;
    let order = (current as i32).cmp(&(end as i32));
    compare(c, order);
    Some(if order.is_gt() {
        RANGE_ERROR
    } else {
        c.pc + 20
    })
}

pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = word(m, c.gpr[27].wrapping_add(0x974))?;
    c.gpr[0] = dest;
    c.gpr[3] = dest.wrapping_add(c.gpr[6]);
    c.gpr[4] = c.gpr[21].wrapping_add(6);
    c.gpr[5] = c.gpr[23];
    call(c, COPY, c.pc + 20)
}

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let window = half(m, c.gpr[27].wrapping_add(0x980))?;
    let end = c.gpr[24].wrapping_add(u32::from(window));
    let copied = (c.gpr[25] & 0xffff).wrapping_add(c.gpr[23]);
    c.gpr[0] = copied;
    c.gpr[3] = end;
    compare(c, (end as i32).cmp(&(copied as i32)));
    Some(if copied == end { c.pc + 24 } else { SNAPSHOT })
}

pub(super) fn log_base(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = word(m, c.gpr[27].wrapping_add(0x978))?;
    log(c, 0x47c, 12)
}

pub(super) fn log_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = u32::from(half(m, c.gpr[27].wrapping_add(0x980))?);
    log(c, 0x490, 12)
}

pub(super) fn result(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = word(m, c.gpr[27].wrapping_add(0x97c))?;
    let mask = ((status as i32) >> 31) as u32;
    c.gpr[0] = (-3i32) as u32;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = mask;
    c.gpr[25] = mask & c.gpr[0];
    c.xer = (c.xer & !XER_CA)
        | if mask != 0 && status & 0x7fff_ffff != 0 {
            XER_CA
        } else {
            0
        };
    log(c, 0x4a0, 28)
}

pub(super) fn log_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = byte(m, c.gpr[27].wrapping_add(0x98d))?;
    log(c, 0x4ac, 12)
}

pub(super) fn bank(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[31];
    compare(c, id.cmp(&0x4a4));
    Some(if id == 0x4a4 { c.pc + 8 } else { 0x801e_7214 })
}

pub(super) fn base(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[27].wrapping_add(0x978))?;
    c.gpr[3] = addr;
    compare(c, (addr as i32).cmp(&0));
    Some(c.pc + if addr == 0 { 12 } else { 24 })
}

pub(super) fn firmware(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[27].wrapping_add(0x8e0))?;
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&0));
    Some(c.pc + if flag == 0 { 32 } else { 12 })
}

pub(super) fn version(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3];
    compare(c, addr.cmp(&0x176c));
    Some(c.pc + if addr == 0x176c { 8 } else { 32 })
}

pub(super) fn calibrate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = c.gpr[25];
    call(c, 0x801e_55c0, c.pc + 12)
}

pub(super) fn register<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[27].wrapping_add(0x978))?;
    let delta = addr.wrapping_sub(0x04a4_0000);
    c.gpr[3] = addr;
    c.gpr[0] = delta;
    compare(c, delta.cmp(&OFFSET));
    Some(c.pc + if delta == OFFSET { 16 } else { 28 })
}

pub(super) fn address<const ID: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[27].wrapping_add(0x978))?;
    c.gpr[0] = addr;
    compare(c, addr.cmp(&ID));
    Some(c.pc + if addr == ID { 12 } else { 28 })
}

pub(super) fn read<const INDEX: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = c.gpr[25];
    c.gpr[5] = INDEX;
    call(c, 0x801e_6a30, c.pc + 16)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[27].wrapping_add(0x89c))?;
    c.gpr[12] = target;
    compare(c, (target as i32).cmp(&0));
    Some(c.pc + if target == 0 { 36 } else { 12 })
}

pub(super) fn clear<const CALLBACK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[27];
    m.ram(control, 0x8c0)?;
    if CALLBACK {
        m.write_u32(control + 0x89c, 0).unwrap();
    }
    m.write_u32(control + 0x8bc, 0).unwrap();
    c.gpr[0] = 0;
    Some(SNAPSHOT)
}

pub(super) fn snapshot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = word(m, c.gpr[30].wrapping_add(c.gpr[28]))?;
    let selector = byte(m, control.wrapping_add(0x8c8))?;
    let offset = if selector == 0 { 96 } else { 0 };
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[22];
    c.gpr[4] = control.wrapping_add(0xa0 + offset);
    c.gpr[5] = 96;
    call(c, COPY, c.pc + 40)
}

pub(super) fn buttons(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let packet = c.gpr[21];
    let output = c.gpr[22];
    let status = c.gpr[27].wrapping_add(0x8c1);
    let keys = half(m, packet.wrapping_add(1))?.swap_bytes();
    m.ram(output, 0x29)?;
    m.ram(status, 1)?;
    let saved = half(m, output).unwrap();
    let device = byte(m, output + 40).unwrap();
    m.write_u16(output, (keys & 0x9f1f) | (saved & 0x6000))
        .unwrap();
    let current = byte(m, status).unwrap();
    c.gpr[0] = device;
    c.gpr[3] = current;
    c.gpr[4] = u32::from(saved);
    compare(c, device.cmp(&current));
    Some(c.pc + if device == current { 56 } else { 44 })
}

pub(super) fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    call(c, 0x801b_1180, c.pc + 8)
}

#[test]
fn reply_survives_ram_and_keeps_unsigned_window() {
    let r = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        m.write_u32(0x9000_0978, 0x1234_fffe).unwrap();
        m.write_u8(0x8000_0103, 0xf0).unwrap();
        m.write_u16(0x8000_0104, 0xffff).unwrap();
        Reply::read(&m, 0x9000_0000, 0x8000_0100).unwrap()
    };
    assert_eq!((r.base, r.address, r.size), (0x1234_fffe, 0xffff, 16));
}
