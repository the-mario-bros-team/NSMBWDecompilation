//! Forward and backward searches stop after each comparison. No list
//! pointer or best-fit candidate is kept outside its guest block.
use super::{call, compare, flag, half, save, word, Cpu, Mem, FLAGS, LIST};
use guest_cpu::XER_CA;

struct Candidate {
    start: u32,
    size: u32,
}
impl Candidate {
    fn read(m: &Mem, node: u32) -> Option<Self> {
        Some(Self {
            start: node.wrapping_add(16),
            size: word(m, node.wrapping_add(4))?,
        })
    }
    fn limit(&self) -> u32 {
        self.start.wrapping_add(self.size)
    }
}

pub(super) fn begin<const TAIL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3].wrapping_add(LIST);
    m.ram(list, 20)?;
    if TAIL {
        save::<16, 30>(c, m)?;
    } else {
        save::<32, 29>(c, m)?;
    }
    let mode = u32::from(half(m, list + 18).unwrap());
    let zeros = (mode & 1).leading_zeros();
    let mask = !c.gpr[5].wrapping_sub(1);
    c.gpr[0] = zeros;
    c.gpr[3] = list;
    c.gpr[6] = c.gpr[4];
    if TAIL {
        c.gpr[8] = mask;
        c.gpr[12] = 0;
        c.gpr[31] = u32::MAX;
        c.gpr[5] = 0;
        c.gpr[11] = word(m, list + 4).unwrap();
        c.gpr[10] = zeros >> 5;
        Some(0x801d_41cc)
    } else {
        c.gpr[7] = mode;
        c.gpr[9] = mask;
        c.gpr[31] = 0;
        c.gpr[30] = u32::MAX;
        c.gpr[29] = 0;
        c.gpr[12] = word(m, list).unwrap();
        c.gpr[11] = zeros >> 5;
        Some(0x801d_40f8)
    }
}

pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let block = Candidate::read(m, c.gpr[12])?;
    let aligned = block.start.wrapping_add(c.gpr[5]).wrapping_sub(1) & c.gpr[9];
    let need = c.gpr[4].wrapping_add(aligned.wrapping_sub(block.start));
    c.gpr[8] = block.start;
    c.gpr[10] = block.size;
    c.gpr[7] = aligned;
    c.gpr[0] = need;
    compare(c, block.size.cmp(&need));
    Some(if block.size < need {
        0x801d_40f4
    } else {
        c.pc + 36
    })
}

pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let block = Candidate::read(m, c.gpr[11])?;
    let aligned = block.limit().wrapping_sub(c.gpr[4]) & c.gpr[8];
    let room = aligned.wrapping_sub(block.start);
    c.gpr[9] = block.size;
    c.gpr[7] = block.start;
    c.gpr[30] = aligned;
    c.gpr[0] = room;
    compare(c, (room as i32).cmp(&0));
    Some(if (room as i32) < 0 {
        0x801d_41c8
    } else {
        c.pc + 28
    })
}

pub(super) fn better<const TAIL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (saved, size, skip) = if TAIL {
        (31, 9, 0x801d_41c8)
    } else {
        (30, 10, 0x801d_40f4)
    };
    let order = c.gpr[saved].cmp(&c.gpr[size]);
    compare(c, order);
    Some(if order.is_gt() { c.pc + 8 } else { skip })
}

pub(super) fn choose<const TAIL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (fast, done) = if TAIL {
        c.gpr[12] = c.gpr[11];
        c.gpr[31] = c.gpr[9];
        c.gpr[5] = c.gpr[30];
        (c.gpr[10], 0x801d_41d4)
    } else {
        c.gpr[31] = c.gpr[12];
        c.gpr[30] = c.gpr[10];
        c.gpr[29] = c.gpr[7];
        (c.gpr[11], 0x801d_4100)
    };
    compare(c, (fast as i32).cmp(&0));
    Some(if fast != 0 { done } else { c.pc + 20 })
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[12].wrapping_add(12))?;
    c.gpr[12] = next;
    compare(c, (next as i32).cmp(&0));
    Some(if next != 0 { 0x801d_40ac } else { c.pc + 12 })
}

pub(super) fn split<const TAIL: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if TAIL {
        c.gpr[4] = c.gpr[12];
    } else {
        c.gpr[4] = c.gpr[31];
        c.gpr[5] = c.gpr[29];
    }
    c.gpr[7] = u32::from(TAIL);
    call(c, 0x801d_3e30, c.pc + if TAIL { 12 } else { 16 })
}

pub(super) fn total(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = c.gpr[3].wrapping_add(FLAGS);
    m.ram(flags, 4)?;
    save::<16, 30>(c, m)?;
    c.gpr[31] = 0;
    c.gpr[30] = c.gpr[3];
    flag(c, word(m, flags).unwrap() & 4, 0x801d_4810)
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[30].wrapping_add(LIST))?;
    Some(0x801d_4824)
}

pub(super) fn sum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[3];
    let size = word(m, node.wrapping_add(4))?;
    let next = word(m, node.wrapping_add(12))?;
    c.gpr[0] = size;
    c.gpr[3] = next;
    c.gpr[31] = c.gpr[31].wrapping_add(size);
    compare(c, (next as i32).cmp(&0));
    Some(if next != 0 { c.pc } else { c.pc + 20 })
}

pub(super) fn maximum(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = c.gpr[3].wrapping_add(FLAGS);
    m.ram(flags, 4)?;
    save::<32, 29>(c, m)?;
    let value = c.gpr[4] as i32;
    // The arithmetic shift sets carry when a negative value loses a set bit.
    let carry = value < 0 && value != i32::MIN;
    c.xer = (c.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    c.gpr[5] = (value >> 31) as u32;
    c.gpr[31] = value.unsigned_abs();
    c.gpr[30] = c.gpr[3];
    flag(c, word(m, flags).unwrap() & 4, 0x801d_489c)
}

pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = word(m, c.gpr[30].wrapping_add(LIST))?;
    c.gpr[0] = c.gpr[31].wrapping_sub(1);
    c.gpr[4] = !c.gpr[0];
    c.gpr[6] = first;
    c.gpr[29] = 0;
    c.gpr[7] = u32::MAX;
    Some(0x801d_48fc)
}

pub(super) fn capacity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let block = Candidate::read(m, c.gpr[6])?;
    let aligned = block.start.wrapping_add(c.gpr[31]).wrapping_sub(1) & c.gpr[4];
    let limit = block.limit();
    c.gpr[5] = block.start;
    c.gpr[0] = limit;
    c.gpr[3] = aligned;
    compare(c, aligned.cmp(&limit));
    Some(if aligned < limit {
        c.pc + 32
    } else {
        0x801d_48f8
    })
}

pub(super) fn compare_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let usable = c.gpr[0].wrapping_sub(c.gpr[3]);
    c.gpr[0] = usable;
    c.gpr[3] = c.gpr[3].wrapping_sub(c.gpr[5]);
    compare(c, c.gpr[29].cmp(&usable));
    Some(if c.gpr[29] < usable {
        0x801d_48f0
    } else {
        c.pc + 16
    })
}

pub(super) fn best(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[6].wrapping_add(12))?;
    c.gpr[29] = c.gpr[0];
    c.gpr[7] = c.gpr[3];
    c.gpr[6] = next;
    compare(c, (next as i32).cmp(&0));
    Some(if next != 0 { 0x801d_48b4 } else { c.pc + 20 })
}
