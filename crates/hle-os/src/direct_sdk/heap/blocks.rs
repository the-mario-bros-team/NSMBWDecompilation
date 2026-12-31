//! Removal from the free list, optional prefix and suffix splits, and
//! insertion into the used list. A split needs room for a header and a word.
use super::{call, compare, half, store, word, Cpu, Links, Mem, HEADER};

const MIN_SPLIT: u32 = HEADER + 4;

struct FreeBlock {
    padding: u32,
    size: u32,
    links: Links,
}
impl FreeBlock {
    fn read(m: &Mem, node: u32) -> Option<Self> {
        Some(Self {
            padding: (u32::from(half(m, node.wrapping_add(2))?) >> 8) & 127,
            size: word(m, node.wrapping_add(4))?,
            links: Links::read(m, node)?,
        })
    }
}

pub(super) fn split(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[4];
    let block = FreeBlock::read(m, node)?;
    let base = c.gpr[5];
    let header = base.wrapping_sub(HEADER);
    let limit = base.wrapping_add(c.gpr[6]);
    c.gpr[0] = block.size;
    c.gpr[5] = node.wrapping_sub(block.padding);
    c.gpr[6] = node.wrapping_add(block.size).wrapping_add(HEADER);
    c.gpr[8..11].copy_from_slice(&[block.links.previous, block.padding, block.links.next]);
    let list = c.gpr[3];
    let flag = c.gpr[7];
    c.gpr[26..].copy_from_slice(&[list, base, flag, header, limit, header]);
    compare(c, (block.links.previous as i32).cmp(&0));
    Some(if block.links.previous == 0 {
        0x801d_3e8c
    } else {
        c.pc + 64
    })
}

pub(super) fn unlink<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[10];
    if FIRST {
        store(m, c.gpr[3], next)?;
    }
    compare(c, (next as i32).cmp(&0));
    Some(if next == 0 { 0x801d_3ea0 } else { 0x801d_3e98 })
}

pub(super) fn prefix<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if LAST {
        store(m, c.gpr[3].wrapping_add(4), c.gpr[8])?;
    }
    let space = c.gpr[29].wrapping_sub(c.gpr[5]);
    c.gpr[0] = space;
    compare(c, space.cmp(&MIN_SPLIT));
    Some(if space < MIN_SPLIT {
        0x801d_3ec4
    } else {
        0x801d_3eb0
    })
}

pub(super) fn direction(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[7] as i32).cmp(&0));
    Some(if c.gpr[7] != 0 { 0x801d_3ecc } else { c.pc + 8 })
}

pub(super) fn preserve<const SPLIT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let enabled = u32::from(half(m, c.gpr[3].wrapping_add(18))? >> 1) & 1;
    c.gpr[0] = enabled;
    compare(c, enabled.cmp(&0));
    Some(if enabled != 0 { SPLIT } else { c.pc + 12 })
}

pub(super) fn keep_prefix(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[5];
    Some(0x801d_3f28)
}

pub(super) fn suffix<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if LAST {
        store(m, c.gpr[3].wrapping_add(4), c.gpr[5])?;
        c.gpr[8] = c.gpr[5];
    }
    let space = c.gpr[6].wrapping_sub(c.gpr[30]);
    c.gpr[0] = space;
    compare(c, space.cmp(&MIN_SPLIT));
    Some(if space < MIN_SPLIT {
        0x801d_3f48
    } else {
        0x801d_3f34
    })
}

pub(super) fn reverse(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[7].cmp(&1));
    Some(if c.gpr[7] != 1 { 0x801d_3f50 } else { c.pc + 8 })
}

pub(super) fn keep_suffix(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[6];
    Some(0x801d_3fa8)
}

pub(super) fn insert<const PREV: usize, const NODE: usize, const OUT: usize, const RESUME: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let link = c.gpr[PREV].wrapping_add(12);
    let next = word(m, link)?;
    m.write_u32(link, c.gpr[NODE]).unwrap();
    c.gpr[OUT] = next;
    Some(RESUME)
}

pub(super) fn successor<const NODE: usize, const NEXT: usize, const LAST: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let next = c.gpr[NEXT];
    store(m, c.gpr[NODE].wrapping_add(12), next)?;
    compare(c, (next as i32).cmp(&0));
    Some(if next == 0 { LAST } else { c.pc + 12 })
}

pub(super) fn clear<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[3].wrapping_sub(4))? & 1;
    if LAST {
        store(m, c.gpr[3].wrapping_add(4), c.gpr[30])?;
    }
    c.gpr[0] = mode;
    c.gpr[5] = c.gpr[30].wrapping_sub(c.gpr[31]);
    compare(c, mode.cmp(&0));
    Some(if mode == 0 { 0x801d_3fc4 } else { 0x801d_3fb8 })
}

struct UsedBlock {
    size: u32,
    flags: u16,
}
impl UsedBlock {
    fn write(&self, m: &mut Mem, node: u32, list: u32) -> Option<(u32, u32, u32)> {
        m.ram(node, HEADER as usize)?;
        let tag = list.wrapping_add(16);
        let tail = list.wrapping_add(12);
        m.ram(tag, 2)?;
        m.ram(tail, 4)?;
        // The list can overlap the new header. Both flag stores are observable.
        m.write_u16(node, 0x5544).unwrap();
        m.write_u32(node + 4, self.size).unwrap();
        m.write_u32(node + 8, 0).unwrap();
        m.write_u32(node + 12, 0).unwrap();
        m.write_u16(node + 2, self.flags).unwrap();
        let group = half(m, tag).unwrap();
        let flags = self.flags | (group & 255);
        m.write_u16(node + 2, flags).unwrap();
        let previous = word(m, tail).unwrap();
        m.write_u32(node + 8, previous).unwrap();
        Some((group.into(), flags.into(), previous))
    }
}

pub(super) fn used(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[29];
    let padding = node.wrapping_sub(c.gpr[31]) & 127;
    let block = UsedBlock {
        size: c.gpr[30].wrapping_sub(node.wrapping_add(HEADER)),
        flags: (((c.gpr[28] & 1) << 15) | (padding << 8)) as u16,
    };
    let (group, flags, previous) = block.write(m, node, c.gpr[26])?;
    c.gpr[0] = group;
    c.gpr[3..7].copy_from_slice(&[flags, previous, 0, 0x5544]);
    compare(c, (previous as i32).cmp(&0));
    Some(if previous == 0 {
        0x801d_4020
    } else {
        c.pc + 80
    })
}

pub(super) fn first_used(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[26].wrapping_add(8);
    let node = c.gpr[29];
    let next = word(m, list)?;
    let link = node.wrapping_add(12);
    m.ram(link, 4)?;
    m.write_u32(list, node).unwrap();
    m.write_u32(link, next).unwrap();
    c.gpr[3] = next;
    compare(c, (next as i32).cmp(&0));
    Some(if next == 0 { 0x801d_403c } else { c.pc + 20 })
}

pub(super) fn allocated(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[26].wrapping_add(12), c.gpr[29])?;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = c.gpr[27];
    call(c, 0x802d_cdbc, c.pc + 16)
}
