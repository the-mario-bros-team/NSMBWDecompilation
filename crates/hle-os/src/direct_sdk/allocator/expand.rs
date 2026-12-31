//! Expandable heap creation, resizing, freeing and mode updates.
use super::{call, compare, flag, half, restore, save, store, word, Bounds, Cpu, Mem, FLAGS, LIST};

const RECYCLE: u32 = 0x801d_4210;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let heap = c.gpr[31];
    m.ram(heap, 80)?;
    m.ram(c.gpr[1], 24)?;
    let range = Bounds::read(m, heap + 24)?;
    let node = range.start;
    m.ram(node, 16)?;
    m.write_u16(heap + 76, 0).unwrap();
    m.write_u16(heap + 78, 0).unwrap();
    m.write_u16(node, 0x4652).unwrap();
    m.write_u16(node + 2, 0).unwrap();
    m.write_u32(node + 4, range.end.wrapping_sub(node + 16))
        .unwrap();
    m.write_u32(node + 8, 0).unwrap();
    m.write_u32(node + 12, 0).unwrap();
    m.write_u32(heap + 60, node).unwrap();
    m.write_u32(heap + 64, node).unwrap();
    m.write_u32(heap + 68, 0).unwrap();
    m.write_u32(heap + 72, 0).unwrap();
    c.gpr[3..8].copy_from_slice(&[heap, 0x4652, 0, node, range.end]);
    restore::<16, 31, 3>(c, m)
}

pub(super) fn find<const TAIL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let alignment = c.gpr[31];
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = if TAIL {
        alignment.wrapping_neg()
    } else {
        alignment
    };
    call(c, if TAIL { 0x801d_4140 } else { 0x801d_4060 }, c.pc + 16)
}

pub(super) fn result(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = word(m, c.gpr[29].wrapping_add(FLAGS))?;
    c.gpr[31] = c.gpr[3];
    flag(c, bits & 4, 0x801d_44f0)
}

pub(super) fn resize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let block = c.gpr[4];
    let old = word(m, block.wrapping_sub(12))?;
    let padded = c.gpr[5].wrapping_add(3);
    let want = padded & !3;
    let heap = c.gpr[3];
    c.gpr[5] = padded;
    c.gpr[0] = old;
    c.gpr[27..].copy_from_slice(&[
        heap,
        block,
        want,
        block.wrapping_sub(16),
        heap.wrapping_add(LIST),
    ]);
    compare(c, want.cmp(&old));
    Some(if want != old { 0x801d_4550 } else { c.pc + 36 })
}

// The allocation may have changed while acquiring the mutex.
pub(super) fn current(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = word(m, c.gpr[30].wrapping_add(4))?;
    c.gpr[26] = old;
    compare(c, c.gpr[29].cmp(&old));
    Some(if c.gpr[29] <= old {
        0x801d_46ac
    } else {
        c.pc + 12
    })
}

pub(super) fn shrink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(8);
    let size = c.gpr[30].wrapping_add(4);
    m.ram(slot, 8)?;
    m.ram(size, 4)?;
    let released = Bounds {
        start: c.gpr[28].wrapping_add(c.gpr[29]),
        end: c.gpr[30].wrapping_add(c.gpr[26]).wrapping_add(16),
    };
    m.write_u32(slot, released.start).unwrap();
    m.write_u32(slot + 4, released.end).unwrap();
    m.write_u32(size, c.gpr[29]).unwrap();
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = slot;
    c.gpr[0] = released.end;
    call(c, RECYCLE, c.pc + 36)
}

pub(super) fn resized(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[30].wrapping_add(4))?;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdbc, c.pc + 12)
}

pub(super) fn free(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<32, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    compare(c, (c.gpr[4] as i32).cmp(&0));
    Some(if c.gpr[4] == 0 {
        0x801d_47bc
    } else {
        c.pc + 36
    })
}

pub(super) fn range(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[31].wrapping_sub(16);
    let slot = c.gpr[1].wrapping_add(8);
    m.ram(node, 16)?;
    m.ram(slot, 8)?;
    // The range can overlap the used block. Read size and links only
    // after the preceding endpoint has been stored.
    let pad = u32::from(half(m, node + 2).unwrap() >> 8) & 127;
    m.write_u32(slot, node.wrapping_sub(pad)).unwrap();
    let end = c.gpr[31].wrapping_add(word(m, node + 4).unwrap());
    m.write_u32(slot + 4, end).unwrap();
    let prev = word(m, node + 8).unwrap();
    let next = word(m, node + 12).unwrap();
    c.gpr[0] = end;
    c.gpr[6] = node;
    c.gpr[3] = c.gpr[30].wrapping_add(LIST);
    c.gpr[4] = next;
    c.gpr[5] = prev;
    compare(c, (prev as i32).cmp(&0));
    Some(if prev == 0 { 0x801d_4788 } else { c.pc + 56 })
}

pub(super) fn unlink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[5].wrapping_add(12), c.gpr[4])?;
    Some(0x801d_478c)
}

pub(super) fn recycle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(12), c.gpr[5])?;
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    call(c, RECYCLE, c.pc + 12)
}

pub(super) fn disable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<32, 29>(c, m)?;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 36)
}

pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29].wrapping_add(78);
    let old = half(m, addr)?;
    let new = (old & !1) | (c.gpr[30] as u16 & 1);
    m.write_u16(addr, new).unwrap();
    c.gpr[0] = new.into();
    c.gpr[31] = (old & 1).into();
    call(c, 0x801b_1180, c.pc + 20)
}

pub(super) fn block_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_sub(12))?;
    Some(c.lr & !3)
}
