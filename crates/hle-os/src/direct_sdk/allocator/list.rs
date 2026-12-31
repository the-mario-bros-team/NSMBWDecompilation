//! Allocator descriptors and lists whose embedded links have a byte offset.
use super::{compare, half, word, Cpu, Mem};

pub(super) fn unit_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let align = c.gpr[5];
    let mask = !align.wrapping_sub(1);
    let span = c.gpr[3].wrapping_add(align).wrapping_sub(1) & mask;
    let bytes = c.gpr[4].wrapping_mul(span);
    c.gpr[0] = bytes;
    c.gpr[3] = align.wrapping_add(bytes).wrapping_add(64);
    c.gpr[6] = mask;
    Some(c.lr & !3)
}

struct Allocator {
    heap: u32,
    alignment: u32,
}

impl Allocator {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self {
            heap: word(m, addr.wrapping_add(4))?,
            alignment: word(m, addr.wrapping_add(8))?,
        })
    }
    fn write(&self, m: &mut Mem, addr: u32, methods: u32) -> Option<()> {
        m.ram(addr, 16)?;
        m.write_u32(addr, methods).unwrap();
        m.write_u32(addr + 4, self.heap).unwrap();
        m.write_u32(addr + 8, self.alignment).unwrap();
        m.write_u32(addr + 12, 0).unwrap();
        Some(())
    }
}

pub(super) fn forward(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let allocator = Allocator::read(m, c.gpr[3])?;
    c.gpr[5] = allocator.alignment;
    c.gpr[3] = allocator.heap;
    Some(0x801d_4460)
}

pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = word(m, c.gpr[3])?;
    let target = word(m, table)?;
    c.gpr[5] = table;
    c.gpr[12] = target;
    c.ctr = target;
    Some(target & !3)
}

pub(super) fn allocator<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let methods = c.gpr[2].wrapping_sub(OFFSET);
    let allocator = Allocator {
        heap: c.gpr[4],
        alignment: c.gpr[5],
    };
    allocator.write(m, c.gpr[3], methods)?;
    c.gpr[6] = methods;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    m.ram(list, 12)?;
    m.write_u32(list, 0).unwrap();
    m.write_u32(list + 4, 0).unwrap();
    m.write_u16(list + 8, 0).unwrap();
    m.write_u16(list + 10, c.gpr[4] as u16).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn append(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = word(m, c.gpr[3])?;
    c.gpr[0] = first;
    compare(c, (first as i32).cmp(&0));
    Some(if first != 0 { 0x801d_5618 } else { c.pc + 12 })
}

struct Entry {
    list: u32,
    node: u32,
    offset: u32,
    link: u32,
}

impl Entry {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        let list = c.gpr[3];
        let node = c.gpr[4];
        m.ram(list, 12)?;
        let offset = u32::from(half(m, list + 10)?);
        let link = node.wrapping_add(offset);
        m.ram(link, 8)?;
        Some(Self {
            list,
            node,
            offset,
            link,
        })
    }
    fn publish(&self, c: &mut Cpu, m: &mut Mem, first: bool) -> Option<u32> {
        // Count is read after updating the links. Only the halfword in RAM wraps.
        let count = u32::from(half(m, self.list + 8).unwrap());
        if first {
            m.write_u32(self.list, self.node).unwrap();
        }
        m.write_u32(self.list + 4, self.node).unwrap();
        m.write_u16(self.list + 8, (count + 1) as u16).unwrap();
        c.gpr[5] = count;
        c.gpr[0] = count + 1;
        Some(c.lr & !3)
    }
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = Entry::read(c, m)?;
    m.write_u32(entry.link + 4, 0).unwrap();
    m.write_u32(entry.link, 0).unwrap();
    entry.publish(c, m, true)
}

pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = Entry::read(c, m)?;
    let last = word(m, entry.list + 4)?;
    // Both tail and offset are reloaded after writing the new link. If
    // those writes could redirect the next store, decline before mutation.
    let writes = m.ram(entry.link, 8)?.as_ptr_range();
    for (addr, len) in [(entry.list + 4, 4), (entry.list + 10, 2)] {
        let field = m.ram(addr, len)?.as_ptr_range();
        if writes.start < field.end && field.start < writes.end {
            return None;
        }
    }
    let prev_next = last.wrapping_add(entry.offset).wrapping_add(4);
    m.ram(prev_next, 4)?;
    m.write_u32(entry.link, last).unwrap();
    m.write_u32(entry.link + 4, 0).unwrap();
    m.write_u32(prev_next, entry.node).unwrap();
    c.gpr[6] = entry.link;
    entry.publish(c, m, false)
}

pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3])?;
    Some(c.lr & !3)
}

pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = u32::from(half(m, c.gpr[3].wrapping_add(10))?);
    let addr = c.gpr[4].wrapping_add(offset).wrapping_add(4);
    let node = word(m, addr)?;
    c.gpr[0] = offset;
    c.gpr[3] = node;
    Some(c.lr & !3)
}
