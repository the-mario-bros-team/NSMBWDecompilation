//! Link table searches and device notifications.
use super::*;

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<288, 31>(c, m)?;
    c.gpr[31] = c.gpr[5];
    let status = c.gpr[6] as i32;
    branch(c, status.cmp(&0), status == 0, 0x801f_c404, 28)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = pop::<288, 31>(c, m)?;
    c.gpr[3] = 0;
    Some(target)
}
pub(super) fn local(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handler = word(m, DM + 80)?;
    c.gpr[4] = DM;
    c.gpr[12] = handler;
    branch(c, (handler as i32).cmp(&0), handler == 0, c.lr & !3, 20)
}
pub(super) fn dispatch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = 0;
    c.ctr = c.gpr[12];
    Some(c.ctr & !3)
}
pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[30] = c.gpr[7];
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = 18;
    call(c, ALLOC, c.pc + 40)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[29];
    c.gpr[3] = c.gpr[3].wrapping_add(11);
    call(c, COPY, c.pc + 12)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[31];
    m.ram(ptr, 11)?;
    m.write_u8(ptr + 10, c.gpr[30] as u8).unwrap();
    m.write_u16(ptr, 0x105).unwrap();
    c.gpr[0] = 0x105;
    c.gpr[3] = ptr;
    call(c, SEND, c.pc + 20)
}
pub(super) fn change(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[3].wrapping_add(10);
    m.ram(field, 1)?;
    push::<304, 29>(c, m)?;
    let status = byte(m, field).unwrap();
    c.gpr[0] = status;
    c.gpr[31] = field + 1;
    branch(c, status.cmp(&0), status == 0, 0x801f_c6c8, 40)
}
pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = HIGH;
    c.gpr[29] = 0;
    c.gpr[30] = DM;
    Some(0x801f_c63c)
}
pub(super) fn compare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = (c.gpr[29] & 255) * 11;
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[30].wrapping_add(c.gpr[0]);
    call(c, COMPARE, c.pc + 20)
}
pub(super) fn scan<const INDEX: usize, const BASE: usize, const STEP: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let count = byte(m, c.gpr[BASE].wrapping_add(77))?;
    if STEP {
        c.gpr[INDEX] = c.gpr[INDEX].wrapping_add(1);
    }
    let i = c.gpr[INDEX] & 255;
    c.gpr[0] = count;
    c.gpr[3] = i;
    branch(
        c,
        i.cmp(&count),
        i < count,
        TARGET,
        if STEP { 20 } else { 16 },
    )
}
pub(super) fn match_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = byte(m, DM + 77)?;
    let index = c.gpr[29] & 255;
    c.gpr[30] = DM;
    c.gpr[0] = index;
    c.gpr[3] = n;
    branch(c, index.cmp(&n), index != n, 0x801f_c680, 24)
}
pub(super) fn append(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[3].wrapping_mul(11);
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[30].wrapping_add(c.gpr[0]);
    call(c, COPY, c.pc + 16)
}
pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = c.gpr[30].wrapping_add(77);
    let n = byte(m, count)?;
    let slot = DM + (c.gpr[29] & 255) * 11;
    m.ram(slot + 6, 2)?;
    m.write_u8(count, (n + 1) as u8).unwrap();
    m.write_u8(slot + 6, 1).unwrap();
    m.write_u8(slot + 7, 0).unwrap();
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[0] = 0;
    c.gpr[30] = DM;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = slot;
    call(c, COPY, c.pc + 60)
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[30].wrapping_add(80))?;
    c.gpr[12] = target;
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    c.gpr[3] = 5;
    c.ctr = target;
    call(c, target & !3, c.pc + 20)
}
pub(super) fn compress(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let event = c.gpr[3] as i32;
    branch(c, event.cmp(&0), event != 0, 0x801f_cbb0, 32)
}
pub(super) fn table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, c.gpr[13].wrapping_sub(0x5da4))?;
    let count = byte(m, base.wrapping_add(1))?;
    c.gpr[3] = base;
    c.gpr[7] = 1;
    c.gpr[9] = count;
    Some(0x801f_cba0)
}
struct Entry {
    offset: u32,
    addr: u32,
    class: u32,
}
impl Entry {
    fn read(m: &Mem, base: u32, i: u32) -> Option<Self> {
        let offset = (i & 255) * 3;
        let addr = base.wrapping_add(offset);
        Some(Self {
            offset,
            addr,
            class: byte(m, addr.wrapping_add(1))?,
        })
    }
}
pub(super) fn entry<const REMOVE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (base, reg, target) = if REMOVE {
        (6, 31, 0x801f_cd08)
    } else {
        (3, 5, 0x801f_ca90)
    };
    let entry = Entry::read(m, c.gpr[base], c.gpr[7])?;
    let class = c.gpr[reg];
    if REMOVE {
        c.gpr[3] = entry.addr;
        c.gpr[5] = entry.offset;
    } else {
        c.gpr[8] = entry.addr;
    }
    c.gpr[0] = entry.class;
    branch(c, class.cmp(&entry.class), class == entry.class, target, 28)
}
pub(super) fn wildcard<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    branch(c, v.cmp(&255), v != 255, TARGET, 8)
}
pub(super) fn id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[8])?;
    c.gpr[0] = id;
    let requested = c.gpr[4];
    branch(c, requested.cmp(&id), requested != id, 0x801f_cb9c, 12)
}
pub(super) fn walk<const COUNT: usize, const STEP: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    if STEP {
        c.gpr[7] = c.gpr[7].wrapping_add(1);
    }
    let i = c.gpr[7] & 255;
    let n = c.gpr[COUNT];
    c.gpr[0] = i;
    branch(c, i.cmp(&n), i <= n, TARGET, if STEP { 16 } else { 12 })
}
pub(super) fn remove(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = c.gpr[5];
    c.gpr[26] = c.gpr[6];
    branch(c, v.cmp(&0), v != 0, 0x801f_cd64, 20)
}
pub(super) fn first(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = HIGH;
    c.gpr[27] = 0;
    c.gpr[29] = DM;
    Some(0x801f_cd54)
}
pub(super) fn search(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[27] & 255;
    c.gpr[4] = c.gpr[26];
    c.gpr[28] = c.gpr[0] * 11;
    c.gpr[3] = c.gpr[29].wrapping_add(c.gpr[28]);
    call(c, COMPARE, c.pc + 20)
}
pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let record = c.gpr[29].wrapping_add(c.gpr[28]);
    let mark = record.wrapping_add(6);
    let table = c.gpr[13].wrapping_sub(0x5da8);
    let ptr = after_byte(m, table, mark, 1)?;
    let field = ptr.wrapping_add(1);
    m.ram(field, 1)?;
    m.write_u8(mark, 1).unwrap();
    c.gpr[3] = record;
    c.gpr[0] = 1;
    c.gpr[7] = 1;
    c.gpr[6] = ptr;
    c.gpr[4] = byte(m, field).unwrap();
    Some(0x801f_cd40)
}
