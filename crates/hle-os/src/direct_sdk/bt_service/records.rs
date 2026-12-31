//! SDP record allocation, ordered attribute insertion and value storage.
use super::*;
const STRIDE: u32 = 0x298;

pub(super) fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(LAST + 6, 2)?;
    push::<32, 31>(c, m)?;
    let n = half(m, LAST + 6).unwrap();
    c.gpr[0] = n.into();
    c.gpr[3] = SDP;
    c.gpr[31] = LAST;
    branch(c, n.cmp(&20), n >= 20, 0x8021_fe0c, 40)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[0].wrapping_mul(STRIDE);
    c.gpr[0] = offset;
    c.gpr[4] = 0;
    c.gpr[5] = STRIDE;
    c.gpr[3] = c.gpr[31].wrapping_add(offset).wrapping_add(8);
    call(c, 0x8000_46b4, c.pc + 24)
}

pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = half(m, c.gpr[31].wrapping_add(6))?;
    c.gpr[4] = n.into();
    branch(c, n.cmp(&0), n == 0, 0x8021_fda8, 12)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = 0x10000u32;
    let dst = c.gpr[1].wrapping_add(8);
    let slot = c.gpr[31]
        .wrapping_add(c.gpr[4].wrapping_mul(STRIDE))
        .wrapping_add(8);
    let count = c.gpr[31].wrapping_add(6);
    m.ram(dst, 4)?;
    m.ram(slot, 4)?;
    m.ram(count, 2)?;
    let bytes = handle.to_be_bytes();
    m.write_u8(dst, bytes[0]).unwrap();
    m.write_u32(slot, handle).unwrap();
    let next = u32::from(half(m, count).unwrap()) + 1;
    m.write_u8(dst + 1, bytes[1]).unwrap();
    m.write_u16(count, next as u16).unwrap();
    m.write_u8(dst + 2, bytes[2]).unwrap();
    m.write_u8(dst + 3, bytes[3]).unwrap();
    c.gpr[3..9].copy_from_slice(&[handle, 0, 1, 4, dst, next]);
    c.gpr[0] = bytes[2].into();
    call(c, ADD, c.pc + 76)
}

pub(super) fn latest(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    let offset = u32::from(half(m, p.wrapping_add(6))?)
        .wrapping_sub(1)
        .wrapping_mul(STRIDE);
    c.gpr[3] = word(m, p.wrapping_add(offset).wrapping_add(8))?;
    c.gpr[0] = offset;
    Some(0x8021_fe10)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = half(m, LAST + 6)?;
    c.gpr[8] = SDP;
    c.gpr.copy_within(3..8, 24);
    c.gpr[9] = count.into();
    c.gpr[30] = LAST + 8;
    c.gpr[5] = 0;
    Some(0x8022_02a8)
}

pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = word(m, c.gpr[30])?;
    let wanted = c.gpr[3];
    c.gpr[0] = handle;
    branch(c, handle.cmp(&wanted), handle != wanted, 0x8022_02a0, 12)
}

pub(super) fn list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    c.gpr[3] = half(m, p.wrapping_add(8))?.into();
    c.gpr[29] = p.wrapping_add(12);
    c.gpr[31] = 0;
    Some(0x8021_ffbc)
}

pub(super) fn attribute(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = u32::from(half(m, c.gpr[29].wrapping_add(8))?);
    let wanted = c.gpr[4];
    c.gpr[0] = id;
    branch(c, id.cmp(&wanted), id != wanted, 0x8021_ffb0, 12)
}

pub(super) fn next<const INC: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INC {
        c.gpr[31] = c.gpr[31].wrapping_add(1);
        c.gpr[29] = c.gpr[29].wrapping_add(12);
    }
    let n = c.gpr[31] & 65535;
    let count = c.gpr[3];
    c.gpr[0] = n;
    branch(
        c,
        n.cmp(&count),
        n < count,
        0x8021_ff94,
        if INC { 20 } else { 12 },
    )
}

pub(super) fn capacity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = half(m, c.gpr[30].wrapping_add(8))?;
    c.gpr[5] = count.into();
    branch(c, count.cmp(&25), count != 25, 0x8021_ffdc, 12)
}

pub(super) fn position(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[31] & 65535;
    let count = c.gpr[5];
    c.gpr[0] = index;
    branch(c, index.cmp(&count), index != count, 0x8021_fff8, 12)
}

pub(super) fn append(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[5].wrapping_mul(12);
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[30].wrapping_add(offset);
    c.gpr[29] = c.gpr[3].wrapping_add(12);
    Some(0x8022_01bc)
}

pub(super) fn insert(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[5].cmp(&c.gpr[0]);
    let field = if order.is_lt() {
        8
    } else if order.is_eq() {
        2
    } else {
        4
    };
    c.cr = (c.cr & !0x0f00_0000) | ((field | (c.xer >> 31)) << 24);
    Some(if order.is_gt() { c.pc + 8 } else { 0x8022_01bc })
}

pub(super) fn groups(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[5].wrapping_sub(c.gpr[31]) & 65535;
    c.gpr[0] = n;
    c.gpr[3] = c.gpr[31].wrapping_add(8);
    branch(c, n.cmp(&8), n <= 8, 0x8022_0178, 20)
}

pub(super) fn remaining(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (index, count) = (c.gpr[31] & 65535, c.gpr[5] & 65535);
    c.gpr[3] = index;
    c.gpr[4] = count;
    c.gpr[0] = count.wrapping_sub(index);
    c.ctr = c.gpr[0];
    branch(c, count.cmp(&index), count <= index, 0x8022_01bc, 24)
}

struct Attribute {
    size: u32,
    value: u32,
    metadata: u32,
}

pub(super) fn shift(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30].wrapping_add((c.gpr[5] & 65535) * 12);
    m.ram(p, 24)?;
    let item = Attribute {
        size: word(m, p)?,
        value: word(m, p + 4)?,
        metadata: word(m, p + 8)?,
    };
    m.write_u32(p + 12, item.size).unwrap();
    m.write_u32(p + 16, item.value).unwrap();
    m.write_u32(p + 20, item.metadata).unwrap();
    c.gpr[0] = item.metadata;
    c.gpr[5] = c.gpr[5].wrapping_sub(1);
    c.gpr[4] = p;
    c.gpr[3] = item.size;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { c.pc } else { c.pc + 44 })
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[29];
    let record = c.gpr[30];
    m.ram(slot, 11)?;
    m.ram(record, 10)?;
    let n = half(m, record + 8)?;
    m.write_u16(record + 8, n.wrapping_add(1)).unwrap();
    m.write_u16(slot + 8, c.gpr[25] as u16).unwrap();
    m.write_u32(slot, c.gpr[27]).unwrap();
    m.write_u8(slot + 10, c.gpr[26] as u8).unwrap();
    let used = word(m, record + 4).unwrap();
    let end = used.wrapping_add(c.gpr[27]);
    c.gpr[3] = n.into();
    c.gpr[0] = end;
    c.gpr[6] = used;
    branch(c, end.cmp(&350), end < 350, 0x8022_0230, 40)
}

pub(super) fn nonzero<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let x = c.gpr[REG] as i32;
    branch(c, x.cmp(&0), x == 0, 0x8022_0274, 8)
}

pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    let used = word(m, p.wrapping_add(4))?;
    c.gpr[0] = used;
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[27];
    c.gpr[3] = p.wrapping_add(used).wrapping_add(0x138);
    call(c, 0x8000_4364, c.pc + 24)
}

pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    let field = p.wrapping_add(4);
    let used = word(m, field)?;
    m.ram(LAST, 4)?;
    store(
        m,
        c.gpr[29].wrapping_add(4),
        p.wrapping_add(used).wrapping_add(0x138),
    )?;
    let next = word(m, field).unwrap().wrapping_add(c.gpr[27]);
    m.write_u32(field, next).unwrap();
    let handle = word(m, LAST).unwrap();
    c.gpr[0] = handle;
    c.gpr[3] = SDP;
    let id = c.gpr[24];
    branch(c, id.cmp(&handle), id != handle, 0x8022_0298, 48)
}

pub(super) fn special(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[25];
    branch(c, id.cmp(&0x8001), id != 0x8001, 0x8022_0298, 8)
}

pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[3].wrapping_add(0x1220), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = 1;
    Some(0x8022_02b8)
}

pub(super) fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x8022_02b8)
}

pub(super) fn search(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[5] & 65535;
    let count = c.gpr[9];
    c.gpr[0] = i;
    branch(c, i.cmp(&count), i < count, 0x8021_ff78, 12)
}
