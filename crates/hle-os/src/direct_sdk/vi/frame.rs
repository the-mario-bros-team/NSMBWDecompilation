//! Framebuffer addresses, retrace waits and TV status queries.
use super::upload::Pending;
use super::*;

pub(super) fn mask<const SIZE: u32, const FIRST: usize, const SAVE: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    push::<SIZE, FIRST>(c, m)?;
    if SAVE {
        c.gpr[30] = c.gpr[3];
    }
    let words = 4 + (32 - FIRST) as u32 + u32::from(SAVE);
    call(c, 0x801b_1140, c.pc + 4 * words)
}
pub(super) fn wait(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let frame = get(c, m, COUNT)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = frame;
    c.gpr[3] = sda(c, QUEUE);
    call(c, 0x801b_5c90, c.pc + 16)
}
pub(super) fn changed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let frame = get(c, m, COUNT)?;
    let old = c.gpr[30];
    c.gpr[0] = frame;
    branch(c, old.cmp(&frame), old == frame, 0x801b_cd10, 12)
}
pub(super) fn restore<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    call(c, 0x801b_1180, c.pc + 8)
}

struct Framebuffer {
    stride: u32,
    top: u32,
    mode: u32,
    pan: u32,
    buffer: u32,
    field: u32,
}
impl Framebuffer {
    fn read(m: &Mem, addr: u32) -> Self {
        Self {
            stride: byte(m, addr + 44).unwrap() << 5,
            top: half(m, addr + 14).unwrap().into(),
            mode: word(m, addr + 32).unwrap(),
            pan: half(m, addr + 22).unwrap().into(),
            buffer: word(m, addr + 48).unwrap(),
            field: half(m, addr + 10).unwrap().into(),
        }
    }
}
pub(super) fn base(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let src = c.gpr[3];
    let dst = c.gpr[4];
    m.ram(sp, 16)?;
    m.ram(src, 52)?;
    m.ram(dst, 4)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + 12, c.gpr[31]).unwrap();
    let frame = Framebuffer::read(m, src);
    let rows = frame.stride * frame.top;
    let start = frame.buffer.wrapping_add((frame.pan & !15) << 1);
    let addr = start.wrapping_add(rows);
    m.write_u32(dst, addr).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = start;
    c.gpr[31] = frame.stride;
    c.gpr[8] = rows;
    c.gpr[9] = addr;
    c.gpr[10] = frame.buffer;
    c.gpr[11] = frame.mode;
    c.gpr[12] = frame.field;
    branch(
        c,
        (frame.mode as i32).cmp(&0),
        frame.mode != 0,
        0x801b_cd94,
        64,
    )
}
pub(super) fn second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[9].wrapping_add(c.gpr[31]);
    store(m, c.gpr[5], next)?;
    let parity = (c.gpr[12] as i32) % 2;
    c.gpr[9] = next;
    c.gpr[8] = c.gpr[12] >> 31;
    c.gpr[0] = parity as u32;
    branch(c, parity.cmp(&1), parity != 1, 0x801b_cdc0, 32)
}
pub(super) fn physical(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let stereo = c.gpr[3].wrapping_add(68);
    m.ram(stereo, 4)?;
    m.ram(c.gpr[4], 4)?;
    m.ram(c.gpr[5], 4)?;
    for &addr in &c.gpr[4..6] {
        let value = word(m, addr).unwrap() & 0x3fff_ffff;
        m.write_u32(addr, value).unwrap();
    }
    let flag = word(m, stereo).unwrap();
    c.gpr[0] = flag;
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x801b_ce64, 36)
}
pub(super) fn wide(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = word(m, c.gpr[4])?;
    let limit = 1 << 24;
    c.gpr[0] = address;
    c.gpr[8] = limit;
    branch(c, address.cmp(&limit), address >= limit, 0x801b_cea0, 16)
}
pub(super) fn enable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[10] = 1;
    compare(c, 1.cmp(&0));
    Some(c.pc + 12)
}
pub(super) fn upper(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    for &addr in &c.gpr[4..8] {
        m.ram(addr, 4)?;
    }
    let shift = c.gpr[3].wrapping_add(60);
    m.ram(shift, 1)?;
    check_words(c, m, &[0x4e88, 0x4e84])?;
    // Convert in order. A later pointer may reference a previously shifted word.
    for &addr in &c.gpr[4..8] {
        let value = word(m, addr).unwrap() >> 5;
        m.write_u32(addr, value).unwrap();
    }
    let mut mask = Pending::read(c, m).unwrap();
    let addr = word(m, c.gpr[4]).unwrap();
    mask.high |= 0x10000;
    mask.publish(c, m);
    m.write_u16(VALUES + 30, addr as u16).unwrap();
    mask.low = get(c, m, 0x4e84).unwrap();
    let pan = byte(m, shift).unwrap() << 8;
    mask.high |= 0x20000;
    mask.publish(c, m);
    c.gpr[0] = mask.high;
    c.gpr[8] = VALUES;
    c.gpr[11] = addr;
    c.gpr[9] = pan;
    c.gpr[10] = (c.gpr[10] << 12) | (addr >> 16);
    c.gpr[4] = c.gpr[10] | pan;
    Some(c.pc + 128)
}
pub(super) fn lower(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[8];
    let flag = c.gpr[3].wrapping_add(68);
    m.ram(dst, 40)?;
    m.ram(c.gpr[5], 4)?;
    m.ram(flag, 4)?;
    check_words(c, m, &[0x4e88, 0x4e84])?;
    m.write_u16(dst + 28, c.gpr[4] as u16).unwrap();
    let mut mask = Pending::read(c, m).unwrap();
    let address = word(m, c.gpr[5]).unwrap();
    mask.high |= 0x1000;
    mask.publish(c, m);
    m.write_u16(dst + 38, address as u16).unwrap();
    write(c, m, 0x4e84, mask.low);
    m.write_u16(dst + 36, (address >> 16) as u16).unwrap();
    write(c, m, 0x4e88, mask.high | 0x2000);
    let stereo = word(m, flag).unwrap();
    c.gpr[0] = stereo;
    c.gpr[5] = address >> 16;
    c.gpr[4] = mask.low;
    branch(c, (stereo as i32).cmp(&0), stereo == 0, 0x801b_cfec, 72)
}
pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = word(m, c.gpr[1].wrapping_add(12))?;
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(sda(c, 0x4e70), 4)?;
    m.write_u32(DISPLAY + 48, c.gpr[30]).unwrap();
    write(c, m, 0x4e70, 1);
    c.gpr[31] = c.gpr[3];
    c.gpr[0] = 1;
    c.gpr[3..8].copy_from_slice(&[
        DISPLAY,
        DISPLAY + 52,
        DISPLAY + 56,
        DISPLAY + 76,
        DISPLAY + 80,
    ]);
    call(c, 0x801b_cd50, c.pc + 48)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = get(c, m, COUNT)?;
    Some(c.lr & !3)
}
pub(super) fn format(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let format = get(c, m, 0x4e50)?;
    c.gpr[31] = format;
    branch(c, format.cmp(&8), format > 8, 0x801b_e054, 12)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let input = Registers(VI).read(m, 0x6e);
    c.gpr[4] = DEVICE;
    c.gpr[0] = input;
    c.gpr[31] = input & 3;
    call(c, 0x801b_1180, c.pc + 16)
}
pub(super) fn result<const DIGITAL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[31];
    let target = pop::<16, 31>(c, m)?;
    c.gpr[3] = if DIGITAL { value & 1 } else { value };
    Some(target)
}
