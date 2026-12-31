//! GKI queue links point to block headers, while queue endpoints point to data.
use super::*;
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = c.gpr[3];
    m.ram(q, 10)?;
    m.write_u32(q + 4, 0).unwrap();
    m.write_u32(q, 0).unwrap();
    m.write_u16(q + 8, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn align(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_sub(8);
    let odd = c.gpr[3] & 1;
    c.gpr[0] = odd;
    branch(c, odd.cmp(&0), odd == 0, 0x801f_73c4, 12)
}
pub(super) fn owner<const R: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pool = byte(m, c.gpr[R].wrapping_add(4))?;
    c.gpr[0] = pool;
    branch(c, pool.cmp(&9), pool >= 9, TARGET, 12)
}
pub(super) fn size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[0] & 255) * 16;
    c.gpr[3] = half(m, CONTROL + offset - 0x766c)?.into();
    c.gpr[0] = offset;
    Some(c.lr & !3)
}
pub(super) fn enqueue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let block = c.gpr[4].wrapping_sub(8);
    c.gpr[0] = block & 1;
    c.gpr[31] = block;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    branch(c, (block & 1).cmp(&0), block & 1 == 0, 0x801f_76a4, 44)
}
pub(super) fn length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = CONTROL - 84 + (c.gpr[0] & 255) * 16;
    c.gpr[0] = half(m, table - 0x7618)?.into();
    c.gpr[3] = table;
    Some(0x801f_76d0)
}
pub(super) fn check_end(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(c.gpr[0]);
    let odd = c.gpr[4] & 1;
    c.gpr[0] = odd;
    branch(c, odd.cmp(&0), odd == 0, 0x801f_76e4, 12)
}
pub(super) fn trailer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[4])?;
    let bad = u32::from(v != MARKER);
    c.gpr[3] = MARKER.wrapping_sub(v);
    c.gpr[4] = v;
    c.gpr[0] = bad;
    branch(c, bad.cmp(&0), bad == 0, 0x801f_7724, 36)
}
pub(super) fn available(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[31].wrapping_add(6))?;
    c.gpr[0] = state;
    branch(c, state.cmp(&1), state == 1, 0x801f_774c, 12)
}
pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = word(m, c.gpr[29])?;
    c.gpr[0] = first;
    branch(c, (first as i32).cmp(&0), first == 0, 0x801f_7768, 12)
}
pub(super) fn append(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tail = word(m, c.gpr[29].wrapping_add(4))?;
    store(m, tail.wrapping_sub(8), c.gpr[31])?;
    c.gpr[3] = tail;
    Some(0x801f_776c)
}
struct QueueUpdate {
    base: u32,
    block: u32,
    count: u32,
}
impl QueueUpdate {
    fn read(m: &Mem, base: u32, block: u32) -> Option<Self> {
        m.ram(base, 10)?;
        m.ram(block, 7)?;
        Some(Self {
            base,
            block,
            count: half(m, base + 8)?.into(),
        })
    }
    fn finish(&self, m: &mut Mem, count: u32, state: u8) {
        m.write_u16(self.base + 8, count as u16).unwrap();
        m.write_u32(self.block, 0).unwrap();
        m.write_u8(self.block + 6, state).unwrap();
    }
}
pub(super) fn publish<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = QueueUpdate::read(m, c.gpr[29], c.gpr[31])?;
    if FIRST {
        m.write_u32(q.base, c.gpr[30]).unwrap();
    }
    m.write_u32(q.base + 4, c.gpr[30]).unwrap();
    q.finish(m, q.count + 1, 2);
    c.gpr[4] = q.count + 1;
    c.gpr[3] = 0;
    c.gpr[0] = 2;
    call(c, ENABLE, c.pc + if FIRST { 40 } else { 36 })
}
pub(super) fn dequeue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    call(c, DISABLE, c.pc + 28)
}
pub(super) fn null(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let q = c.gpr[30] as i32;
    branch(c, q.cmp(&0), q == 0, 0x801f_7920, 8)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = half(m, c.gpr[30].wrapping_add(8))? as u32;
    c.gpr[0] = n;
    branch(c, n.cmp(&0), n != 0, 0x801f_792c, 12)
}
pub(super) fn empty(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x801f_7978)
}
pub(super) fn inspect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let data = word(m, c.gpr[30])?;
    let next = word(m, data.wrapping_sub(8))?;
    c.gpr[31] = data;
    c.gpr[3] = next;
    branch(c, (next as i32).cmp(&0), next == 0, 0x801f_7948, 16)
}
pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = c.gpr[3].wrapping_add(8);
    store(m, c.gpr[30], next)?;
    c.gpr[0] = next;
    Some(0x801f_7954)
}
pub(super) fn take<const LAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = QueueUpdate::read(m, c.gpr[30], c.gpr[31].wrapping_sub(8))?;
    if LAST {
        m.write_u32(q.base, 0).unwrap();
        m.write_u32(q.base + 4, 0).unwrap();
    }
    let n = q.count.wrapping_sub(1);
    q.finish(m, n, 1);
    c.gpr[4] = n;
    c.gpr[3] = 0;
    c.gpr[0] = 1;
    call(c, ENABLE, c.pc + if LAST { 44 } else { 32 })
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let data = c.gpr[31];
    let pc = pop::<16, 30>(c, m)?;
    c.gpr[3] = data;
    Some(pc)
}
pub(super) fn is_empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = half(m, c.gpr[3].wrapping_add(8))? as u32;
    c.gpr[0] = n.leading_zeros();
    c.gpr[3] = u32::from(n == 0);
    Some(c.lr & !3)
}
