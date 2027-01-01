//! AX voice stack transitions and auxiliary initialization. Validate
//! every destination before changing a link, including aliased neighbors.
use super::{call, compare, half, restore, save, sda, store, word, Cpu, Mem, DISABLE, RESTORE};

const HEADS: u32 = 0x8037_8c10;
const TAILS: u32 = 0x8037_8c90;
const PENDING: u32 = 0x5180;
const INITIALIZED: u32 = 0x5188;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, INITIALIZED);
    m.ram(addr, 4)?;
    save::<0>(c, m, 16)?;
    let ready = word(m, addr).unwrap();
    c.gpr[0] = ready;
    compare(c, (ready as i32).cmp(&0));
    Some(if ready == 0 { 0x801a_0068 } else { 0x801a_0094 })
}

pub(super) fn init_arg(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, sda(c, 0x61d0))?;
    call(c, 0x801a_b1c0, 8)
}

pub(super) fn output(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x801a_1dd0, 8)
}

pub(super) fn initialized(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1].wrapping_add(16), 8)?;
    store(m, sda(c, INITIALIZED), 1)?;
    restore::<0>(c, m, 16)
}

pub(super) fn stack_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[3] << 2;
    let head = word(m, HEADS.wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[3] = head;
    c.gpr[4] = HEADS;
    Some(c.lr & !3)
}

pub(super) fn callbacks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = sda(c, PENDING);
    m.ram(addr, 4)?;
    save::<3>(c, m, 32)?;
    let head = word(m, addr).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[29] = head;
    compare(c, (head as i32).cmp(&0));
    Some(if head == 0 { 0x801a_010c } else { 0x801a_0104 })
}

pub(super) fn empty(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0x8038_0000;
    c.gpr[31] = 0;
    Some(0x801a_0168)
}

pub(super) fn more_callbacks(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let node = c.gpr[29] as i32;
    compare(c, node.cmp(&0));
    Some(if node == 0 { 0x801a_0170 } else { 0x801a_0118 })
}

pub(super) fn stacks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TAILS, 48)?;
    m.ram(HEADS, 48)?;
    store(m, sda(c, PENDING), 0)?;
    for i in 0..12 {
        m.write_u32(TAILS + i * 4, 0).unwrap();
        m.write_u32(HEADS + i * 4, 0).unwrap();
    }
    c.gpr[0] = 2;
    c.ctr = 2;
    c.gpr[3..6].copy_from_slice(&[0, TAILS, HEADS]);
    Some(0x801a_0210)
}

// The block limit can fall between the tail and head of the last pair.
// Only the destination that has already advanced uses the new base.
pub(super) fn clear_pairs<const START: usize, const END: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    for i in START..END {
        m.ram(c.gpr[4 + i % 2].wrapping_add((i / 2 * 4) as u32), 4)?;
    }
    for i in START..END {
        let addr = c.gpr[4 + i % 2].wrapping_add((i / 2 * 4) as u32);
        m.write_u32(addr, c.gpr[3]).unwrap();
    }
    if START < 31 {
        c.gpr[4] = c.gpr[4].wrapping_add(64);
    }
    if END == 31 {
        return Some(0x801a_0230);
    }
    c.gpr[5] = c.gpr[5].wrapping_add(64);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { 0x801a_023c } else { 0x801a_01b0 })
}

pub(super) fn free_push<const UNLOCK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[if UNLOCK { 30 } else { 3 }];
    let head = word(m, HEADS)?;
    m.ram(node, 16)?;
    m.write_u32(node, head).unwrap();
    m.write_u32(HEADS, node).unwrap();
    m.write_u32(node + 12, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = head;
    c.gpr[5] = 0x8038_0000;
    if UNLOCK {
        c.gpr[3] = c.gpr[31];
        call(c, RESTORE, 32)
    } else {
        Some(c.lr & !3)
    }
}

struct StackEnds {
    offset: u32,
    head: u32,
    tail: u32,
}

impl StackEnds {
    fn read(m: &Mem, node: u32) -> Option<Self> {
        let offset = word(m, node.wrapping_add(12))? << 2;
        Some(Self {
            offset,
            head: word(m, HEADS.wrapping_add(offset))?,
            tail: word(m, TAILS.wrapping_add(offset))?,
        })
    }
}

pub(super) fn inspect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ends = StackEnds::read(m, c.gpr[3])?;
    c.gpr[0] = ends.head;
    c.gpr[4..8].copy_from_slice(&[TAILS, HEADS, ends.offset, ends.tail]);
    compare(c, ends.head.cmp(&ends.tail));
    Some(if ends.head == ends.tail {
        0x801a_0298
    } else {
        0x801a_02a8
    })
}

// __AXRemoveFromStack clears the tail before the head in the singleton
// case. The two slots can overlap, including through RAM mirrors.
pub(super) fn remove_only(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tail = c.gpr[4].wrapping_add(c.gpr[6]);
    let head = c.gpr[5].wrapping_add(c.gpr[6]);
    m.ram(head, 4)?;
    store(m, tail, 0)?;
    m.write_u32(head, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn at_head(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[3].cmp(&c.gpr[0]);
    compare(c, order);
    Some(if order.is_eq() {
        0x801a_02b0
    } else {
        0x801a_02c4
    })
}

pub(super) fn pop_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[3])?;
    let previous = next.wrapping_add(4);
    let slot = c.gpr[5].wrapping_add(c.gpr[6]);
    m.ram(previous, 4)?;
    store(m, slot, next)?;
    m.write_u32(previous, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = next;
    Some(c.lr & !3)
}

pub(super) fn at_tail(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = c.gpr[3].cmp(&c.gpr[7]);
    compare(c, order);
    Some(if order.is_eq() {
        0x801a_02cc
    } else {
        0x801a_02e0
    })
}

pub(super) fn pop_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let previous = word(m, c.gpr[3].wrapping_add(4))?;
    let slot = c.gpr[4].wrapping_add(c.gpr[6]);
    m.ram(previous, 4)?;
    store(m, slot, previous)?;
    m.write_u32(previous, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = previous;
    Some(c.lr & !3)
}

struct Links {
    previous: u32,
    next: u32,
}

impl Links {
    fn read(m: &Mem, node: u32) -> Option<Self> {
        Some(Self {
            previous: word(m, node.wrapping_add(4))?,
            next: word(m, node)?,
        })
    }
}

pub(super) fn unlink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let links = Links::read(m, c.gpr[3])?;
    let back = links.next.wrapping_add(4);
    m.ram(back, 4)?;
    store(m, links.previous, links.next)?;
    m.write_u32(back, links.previous).unwrap();
    c.gpr[3] = links.next;
    c.gpr[4] = links.previous;
    Some(c.lr & !3)
}

pub(super) fn release(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<2>(c, m, 16)?;
    c.gpr[0] = c.lr;
    c.gpr[30] = c.gpr[3];
    call(c, DISABLE, 28)
}

pub(super) fn remove<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[R];
    call(c, 0x801a_0270, 12)
}

pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = half(m, c.gpr[30].wrapping_add(0x38))?;
    c.gpr[0] = value;
    compare(c, value.cmp(&1));
    Some(if value == 1 { 0x801a_0334 } else { 0x801a_033c })
}

pub(super) fn defaults(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801a_2e30, 8)
}

pub(super) fn priority(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<3>(c, m, 32)?;
    c.gpr[0] = c.lr;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    call(c, DISABLE, 36)
}

pub(super) fn prepend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = c.gpr[30] << 2;
    let head = word(m, HEADS.wrapping_add(offset))?;
    let node = c.gpr[29];
    m.ram(node, 8)?;
    m.write_u32(node, head).unwrap();
    m.write_u32(node + 4, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3..6].copy_from_slice(&[head, HEADS, offset]);
    compare(c, (head as i32).cmp(&0));
    Some(if head == 0 { 0x801a_0574 } else { 0x801a_0564 })
}

pub(super) fn replace_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[4].wrapping_add(c.gpr[5]);
    let first = word(m, slot)?;
    store(m, first.wrapping_add(4), c.gpr[29])?;
    m.write_u32(slot, c.gpr[29]).unwrap();
    c.gpr[3] = first;
    Some(0x801a_0584)
}

pub(super) fn set_priority(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[29].wrapping_add(12), c.gpr[30])?;
    c.gpr[3] = c.gpr[31];
    call(c, RESTORE, 12)
}

pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<2>(c, m, 16)?;
    c.gpr[0] = c.lr;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    call(c, DISABLE, 32)
}

pub(super) fn changed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = half(m, c.gpr[30].wrapping_add(0x38))?;
    c.gpr[0] = value;
    let order = value.cmp(&c.gpr[31]);
    compare(c, order);
    Some(if order.is_eq() {
        0x801a_315c
    } else {
        0x801a_3164
    })
}

pub(super) fn change(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[30].wrapping_add(0x38);
    let addr = c.gpr[30].wrapping_add(0x1c);
    let flags = word(m, addr)? | 4;
    m.ram(state, 2)?;
    m.write_u16(state, c.gpr[31] as u16).unwrap();
    m.write_u32(addr, flags).unwrap();
    c.gpr[0] = flags;
    let value = c.gpr[31] as i32;
    compare(c, value.cmp(&0));
    Some(if value == 0 { 0x801a_317c } else { 0x801a_3184 })
}

pub(super) fn stop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30].wrapping_add(32), 1)?;
    c.gpr[0] = 1;
    call(c, RESTORE, 12)
}

pub(super) fn auxiliary(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const BASE: u32 = 0x8037_8d20;
    let buffers = [BASE, BASE + 0x1200, BASE + 0x2400];
    for addr in buffers {
        m.ram(addr, 16)?;
    }
    m.ram(sda(c, 0x5154), 24)?;
    m.ram(sda(c, 0x5178), 12)?;
    save::<0>(c, m, 16)?;
    for i in 0..6 {
        m.write_u32(sda(c, 0x5140 + 4 * i), 0).unwrap();
    }
    for i in 0..3 {
        m.write_u32(sda(c, 0x5170 + 4 * i), i).unwrap();
    }
    for i in 0..10 {
        m.write_u32(buffers[i % 3] + (i / 3 * 4) as u32, 0).unwrap();
    }
    c.gpr[0] = 32;
    c.ctr = 32;
    c.gpr[3..9].copy_from_slice(&[2, 1, 0, buffers[2], buffers[0], buffers[1]]);
    Some(0x801a_0630)
}

pub(super) fn clear_aux<const START: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffers = [c.gpr[7], c.gpr[8], c.gpr[6]];
    for addr in buffers {
        m.ram(addr, 36)?;
    }
    for i in START..27 {
        m.write_u32(buffers[i % 3] + (i / 3 * 4) as u32, c.gpr[5])
            .unwrap();
    }
    for index in 6..=8 {
        c.gpr[index] = c.gpr[index].wrapping_add(36);
    }
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { 0x801a_0684 } else { 0x801a_0608 })
}

pub(super) fn dirty<const BANK: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = sda(c, 0x5134 + 4 * BANK);
    c.gpr[4] = 0;
    c.gpr[5] = 3;
    call(c, 0x8000_46b4, 16)
}

#[test]
fn stack_ends_and_links_are_independent_of_their_source() {
    let (ends, links) = {
        let mut m = Mem::new(Box::new(super::super::checks::NoIo));
        let node = 0x9000_0051;
        m.write_u32(node + 12, 3).unwrap();
        m.write_u32(HEADS + 12, 11).unwrap();
        m.write_u32(TAILS + 12, 22).unwrap();
        m.write_u32(node, 33).unwrap();
        m.write_u32(node + 4, 44).unwrap();
        (
            StackEnds::read(&m, node).unwrap(),
            Links::read(&m, node).unwrap(),
        )
    };
    assert_eq!((ends.offset, ends.head, ends.tail), (12, 11, 22));
    assert_eq!((links.previous, links.next), (44, 33));
}
