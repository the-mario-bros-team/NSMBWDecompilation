//! IOS heap allocation (`__iosAlloc`): parameter validation, best-fit search,
//! optional tail split, free-list removal and alignment shim header creation.

use super::{
    after_store, branch, call, predict, push, store, word, Chunk, Cpu, HeapSlot, Mem, DISABLE,
    HEADER, MAGIC_ALIGNED, MAGIC_FREE, MAGIC_USED, RESTORE,
};
use crate::direct_sdk::{IpcChunk, IpcHeap};

pub(super) fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = 0;
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    call(c, DISABLE, c.pc + 48)
}

pub(super) fn power_of_two(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let align = c.gpr[30];
    let bits = align & align.wrapping_sub(1);
    c.gpr[0] = bits;
    branch(c, (bits as i32).cmp(&0), bits != 0, 0x8022_6084, 12)
}

pub(super) fn min_align(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let align = c.gpr[30];
    branch(c, align.cmp(&0x20), align >= 0x20, 0x8022_5f08, 8)
}

pub(super) fn round_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[28];
    let bumped = c.gpr[29].wrapping_add(31);
    c.gpr[0] = bumped;
    c.gpr[29] = bumped & !31;
    branch(c, id.cmp(&7), id > 7, 0x8022_5f30, 16)
}

pub(super) fn heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let desc = HeapSlot::index(c.gpr[28]);
    let base = word(m, desc.base())?;
    c.gpr[4] = desc.0;
    c.gpr[0] = base;
    branch(c, (base as i32).cmp(&0), base != 0, 0x8022_5f38, 24)
}

pub(super) fn start_search(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = IpcHeap::observe(m, c.gpr[4])
        .map(|h| h.head)
        .or_else(|| word(m, HeapSlot(c.gpr[4]).head()))?;
    c.gpr[8] = head;
    c.gpr[6] = c.gpr[30].wrapping_sub(1);
    c.gpr[5] = 0;
    Some(0x8022_5f9c)
}

pub(super) fn inspect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[8]);
    let size = IpcChunk::length(m, node.0)?;
    let mask = c.gpr[6];
    let pad = IpcChunk::padding(node.0, c.gpr[30], mask);
    c.gpr[7] = size;
    c.gpr[0] = pad;
    let wanted = c.gpr[29];
    branch(c, size.cmp(&wanted), size != wanted, 0x8022_5f74, 28)
}

pub(super) fn fits(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let needed = c.gpr[29].wrapping_add(c.gpr[0]);
    c.gpr[0] = needed;
    let size = c.gpr[7];
    branch(c, size.cmp(&needed), size < needed, 0x8022_5f98, 12)
}

pub(super) fn better(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let best_size = IpcChunk::length(m, c.gpr[5])?;
    c.gpr[0] = best_size;
    let size = c.gpr[7];
    branch(c, size.cmp(&best_size), size >= best_size, 0x8022_5f98, 12)
}

pub(super) fn advance<const RECORD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cur = c.gpr[8];
    let next = word(m, Chunk(cur).next())?;
    if RECORD {
        c.gpr[5] = cur;
    }
    c.gpr[8] = next;
    branch(
        c,
        (next as i32).cmp(&0),
        next != 0,
        0x8022_5f48,
        if RECORD { 16 } else { 12 },
    )
}

pub(super) fn can_split(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[5]);
    let align = c.gpr[30];
    let mask = align.wrapping_sub(1);
    let size = IpcChunk::length(m, node.0)?;
    let pad = IpcChunk::padding(node.0, align, mask);
    let alloc_size = c.gpr[29].wrapping_add(pad);
    let min_split = alloc_size.wrapping_add(HEADER);
    c.gpr[0] = min_split;
    c.gpr[6] = size;
    c.gpr[7] = alloc_size;
    c.gpr[8] = pad;
    branch(c, size.cmp(&min_split), size <= min_split, 0x8022_6018, 40)
}

pub(super) fn split(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[5]);
    let wanted = c.gpr[29];
    let pad = c.gpr[8];
    let tail = Chunk(
        pad.wrapping_add(node.0.wrapping_add(wanted))
            .wrapping_add(HEADER),
    );

    let mut writes = [(0u32, 0u32); 3];
    writes[0] = (tail.tag(), MAGIC_FREE);
    let old_size = predict(m, node.size(), &writes[..1])?;
    let rem = old_size
        .wrapping_sub(wanted)
        .wrapping_sub(pad)
        .wrapping_sub(HEADER);
    writes[1] = (tail.size(), rem);
    let next = predict(m, node.next(), &writes[..2])?;
    writes[2] = (tail.next(), next);
    m.ram(writes[2].0, 4)?;

    for (addr, value) in writes {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[0] = rem;
    c.gpr[6] = next;
    c.gpr[9] = tail.0;
    branch(c, (next as i32).cmp(&0), next == 0, 0x8022_6010, 56)
}

pub(super) fn claim<const LINK_NEXT: bool, const SPLIT: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let node = Chunk(c.gpr[5]);
    let mut writes = [(0u32, 0u32); 4];
    let mut count = 0;
    if LINK_NEXT {
        writes[count] = (Chunk(c.gpr[6]).prev(), c.gpr[9]);
        count += 1;
    }
    if SPLIT {
        writes[count] = (node.next(), c.gpr[9]);
        writes[count + 1] = (node.size(), c.gpr[7]);
        count += 2;
    }
    writes[count] = (node.tag(), MAGIC_USED);
    count += 1;

    let prev = predict(m, node.prev(), &writes[..count])?;
    for &(addr, value) in &writes[..count] {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[0] = MAGIC_USED;
    c.gpr[6] = prev;
    let next_pc = match (LINK_NEXT, SPLIT) {
        (true, true) => 36,
        (false, true) => 32,
        _ => 24,
    };
    branch(c, (prev as i32).cmp(&0), prev == 0, 0x8022_603c, next_pc)
}

pub(super) fn unlink_prev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, Chunk(c.gpr[5]).next())?;
    store(m, Chunk(c.gpr[6]).next(), next)?;
    c.gpr[0] = next;
    Some(0x8022_6044)
}

pub(super) fn next<const UPDATE_HEAD: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = Chunk(c.gpr[5]).next();
    if UPDATE_HEAD {
        let first = word(m, link)?;
        let head = HeapSlot(c.gpr[4]).head();
        let reloaded = after_store(m, link, head, first)?;
        m.write_u32(head, first).unwrap();
        c.gpr[0] = first;
        c.gpr[4] = reloaded;
        branch(c, (reloaded as i32).cmp(&0), reloaded == 0, 0x8022_6058, 20)
    } else {
        let reloaded = word(m, link)?;
        c.gpr[4] = reloaded;
        branch(c, (reloaded as i32).cmp(&0), reloaded == 0, 0x8022_6058, 12)
    }
}

pub(super) fn detach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[5]);
    let prev = word(m, node.prev())?;
    let next_prev = Chunk(c.gpr[4]).prev();
    m.ram(next_prev, 4)?;
    m.ram(node.next(), 4)?;
    m.write_u32(next_prev, prev).unwrap();
    m.write_u32(node.next(), 0).unwrap();
    m.write_u32(node.prev(), 0).unwrap();
    let pad = c.gpr[8];
    c.gpr[0] = 0;
    c.gpr[31] = node.0.wrapping_add(pad).wrapping_add(HEADER);
    branch(c, (pad as i32).cmp(&0), pad == 0, 0x8022_6084, 36)
}

pub(super) fn align_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let shim = Chunk(c.gpr[31].wrapping_sub(HEADER));
    m.ram(shim.tag(), 4)?;
    m.ram(shim.prev(), 4)?;
    m.write_u32(shim.tag(), MAGIC_ALIGNED).unwrap();
    m.write_u32(shim.prev(), c.gpr[5]).unwrap();
    c.gpr[4] = MAGIC_FREE;
    c.gpr[0] = MAGIC_ALIGNED;
    call(c, RESTORE, c.pc + 20)
}
