//! Heap registration and nested containment queries. A lookup compares
//! the lower bound before reading the exclusive upper bound.
use super::{call, compare, store, word, Cpu, Mem};

const ROOT: u32 = 0x8039_5da0;
const LOCK: u32 = ROOT + 16;
const CHILDREN: u32 = 12;
const NEXT: u32 = 0x801d_56c0;

struct SearchFrame {
    link: u32,
    saved: [u32; 4],
}
impl SearchFrame {
    fn read(m: &Mem, sp: u32) -> Option<Self> {
        let base = sp.wrapping_add(16);
        m.ram(base, 24)?;
        Some(Self {
            link: word(m, base + 20).unwrap(),
            saved: std::array::from_fn(|i| word(m, base + 4 * i as u32).unwrap()),
        })
    }
}

pub(super) fn begin<const GLOBAL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    m.ram(sp, 40)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    for i in (0..4).rev() {
        m.write_u32(sp + 16 + i as u32 * 4, c.gpr[28 + i]).unwrap();
    }
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.gpr[29] = 0;
    if GLOBAL {
        c.gpr[31] = ROOT & 0xffff_0000;
        c.gpr[28] = c.gpr[3];
        Some(0x801d_3df4)
    } else {
        c.gpr[30] = c.gpr[3];
        c.gpr[28] = c.gpr[4];
        Some(0x801d_3984)
    }
}

pub(super) fn finish_search<const EMPTY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let frame = SearchFrame::read(m, c.gpr[1])?;
    if EMPTY {
        c.gpr[3] = 0;
    }
    c.gpr[0] = frame.link;
    c.gpr[1] = c.gpr[1].wrapping_add(32);
    c.gpr[28..].copy_from_slice(&frame.saved);
    c.lr = frame.link;
    Some(frame.link & !3)
}

pub(super) fn low<const KEY: usize, const RETRY: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let lo = word(m, c.gpr[3].wrapping_add(24))?;
    c.gpr[0] = lo;
    let order = lo.cmp(&c.gpr[KEY]);
    compare(c, order);
    Some(if order.is_gt() { RETRY } else { c.pc + 12 })
}

pub(super) fn high<const KEY: usize, const RETRY: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let hi = word(m, c.gpr[3].wrapping_add(28))?;
    c.gpr[0] = hi;
    let order = c.gpr[KEY].cmp(&hi);
    compare(c, order);
    Some(if order.is_lt() { c.pc + 12 } else { RETRY })
}

pub(super) fn descend<const CURSOR: usize, const ENTRY: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[CURSOR] = 0;
    Some(ENTRY)
}

pub(super) fn next<const LIST: usize, const CURSOR: usize, const OFFSET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[4] = c.gpr[CURSOR];
    c.gpr[3] = c.gpr[LIST].wrapping_add(OFFSET);
    call(c, NEXT, c.pc + 12)
}

pub(super) fn candidate<const CURSOR: usize, const CHECK: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let node = c.gpr[3];
    c.gpr[CURSOR] = node;
    compare(c, (node as i32).cmp(&0));
    Some(if node != 0 { CHECK } else { c.pc + 12 })
}

pub(super) fn recurse<const KEY: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[KEY];
    c.gpr[3] = c.gpr[3].wrapping_add(CHILDREN);
    call(c, 0x801d_3880, c.pc + 12)
}

pub(super) fn result<const EMPTY: bool, const FALLBACK: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    if EMPTY {
        c.gpr[3] = 0;
    }
    compare(c, (c.gpr[3] as i32).cmp(&0));
    Some(if c.gpr[3] == 0 { FALLBACK } else { c.pc + 8 })
}

pub(super) fn parent<const NODE: usize, const RESUME: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[NODE];
    Some(RESUME)
}

struct HeapHead {
    tag: u32,
    start: u32,
    end: u32,
    flags: u8,
}

impl HeapHead {
    fn write(&self, m: &mut Mem, block: u32) -> Option<()> {
        m.ram(block, 60)?;
        m.write_u32(block, self.tag).unwrap();
        m.write_u32(block + 24, self.start).unwrap();
        m.write_u32(block + 28, self.end).unwrap();
        m.write_u32(block + 56, self.flags.into()).unwrap();
        Some(())
    }
}

pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let block = c.gpr[3];
    let head = HeapHead {
        tag: c.gpr[4],
        start: c.gpr[5],
        end: c.gpr[6],
        flags: c.gpr[7] as u8,
    };
    head.write(m, block)?;
    c.gpr[0] = head.flags.into();
    c.gpr[27] = block;
    c.gpr[3] = block + CHILDREN;
    c.gpr[4] = 4;
    call(c, 0x801d_55c0, c.pc + 40)
}

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[13].wrapping_sub(0x4c70))?;
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&0));
    Some(if flag != 0 { 0x801d_3a2c } else { c.pc + 12 })
}

pub(super) fn root(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = ROOT;
    c.gpr[4] = 4;
    call(c, 0x801d_55c0, c.pc + 16)
}

pub(super) fn mutex<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = LOCK;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn init_lock<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if FIRST {
        store(m, c.gpr[13].wrapping_sub(0x4c70), 1)?;
        c.gpr[0] = 1;
    }
    c.gpr[3] = c.gpr[27].wrapping_add(32);
    call(c, 0x801b_2e20, 0x801d_3a34)
}

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = ROOT & 0xffff_0000;
    c.gpr[30] = 0;
    c.gpr[28] = ROOT;
    Some(0x801d_3b28)
}

pub(super) fn append<const CHILD: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if CHILD {
        c.gpr[28] = c.gpr[3].wrapping_add(CHILDREN);
    }
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[27];
    call(c, 0x801d_55e0, 0x801d_3b5c)
}
