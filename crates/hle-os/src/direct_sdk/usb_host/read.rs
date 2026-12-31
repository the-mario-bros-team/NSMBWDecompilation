//! Interrupt and bulk input, including the next read scheduled by a callback.
use super::*;

pub(super) fn begin<const BULK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(STATE + 41, 3)?;
    push::<32, 28>(c, m)?;
    let status = byte(m, STATE + 41).unwrap();
    if !BULK {
        m.write_u8(STATE + 43, 0).unwrap();
        c.gpr[5] = 0;
        c.gpr[31] = c.gpr[3];
    }
    c.gpr[0] = status;
    c.gpr[30] = STATE;
    c.gpr[29] = c.gpr[4];
    branch(
        c,
        status.cmp(&2),
        status == 2,
        if BULK { 0x801f_9170 } else { 0x801f_8fcc },
        if BULK { 52 } else { 64 },
    )
}
pub(super) fn buffer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    let ptr = c.gpr[4];
    branch(c, ptr.cmp(&0), ptr == 0, 0x801f_9068, 12)
}
pub(super) fn positive<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let length = c.gpr[3] as i32;
    branch(c, length.cmp(&0), length > 0, TARGET, 8)
}
pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, GET, c.pc + 8)
}
pub(super) fn bulk(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[4].wrapping_add(2);
    m.ram(field, 2)?;
    m.write_u16(field, c.gpr[3] as u16).unwrap();
    c.gpr[3] = 3;
    call(c, GET, c.pc + 12)
}

struct Payload {
    length: u16,
    offset: u16,
}
impl Payload {
    fn span(&self) -> u32 {
        u32::from(self.length) + u32::from(self.offset) + 8
    }
}
pub(super) fn copy<const BULK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[29];
    let offset = half(m, src.wrapping_add(4))?;
    let length = if BULK {
        half(m, src.wrapping_add(2))?
    } else {
        m.ram(src, 4)?;
        let len = c.gpr[31] as u16;
        m.write_u16(src, 0x1000).unwrap();
        m.write_u16(src + 2, len).unwrap();
        len
    };
    let frame = Payload { length, offset };
    c.gpr[0] = frame.span();
    // Include the trailing word even when the payload is already aligned.
    c.gpr[5] = (frame.span() & !3) + 4;
    c.gpr[4] = src;
    call(c, COPY, c.pc + if BULK { 32 } else { 44 })
}
pub(super) fn parser(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    call(c, 0x8021_5460, c.pc + 8)
}
pub(super) fn parsed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3];
    c.gpr[0] = 0;
    c.gpr[28] = ptr;
    branch(c, ptr.cmp(&0), ptr == 0, 0x801f_9214, 16)
}
pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ok = c.gpr[3] & 255;
    c.gpr[0] = ok;
    branch(c, ok.cmp(&0), ok == 0, 0x801f_9214, 8)
}
pub(super) fn complete<const STACK: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = 0;
    c.gpr[7] = 0x801f_9c10;
    c.gpr[3] = c.gpr[28];
    c.gpr[8] = STACK;
    c.gpr[4] = 0;
    c.gpr[6] = 0;
    call(c, 0x801a_cf50, c.pc + 40)
}
pub(super) fn pool<const FIELD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, STATE + FIELD)?;
    c.gpr[30] = HIGH;
    c.gpr[31] = STATE;
    c.gpr[3] = id;
    call(c, GET, c.pc + 16)
}
pub(super) fn prepare<const BULK: bool, const DEST: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let buffer = Buffer::at(c.gpr[3]);
    buffer.initialize(m, Some(if BULK { 0x1100 } else { 0x1000 }), 0)?;
    c.gpr[0] = buffer.offset;
    c.gpr[4] = 0;
    c.gpr[DEST] = buffer.data;
    call(c, 0x801f_73b0, c.pc + 40)
}

struct Request {
    buffer: u32,
    data: u32,
    offset: u16,
    handle: u32,
    endpoint: u32,
}
pub(super) fn submit<const BULK: bool, const BUF: usize, const DEVICE: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let buffer = c.gpr[BUF];
    let request = Request {
        buffer,
        data: c.gpr[if BUF == 28 { 29 } else { 28 }],
        offset: half(m, buffer.wrapping_add(4))?,
        handle: word(m, c.gpr[DEVICE].wrapping_sub(0x2220))?,
        endpoint: byte(
            m,
            c.gpr[if DEVICE == 30 { 31 } else { 30 }].wrapping_add(if BULK { 17 } else { 18 }),
        )?,
    };
    let available = (c.gpr[3] & 0xffff).wrapping_sub(40 + u32::from(request.offset));
    c.gpr[3] = request.handle;
    c.gpr[0] = request.offset.into();
    c.gpr[5] = available;
    c.gpr[7] = if BULK { 0x801f_9120 } else { 0x801f_8f70 };
    c.gpr[6] = request.data;
    c.gpr[4] = request.endpoint;
    c.gpr[8] = request.buffer;
    call(c, if BULK { 0x801e_f770 } else { 0x801e_f6f0 }, c.pc + 44)
}
pub(super) fn armed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    put(m, STATE + 43, 1)?;
    c.gpr[3] = STATE;
    pop::<32, 28>(c, m)
}
