//! Reload state is shared by two asynchronous file reads. Each callback
//! takes a fresh snapshot of just the fields it needs.
use super::*;

const STATE: u32 = 0x4c30;
const INDEX: u32 = AREA + 0x15a;
const OPEN: u32 = 0x801d_9750;
const OPENED: u32 = 0x801d_bb20;
const TEXT: u32 = 0x8000_3800;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    call(c, DISABLE, c.pc + 20)
}

pub(super) fn initialized(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[13].wrapping_sub(0x4c1a))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x801d_b868, 12)
}

pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[13].wrapping_sub(STATE);
    m.ram(state, 1)?;
    put(m, c.gpr[13].wrapping_sub(0x4c1a), 1)?;
    put(m, state, 1).unwrap();
    c.gpr[31] = 1;
    call(c, RESTORE, c.pc + 16)
}

pub(super) fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x5fb8))?;
    call(c, 0x801a_b1c0, c.pc + 8)
}

pub(super) fn mount(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = AREA;
    call(c, 0x801b_4b20, c.pc + 12)
}

pub(super) fn reset_flag(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[3] & 0x1000_0000;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x801d_b89c, 8)
}

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = BUFFER;
    c.gpr[4] = CAPACITY;
    c.gpr[5] = 0;
    call(c, 0x801d_ba00, c.pc + 20)
}

pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    call(c, DISABLE, c.pc + 28)
}

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[13].wrapping_sub(STATE))?;
    c.gpr[29] = state;
    branch(c, state.cmp(&3), state != 3, 0x801d_b9d8, 12)
}

pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(STATE), 1)?;
    c.gpr[0] = 1;
    call(c, RESTORE, c.pc + 12)
}

pub(super) fn parse_file(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = word(m, AREA + 0x16c)?;
    let size = word(m, AREA + 0x17c)?;
    c.gpr[31] = AREA;
    c.gpr[3] = buffer;
    c.gpr[4] = size;
    call(c, 0x801d_beb0, c.pc + 20)
}

pub(super) fn same_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[31].wrapping_add(0x16c))?;
    c.gpr[5] = BUFFER;
    c.gpr[4] = addr;
    c.gpr[29] = c.gpr[3];
    branch(c, BUFFER.cmp(&addr), BUFFER == addr, 0x801d_b958, 24)
}

pub(super) fn clean(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(0x4c1b), 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[29];
    call(c, RESTORE, c.pc + 16)
}

pub(super) fn idle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(STATE), 0)?;
    c.gpr[29] = 0;
    Some(0x801d_b9dc)
}

pub(super) fn return_status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[29];
    let target = pop::<32, 29>(c, m)?;
    c.gpr[3] = state;
    Some(target)
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    let size = c.gpr[4];
    branch(c, size.cmp(&CAPACITY), size >= CAPACITY, 0x801d_ba2c, 36)
}

struct ReloadFile {
    path: u32,
    buffer: u32,
    capacity: u32,
}

pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let conf = ReloadFile {
        path: 0x802f_6c90,
        buffer: c.gpr[3],
        capacity: CAPACITY,
    };
    let text = ReloadFile {
        path: 0x802f_6ca8,
        buffer: TEXT,
        capacity: 256,
    };
    let state = c.gpr[13].wrapping_sub(STATE);
    m.ram(state, 1)?;
    m.ram(AREA + 0x15a, 42)?;
    m.write_u32(AREA + 0x15c, c.gpr[5]).unwrap();
    m.write_u8(state, 1).unwrap();
    m.write_u32(AREA + 0x160, 0).unwrap();
    m.write_u8(INDEX, 0).unwrap();
    for (offset, value) in [
        (0x17c, 0),
        (0x180, 0),
        (0x164, conf.path),
        (0x168, text.path),
        (0x16c, conf.buffer),
        (0x170, text.buffer),
        (0x174, conf.capacity),
        (0x178, text.capacity),
    ] {
        m.write_u32(AREA + offset, value).unwrap();
    }
    c.gpr[30] = AREA;
    c.gpr[9] = conf.path;
    c.gpr[8] = text.path;
    c.gpr[31] = 0;
    c.gpr[4] = 0;
    c.gpr[7] = text.buffer;
    c.gpr[6] = conf.capacity;
    c.gpr[0] = text.capacity;
    c.gpr[5] = conf.capacity;
    call(c, FILL, c.pc + 108)
}

pub(super) fn signature<const TAIL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(if TAIL { CAPACITY - 4 } else { 0 });
    c.gpr[4] = c.gpr[13].wrapping_sub(if TAIL { 0x5eb0 } else { 0x5eb8 });
    c.gpr[5] = 4;
    call(c, COPY, c.pc + 16)
}

pub(super) fn first_open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let header = c.gpr[29].wrapping_add(6);
    let base = c.gpr[30];
    let index = base.wrapping_add(0x15a);
    let state = base.wrapping_add(0x159);
    let bias = c.gpr[13].wrapping_sub(BIAS);
    // The header store precedes the index load, including through RAM mirrors.
    let dest = m.ram(header, 2)?;
    let source = m.ram(index, 1)?;
    let slot = if dest.as_ptr() == source.as_ptr() {
        0
    } else if dest[1..].as_ptr() == source.as_ptr() {
        8
    } else {
        source[0] as u32
    };
    let entry = base.wrapping_add(0x164 + slot * 4);
    m.ram(entry, 4)?;
    m.ram(state, 1)?;
    m.ram(bias.wrapping_sub(12), 16)?;
    m.write_u16(header, 8).unwrap();
    m.write_u8(state, c.gpr[31] as u8).unwrap();
    m.write_u32(bias, c.gpr[31]).unwrap();
    c.gpr[3] = word(m, entry).unwrap();
    m.write_u32(bias - 8, c.gpr[31]).unwrap();
    m.write_u32(bias - 12, c.gpr[31]).unwrap();
    c.gpr[0] = slot * 4;
    c.gpr[6] = OPENED;
    c.gpr[4] = base.wrapping_add(8);
    c.gpr[7] = base.wrapping_add(0x94);
    c.gpr[5] = 1;
    call(c, OPEN, c.pc + 64)
}

pub(super) fn opened(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v != 0, 0x801d_bb7c, 28)
}

pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = byte(m, INDEX)? * 4;
    let buffer = word(m, AREA + offset + 0x16c)?;
    let size = word(m, AREA + offset + 0x174)?;
    put(m, AREA + 0x159, 1)?;
    c.gpr[4] = buffer;
    c.gpr[6] = 0x801d_bbf0;
    c.gpr[5] = size;
    c.gpr[0] = offset;
    c.gpr[3] = AREA + 8;
    c.gpr[7] = AREA + 0x94;
    call(c, 0x801d_8a60, c.pc + 56)
}

pub(super) fn received(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(AREA + 0x15a, 0x41a)?;
    push::<16, 31>(c, m)?;
    let base = AREA + byte(m, INDEX).unwrap() * 4;
    let size = word(m, base + 0x174).unwrap();
    let bytes = c.gpr[3];
    c.gpr[0] = size;
    c.gpr[5] = AREA;
    c.gpr[31] = bytes;
    c.gpr[4] = base;
    branch(c, bytes.cmp(&size), bytes != size, 0x801d_bc4c, 52)
}

pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[5];
    let state = base.wrapping_add(0x159);
    m.ram(state, 1)?;
    store(m, c.gpr[4].wrapping_add(0x17c), c.gpr[3])?;
    m.write_u8(state, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = 0x801d_bce0;
    c.gpr[3] = base.wrapping_add(8);
    c.gpr[5] = base.wrapping_add(0x94);
    call(c, 0x801d_98c0, c.pc + 32)
}

pub(super) fn closed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v != 0, 0x801d_bcfc, 20)
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(INDEX, 1)?;
    push::<32, 28>(c, m)?;
    let next = byte(m, INDEX).unwrap() + 1;
    m.write_u8(INDEX, next as u8).unwrap();
    let slot = next & 255;
    c.gpr[0] = slot;
    c.gpr[31] = 0;
    c.gpr[30] = 0x801e_0000;
    c.gpr[29] = AREA;
    c.gpr[3] = next;
    branch(c, slot.cmp(&2), slot >= 2, 0x801d_bde4, 68)
}

pub(super) fn next_open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[29];
    let offset = (c.gpr[3] & 255) * 4;
    let path = word(m, base.wrapping_add(0x164 + offset))?;
    put(m, base.wrapping_add(0x159), c.gpr[31])?;
    c.gpr[0] = offset;
    c.gpr[3] = path;
    c.gpr[4] = base.wrapping_add(8);
    c.gpr[6] = c.gpr[30].wrapping_sub(0x44e0);
    c.gpr[7] = base.wrapping_add(0x94);
    c.gpr[5] = 1;
    call(c, OPEN, c.pc + 36)
}

pub(super) fn error(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[29].wrapping_add(0x160))? as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x801d_bdf8, 12)
}

pub(super) fn complete(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = 3;
    Some(0x801d_be40)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let callback = word(m, AREA + 0x15c)?;
    put(m, TEXT + 255, 0)?;
    c.gpr[3] = 0x8000_0000;
    c.gpr[30] = 0;
    c.gpr[31] = AREA;
    c.gpr[12] = callback;
    branch(c, (callback as i32).cmp(&0), callback == 0, 0x801d_be70, 32)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    put(m, c.gpr[13].wrapping_sub(STATE), c.gpr[28])?;
    pop::<32, 28>(c, m)
}
