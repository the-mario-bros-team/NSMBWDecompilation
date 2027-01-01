//! IOS heap creation (`iosCreateHeap`): alignment validation, free slot lookup
//! and descriptor plus initial free-chunk setup.

use super::{branch, call, predict, word, Chunk, Cpu, HeapSlot, Mem, HEAPS, RESTORE};

pub(super) fn aligned(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rem = c.gpr[29] & 0x1f;
    c.gpr[0] = rem;
    branch(c, (rem as i32).cmp(&0), rem != 0, 0x8022_5e8c, 8)
}

pub(super) fn first_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, HEAPS)?;
    c.gpr[4] = HEAPS;
    c.gpr[0] = base;
    c.gpr[31] = 0;
    branch(c, (base as i32).cmp(&0), base == 0, 0x8022_5e38, 20)
}

pub(super) fn slot<const INDEX: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, c.gpr[4].wrapping_add(INDEX * 16))?;
    c.gpr[0] = base;
    c.gpr[31] = INDEX;
    branch(c, (base as i32).cmp(&0), base == 0, 0x8022_5e38, 16)
}

pub(super) fn full(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[31] as i32;
    branch(c, id.cmp(&8), id != 8, 0x8022_5e48, 8)
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let desc = HeapSlot::index(c.gpr[31]);
    let base = c.gpr[29];
    let size = c.gpr[30];
    let (heap, first) = crate::direct_sdk::IpcHeap::create(base, size);
    let payload = first.size;

    let mut writes = [(0u32, 0u32); 7];
    writes[0] = (desc.base(), heap.start);
    writes[1] = (desc.size(), heap.size);
    writes[2] = (desc.head(), heap.head);
    writes[3] = (Chunk(base).tag(), first.magic);
    let head1 = predict(m, desc.head(), &writes[..4])?;
    writes[4] = (Chunk(head1).size(), payload);
    let head2 = predict(m, desc.head(), &writes[..5])?;
    writes[5] = (Chunk(head2).prev(), first.prev);
    let head3 = predict(m, desc.head(), &writes[..6])?;
    writes[6] = (Chunk(head3).next(), first.next);
    m.ram(writes[6].0, 4)?;

    for (addr, value) in writes {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[0] = 0;
    c.gpr[4] = head3;
    c.gpr[5] = payload;
    c.gpr[6] = desc.0;
    call(c, RESTORE, c.pc + 72)
}
