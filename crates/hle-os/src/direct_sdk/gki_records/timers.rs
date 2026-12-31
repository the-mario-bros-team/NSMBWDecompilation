//! GKI timer arrays and lists of relative deadlines.
use super::*;

fn clear_words(m: &mut Mem, base: u32, start: u32, end: u32, v: u32) -> Option<()> {
    let addr = |i: u32| {
        base.wrapping_sub(0x77c0)
            .wrapping_add((i % 5) * 32 + (i / 5) * 4)
    };
    for i in start..end {
        m.ram(addr(i), 4)?;
    }
    for i in start..end {
        m.write_u32(addr(i), v).unwrap();
    }
    Some(())
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = GKI + HIGH;
    m.ram(base - 0x77c8, 168)?;
    m.write_u32(base - 0x77c8, 0).unwrap();
    m.write_u32(base - 0x77c4, 0).unwrap();
    clear_words(m, base, 0, 26, 0).unwrap();
    c.gpr[3] = base;
    c.gpr[0] = 0;
    Some(c.pc + 128)
}
pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    clear_words(m, c.gpr[3], 26, 40, c.gpr[0])?;
    Some(c.lr & !3)
}
pub(super) fn stop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801f_8720, c.pc + 24)
}
pub(super) fn index<const INDEX: i32, const PC: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[31] as i32;
    branch(c, i.cmp(&INDEX), i == INDEX, PC, 8)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = GKI + HIGH + (c.gpr[3] & 255) * 4;
    m.ram(c.gpr[1], 24)?;
    m.ram(base - 0x7760, 36)?;
    m.write_u32(base - 0x7740, 0).unwrap();
    m.write_u32(base - 0x7760, 0).unwrap();
    c.gpr[4] = GKI;
    c.gpr[3] = base;
    c.gpr[5] = 0;
    pop::<16, 31>(c, m)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    m.ram(list, 12)?;
    for offset in [0, 4, 8] {
        m.write_u32(list + offset, 0).unwrap();
    }
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn valid(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let delay = word(m, c.gpr[4].wrapping_add(12))? as i32;
    c.gpr[5] = delay as u32;
    branch(c, delay.cmp(&0), delay < 0, c.lr & !3, 12)
}
pub(super) fn position(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let total = word(m, c.gpr[3].wrapping_add(8))?;
    c.gpr[0] = total;
    let order = (c.gpr[5] as i32).cmp(&(total as i32));
    branch(c, order, order.is_lt(), 0x801f_8338, 12)
}
pub(super) fn head<const PC: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[3])?;
    c.gpr[0] = addr;
    branch(c, (addr as i32).cmp(&0), addr != 0, PC, 12)
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], c.gpr[4])?;
    Some(0x801f_8314)
}
pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = word(m, c.gpr[3].wrapping_add(4))?;
    c.gpr[5] = addr;
    branch(c, (addr as i32).cmp(&0), addr == 0, 0x801f_830c, 12)
}
struct Deadlines {
    total: u32,
    requested: u32,
}
pub(super) fn append<const LINK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[4];
    m.ram(list.wrapping_add(4), 8)?;
    m.ram(node, 16)?;
    if LINK {
        store(m, c.gpr[5], node)?;
        let tail = word(m, list.wrapping_add(4)).unwrap();
        m.write_u32(node + 4, tail).unwrap();
    }
    m.write_u32(node, 0).unwrap();
    m.write_u32(list.wrapping_add(4), node).unwrap();
    let d = Deadlines {
        total: word(m, list.wrapping_add(8)).unwrap(),
        requested: word(m, node + 12).unwrap(),
    };
    let delta = d.requested.wrapping_sub(d.total);
    m.write_u32(node + 12, delta).unwrap();
    m.write_u32(list.wrapping_add(8), d.requested).unwrap();
    c.gpr[0] = delta;
    c.gpr[5] = d.requested;
    Some(0x801f_83b0)
}
pub(super) fn cursor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[6] = word(m, c.gpr[3])?;
    Some(0x801f_8358)
}
pub(super) fn due(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let current = word(m, c.gpr[6].wrapping_add(12))?;
    let requested = word(m, c.gpr[4].wrapping_add(12))?;
    c.gpr[5] = current;
    c.gpr[0] = requested;
    let order = (requested as i32).cmp(&(current as i32));
    branch(c, order, order.is_gt(), 0x801f_8340, 16)
}
pub(super) fn front(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = word(m, c.gpr[3])?;
    c.gpr[0] = head;
    let cursor = c.gpr[6];
    branch(c, cursor.cmp(&head), cursor != head, 0x801f_8388, 12)
}
pub(super) fn prepend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[4];
    let old = after_store(m, list, node, c.gpr[0])?;
    let prev = old.wrapping_add(4);
    m.ram(prev, 4)?;
    m.write_u32(node, c.gpr[0]).unwrap();
    m.write_u32(prev, node).unwrap();
    m.write_u32(list, node).unwrap();
    c.gpr[5] = old;
    Some(0x801f_83a0)
}
pub(super) fn adjust(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let delay = word(m, c.gpr[4].wrapping_add(12))?;
    let offset = c.gpr[6].wrapping_add(12);
    let value = word(m, offset)?.wrapping_sub(delay);
    m.ram(c.gpr[4].wrapping_add(22), 1)?;
    m.write_u32(offset, value).unwrap();
    c.gpr[3] = delay;
    active(c, m)
}
pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[4].wrapping_add(22), 1)?;
    c.gpr[0] = 1;
    Some(c.lr & !3)
}
pub(super) fn present(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[4] as i32;
    branch(c, ptr.cmp(&0), ptr == 0, c.lr & !3, 8)
}
pub(super) fn linked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, c.gpr[4].wrapping_add(22))?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, c.lr & !3, 12)
}
pub(super) fn successor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[4])?;
    c.gpr[6] = next;
    branch(c, (next as i32).cmp(&0), next == 0, 0x801f_8404, 12)
}
pub(super) fn transfer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[6].wrapping_add(12);
    let delay = word(m, addr)?;
    let sum = delay.wrapping_add(word(m, c.gpr[4].wrapping_add(12))?);
    m.write_u32(addr, sum).unwrap();
    c.gpr[5] = delay;
    c.gpr[0] = sum;
    Some(0x801f_8414)
}
pub(super) fn reduce(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let delay = word(m, c.gpr[4].wrapping_add(12))?;
    let slot = c.gpr[3].wrapping_add(8);
    let total = word(m, slot)?.wrapping_sub(delay);
    let first = word(m, c.gpr[3])?;
    m.write_u32(slot, total).unwrap();
    c.gpr[5] = delay;
    c.gpr[0] = first;
    branch(c, first.cmp(&c.gpr[4]), first != c.gpr[4], 0x801f_8450, 28)
}
pub(super) fn endpoint<const OFFSET: u32, const PC: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[3].wrapping_add(OFFSET))?;
    c.gpr[0] = ptr;
    branch(c, ptr.cmp(&c.gpr[4]), ptr != c.gpr[4], PC, 12)
}
pub(super) fn move_end<const OFFSET: u32, const PC: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[4].wrapping_add(OFFSET))?;
    store(m, c.gpr[3].wrapping_add(OFFSET), ptr)?;
    c.gpr[5] = ptr;
    branch(c, (ptr as i32).cmp(&0), ptr == 0, PC, 16)
}
pub(super) fn detach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[3].wrapping_add(4);
    let dest = c.gpr[5].wrapping_add(4);
    let tail = after_store(m, field, dest, 0)?;
    m.write_u32(dest, 0).unwrap();
    c.gpr[0] = tail;
    branch(c, tail.cmp(&c.gpr[4]), tail != c.gpr[4], 0x801f_84c8, 20)
}
pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(4), 0)?;
    c.gpr[0] = 0;
    Some(0x801f_84c8)
}
pub(super) fn truncate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[5], 0)?;
    c.gpr[0] = 0;
    Some(0x801f_84c8)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[4];
    m.ram(node, 23)?;
    m.write_u32(node + 4, 0).unwrap();
    m.write_u32(node, 0).unwrap();
    m.write_u32(node + 12, 0x8000_0000).unwrap();
    m.write_u8(node + 22, 0).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = 0x8000_0000;
    Some(c.lr & !3)
}
