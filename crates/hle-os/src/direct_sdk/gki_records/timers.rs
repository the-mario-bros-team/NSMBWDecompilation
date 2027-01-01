//! GKI timer arrays and lists of relative deadlines.
use super::*;

mod native;
mod tasks;

// Partial mappings still use the exact field width of the incoming block.
pub(in crate::direct_sdk) fn first_link(m: &Mem, q: u32) -> Option<u32> {
    native::list(m, q, |_| {})
        .map(|l| l.first)
        .or_else(|| word(m, q))
}
pub(in crate::direct_sdk) fn ticks(m: &Mem, node: u32) -> Option<u32> {
    native::entry(m, node, |_| {})
        .map(|e| e.ticks)
        .or_else(|| word(m, node.wrapping_add(12)))
}
pub(in crate::direct_sdk) fn event(m: &Mem, node: u32) -> Option<u16> {
    native::entry(m, node, |_| {})
        .map(|e| e.event)
        .or_else(|| half(m, node.wrapping_add(20)))
}
pub(in crate::direct_sdk) fn schedule(
    m: &mut Mem,
    node: u32,
    event: u16,
    delay: u32,
) -> Option<()> {
    let code = node.wrapping_add(20);
    let time = node.wrapping_add(12);
    m.ram(code, 2)?;
    m.ram(time, 4)?;
    let (event, delay) = native::entry(m, node, |e| {
        e.event = event;
        e.ticks = delay;
    })
    .map(|e| (e.event, e.ticks))
    .unwrap_or((event, delay));
    m.write_u16(code, event).unwrap();
    m.write_u32(time, delay).unwrap();
    Some(())
}

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    tasks::init(m)?;
    c.gpr[3] = GKI + HIGH;
    c.gpr[0] = 0;
    Some(c.pc + 128)
}
pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    tasks::finish(m, c.gpr[3], c.gpr[0])?;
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
    m.ram(c.gpr[1], 24)?;
    let base = tasks::stop(m, c.gpr[3] as u8)?;
    c.gpr[4] = GKI;
    c.gpr[3] = base;
    c.gpr[5] = 0;
    pop::<16, 31>(c, m)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let init = native::init(m, list)?;
    m.write_u32(list, init.first).unwrap();
    m.write_u32(list + 4, init.last).unwrap();
    m.write_u32(list + 8, init.total).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn valid(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let delay = ticks(m, c.gpr[4])? as i32;
    c.gpr[5] = delay as u32;
    branch(c, delay.cmp(&0), delay < 0, c.lr & !3, 12)
}
pub(super) fn position(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let total = native::list(m, c.gpr[3], |_| {})
        .map(|q| q.total)
        .or_else(|| word(m, c.gpr[3].wrapping_add(8)))?;
    c.gpr[0] = total;
    let order = (c.gpr[5] as i32).cmp(&(total as i32));
    branch(c, order, order.is_lt(), 0x801f_8338, 12)
}
pub(super) fn head<const PC: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = first_link(m, c.gpr[3])?;
    c.gpr[0] = addr;
    branch(c, (addr as i32).cmp(&0), addr != 0, PC, 12)
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    set_end::<0>(m, c.gpr[3], c.gpr[4])?;
    Some(0x801f_8314)
}
pub(super) fn tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = endpoint_value::<4>(m, c.gpr[3])?;
    c.gpr[5] = addr;
    branch(c, (addr as i32).cmp(&0), addr == 0, 0x801f_830c, 12)
}
// A stale endpoint, an alias or a short mapping can make an earlier
// store change a later load. Preserve that order on the scalar path.
pub(super) fn append<const LINK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[4];
    if let Some((q, e, tail)) = native::insert::<false>(m, list, node, LINK.then_some(c.gpr[5])) {
        if LINK {
            m.write_u32(c.gpr[5], tail.next).unwrap();
            m.write_u32(node + 4, e.prev).unwrap();
        }
        m.write_u32(node, e.next).unwrap();
        m.write_u32(list + 4, q.last).unwrap();
        m.write_u32(node + 12, e.ticks).unwrap();
        m.write_u32(list + 8, q.total).unwrap();
        c.gpr[0] = e.ticks;
        c.gpr[5] = q.total;
    } else {
        m.ram(list.wrapping_add(4), 8)?;
        m.ram(node, 16)?;
        if LINK {
            store(m, c.gpr[5], node)?;
            let tail = word(m, list.wrapping_add(4)).unwrap();
            m.write_u32(node + 4, tail).unwrap();
        }
        m.write_u32(node, 0).unwrap();
        m.write_u32(list.wrapping_add(4), node).unwrap();
        let total = word(m, list.wrapping_add(8)).unwrap();
        let requested = word(m, node + 12).unwrap();
        let delta = requested.wrapping_sub(total);
        m.write_u32(node + 12, delta).unwrap();
        m.write_u32(list.wrapping_add(8), requested).unwrap();
        c.gpr[0] = delta;
        c.gpr[5] = requested;
    }
    Some(0x801f_83b0)
}
pub(super) fn cursor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[6] = first_link(m, c.gpr[3])?;
    Some(0x801f_8358)
}
pub(super) fn due(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let current = ticks(m, c.gpr[6])?;
    let requested = ticks(m, c.gpr[4])?;
    c.gpr[5] = current;
    c.gpr[0] = requested;
    let order = (requested as i32).cmp(&(current as i32));
    branch(c, order, order.is_gt(), 0x801f_8340, 16)
}
pub(super) fn front(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = first_link(m, c.gpr[3])?;
    c.gpr[0] = head;
    let cursor = c.gpr[6];
    branch(c, cursor.cmp(&head), cursor != head, 0x801f_8388, 12)
}
pub(super) fn prepend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[4];
    if let Some((q, e, head)) = native::insert::<true>(m, list, node, Some(c.gpr[0])) {
        m.write_u32(node, e.next).unwrap();
        m.write_u32(e.next + 4, head.prev).unwrap();
        m.write_u32(list, q.first).unwrap();
        c.gpr[5] = e.next;
        return Some(0x801f_83a0);
    }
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
    let delay = ticks(m, c.gpr[4])?;
    let offset = c.gpr[6].wrapping_add(12);
    m.ram(c.gpr[4].wrapping_add(22), 1)?;
    let value = native::change::<false>(m, c.gpr[6], delay)
        .map(|(_, ticks)| ticks)
        .or_else(|| word(m, offset).map(|t| t.wrapping_sub(delay)))?;
    m.write_u32(offset, value).unwrap();
    c.gpr[3] = delay;
    active(c, m)
}
pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = native::entry(m, c.gpr[4], |e| e.active = 1).map_or(1, |e| e.active);
    put(m, c.gpr[4].wrapping_add(22), u32::from(active))?;
    c.gpr[0] = 1;
    Some(c.lr & !3)
}
pub(super) fn present(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[4] as i32;
    branch(c, ptr.cmp(&0), ptr == 0, c.lr & !3, 8)
}
pub(super) fn linked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = native::entry(m, c.gpr[4], |_| {})
        .map(|e| u32::from(e.active))
        .or_else(|| byte(m, c.gpr[4].wrapping_add(22)))?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, c.lr & !3, 12)
}
pub(super) fn successor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = native::entry(m, c.gpr[4], |_| {})
        .map(|e| e.next)
        .or_else(|| word(m, c.gpr[4]))?;
    c.gpr[6] = next;
    branch(c, (next as i32).cmp(&0), next == 0, 0x801f_8404, 12)
}
pub(super) fn transfer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[6].wrapping_add(12);
    let removed = ticks(m, c.gpr[4])?;
    let (delay, sum) = native::change::<true>(m, c.gpr[6], removed)
        .or_else(|| word(m, addr).map(|t| (t, t.wrapping_add(removed))))?;
    m.write_u32(addr, sum).unwrap();
    c.gpr[5] = delay;
    c.gpr[0] = sum;
    Some(0x801f_8414)
}
pub(super) fn reduce(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let delay = ticks(m, c.gpr[4])?;
    let slot = c.gpr[3].wrapping_add(8);
    let first = first_link(m, c.gpr[3])?;
    let total = native::reduce(m, c.gpr[3], delay)
        .or_else(|| word(m, slot).map(|t| t.wrapping_sub(delay)))?;
    m.write_u32(slot, total).unwrap();
    c.gpr[5] = delay;
    c.gpr[0] = first;
    branch(c, first.cmp(&c.gpr[4]), first != c.gpr[4], 0x801f_8450, 28)
}
fn endpoint_value<const OFFSET: u32>(m: &Mem, q: u32) -> Option<u32> {
    native::list(m, q, |_| {})
        .map(|l| if OFFSET == 0 { l.first } else { l.last })
        .or_else(|| word(m, q.wrapping_add(OFFSET)))
}
fn set_end<const OFFSET: u32>(m: &mut Mem, q: u32, value: u32) -> Option<()> {
    native::list(m, q, |l| {
        if OFFSET == 0 {
            l.first = value
        } else {
            l.last = value
        }
    });
    store(m, q.wrapping_add(OFFSET), value)
}
pub(super) fn endpoint<const OFFSET: u32, const PC: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = endpoint_value::<OFFSET>(m, c.gpr[3])?;
    c.gpr[0] = ptr;
    branch(c, ptr.cmp(&c.gpr[4]), ptr != c.gpr[4], PC, 12)
}
pub(super) fn move_end<const OFFSET: u32, const PC: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = native::entry(m, c.gpr[4], |_| {})
        .map(|e| if OFFSET == 0 { e.next } else { e.prev })
        .or_else(|| word(m, c.gpr[4].wrapping_add(OFFSET)))?;
    set_end::<OFFSET>(m, c.gpr[3], ptr)?;
    c.gpr[5] = ptr;
    branch(c, (ptr as i32).cmp(&0), ptr == 0, PC, 16)
}
pub(super) fn detach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[3].wrapping_add(4);
    let dest = c.gpr[5].wrapping_add(4);
    let tail = after_store(m, field, dest, 0)?;
    native::entry(m, c.gpr[5], |e| e.prev = 0);
    m.write_u32(dest, 0).unwrap();
    c.gpr[0] = tail;
    branch(c, tail.cmp(&c.gpr[4]), tail != c.gpr[4], 0x801f_84c8, 20)
}
pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    set_end::<4>(m, c.gpr[3], 0)?;
    c.gpr[0] = 0;
    Some(0x801f_84c8)
}
pub(super) fn truncate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    native::entry(m, c.gpr[5], |e| e.next = 0);
    store(m, c.gpr[5], 0)?;
    c.gpr[0] = 0;
    Some(0x801f_84c8)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[4];
    let e = native::reset(m, node)?;
    m.write_u32(node + 4, e.prev).unwrap();
    m.write_u32(node, e.next).unwrap();
    m.write_u32(node + 12, e.ticks).unwrap();
    m.write_u8(node + 22, e.active).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = e.ticks;
    Some(c.lr & !3)
}
