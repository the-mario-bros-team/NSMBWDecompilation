//! WPAD command consumption. Use live operands for each block, including
//! the callback, transfer destination and selector after nested calls.
use super::{call, compare, half, store, word, Cpu, Mem, COPY, DISABLE, RESTORE, TABLE};
use guest_cpu::XER_CA;

struct Header {
    command: u32,
    length: u16,
}

impl Header {
    fn read(m: &Mem, src: u32) -> Option<Self> {
        Some(Self {
            command: word(m, src)?,
            length: half(m, src.wrapping_add(0x1a))?,
        })
    }
}

#[test]
fn header_owns_the_original_word_and_unsigned_length() {
    let header = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        m.write_u32(0x8001_0001, 0x1234_5617).unwrap();
        m.write_u16(0x8001_001b, 0x8001).unwrap();
        Header::read(&m, 0xc001_0001).unwrap()
    };
    assert_eq!((header.command, header.length), (0x1234_5617, 0x8001));
}

pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[3] << 2;
    let block = c.gpr[4];
    let controller = word(m, TABLE.wrapping_add(offset))?;
    let message = Header::read(m, block)?;
    c.gpr[0] = message.command;
    c.gpr[3] = offset;
    c.gpr[5] = TABLE;
    c.gpr[24..29].copy_from_slice(&[
        block,
        u32::from(message.length),
        block.wrapping_add(4),
        message.command & 255,
        controller,
    ]);
    call(c, DISABLE, c.pc + 40)
}

pub(super) fn link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[28];
    let handle = m.ram(control.wrapping_add(0x8c3), 1)?[0];
    let state = word(m, control.wrapping_add(0x8bc))?;
    let signed = handle as i8 as i32;
    c.gpr[0] = signed as u32;
    c.gpr[4] = state;
    c.gpr[29] = u32::from(handle);
    c.gpr[31] = c.gpr[3];
    compare(c, signed.cmp(&0));
    Some(c.pc + if signed < 0 { 20 } else { 28 })
}

pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[28];
    let selector = control.wrapping_add(0x8d4);
    let mask = c.gpr[13].wrapping_sub(0x4bc8);
    m.ram(selector, 4)?;
    m.ram(mask, 4)?;
    store(m, control.wrapping_add(0x8bc), (-2i32) as u32)?;
    c.gpr[3] = word(m, selector).unwrap();
    c.gpr[0] = word(m, mask).unwrap();
    c.gpr[30] = c.gpr[3] & c.gpr[0];
    let kind = c.gpr[27];
    compare(c, kind.cmp(&0x10));
    Some(c.pc + if kind == 0x10 { 28 } else { 36 })
}

pub(super) fn restore_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[28].wrapping_add(0x8bc), c.gpr[4])?;
    Some(0x801d_de50)
}

pub(super) fn other_kind(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[27];
    compare(c, kind.cmp(&0x18));
    Some(c.pc + if kind == 0x18 { 8 } else { 28 })
}

pub(super) fn kind<const ID: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[27] as i32;
    compare(c, kind.cmp(&ID));
    Some(if kind == ID { TARGET } else { c.pc + 8 })
}

pub(super) fn read_request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[24].wrapping_add(0x1c);
    let dest = c.gpr[28].wrapping_add(0x974);
    m.ram(src, 12)?;
    m.ram(dest, 14)?;
    // A command can alias the response fields through a RAM mirror.
    m.write_u32(dest + 8, 0).unwrap();
    let register = word(m, src + 8).unwrap();
    m.write_u32(dest + 4, register).unwrap();
    let length = half(m, src + 4).unwrap();
    m.write_u16(dest + 12, length).unwrap();
    let buffer = word(m, src).unwrap();
    m.write_u32(dest, buffer).unwrap();
    c.gpr[0] = buffer;
    Some(0x801d_de1c)
}

pub(super) fn report(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = c.gpr[28];
    let source = c.gpr[24].wrapping_add(0x28);
    let dest = control.wrapping_add(0x850);
    let state = control.wrapping_add(0x8bc);
    m.ram(source, 4)?;
    m.ram(dest, 4)?;
    m.ram(state, 5)?;
    m.write_u32(state, c.gpr[4]).unwrap();
    let value = word(m, source).unwrap();
    m.write_u32(dest, value).unwrap();
    m.write_u8(state + 4, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = value;
    Some(0x801d_de1c)
}

pub(super) fn schedule<const MARK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let source = c.gpr[24].wrapping_add(0x2c);
    let callback = c.gpr[28].wrapping_add(0x89c);
    let kind = c.gpr[28].wrapping_add(0x987);
    m.ram(source, 4)?;
    m.ram(callback, 4)?;
    m.ram(kind, 1)?;
    if MARK {
        let addr = c.gpr[26];
        let byte = m.ram(addr, 1)?[0];
        m.write_u8(addr, byte | 2).unwrap();
    }
    let value = word(m, source).unwrap();
    m.write_u32(callback, value).unwrap();
    m.write_u8(kind, c.gpr[27] as u8).unwrap();
    c.gpr[0] = value;
    call(c, 0x801b_5fb0, 0x801d_de2c)
}

struct Deadline {
    high: u32,
    low: u32,
    carry: bool,
}

impl Deadline {
    fn after(high: u32, low: u32, clock: u32) -> Self {
        let (low, carry) = low.overflowing_add((clock >> 1) & 0x7fff_fffe);
        let (high, overflow) = high.overflowing_add(u32::from(carry));
        Self {
            high,
            low,
            carry: overflow,
        }
    }
}

pub(super) fn deadline(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[28].wrapping_add(0x908);
    let due = Deadline::after(c.gpr[3], c.gpr[4], word(m, 0x8000_00f8)?);
    m.ram(dst, 9)?;
    m.write_u32(dst + 4, due.low).unwrap();
    m.write_u32(dst, due.high).unwrap();
    m.write_u8(dst + 8, 0).unwrap();
    c.gpr[0] = due.high;
    c.gpr[3] = c.gpr[31];
    c.gpr[5] = 0;
    c.gpr[6] = 0x8000_0000;
    c.xer = (c.xer & !XER_CA) | if due.carry { XER_CA } else { 0 };
    call(c, RESTORE, c.pc + 44)
}

pub(super) fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, RESTORE, c.pc + 8)
}

pub(super) fn trace(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8034_3b28;
    c.gpr[4] = c.gpr[29] as i8 as i32 as u32;
    c.gpr[5] = c.gpr[27];
    c.cr &= !(1 << 25);
    Some(c.pc + 20)
}

pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let length = c.gpr[25].wrapping_add(18);
    c.gpr[0] = length;
    c.gpr[3] = length & 255;
    call(c, 0x801f_6fb0, c.pc + 12)
}

pub(super) fn buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let size = c.gpr[25].wrapping_add(1) & 255;
    m.ram(base, 19)?;
    m.write_u16(base + 2, size as u16).unwrap();
    m.write_u16(base + 4, 10).unwrap();
    m.write_u8(base + 18, c.gpr[27] as u8).unwrap();
    c.gpr[0] = 10;
    c.gpr[28] = base + 18;
    c.gpr[24] = base;
    c.gpr[3] = base + 19;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = c.gpr[25];
    call(c, COPY, c.pc + 48)
}

pub(super) fn selector(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30] as i32;
    compare(c, value.cmp(&0));
    Some(c.pc + if value == 0 { 24 } else { 8 })
}

fn payload(c: &mut Cpu, m: &mut Mem, bit: u8) -> Option<()> {
    let address = c.gpr[28].wrapping_add(1);
    let byte = (m.ram(address, 1)?[0] & !1) | bit;
    m.write_u8(address, byte).unwrap();
    c.gpr[0] = u32::from(byte);
    Some(())
}

pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    payload(c, m, 1)?;
    Some(0x801d_ded0)
}

pub(super) fn post<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if CLEAR {
        payload(c, m, 0)?;
    }
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[24];
    call(c, 0x801f_f778, 0x801d_dedc)
}
