//! SYSCONF offset validation and reverse directory construction.
use super::*;
const INVALID: u32 = 0x801d_c0dc;
const MEMCMP: u32 = 0x802d_f098;

pub(super) fn bounds(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let size = c.gpr[4].wrapping_sub(12);
    c.gpr[0] = size;
    c.gpr[27] = 0x8034_38b8;
    c.gpr[25] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    branch(
        c,
        size.cmp(&(CAPACITY - 12)),
        size > CAPACITY - 12,
        INVALID,
        28,
    )
}

pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(COUNT), 37)?;
    c.gpr[31] = c.gpr[3].wrapping_add(c.gpr[4]).wrapping_sub(4);
    c.gpr[0] = 37;
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5eb8);
    c.gpr[5] = 4;
    call(c, MEMCMP, c.pc + 28)
}

pub(super) fn footer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5eb0);
    c.gpr[5] = 4;
    call(c, MEMCMP, c.pc + 16)
}

pub(super) fn capacity(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let size = c.gpr[26];
    branch(c, size.cmp(&CAPACITY), size >= CAPACITY, 0x801d_bf4c, 8)
}

pub(super) fn minimum(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let first = c.gpr[25].wrapping_add(6);
    c.gpr[0] = first;
    branch(
        c,
        first.cmp(&c.gpr[31]),
        first <= c.gpr[31],
        0x801d_bf60,
        12,
    )
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = u32::from(half(m, c.gpr[25].wrapping_add(4))?);
    c.gpr[3] = n >> 8;
    c.gpr[0] = 1;
    c.gpr[30] = n;
    compare(c, 1.cmp(&0));
    Some(c.pc + 24)
}

pub(super) fn table(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let first = c.gpr[25].wrapping_add(6);
    let last = first.wrapping_add(c.gpr[30] << 1);
    let data = last.wrapping_add(2);
    c.gpr[29] = first;
    c.gpr[0] = data;
    c.gpr[3] = last;
    c.gpr[23] = 0;
    c.gpr[24] = first;
    c.gpr[28] = data.wrapping_sub(c.gpr[25]);
    Some(0x801d_bfdc)
}

pub(super) fn data_end(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[28].cmp(&c.gpr[26]);
    branch(c, order, order.is_gt(), INVALID, 8)
}

pub(super) fn index_end(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[24].wrapping_sub(c.gpr[25]);
    c.gpr[0] = offset;
    branch(c, offset.cmp(&c.gpr[26]), offset > c.gpr[26], INVALID, 12)
}

pub(super) fn offset<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = if LAST {
        c.gpr[29].wrapping_add(c.gpr[23] << 1)
    } else {
        c.gpr[24]
    };
    let value = u32::from(half(m, addr)?);
    c.gpr[0] = value;
    branch(
        c,
        c.gpr[28].cmp(&value),
        value != c.gpr[28],
        INVALID,
        if LAST { 16 } else { 12 },
    )
}

pub(super) fn unpack(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[25].wrapping_add(c.gpr[28]);
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    call(c, UNPACK, c.pc + 12)
}

// Both passes walk the halfword table. Only validation consumes a size.
pub(super) fn next<const VALIDATE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if VALIDATE {
        let len = word(m, c.gpr[1].wrapping_add(36))?;
        c.gpr[0] = len;
        c.gpr[28] = c.gpr[28].wrapping_add(len);
    }
    c.gpr[24] = c.gpr[24].wrapping_add(2);
    c.gpr[23] = c.gpr[23].wrapping_add(1);
    more::<VALIDATE>(c, m)
}

pub(super) fn more<const VALIDATE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[23].cmp(&c.gpr[30]);
    let target = if VALIDATE { 0x801d_bf98 } else { 0x801d_c048 };
    let end = if VALIDATE { 0x801d_bfe4 } else { 0x801d_c0ac };
    compare(c, order);
    Some(if order.is_lt() { target } else { end })
}

pub(super) fn room(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let limit = c.gpr[31].wrapping_sub(72);
    let end = c.gpr[25].wrapping_add(c.gpr[28]);
    c.gpr[3] = limit;
    c.gpr[0] = end;
    branch(c, end.cmp(&limit), end > limit, INVALID, 16)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[28] = c.gpr[3].wrapping_sub(c.gpr[0]);
    c.gpr[5] = c.gpr[31].wrapping_sub(c.gpr[3]);
    c.gpr[4] = 0;
    call(c, FILL, c.pc + 16)
}

pub(super) fn directory(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, c.gpr[13].wrapping_sub(COUNT))? << 3;
    c.gpr[0] = size;
    c.gpr[31] = c.gpr[31].wrapping_sub(2);
    c.gpr[26] = c.gpr[27].wrapping_add(size);
    Some(0x801d_c0b0)
}

pub(super) fn strlen(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[22];
    call(c, 0x802d_c69c, c.pc + 8)
}

pub(super) fn scan(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[21] = c.gpr[3];
    c.gpr[24] = c.gpr[29];
    c.gpr[23] = 0;
    Some(0x801d_c0a4)
}

pub(super) fn match_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = c.gpr[25].wrapping_add(u32::from(half(m, c.gpr[24])?));
    let n = byte(m, entry)? & 31;
    c.gpr[0] = n + 1;
    c.gpr[4] = entry;
    c.gpr[3] = n;
    branch(
        c,
        c.gpr[21].cmp(&(n + 1)),
        c.gpr[21] != n + 1,
        0x801d_c09c,
        28,
    )
}

pub(super) fn match_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[22];
    c.gpr[5] = c.gpr[21];
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    call(c, MEMCMP, c.pc + 16)
}

pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = word(m, c.gpr[27].wrapping_add(4))?.wrapping_neg() << 1;
    let offset = c.gpr[29]
        .wrapping_add(c.gpr[23] << 1)
        .wrapping_sub(c.gpr[25]);
    let addr = c.gpr[31].wrapping_add(slot);
    m.ram(addr, 2)?;
    m.write_u16(addr, offset as u16).ok()?;
    c.gpr[0] = slot;
    c.gpr[3] = offset;
    Some(0x801d_c0ac)
}

pub(super) fn key<const NEXT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if NEXT {
        c.gpr[27] = c.gpr[27].wrapping_add(8);
    }
    let order = c.gpr[27].cmp(&c.gpr[26]);
    compare(c, order);
    Some(if order.is_lt() {
        0x801d_c0b8
    } else {
        0x801d_c0c4
    })
}

pub(super) fn name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[27])?;
    c.gpr[22] = addr;
    branch(c, (addr as i32).cmp(&0), addr != 0, 0x801d_c030, 12)
}

struct Directory {
    bias: u32,
    items: u32,
    free: u32,
}

pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dir = Directory {
        bias: c.gpr[31].wrapping_sub(c.gpr[25]),
        items: c.gpr[30],
        free: c.gpr[28],
    };
    let base = c.gpr[13].wrapping_sub(0x4c2c);
    m.ram(base, 16)?;
    m.write_u32(base + 12, dir.bias).unwrap();
    m.write_u32(base + 4, dir.items).unwrap();
    m.write_u32(base, dir.free).unwrap();
    c.gpr[0] = dir.bias;
    c.gpr[3] = 0;
    Some(0x801d_c0e0)
}
