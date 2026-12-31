//! IOS heap deallocation (`iosFree`): heap bounds checks, aligned shim
//! unwinding, address-ordered free-list insertion and neighbor coalescing.

use super::{
    after_store, branch, call, predict, store, word, Chunk, Cpu, HeapSlot, Mem, HEADER, MAGIC_FREE,
    MAGIC_OFFSET, RESTORE,
};

pub(super) fn heap_id(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[29];
    branch(c, id.cmp(&7), id > 7, 0x8022_6114, 8)
}

pub(super) fn heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[29].wrapping_shl(4);
    let desc = HeapSlot::index(c.gpr[29]);
    let base = word(m, desc.base())?;
    c.gpr[0] = off;
    c.gpr[5] = desc.0;
    c.gpr[4] = base;
    branch(c, (base as i32).cmp(&0), base != 0, 0x8022_611c, 28)
}

pub(super) fn below_base(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let low = c.gpr[4].wrapping_add(HEADER);
    c.gpr[0] = low;
    let ptr = c.gpr[30];
    branch(c, ptr.cmp(&low), ptr < low, 0x8022_6284, 12)
}

pub(super) fn above_end(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, HeapSlot(c.gpr[5]).size())?;
    let high = c.gpr[4].wrapping_add(size);
    c.gpr[0] = high;
    let ptr = c.gpr[30];
    branch(c, ptr.cmp(&high), ptr > high, 0x8022_6284, 16)
}

pub(super) fn aligned_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let header = Chunk(c.gpr[30].wrapping_sub(HEADER));
    let tag = word(m, header.tag())?;
    let delta = tag.wrapping_add(MAGIC_OFFSET);
    c.gpr[4] = tag;
    c.gpr[6] = header.0;
    c.gpr[0] = delta;
    branch(c, delta.cmp(&2), delta != 2, 0x8022_6150, 20)
}

pub(super) fn used_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let header = Chunk(word(m, Chunk(c.gpr[6]).prev())?);
    let tag = word(m, header.tag())?;
    let delta = tag.wrapping_add(MAGIC_OFFSET);
    c.gpr[6] = header.0;
    c.gpr[4] = tag;
    c.gpr[0] = delta;
    branch(c, delta.cmp(&1), delta != 1, 0x8022_6284, 20)
}

pub(super) fn mark_free(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[6]);
    let head = after_store(m, HeapSlot(c.gpr[5]).head(), node.tag(), MAGIC_FREE)?;
    m.write_u32(node.tag(), MAGIC_FREE).unwrap();
    c.gpr[0] = MAGIC_FREE;
    c.gpr[4] = head;
    c.gpr[7] = head;
    Some(0x8022_6190)
}

pub(super) fn scan_next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, Chunk(c.gpr[7]).next())?;
    c.gpr[0] = next;
    branch(c, (next as i32).cmp(&0), next == 0, 0x8022_6198, 12)
}

pub(super) fn past_node(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next = c.gpr[0];
    let node = c.gpr[6];
    branch(c, next.cmp(&node), next > node, 0x8022_6198, 8)
}

pub(super) fn step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let cur = c.gpr[0];
    c.gpr[7] = cur;
    branch(c, (cur as i32).cmp(&0), cur != 0, 0x8022_6178, 12)
}

pub(super) fn before_cursor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let node = c.gpr[6];
    let cursor = c.gpr[7];
    branch(c, node.cmp(&cursor), node <= cursor, 0x8022_61cc, 8)
}

pub(super) fn insert_after(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[6]);
    let prev = Chunk(c.gpr[7]);
    let mut writes = [(0u32, 0u32); 3];
    writes[0] = (node.prev(), prev.0);
    let old_next = predict(m, prev.next(), &writes[..1])?;
    writes[1] = (node.next(), old_next);
    writes[2] = (prev.next(), node.0);
    let next = predict(m, node.next(), &writes)?;
    for (addr, value) in writes {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[0] = old_next;
    c.gpr[4] = next;
    branch(c, (next as i32).cmp(&0), next == 0, 0x8022_61ec, 28)
}

pub(super) fn link_next_after(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, Chunk(c.gpr[4]).prev(), c.gpr[6])?;
    Some(0x8022_61ec)
}

pub(super) fn insert_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[6]);
    let writes = [
        (node.next(), c.gpr[4]),
        (HeapSlot(c.gpr[5]).head(), node.0),
        (node.prev(), 0),
    ];
    let next = predict(m, node.next(), &writes)?;
    for (addr, value) in writes {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[0] = 0;
    c.gpr[4] = next;
    branch(c, (next as i32).cmp(&0), next == 0, 0x8022_61ec, 28)
}

pub(super) fn link_next_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, Chunk(c.gpr[4]).prev(), c.gpr[6])?;
    let node = c.gpr[6] as i32;
    branch(c, node.cmp(&0), node == 0, 0x8022_6234, 12)
}

pub(super) fn adjacent<const BASE: usize, const NEXT: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let node = Chunk(c.gpr[BASE]);
    let size = word(m, node.size())?;
    let next = word(m, node.next())?;
    let end = node.0.wrapping_add(size);
    let expected = end.wrapping_add(HEADER);
    c.gpr[NEXT] = next;
    c.gpr[4] = end;
    c.gpr[0] = expected;
    branch(c, next.cmp(&expected), next != expected, TARGET, 24)
}

pub(super) fn bypass<const DST: usize, const SRC: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let after = word(m, Chunk(c.gpr[SRC]).next())?;
    store(m, Chunk(c.gpr[DST]).next(), after)?;
    c.gpr[4] = after;
    branch(c, (after as i32).cmp(&0), after == 0, TARGET, 16)
}

pub(super) fn merge_next<const LINK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = Chunk(c.gpr[6]);
    let next = Chunk(c.gpr[5]);
    let mut writes = [(0u32, 0u32); 2];
    let mut count = 0;
    if LINK {
        writes[count] = (Chunk(c.gpr[4]).prev(), node.0);
        count += 1;
    }
    let size_a = predict(m, node.size(), &writes[..count])?;
    let size_b = predict(m, next.size(), &writes[..count])?;
    let sum = size_b.wrapping_add(size_a);
    let merged = sum.wrapping_add(HEADER);
    writes[count] = (node.size(), merged);
    count += 1;
    let prev = predict(m, node.prev(), &writes[..count])?;

    for &(addr, value) in &writes[..count] {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[4] = sum;
    c.gpr[0] = merged;
    c.gpr[5] = prev;
    branch(
        c,
        (prev as i32).cmp(&0),
        prev == 0,
        0x8022_6280,
        if LINK { 36 } else { 32 },
    )
}

pub(super) fn load_prev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = word(m, Chunk(c.gpr[6]).prev())?;
    c.gpr[5] = prev;
    branch(c, (prev as i32).cmp(&0), prev == 0, 0x8022_6280, 12)
}

pub(super) fn merge_prev<const LINK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = Chunk(c.gpr[5]);
    let node = Chunk(c.gpr[6]);
    let mut writes = [(0u32, 0u32); 2];
    let mut count = 0;
    if LINK {
        writes[count] = (Chunk(c.gpr[4]).prev(), prev.0);
        count += 1;
    }
    let size_a = predict(m, prev.size(), &writes[..count])?;
    let size_b = predict(m, node.size(), &writes[..count])?;
    let sum = size_b.wrapping_add(size_a);
    let merged = sum.wrapping_add(HEADER);
    writes[count] = (prev.size(), merged);
    count += 1;

    for &(addr, value) in &writes[..count] {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[4] = sum;
    c.gpr[0] = merged;
    c.gpr[31] = 0;
    call(c, RESTORE, c.pc + if LINK { 32 } else { 28 })
}

pub(super) fn succeed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0;
    call(c, RESTORE, c.pc + 8)
}
