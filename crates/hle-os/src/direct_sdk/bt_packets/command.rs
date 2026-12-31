//! Signaling commands, channel configuration options and link allocation.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let cursor = c.gpr[4];
    let end = cursor.wrapping_add(c.gpr[5]);
    let last = end.wrapping_sub(4);
    c.gpr[22] = end;
    c.gpr[23] = 0x8034_b3f8;
    c.gpr[30] = BASE + 0x1650;
    c.gpr[21] = cursor;
    c.gpr[31] = 0;
    c.gpr[15] = c.gpr[3];
    c.gpr[14] = c.gpr[5];
    c.gpr[24] = last;
    c.gpr[28] = 1;
    c.gpr[29] = 0x80000;
    c.gpr[27] = BASE;
    c.gpr[26] = 0x8035_0000;
    c.gpr[16] = cursor;
    branch(c, cursor.cmp(&last), cursor > last, 0x8021_6744, 68)
}

pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let cursor = c.gpr[21];
    let last = c.gpr[24];
    c.gpr[16] = cursor;
    branch(c, cursor.cmp(&last), cursor > last, 0x8021_6744, 12)
}

struct CommandHeader {
    code: u8,
    identifier: u8,
    length: u16,
}

pub(super) fn decode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[21];
    let data = m.ram(p, 4)?;
    let header = CommandHeader {
        code: data[0],
        identifier: data[1],
        length: u16::from_le_bytes([data[2], data[3]]),
    };
    let len = u32::from(header.length);
    let end = c.gpr[22];
    let next = p.wrapping_add(len).wrapping_add(4);
    c.gpr[0] = len;
    c.gpr[3] = p.wrapping_add(len);
    c.gpr[7] = header.code.into();
    c.gpr[25] = header.identifier.into();
    c.gpr[17] = len;
    c.gpr[21] = next;
    branch(c, next.cmp(&end), next <= end, 0x8021_5d9c, 44)
}

pub(super) fn known(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[7];
    branch(c, code.cmp(&11), code > 11, 0x8021_6708, 8)
}

pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[7] << 2;
    let target = word(m, c.gpr[26].wrapping_sub(0x4964).wrapping_add(off))?;
    c.gpr[3] = target;
    c.gpr[0] = off;
    c.ctr = target;
    Some(target & !3)
}

pub(super) fn service(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[16].wrapping_add(4);
    let dst = c.gpr[1].wrapping_add(16);
    m.ram(p, 4)?;
    m.ram(dst, 2)?;
    let psm = little(m, p)?;
    m.write_u16(dst, psm).unwrap();
    let id = little(m, p + 2).unwrap();
    c.gpr[0] = id.into();
    c.gpr[3] = psm.into();
    c.gpr[4] = id as u8 as u32;
    c.gpr[17] = id.into();
    call(c, 0x8021_8040, c.pc + 48)
}

pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[15];
    call(c, 0x8021_7cd8, c.pc + 8)
}

pub(super) fn connect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[3];
    m.ram(channel, 55)?;
    m.write_u8(channel + 54, c.gpr[25] as u8).unwrap();
    m.write_u32(channel + 48, c.gpr[16]).unwrap();
    m.write_u16(channel + 22, c.gpr[17] as u16).unwrap();
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 10;
    call(c, 0x8021_3240, c.pc + 24)
}

struct Configuration {
    channel: u16,
    flags: u16,
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[16].wrapping_add(4);
    let sp = c.gpr[1];
    let request = Configuration {
        flags: little(m, p.wrapping_add(2))?,
        channel: little(m, p)?,
    };
    m.ram(sp, 82)?;
    m.write_u16(sp + 80, request.flags).unwrap();
    for off in [60, 30, 26, 56] {
        m.write_u8(sp + off, 0).unwrap();
    }
    c.gpr[0] = request.flags.into();
    c.gpr[19] = 0;
    c.gpr[4] = request.channel.into();
    c.gpr[18] = 0;
    c.gpr[3] = request.channel.into();
    c.gpr[5] = request.channel as u8 as u32;
    c.gpr[16] = p.wrapping_add(4);
    c.gpr[20] = c.gpr[16];
    Some(0x8021_6298)
}

pub(super) fn option(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[16];
    let data = m.ram(p, 2)?;
    let code = u32::from(data[0] & 127);
    c.gpr[5] = data[0].into();
    c.gpr[3] = data[1].into();
    c.gpr[16] = p + 2;
    c.gpr[0] = code;
    branch(c, code.cmp(&3), code == 3, 0x8021_6114, 24)
}

pub(super) fn code<const CODE: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&CODE), v == CODE, TARGET, 8)
}

pub(super) fn mtu(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let p = c.gpr[16];
    m.ram(sp, 30)?;
    m.ram(p, 2)?;
    m.write_u8(sp + 26, c.gpr[28] as u8).unwrap();
    let value = little(m, p).unwrap();
    m.write_u16(sp + 28, value).unwrap();
    c.gpr[0] = value.into();
    c.gpr[3] = value as u8 as u32;
    c.gpr[16] = p + 2;
    Some(0x8021_6298)
}

pub(super) fn more<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (cursor, end) = (c.gpr[16], c.gpr[21]);
    branch(c, cursor.cmp(&end), cursor < end, TARGET, 8)
}

pub(super) fn channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[15];
    call(c, 0x8021_7f88, c.pc + 8)
}

pub(super) fn identifier(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[3].wrapping_add(54), c.gpr[25])?;
    let code = c.gpr[19] as i32;
    branch(c, code.cmp(&0), code == 0, 0x8021_62d4, 12)
}

pub(super) fn event<const CODE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[1].wrapping_add(24);
    c.gpr[4] = CODE;
    call(c, 0x8021_3240, c.pc + 12)
}

pub(super) fn response(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[16].wrapping_add(4);
    let sp = c.gpr[1];
    m.ram(p, 6)?;
    m.ram(sp, 82)?;
    let config = Configuration {
        flags: little(m, p + 2)?,
        channel: little(m, p)?,
    };
    m.write_u16(sp + 80, config.flags).unwrap();
    // Resolve the result after the flags store. Input may be a stack alias.
    let result = little(m, p + 4).unwrap();
    let reset = c.gpr[31] as u8;
    m.write_u8(sp + 30, reset).unwrap();
    m.write_u16(sp + 24, result).unwrap();
    for off in [26, 56, 60] {
        m.write_u8(sp + off, reset).unwrap();
    }
    c.gpr[0] = result.into();
    c.gpr[3] = result as u8 as u32;
    c.gpr[4] = u32::from(config.channel >> 8);
    c.gpr[5] = config.channel as u8 as u32;
    c.gpr[17] = config.channel.into();
    c.gpr[16] = p + 6;
    Some(0x8021_651c)
}

pub(super) fn lookup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[15];
    c.gpr[4] = c.gpr[17];
    call(c, 0x8021_7f88, c.pc + 12)
}

pub(super) fn matches(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[3].wrapping_add(53))?;
    let wanted = c.gpr[25];
    c.gpr[5] = id;
    branch(c, id.cmp(&wanted), id == wanted, 0x8021_6564, 12)
}

pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = half(m, c.gpr[3].wrapping_add(20))?;
    c.gpr[0] = kind.into();
    branch(c, kind.cmp(&4), kind == 4, 0x8021_67a0, 12)
}

pub(super) fn owner(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(16))?;
    Some(0x8021_4c88)
}

pub(super) fn held(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = half(m, CONTEXT + 0x7c8)?;
    c.gpr[31] = BASE;
    c.gpr[27] = c.gpr[3];
    c.gpr[4] = CONTEXT;
    c.gpr[0] = count.into();
    c.gpr[28] = CONTEXT + 0x7c0;
    branch(c, count.cmp(&0), count == 0, 0x8021_68c0, 28)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(CONTEXT + 8, 1)?;
    push::<16, 30>(c, m)?;
    let active = byte(m, CONTEXT + 8).unwrap();
    c.gpr[0] = active;
    c.gpr[4] = CONTEXT;
    c.gpr[31] = CONTEXT + 8;
    c.gpr[30] = c.gpr[3];
    c.ctr = 4;
    branch(c, active.cmp(&0), active != 0, 0x8021_6988, 56)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    c.gpr[5] = 92;
    call(c, 0x8000_46b4, c.pc + 16)
}

pub(super) fn copy_address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31], 1)?;
    c.gpr[0] = 1;
    c.gpr[4] = c.gpr[30];
    c.gpr[3] = c.gpr[31] + 42;
    c.gpr[5] = 6;
    call(c, 0x8000_4364, c.pc + 24)
}

pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 90)?;
    m.ram(CONTEXT + 0x7b8, 4)?;
    m.write_u32(p + 4, 0).unwrap();
    m.write_u16(p + 40, u16::MAX).unwrap();
    m.write_u32(p + 80, 0).unwrap();
    m.write_u16(p + 50, u16::MAX).unwrap();
    m.write_u32(p + 32, p).unwrap();
    m.write_u16(p + 56, 0).unwrap();
    let timeout = half(m, CONTEXT + 0x7ba).unwrap();
    m.write_u16(p + 88, timeout).unwrap();
    m.write_u8(p + 49, 0).unwrap();
    let active = half(m, CONTEXT + 0x7b8).unwrap();
    m.write_u16(CONTEXT + 0x7b8, active.wrapping_add(1))
        .unwrap();
    c.gpr[5] = 0;
    c.gpr[3] = active.into();
    c.gpr[0] = u32::from(active) + 1;
    c.gpr[4] = CONTEXT;
    call(c, 0x8021_51d0, c.pc + 72)
}

pub(super) fn selected(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    Some(0x8021_6994)
}

pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[31].wrapping_add(92);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8021_6904 } else { c.pc + 8 })
}
