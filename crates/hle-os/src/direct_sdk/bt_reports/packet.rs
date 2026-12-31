//! Report delivery and transmit buffer updates.
use super::*;

pub(super) fn receive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[4].wrapping_add(4);
    m.ram(offset, 2)?;
    m.ram(POOL, 1)?;
    push::<32, 29>(c, m)?;
    let data = c.gpr[4].wrapping_add(half(m, offset).unwrap().into());
    let used = byte(m, POOL).unwrap();
    c.gpr[0] = used;
    c.gpr[5] = c.gpr[3];
    c.gpr[6] = POOL;
    c.gpr[7] = data;
    c.gpr[8] = POOL;
    c.gpr[9] = 0;
    c.gpr[31] = 0;
    c.gpr[30] = c.gpr[4];
    c.ctr = 4;
    branch(c, used.cmp(&0), used == 0, 0x8021_1f94, 88)
}

struct ReportHeader {
    kind: u32,
    length: u16,
    offset: u16,
}

pub(super) fn consume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4];
    let header = ReportHeader {
        kind: byte(m, c.gpr[7].wrapping_add(8))?,
        length: half(m, p.wrapping_add(2))?,
        offset: half(m, p.wrapping_add(4))?,
    };
    let length = u32::from(header.length).wrapping_sub(1);
    let offset = u32::from(header.offset) + 1;
    m.write_u16(p.wrapping_add(2), length as u16).unwrap();
    m.write_u16(p.wrapping_add(4), offset as u16).unwrap();
    c.gpr[7] = header.kind & 3;
    c.gpr[6] = length;
    c.gpr[3] = offset;
    let kind = header.kind >> 4;
    c.gpr[0] = kind;
    c.gpr[8] = header.kind & 15;
    branch(c, kind.cmp(&10), kind == 10, 0x8021_21fc, 48)
}

pub(super) fn route(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[31] & 255;
    let p = POOL + index * STRIDE;
    let id = u32::from(half(m, p + 22)?);
    c.gpr[3] = index;
    c.gpr[6] = p;
    c.gpr[0] = id;
    c.gpr[4] = 5;
    let requested = c.gpr[5];
    branch(c, requested.cmp(&id), requested != id, 0x8021_2224, 36)
}

pub(super) fn deliver(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = word(m, POOL + 0x340)?;
    c.gpr[4] = 3;
    c.gpr[6] = c.gpr[30];
    c.gpr[5] = c.gpr[7];
    c.gpr[12] = dest;
    c.ctr = dest;
    call(c, dest & !3, c.pc + 32)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = POOL.wrapping_add(c.gpr[3].wrapping_mul(STRIDE));
    let busy = byte(m, record.wrapping_add(17))? & 32;
    c.gpr[0] = busy;
    c.gpr[3] = POOL;
    c.gpr[17] = c.gpr[4];
    c.gpr[27] = record;
    c.gpr[18] = c.gpr[7];
    c.gpr[19] = c.gpr[8];
    c.gpr[21] = 0;
    c.gpr[20] = 0;
    branch(c, busy.cmp(&0), busy == 0, 0x8021_230c, 48)
}

pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&4), v >= 4, 0x8021_2320, 8)
}

pub(super) fn is_data(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&10), v == 10, 0x8021_2338, 8)
}

pub(super) fn interrupt(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[23] = half(m, c.gpr[27].wrapping_add(22))?.into();
    c.gpr[22] = 2;
    Some(0x8021_234c)
}

pub(super) fn kind<const KIND: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4];
    branch(c, v.cmp(&KIND), v != KIND, TARGET, 8)
}

pub(super) fn fields(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[5] & 15;
    c.gpr[29] = c.gpr[6] & 255;
    c.gpr[28] = (c.gpr[6] >> 8) & 255;
    c.gpr[31] = 9;
    let buffer = c.gpr[19] as i32;
    branch(c, buffer.cmp(&0), buffer == 0, 0x8021_2390, 24)
}

pub(super) fn available(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[20] as i32;
    branch(c, count.cmp(&0), count == 0, 0x8021_23c4, 8)
}

pub(super) fn room(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mtu = u32::from(half(m, c.gpr[27].wrapping_add(24))?);
    let length = u32::from(half(m, c.gpr[19].wrapping_add(2))?);
    c.gpr[3] = mtu;
    c.gpr[24] = length;
    c.gpr[0] = mtu.wrapping_sub(1);
    let order = (length as i32).cmp(&(c.gpr[0] as i32));
    branch(c, order, !order.is_gt(), 0x8021_2410, 20)
}

pub(super) fn prepend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[19];
    let slot = p.wrapping_add(4);
    let offset = half(m, slot)?.wrapping_sub(1);
    // The offset is reloaded as a halfword, including on underflow.
    let dest = p.wrapping_add(u32::from(offset)).wrapping_add(8);
    m.ram(dest, 1)?;
    let kind = c.gpr[17];
    let header = ((kind & 255) << 4) | c.gpr[30];
    m.write_u16(slot, offset).unwrap();
    m.write_u8(dest, header as u8).unwrap();
    c.gpr[3] = dest + 1;
    c.gpr[26] = p;
    c.gpr[25] = c.gpr[24];
    c.gpr[4] = 0;
    c.gpr[0] = header;
    branch(c, kind.cmp(&4), kind != 4, 0x8021_245c, 56)
}

pub(super) fn extra<const COUNT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[21];
    branch(c, v.cmp(&COUNT), v != COUNT, c.pc + 20, 8)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let length = c.gpr[25].wrapping_add(c.gpr[21]);
    let field = c.gpr[26].wrapping_add(2);
    let flags = c.gpr[27].wrapping_add(17);
    m.ram(field, 2)?;
    m.ram(flags, 1)?;
    m.write_u16(field, length.wrapping_add(1) as u16).unwrap();
    let busy = byte(m, flags).unwrap() & 32;
    c.gpr[3] = length;
    c.gpr[24] = c.gpr[24].wrapping_sub(c.gpr[25]);
    c.gpr[0] = busy;
    branch(c, busy.cmp(&0), busy != 0, 0x8021_24ec, 28)
}

pub(super) fn send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[23];
    c.gpr[4] = c.gpr[26];
    call(c, 0x8021_2f34, c.pc + 12)
}

pub(super) fn sent(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ok = c.gpr[3] & 255;
    c.gpr[0] = ok;
    branch(c, ok.cmp(&0), ok != 0, 0x8021_24f4, 8)
}

pub(super) fn remaining<const ZERO: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[24] & 65535;
    c.gpr[0] = n;
    branch(
        c,
        n.cmp(&0),
        (n == 0) == ZERO,
        if ZERO { 0x8021_2504 } else { 0x8021_2380 },
        8,
    )
}

pub(super) fn full(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mtu = u32::from(half(m, c.gpr[27].wrapping_add(24))?);
    let size = c.gpr[25] & 65535;
    c.gpr[3] = mtu;
    c.gpr[4] = size;
    c.gpr[0] = mtu.wrapping_sub(1);
    let order = (size as i32).cmp(&(c.gpr[0] as i32));
    branch(c, order, !order.is_eq(), 0x8021_2520, 20)
}

pub(super) fn pending(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[20] as i32;
    branch(c, count.cmp(&0), count != 0, 0x8021_2380, 8)
}

pub(super) fn finish_send(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(80);
    call(c, 0x802d_cd98, c.pc + 12)
}
pub(super) fn no_extra(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[4] as i32;
    branch(c, code.cmp(&0), code == 0, 0x8021_2494, 8)
}
