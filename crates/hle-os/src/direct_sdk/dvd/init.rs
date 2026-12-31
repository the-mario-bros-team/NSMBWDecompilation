//! Reserve two aligned buffers, initialize four completion slots and open
//! the device through the existing IOS entry points.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let started = sda(c, STARTED);
    m.ram(started, 1)?;
    push::<16, 30>(c, m)?;
    let v = byte(m, started).unwrap();
    c.gpr[0] = v;
    c.gpr[31] = MESSAGES;
    branch(c, v.cmp(&0), v != 0, 0x801d_13d8, 40)
}

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, sda(c, STARTED), 1)?;
    c.gpr[0] = 1;
    call(c, 0x8022_47d0, c.pc + 12)
}

pub(super) fn limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    call(c, 0x8022_4360, c.pc + 8)
}

pub(super) fn aligned(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let low = c.gpr[30] & 31;
    c.gpr[0] = low;
    branch(c, low.cmp(&0), low == 0, c.pc + 16, 8)
}

pub(super) fn fits<const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let end = c.gpr[30].wrapping_add(SIZE);
    c.gpr[0] = end;
    let order = end.cmp(&c.gpr[3]);
    branch(c, order, !order.is_gt(), c.pc + 28, 12)
}

pub(super) fn reserve<const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30].wrapping_add(SIZE);
    call(c, 0x8022_4380, c.pc + 8)
}

pub(super) fn publish<const FIELD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = c.gpr[30];
    store(m, sda(c, FIELD), address)?;
    branch(c, (address as i32).cmp(&0), address != 0, c.pc + 32, 12)
}

pub(super) fn available(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    compare(c, 1.cmp(&0));
    Some(0x801d_1358)
}

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, sda(c, READY))?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag != 0, 0x801d_13d8, 12)
}

pub(super) fn contexts(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = sda(c, CONTEXT_INDEX);
    let ready = sda(c, READY);
    let device = sda(c, DEVICE);
    m.ram(CONTEXTS, 128)?;
    m.ram(index, 4)?;
    m.ram(ready, 1)?;
    m.ram(device, 4)?;
    // Only the active byte at offset 8 is cleared. Adjacent bytes survive.
    for slot in 0..4 {
        let addr = CONTEXTS + slot * STRIDE;
        m.write_u32(addr, 0).unwrap();
        m.write_u32(addr + 4, 0).unwrap();
        m.write_u8(addr + 8, 0).unwrap();
        m.write_u32(addr + 12, MAGIC).unwrap();
        m.write_u32(addr + 16, slot).unwrap();
    }
    m.write_u32(index, 0).unwrap();
    m.write_u8(ready, 1).unwrap();
    c.gpr[5] = STRIDE;
    c.gpr[4] = sda(c, 0x6030);
    c.gpr[3] = word(m, device).unwrap();
    c.gpr[0] = 1;
    c.gpr[6] = 3;
    Some(c.pc + 128)
}

pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, sda(c, DEVICE))?;
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, c.pc + 12)
}

pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = c.gpr[3] as i32;
    store(m, sda(c, HANDLE), fd as u32)?;
    branch(c, fd.cmp(&0), fd < 0, 0x801d_1408, 12)
}

pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x801d_147c)
}
