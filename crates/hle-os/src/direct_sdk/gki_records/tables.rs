//! Clear paired mailbox arrays, then initialize arena descriptors in order.
use super::*;

fn mailbox(m: &mut Mem, bases: &[u32], skip: usize, count: usize, value: u32) -> Option<()> {
    // Each pair interleaves four words in the two parallel arrays.
    let address = |i: usize| {
        bases[i / 8]
            .wrapping_sub(0x7774)
            .wrapping_add((i % 2 * 128 + i % 8 / 2 * 4) as u32)
    };
    for i in skip..skip + count {
        m.ram(address(i), 4)?;
    }
    for i in skip..skip + count {
        m.write_u32(address(i), value).unwrap();
    }
    Some(())
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(CONTROL - 0x7774, 148)?;
    push::<16, 31>(c, m)?;
    mailbox(m, &[CONTROL, CONTROL + 16], 0, 9, 0).unwrap();
    c.gpr[0] = 48;
    c.gpr[3] = CONTROL + 16;
    c.gpr[6] = 3;
    c.gpr[4] = 0;
    c.gpr[31] = ARENA;
    c.ctr = 2;
    c.gpr[5] = ARENA + 32;
    Some(c.pc + 128)
}
pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let cursor = c.gpr[6];
    let offset = |n| (cursor.wrapping_add(n) & 255) * 16;
    let tables = [0, 1, 2].map(|i| base.wrapping_add(HIGH + offset(i)));
    mailbox(m, &tables, 0, 17, c.gpr[4])?;
    c.gpr[0] = offset(3);
    c.gpr[6] = cursor.wrapping_add(4);
    c.gpr[5] = base.wrapping_add(offset(3));
    c.gpr[3] = tables[2];
    Some(c.pc + 128)
}
pub(super) fn finish<const EARLY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let last = c.gpr[31].wrapping_add(c.gpr[0]);
    let tables = [
        c.gpr[3],
        c.gpr[5].wrapping_add(HIGH),
        last.wrapping_add(HIGH),
    ];
    mailbox(m, &tables, 1, if EARLY { 23 } else { 15 }, c.gpr[4])?;
    if EARLY {
        c.gpr[6] = c.gpr[6].wrapping_add(1);
        c.gpr[3] = tables[2];
        c.gpr[5] = last;
    } else {
        c.gpr[3] = tables[1];
    }
    repeat(c, 0x801f_6d0c, if EARLY { 112 } else { 68 })
}

struct Descriptor {
    range: u32,
    stride: u32,
    queue: u32,
}
impl Descriptor {
    fn validate(&self, m: &Mem) -> Option<()> {
        m.ram(self.range.wrapping_sub(0x75e4), 4)?;
        m.ram(self.range.wrapping_sub(0x75c0), 4)?;
        m.ram(self.stride, 2)?;
        m.ram(self.queue, 16)?;
        Some(())
    }
    fn write(&self, m: &mut Mem, v: u32, counts: u32) {
        m.write_u32(self.range.wrapping_sub(0x75e4), v).unwrap();
        m.write_u32(self.range.wrapping_sub(0x75c0), v).unwrap();
        m.write_u16(self.stride, v as u16).unwrap();
        m.write_u32(self.queue, v).unwrap();
        m.write_u32(self.queue + 4, v).unwrap();
        for i in 0..counts {
            m.write_u16(self.queue + 8 + i * 2, v as u16).unwrap();
        }
    }
}
pub(super) fn begin<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let (index, value) = if FIRST { (0, 0) } else { (c.gpr[10], c.gpr[7]) };
    let id = index & 255;
    let next = index.wrapping_add(1) & 255;
    let last = index.wrapping_add(2) & 255;
    let table = base.wrapping_add(HIGH + id * 16);
    let desc = Descriptor {
        range: base.wrapping_add(HIGH + id * 4),
        stride: base.wrapping_add(HIGH - 0x759c + id * 2),
        queue: table.wrapping_sub(0x7674),
    };
    desc.validate(m)?;
    desc.write(m, value, if FIRST { 1 } else { 2 });
    if FIRST {
        c.gpr[7] = 0;
        c.ctr = 3;
    }
    c.gpr[0] = last * if FIRST { 4 } else { 16 };
    c.gpr[10] = index.wrapping_add(if FIRST { 2 } else { 3 });
    c.gpr[4] = last * 2 + if FIRST { 0 } else { HIGH };
    c.gpr[8] = base.wrapping_add(last * 4);
    c.gpr[6] = base.wrapping_add(HIGH + next * 4);
    c.gpr[9] = base.wrapping_add(next * 16);
    c.gpr[5] = next * 2 + HIGH - 0x759c;
    c.gpr[3] = table;
    Some(c.pc + 128)
}
pub(super) fn remaining<const EARLY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let offset = if EARLY {
        (c.gpr[10] & 255) * 16
    } else {
        c.gpr[0]
    };
    let stride = c.gpr[4].wrapping_add(if EARLY { HIGH } else { 0 });
    let first = c.gpr[3].wrapping_sub(0x766a);
    let second = Descriptor {
        range: c.gpr[6],
        stride: base.wrapping_add(c.gpr[5]),
        queue: c.gpr[9].wrapping_add(HIGH - 0x7674),
    };
    let last = Descriptor {
        range: c.gpr[8].wrapping_add(HIGH),
        stride: base.wrapping_add(stride).wrapping_sub(0x759c),
        queue: base.wrapping_add(offset).wrapping_add(HIGH - 0x7674),
    };
    let v = c.gpr[7];
    let start = if EARLY { 0 } else { 1 };
    for i in start..3 {
        m.ram(first.wrapping_add(2 * i), 2)?;
    }
    second.validate(m)?;
    last.validate(m)?;
    for i in start..3 {
        m.write_u16(first.wrapping_add(2 * i), v as u16).unwrap();
    }
    second.write(m, v, 4);
    last.write(m, v, 4);
    if EARLY {
        c.gpr[0] = offset;
        c.gpr[4] = stride;
        c.gpr[10] = c.gpr[10].wrapping_add(1);
    }
    c.gpr[9] = base.wrapping_add(offset);
    c.gpr[3] = c.gpr[9].wrapping_add(HIGH);
    c.gpr[6] = last.range;
    c.gpr[5] = stride.wrapping_sub(0x759c);
    repeat(c, 0x801f_6de0, if EARLY { 120 } else { 104 })
}
pub(super) fn small(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[31].wrapping_add(HIGH - 0x7584);
    m.ram(addr, 2)?;
    m.write_u16(addr, 0xfff0).unwrap();
    c.gpr[4] = 64;
    c.gpr[3] = 0;
    c.gpr[0] = 0xfff0;
    c.gpr[6] = c.gpr[31];
    c.gpr[5] = 48;
    call(c, INIT_POOL, c.pc + 36)
}
pub(super) fn pool<const ID: u32, const OFFSET: u32, const SIZE: u32, const COUNT: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[6] = c.gpr[31].wrapping_add(OFFSET);
    c.gpr[3] = ID;
    c.gpr[4] = SIZE;
    c.gpr[5] = COUNT;
    call(c, INIT_POOL, c.pc + if ID < 3 { 20 } else { 24 })
}
pub(super) fn order(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(HIGH);
    let dest = base.wrapping_sub(0x7582);
    m.ram(c.gpr[1], 24)?;
    m.ram(dest, 10)?;
    for i in 0..5 {
        m.write_u8(dest + i, i as u8).unwrap();
    }
    m.write_u8(dest + 9, 5).unwrap();
    c.gpr[6] = base;
    c.gpr[5] = 2;
    c.gpr[4] = 3;
    c.gpr[3] = 4;
    pop::<16, 31>(c, m)
}
