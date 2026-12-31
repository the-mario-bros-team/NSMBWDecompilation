//! IPC interrupt acknowledgements, request queue and client startup.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 1;
    call(c, READ, c.pc + 36)
}

pub(super) fn mask<const MASK: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[3] & MASK;
    c.gpr[0] = status;
    branch(c, status.cmp(&MASK), status != MASK, TARGET, 12)
}

pub(super) fn reply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[31];
    call(c, 0x8022_43c0, c.pc + 12)
}

pub(super) fn ack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x5d18);
    // Once the interrupt is acknowledged, the credit read must succeed.
    m.ram(addr, 4)?;
    m.write_u32(0xcd00_0030, IRQ).ok()?;
    let pending = word(m, addr).unwrap();
    c.gpr[3] = 0xcd00_0000;
    c.gpr[0] = IRQ;
    c.gpr[31] = pending;
    branch(
        c,
        (pending as i32).cmp(&1),
        pending as i32 >= 1,
        0x8022_46ac,
        24,
    )
}

pub(super) fn credit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[31].wrapping_add(1);
    store(m, c.gpr[13].wrapping_sub(0x5d18), v)?;
    c.gpr[31] = v;
    call(c, 0x8022_6400, c.pc + 12)
}

pub(super) fn empty(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[31] as i32;
    branch(c, n.cmp(&0), n <= 0, 0x8022_47b4, 8)
}

pub(super) fn counts(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let read = word(m, RING)?;
    let written = word(m, RING + 4)?;
    c.gpr[4] = read;
    c.gpr[3] = RING;
    c.gpr[0] = written;
    branch(c, written.cmp(&read), written >= read, 0x8022_4714, 24)
}

pub(super) fn same(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let equal = u32::from(c.gpr[0] == c.gpr[4]);
    c.gpr[0] = equal;
    branch(c, equal.cmp(&0), equal != 0, 0x8022_47b4, 20)
}

pub(super) fn front(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = word(m, RING + 8)? << 2;
    let p = RING.wrapping_add(off);
    let request = word(m, p.wrapping_add(16))?;
    c.gpr[3] = p;
    c.gpr[0] = off;
    c.gpr[4] = request;
    branch(c, (request as i32).cmp(&0), request == 0, 0x8022_47b4, 32)
}

pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[4].wrapping_add(40))?;
    c.gpr[0] = flag;
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x8022_4760, 12)
}

pub(super) fn message(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] ^= 0x8000_0000;
    c.gpr[3] = 0;
    call(c, WRITE, c.pc + 12)
}

struct QueueHead {
    credits: u32,
    consumed: u32,
    index: u32,
}

pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[13].wrapping_sub(0x5d18);
    let head = QueueHead {
        credits: word(m, field)?,
        consumed: word(m, RING)?,
        index: word(m, RING + 8)?,
    };
    let index = head.index.wrapping_add(1) & 15;
    let left = head.credits.wrapping_sub(1);
    m.write_u32(RING, head.consumed.wrapping_add(1)).unwrap();
    m.write_u32(RING + 8, index).unwrap();
    m.write_u32(field, left).unwrap();
    c.gpr[7] = 0x803e_0000;
    c.gpr[3] = 1;
    c.gpr[6] = RING;
    c.gpr[4] = index;
    c.gpr[5] = head.index;
    c.gpr[0] = left;
    call(c, READ, c.pc + 56)
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let field = c.gpr[13].wrapping_sub(0x4abc);
    m.ram(sp, 40)?;
    m.ram(field, 4)?;
    // The ready word is sampled between saving LR and saving r31..r29.
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    let flag = word(m, field).unwrap();
    for r in (29..32).rev() {
        m.write_u32(top - 4 * (32 - r) as u32, c.gpr[r]).unwrap();
    }
    c.gpr[1] = sp;
    c.gpr[0] = flag;
    c.gpr[30] = 0;
    branch(c, (flag as i32).cmp(&0), flag != 0, 0x8022_4870, 40)
}

pub(super) fn set(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4abc), 1)?;
    c.gpr[0] = 1;
    call(c, 0x8022_42a0, c.pc + 12)
}

pub(super) fn arena(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[3];
    c.gpr[31] = c.gpr[3].wrapping_add(4096);
    call(c, 0x8022_4360, c.pc + 12)
}

pub(super) fn fits(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (end, limit) = (c.gpr[31], c.gpr[3]);
    branch(c, end.cmp(&limit), end <= limit, 0x8022_4824, 8)
}

pub(super) fn heap(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 4096;
    call(c, 0x8022_5d80, c.pc + 12)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x5d14), c.gpr[3])?;
    c.gpr[3] = c.gpr[31];
    call(c, 0x8022_4380, c.pc + 12)
}

pub(super) fn handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x8022_4620;
    c.gpr[3] = 27;
    call(c, 0x801b_11b0, c.pc + 16)
}

pub(super) fn unmask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 16;
    call(c, 0x801b_1590, c.pc + 8)
}

pub(super) fn enable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[4] = 56;
    call(c, WRITE, c.pc + 12)
}

pub(super) fn profile(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x803d_9ed0;
    call(c, 0x801a_b2e0, c.pc + 12)
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = c.gpr[30];
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = status;
    Some(next)
}
