//! Frame heap cursors and saved states. A call may change either cursor.
use super::{call, compare, flag, restore, save, store, word, Bounds, Cpu, Mem, FLAGS, LIST};

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let heap = c.gpr[31];
    m.ram(heap, 72)?;
    m.ram(c.gpr[1], 24)?;
    let bounds = Bounds::read(m, heap + 24)?;
    m.write_u32(heap + 60, bounds.start).unwrap();
    m.write_u32(heap + 64, bounds.end).unwrap();
    m.write_u32(heap + 68, 0).unwrap();
    c.gpr[3] = heap;
    c.gpr[4] = bounds.end;
    restore::<16, 31, 3>(c, m)
}

pub(super) fn align(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let space = Bounds::read(m, c.gpr[31].wrapping_add(LIST))?;
    let mask = c.gpr[29].wrapping_sub(1);
    let padded = space.start.wrapping_add(mask);
    let aligned = padded & !mask;
    let end = aligned.wrapping_add(c.gpr[30]);
    c.gpr[3] = space.start;
    c.gpr[0] = space.end;
    c.gpr[4] = padded;
    c.gpr[5] = !mask;
    c.gpr[29] = aligned;
    c.gpr[30] = end;
    compare(c, end.cmp(&space.end));
    Some(if end <= space.end {
        0x801d_4cc4
    } else {
        c.pc + 40
    })
}

pub(super) fn clear<const HEAP: usize, const START: usize, const SKIP: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bits = word(m, c.gpr[HEAP].wrapping_add(FLAGS))? & 1;
    c.gpr[5] = c.gpr[30].wrapping_sub(c.gpr[START]);
    c.gpr[0] = bits;
    compare(c, bits.cmp(&0));
    Some(if bits == 0 { SKIP } else { c.pc + 16 })
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[31].wrapping_add(LIST), c.gpr[30])?;
    Some(0x801d_4d2c)
}

pub(super) fn record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = word(m, c.gpr[3].wrapping_add(FLAGS))?;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    flag(c, bits & 4, 0x801d_4eb0)
}

pub(super) fn reserve(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let space = Bounds::read(m, c.gpr[27].wrapping_add(LIST))?;
    let padded = space.start.wrapping_add(3);
    let aligned = padded & !3;
    let end = aligned.wrapping_add(16);
    c.gpr[29] = space.start;
    c.gpr[0] = space.end;
    c.gpr[3] = padded;
    c.gpr[31] = aligned;
    c.gpr[30] = end;
    compare(c, end.cmp(&space.end));
    Some(if end <= space.end {
        0x801d_4ed4
    } else {
        c.pc + 28
    })
}

pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[27].wrapping_add(LIST), c.gpr[30])?;
    compare(c, (c.gpr[31] as i32).cmp(&0));
    Some(if c.gpr[31] != 0 {
        0x801d_4f04
    } else {
        c.pc + 12
    })
}

struct SavedState {
    tag: u32,
    front: u32,
}

impl SavedState {
    fn push(&self, m: &mut Mem, slot: u32, heap: u32) -> Option<u32> {
        m.ram(slot, 16)?;
        m.ram(heap, 72)?;
        m.write_u32(slot, self.tag).unwrap();
        m.write_u32(slot + 4, self.front).unwrap();
        // Keep each read after the preceding write in case the slot aliases
        // the heap, including through another mapping of the same physical RAM.
        let back = word(m, heap + 64).unwrap();
        m.write_u32(slot + 8, back).unwrap();
        let prior = word(m, heap + 68).unwrap();
        m.write_u32(slot + 12, prior).unwrap();
        m.write_u32(heap + 68, slot).unwrap();
        Some(word(m, heap + FLAGS).unwrap() & 4)
    }
}

pub(super) fn push(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = SavedState {
        tag: c.gpr[28],
        front: c.gpr[29],
    };
    let bits = state.push(m, c.gpr[31], c.gpr[27])?;
    c.gpr[30] = 1;
    flag(c, bits, 0x801d_4f38)
}

pub(super) fn result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 12)
}

pub(super) fn adjust(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = c.gpr[3].wrapping_add(FLAGS);
    m.ram(flags, 4)?;
    save::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    flag(c, word(m, flags).unwrap() & 4, 0x801d_504c)
}

pub(super) fn gap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let heap = c.gpr[30];
    let back = word(m, heap.wrapping_add(64))?;
    let limit = word(m, heap.wrapping_add(28))?;
    let gap = limit.wrapping_sub(back);
    c.gpr[3] = back;
    c.gpr[0] = gap;
    compare(c, (gap as i32).cmp(&0));
    Some(if gap == 0 { 0x801d_5064 } else { c.pc + 16 })
}

pub(super) fn trim(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let heap = c.gpr[30];
    m.ram(heap, 68)?;
    let front = word(m, heap + LIST).unwrap();
    m.write_u32(heap + 28, front).unwrap();
    m.write_u32(heap + 64, front).unwrap();
    c.gpr[31] = front.wrapping_sub(heap);
    flag(c, word(m, heap + FLAGS).unwrap() & 4, 0x801d_5088)
}
