//! Four circular waiting lists. Load links again after interrupt calls,
//! and keep unlinking separate from clearing the detached node.
use super::records::Links;
use super::*;

#[cfg(test)]
mod tests;
mod waiting;
#[cfg(test)]
use waiting::Waiting;

const HEADS: u32 = 0x8039_58b0;

struct QueueHead {
    addr: u32,
    tail: u32,
}

impl QueueHead {
    fn at(priority: u32) -> Self {
        let addr = HEADS.wrapping_add(priority << 3);
        Self {
            addr,
            tail: addr.wrapping_add(4),
        }
    }
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(HEADS, 32)?;
    waiting::reset();
    for i in 0..4 {
        let head = QueueHead::at(i);
        m.write_u32(head.addr, head.addr).unwrap();
        m.write_u32(head.tail, head.addr).unwrap();
        c.gpr[6 - i as usize] = head.addr;
    }
    Some(c.lr & !3)
}

pub(super) fn push_lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, DISABLE, c.pc + 32)
}

pub(super) fn insert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = QueueHead::at(c.gpr[30]);
    let node = c.gpr[31];
    m.ram(node, 8)?;
    let (tail, previous) = if let Some(tail) = waiting::append(m, head.addr, node) {
        // The native list contains only distinct, preflighted RAM links.
        m.write_u32(tail, node).unwrap();
        (tail, tail)
    } else {
        let tail = Links::observe(m, head.addr)
            .map(|links| links.prev)
            .or_else(|| word(m, head.tail))?;
        store(m, tail, node)?;
        (tail, word(m, head.tail).unwrap())
    };
    m.write_u32(node + 4, previous).unwrap();
    m.write_u32(node, head.addr).unwrap();
    m.write_u32(head.tail, node).unwrap();
    c.gpr[4] = tail;
    c.gpr[0] = previous;
    c.gpr[5] = head.addr;
    call(c, RESTORE, c.pc + 44)
}

pub(super) fn lock<const POP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if POP {
        push::<16, 31>(c, m)?;
    } else {
        push::<16, 32>(c, m)?;
    }
    call(c, DISABLE, c.pc + if POP { 20 } else { 16 })
}

pub(super) fn scan<const POP: bool, const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = if FIRST { HEADS } else { c.gpr[4] };
    let node = waiting::first(m, head).or_else(|| word(m, head))?;
    if FIRST {
        c.gpr[4] = head;
        c.ctr = 4;
        if POP {
            c.gpr[31] = 0;
        }
    }
    c.gpr[0] = node;
    compare(c, node.cmp(&head));
    Some(match (POP, node == head) {
        (true, true) => 0x801c_fb98,
        (true, false) => 0x801c_fb54,
        (false, true) => 0x801c_fbf8,
        (false, false) => 0x801c_fbec,
    })
}

pub(super) fn unlink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = QueueHead::at(c.gpr[31]);
    let (node, next, successor) = if let Some((node, next)) = waiting::remove(m, head.addr) {
        (node, next, next)
    } else {
        let node = Links::observe(m, head.addr)
            .map(|links| links.next)
            .or_else(|| word(m, head.addr))?;
        let next = Links::observe(m, node)
            .map(|links| links.next)
            .or_else(|| word(m, node))?;
        (node, next, after_store(m, node, head.addr, next)?)
    };
    let back = successor.wrapping_add(4);
    m.ram(back, 4)?;
    m.write_u32(head.addr, next).unwrap();
    m.write_u32(back, head.addr).unwrap();
    c.gpr[4] = successor;
    c.gpr[0] = next;
    c.gpr[31] = node;
    c.gpr[5] = head.addr;
    call(c, RESTORE, c.pc + 40)
}

pub(super) fn detach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[31];
    m.ram(node, 8)?;
    m.write_u32(node, 0).unwrap();
    m.write_u32(node + 4, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = node;
    Some(0x801c_fbac)
}

pub(super) fn next<const POP: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(8);
    if POP {
        c.gpr[31] = c.gpr[31].wrapping_add(1);
    }
    c.ctr = c.ctr.wrapping_sub(1);
    Some(match (POP, c.ctr == 0) {
        (true, false) => 0x801c_fb48,
        (true, true) => 0x801c_fba4,
        (false, false) => 0x801c_fbe0,
        (false, true) => 0x801c_fc00,
    })
}

pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x801c_fc08)
}
