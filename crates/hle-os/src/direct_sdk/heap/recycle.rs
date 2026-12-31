//! Reinsert a returned range and coalesce adjacent free blocks. A stack
//! copy holds the evolving endpoints while the caller's range stays live.
use super::{compare, store, word, Cpu, Links, Mem, HEADER};

struct Region {
    start: u32,
    end: u32,
}
impl Region {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self {
            start: word(m, addr)?,
            end: word(m, addr.wrapping_add(4))?,
        })
    }
}

pub(super) fn capture(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let list = c.gpr[3];
    let range = c.gpr[4];
    m.ram(sp, 16)?;
    m.ram(range, 8)?;
    m.ram(list, 4)?;
    m.write_u32(sp, top).unwrap();
    let region = Region::read(m, range).unwrap();
    m.write_u32(sp + 8, region.start).unwrap();
    let first = word(m, list).unwrap();
    m.write_u32(sp + 12, region.end).unwrap();
    c.gpr[1] = sp;
    c.gpr[8] = 0;
    c.gpr[5] = region.start;
    c.gpr[0] = region.end;
    c.gpr[6] = first;
    Some(0x801d_4298)
}

pub(super) fn position(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = word(m, c.gpr[4])?;
    c.gpr[0] = start;
    compare(c, c.gpr[6].cmp(&start));
    Some(if c.gpr[6] >= start {
        0x801d_4244
    } else {
        c.pc + 12
    })
}

pub(super) fn remember(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = c.gpr[6];
    Some(0x801d_4294)
}

pub(super) fn adjacent(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let end = word(m, c.gpr[4].wrapping_add(4))?;
    c.gpr[0] = end;
    compare(c, c.gpr[6].cmp(&end));
    Some(if c.gpr[6] != end {
        0x801d_42a0
    } else {
        c.pc + 12
    })
}

pub(super) fn merge_after(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[6];
    let size = word(m, node.wrapping_add(4))?;
    let links = Links::read(m, node)?;
    let limit = node.wrapping_add(size);
    let end = limit.wrapping_add(HEADER);
    store(m, c.gpr[1].wrapping_add(12), end)?;
    c.gpr[0] = end;
    c.gpr[5] = limit;
    c.gpr[6] = links.next;
    c.gpr[7] = links.previous;
    compare(c, (links.previous as i32).cmp(&0));
    Some(if links.previous == 0 {
        0x801d_4278
    } else {
        c.pc + 32
    })
}

pub(super) fn detach<const NEXT: usize, const LAST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[NEXT];
    store(m, c.gpr[3], next)?;
    compare(c, (next as i32).cmp(&0));
    Some(if next == 0 { LAST } else { c.pc + 12 })
}

pub(super) fn advance<const LOAD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if LOAD {
        c.gpr[6] = word(m, c.gpr[6].wrapping_add(12))?;
    }
    compare(c, (c.gpr[6] as i32).cmp(&0));
    Some(if c.gpr[6] != 0 {
        0x801d_4230
    } else {
        0x801d_42a0
    })
}

pub(super) fn predecessor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[8] as i32).cmp(&0));
    Some(if c.gpr[8] == 0 { 0x801d_42f8 } else { c.pc + 8 })
}

pub(super) fn contiguous(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[8];
    let size = word(m, node.wrapping_add(4))?;
    let start = word(m, c.gpr[4])?;
    let end = node.wrapping_add(size).wrapping_add(HEADER);
    c.gpr[5] = size;
    c.gpr[0] = start;
    c.gpr[4] = end;
    compare(c, end.cmp(&start));
    Some(if end != start { 0x801d_42f8 } else { c.pc + 24 })
}

pub(super) fn merge_before(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[8];
    let before = word(m, node.wrapping_add(8))?;
    let next = node.wrapping_add(12);
    m.ram(next, 4)?;
    store(m, c.gpr[1].wrapping_add(8), node)?;
    c.gpr[4] = word(m, next).unwrap();
    c.gpr[5] = before;
    compare(c, (before as i32).cmp(&0));
    Some(if before == 0 { 0x801d_42dc } else { c.pc + 20 })
}

pub(super) fn room<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let range = c.gpr[1].wrapping_add(8);
    m.ram(range, 8)?;
    if LAST {
        store(m, c.gpr[3].wrapping_add(4), c.gpr[5])?;
        c.gpr[8] = c.gpr[5];
    }
    let region = Region::read(m, range).unwrap();
    let space = region.end.wrapping_sub(region.start);
    c.gpr[6] = region.end;
    c.gpr[5] = region.start;
    c.gpr[0] = space;
    compare(c, space.cmp(&HEADER));
    Some(if space >= HEADER {
        0x801d_4314
    } else {
        0x801d_430c
    })
}

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(4), c.gpr[5])?;
    c.gpr[3] = 1;
    c.gpr[1] = c.gpr[1].wrapping_add(16);
    Some(c.lr & !3)
}
