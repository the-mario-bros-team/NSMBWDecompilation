//! Parallel handle tables and the two doubly linked device pools.
use super::*;

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = STATE;
    c.gpr[30] = STATE;
    trace(c, 0x8034_6710, 24)
}

#[derive(Clone, Copy)]
struct Index {
    word: u32,
    half: u32,
}
impl Index {
    fn at(n: u32) -> Self {
        Self {
            word: (n & 255) * 4,
            half: (n & 255) * 2,
        }
    }
    fn live(c: &Cpu, w: usize, h: usize) -> Self {
        Self {
            word: c.gpr[w],
            half: c.gpr[h],
        }
    }
}
struct Handles {
    pointers: u32,
    input: u32,
    output: u32,
}
impl Handles {
    fn live(c: &Cpu) -> Self {
        Self {
            pointers: c.gpr[29],
            input: c.gpr[12],
            output: c.gpr[11],
        }
    }
    // The second entry point resumes halfway through the third slot.
    // Validate precisely the remaining stores before publishing any of them.
    fn fill(&self, m: &mut Mem, indices: &[Index], value: u32, resume: bool) -> Option<()> {
        for (i, index) in indices.iter().enumerate() {
            if i != 0 || !resume {
                m.ram(self.pointers.wrapping_add(index.word), 4)?;
                m.ram(self.input.wrapping_add(index.half), 2)?;
            }
            m.ram(self.output.wrapping_add(index.half), 2)?;
        }
        for (i, index) in indices.iter().enumerate() {
            if i != 0 || !resume {
                m.write_u32(self.pointers.wrapping_add(index.word), value)
                    .unwrap();
                m.write_u16(self.input.wrapping_add(index.half), value as u16)
                    .unwrap();
            }
            m.write_u16(self.output.wrapping_add(index.half), value as u16)
                .unwrap();
        }
        Some(())
    }
}

fn offsets(c: &mut Cpu, start: u32) {
    for (i, (w, h)) in [(9, 26), (8, 10), (7, 25), (6, 24)].into_iter().enumerate() {
        let index = Index::at(start.wrapping_add(2 + i as u32));
        c.gpr[w] = index.word;
        c.gpr[h] = index.half;
    }
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let handles = Handles {
        pointers: base.wrapping_add(0xdc0),
        input: base.wrapping_add(0x2168),
        output: base.wrapping_add(0x2188),
    };
    handles.fill(m, &[Index::at(0), Index::at(1)], 0, false)?;
    c.gpr[29] = handles.pointers;
    c.gpr[12] = handles.input;
    c.gpr[11] = handles.output;
    c.gpr[3] = 0;
    c.gpr[28] = 0;
    c.ctr = 2;
    offsets(c, 0);
    c.gpr[0] = 6;
    c.gpr[4] = 7;
    c.gpr[27] = 2;
    c.gpr[5] = 5;
    Some(c.pc + 128)
}
fn last_offsets(c: &mut Cpu, six: Index, seven: Index) {
    c.gpr[5] = six.word;
    c.gpr[27] = six.half;
    c.gpr[0] = seven.word;
    c.gpr[4] = seven.half;
    c.gpr[3] = c.gpr[3].wrapping_add(8);
}
pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = c.gpr[3];
    let at = |n| Index::at(start.wrapping_add(n));
    let h = Handles::live(c);
    m.ram(h.pointers.wrapping_add(at(2).word), 4)?;
    m.ram(h.input.wrapping_add(at(2).half), 2)?;
    h.fill(m, &[at(0), at(1)], c.gpr[28], false)?;
    // The first two fields of slot two are part of this block as well.
    let third = at(2);
    m.write_u32(h.pointers.wrapping_add(third.word), c.gpr[28])
        .unwrap();
    m.write_u16(h.input.wrapping_add(third.half), c.gpr[28] as u16)
        .unwrap();
    offsets(c, start);
    last_offsets(c, at(6), at(7));
    Some(c.pc + 128)
}
fn trailing(c: &Cpu, six: Index, seven: Index) -> [Index; 6] {
    [
        Index::live(c, 9, 26),
        Index::live(c, 8, 10),
        Index::live(c, 7, 25),
        Index::live(c, 6, 24),
        six,
        seven,
    ]
}
pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let six = Index::at(c.gpr[0]);
    let seven = Index::at(c.gpr[4]);
    Handles::live(c).fill(m, &trailing(c, six, seven), c.gpr[28], false)?;
    last_offsets(c, six, seven);
    repeat(c, 0x801f_2e3c, 96)
}
pub(super) fn resume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let indices = trailing(c, Index::live(c, 5, 27), Index::live(c, 0, 4));
    Handles::live(c).fill(m, &indices, c.gpr[28], true)?;
    repeat(c, 0x801f_2e3c, 68)
}

struct Pool {
    base: u32,
    links: u32,
    last: u32,
    cursor: usize,
}
impl Pool {
    fn new(base: u32, extra: bool) -> Self {
        if extra {
            Self {
                base,
                links: 28,
                last: 5,
                cursor: 4,
            }
        } else {
            Self {
                base,
                links: 108,
                last: 9,
                cursor: 6,
            }
        }
    }
    fn node(&self, index: u32) -> u32 {
        self.base.wrapping_add(index.wrapping_mul(12))
    }
    fn head(&self, m: &mut Mem, record: u32) -> Option<()> {
        let first = self.base.wrapping_add(self.links);
        let last = first.wrapping_add(self.last * 12);
        let header = first.wrapping_sub(8);
        m.ram(header, 12)?;
        m.write_u32(header + 4, last).unwrap();
        m.write_u32(header, first).unwrap();
        m.write_u32(first, record).unwrap();
        Some(())
    }
    fn reversed(&self, index: u32) -> u32 {
        self.base
            .wrapping_add(self.last.wrapping_sub(index).wrapping_mul(STRIDE))
    }
}

pub(super) fn extra(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pool = Pool::new(c.gpr[30], true);
    let base = pool.reversed(0);
    let record = base.wrapping_add(EXTRA);
    pool.head(m, record)?;
    c.gpr[0] = record;
    c.gpr[4] = 0;
    c.gpr[3] = base;
    c.gpr[5] = pool.base;
    c.ctr = 3;
    carry(c, true);
    compare(c, 0.cmp(&0));
    Some(c.pc + 60)
}
pub(super) fn record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = c.gpr[4];
    let base = Pool::new(c.gpr[30], true).reversed(index);
    let record = base.wrapping_add(EXTRA);
    store(m, c.gpr[5].wrapping_add(28), record)?;
    c.gpr[0] = record;
    c.gpr[3] = base;
    carry(c, index <= 5);
    branch(c, (index as i32).cmp(&0), index != 0, 0x801f_2f44, 28)
}
pub(super) fn main(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pool = Pool::new(c.gpr[30], false);
    let record = pool.base.wrapping_add(MAIN);
    pool.head(m, record)?;
    c.gpr[0] = 5;
    c.gpr[4] = record;
    c.gpr[3] = pool.base.wrapping_add(pool.links);
    c.gpr[5] = pool.base;
    c.gpr[6] = 0;
    c.ctr = 5;
    compare(c, 0.cmp(&0));
    Some(c.pc + 48)
}
pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[5].wrapping_add(108), c.gpr[4])?;
    let index = c.gpr[6] as i32;
    branch(c, index.cmp(&0), index != 0, 0x801f_301c, 12)
}
pub(super) fn null<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    Some(TARGET)
}
pub(super) fn previous<const REVERSE: bool, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let pool = Pool::new(c.gpr[30], REVERSE);
    let index = c.gpr[pool.cursor];
    let base = pool.node(index.wrapping_sub(1));
    let ptr = base.wrapping_add(pool.links);
    store(m, c.gpr[5].wrapping_add(OFFSET), ptr)?;
    c.gpr[0] = ptr;
    c.gpr[3] = base;
    branch(
        c,
        (index as i32).cmp(&(pool.last as i32)),
        index != pool.last,
        TARGET,
        28,
    )
}
pub(super) fn none<const REVERSE: bool, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let pool = Pool::new(c.gpr[30], REVERSE);
    let index = c.gpr[pool.cursor];
    store(m, c.gpr[5].wrapping_add(OFFSET), c.gpr[0])?;
    branch(
        c,
        (index as i32).cmp(&(pool.last as i32)),
        index != pool.last,
        TARGET,
        12,
    )
}
pub(super) fn pair<const REVERSE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pool = Pool::new(c.gpr[30], REVERSE);
    let index = c.gpr[pool.cursor].wrapping_add(1);
    let next = pool.node(index);
    let link = next.wrapping_add(pool.links);
    let addr = c.gpr[5].wrapping_add(pool.links + 8);
    let base = pool.reversed(index);
    let record = if REVERSE {
        base.wrapping_add(EXTRA)
    } else {
        c.gpr[4].wrapping_add(STRIDE)
    };
    m.ram(addr, 8)?;
    m.write_u32(addr, link).unwrap();
    m.write_u32(addr + 4, record).unwrap();
    c.gpr[pool.cursor] = index;
    if REVERSE {
        c.gpr[0] = record;
        c.gpr[3] = base;
        carry(c, index <= 5);
        branch(c, (index as i32).cmp(&0), index != 0, 0x801f_2fa0, 48)
    } else {
        c.gpr[0] = link;
        c.gpr[3] = next;
        c.gpr[4] = record;
        carry(c, index == 0);
        branch(c, (index as i32).cmp(&0), index != 0, 0x801f_306c, 36)
    }
}
pub(super) fn advance<const REVERSE: bool, const LINK: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let pool = Pool::new(c.gpr[30], REVERSE);
    let index = c.gpr[pool.cursor].wrapping_add(1);
    let base = pool.node(index);
    let ptr = if LINK {
        base.wrapping_add(pool.links)
    } else {
        c.gpr[0]
    };
    store(m, c.gpr[5].wrapping_add(pool.links + 20), ptr)?;
    if LINK {
        c.gpr[0] = ptr;
        c.gpr[3] = base;
    }
    c.gpr[5] = c.gpr[5].wrapping_add(24);
    c.gpr[pool.cursor] = index;
    if REVERSE {
        repeat(c, 0x801f_2f20, if LINK { 32 } else { 16 })
    } else {
        c.gpr[4] = c.gpr[4].wrapping_add(STRIDE);
        repeat(c, 0x801f_3008, if LINK { 36 } else { 20 })
    }
}

pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let fields = [
        (12, 0),
        (14, 0),
        (13, 0),
        (15, 0),
        (16, 0),
        (17, 0),
        (0x6e7, 0),
        (0x6e9, 0),
        (0x6e8, 1),
        (0x6ea, 0),
        (0x6eb, 0),
        (0x708, 0),
        (0x70a, 0),
        (0x70b, 0xbf),
    ];
    for (offset, _) in fields {
        m.ram(base.wrapping_add(offset), 1)?;
    }
    for (offset, value) in fields {
        m.write_u8(base.wrapping_add(offset), value).unwrap();
    }
    c.gpr[29] = 0;
    c.gpr[6] = 1;
    c.gpr[0] = (-65i32) as u32;
    zero(c, base.wrapping_add(0x702), 6, 84)
}
pub(super) fn limits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_add(0x744);
    m.ram(base, 4)?;
    m.write_u16(base, c.gpr[29] as u16).unwrap();
    m.write_u16(base + 2, 10).unwrap();
    c.gpr[0] = 10;
    call(c, DISABLE, c.pc + 16)
}
pub(super) fn clear_main(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[31];
    c.gpr[28] = c.gpr[3];
    zero(c, c.gpr[31].wrapping_add(MAIN), 10 * STRIDE, 24)
}
pub(super) fn counts(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let offsets = [18, 19, 0x6e4, 0x6e5, 0x6e6];
    for offset in offsets {
        m.ram(base.wrapping_add(offset), 1)?;
    }
    for offset in offsets {
        m.write_u8(base.wrapping_add(offset), c.gpr[29] as u8)
            .unwrap();
    }
    c.gpr[3] = c.gpr[28];
    call(c, RESTORE, c.pc + 28)
}
