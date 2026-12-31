//! Task startup, mailbox dispatch and timer delivery.
use super::*;

const ALARM: u32 = 0x1620;
const TASK: u32 = HIGH + 0x1650;
const PENDING: u32 = 0x5d64;
const TICK: u32 = 0x4af0;
const LAST: u32 = 0x4aec;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4af4);
    m.ram(flag, 4)?;
    push::<16, 31>(c, m)?;
    m.write_u32(flag, 0).unwrap();
    c.gpr[0] = 0;
    call(c, 0x801f_84f0, c.pc + 28)
}
pub(super) fn transport(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = c.gpr[13].wrapping_sub(0x4b00);
    let context = c.gpr[13].wrapping_sub(0x5d70);
    m.ram(table, 8)?;
    m.write_u32(table, 0x802f_6d30).unwrap();
    m.write_u32(table + 4, context).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = context;
    call(c, 0x801f_9b70, c.pc + 28)
}
pub(super) fn waiting(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[13].wrapping_sub(0x5db8))? as i32;
    c.gpr[0] = value as u32;
    branch(c, value.cmp(&0), value != 0, 0x801f_9e54, 12)
}
pub(super) fn alarm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = HIGH;
    c.gpr[3] = HIGH + ALARM;
    call(c, 0x801a_b2e0, c.pc + 12)
}
pub(super) fn schedule(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bus = word(m, 0x8000_00f8)?;
    let product = ((u64::from(bus >> 2) * 0x1062_4dd3) >> 32) as u32;
    c.gpr[5] = c.gpr[3];
    c.gpr[9] = 0x801f_9df0;
    c.gpr[0] = product;
    c.gpr[6] = c.gpr[4];
    c.gpr[3] = c.gpr[31].wrapping_add(ALARM);
    c.gpr[7] = 0;
    c.gpr[8] = (product >> 5) & !1;
    call(c, 0x801a_b5b0, c.pc + 56)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pc = pop::<16, 31>(c, m)?;
    c.gpr[3] = 0;
    Some(pc)
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = c.gpr[13].wrapping_sub(0x5d68);
    let ticks = c.gpr[13].wrapping_sub(TICK);
    m.ram(flags, 8)?;
    m.ram(ticks, 8)?;
    push::<16, 32>(c, m)?;
    m.write_u8(flags, 1).unwrap();
    m.write_u32(flags + 4, 1).unwrap();
    m.write_u32(ticks, 0).unwrap();
    m.write_u32(ticks + 4, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = 1;
    call(c, 0x8020_b91c, c.pc + 40)
}
pub(super) fn clock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0;
    call(c, 0x801b_5f80, c.pc + 8)
}
pub(super) fn tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(TICK);
    let old = word(m, addr)?;
    let next = old.wrapping_add(1);
    m.write_u32(addr, next).unwrap();
    c.gpr[3] = old;
    c.gpr[0] = next;
    call(c, 0x801f_8760, c.pc + 16)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[13].wrapping_sub(PENDING))? as i32;
    c.gpr[0] = flag as u32;
    branch(c, flag.cmp(&0), flag == 0, 0x801f_9fec, 12)
}
pub(super) fn consume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(PENDING);
    m.ram(addr.wrapping_sub(4), 1)?;
    store(m, addr, 0)?;
    m.write_u8(addr.wrapping_sub(4), 1).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = 1;
    Some(0x801f_a000)
}
struct Ticks {
    previous: u32,
    current: u32,
}
pub(super) fn deadline(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ticks = Ticks {
        previous: word(m, c.gpr[13].wrapping_sub(LAST))?,
        current: word(m, c.gpr[13].wrapping_sub(TICK))?,
    };
    let deadline = ticks.previous.wrapping_add(500);
    c.gpr[3] = ticks.previous;
    c.gpr[31] = 5;
    c.gpr[4] = ticks.current;
    c.gpr[0] = deadline;
    branch(
        c,
        ticks.current.cmp(&deadline),
        ticks.current <= deadline,
        0x801f_a024,
        24,
    )
}
pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(LAST), c.gpr[4])?;
    c.gpr[31] |= 0x30;
    state(c, m)
}
pub(super) fn state(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = HIGH;
    c.gpr[29] = TASK;
    Some(0x801f_a2f4)
}
pub(super) fn primary(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[31] & 1;
    c.gpr[0] = flag;
    c.gpr[30] = 1;
    branch(c, flag.cmp(&0), flag == 0, 0x801f_a138, 12)
}
pub(super) fn message(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = u32::from(half(m, c.gpr[3])?);
    let kind = code & 0xff00;
    c.gpr[0] = code;
    c.gpr[30] = 0;
    c.gpr[28] = kind;
    branch(c, kind.cmp(&0x1100), kind == 0x1100, 0x801f_a078, 20)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[3] as i32;
    c.gpr[27] = ptr as u32;
    branch(c, ptr.cmp(&0), ptr != 0, 0x801f_a040, 12)
}
pub(super) fn test<const MASK: u32, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let flag = c.gpr[31] & MASK;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), (flag == 0) == ZERO, TARGET, 8)
}
pub(super) fn update(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(64);
    c.gpr[4] = 1;
    call(c, 0x801f_8240, c.pc + 12)
}
pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[31] & !16;
    c.gpr[31] = c.gpr[0] & 0xffff;
    Some(0x801f_a29c)
}
pub(super) fn remove(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28];
    c.gpr[3] = c.gpr[29].wrapping_add(64);
    c.gpr[30] = 0;
    call(c, REMOVE, c.pc + 16)
}
pub(super) fn event(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = half(m, c.gpr[28].wrapping_add(20))?;
    c.gpr[0] = id.into();
    branch(c, id.cmp(&10), id == 10, 0x801f_a204, 12)
}
pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[29].wrapping_add(64))? as i32;
    c.gpr[28] = ptr as u32;
    branch(c, ptr.cmp(&0), ptr == 0, 0x801f_a2b4, 12)
}
pub(super) fn expired(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let time = word(m, c.gpr[28].wrapping_add(12))? as i32;
    c.gpr[0] = time as u32;
    branch(c, time.cmp(&0), time == 0, 0x801f_a158, 12)
}
pub(super) fn dispatch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0;
    call(c, 0x801f_a730, c.pc + 8)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[31] & !32;
    c.gpr[31] = c.gpr[0] & 0xffff;
    call(c, 0x801f_a81c, c.pc + 12)
}
pub(super) fn exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(PENDING), 1)?;
    c.gpr[0] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, c.pc + 16)
}
pub(super) fn restart(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = TASK;
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = TASK + 64;
    call(c, REMOVE, c.pc + 60)
}
struct Timer {
    event: u16,
    delay: u32,
}
pub(super) fn add(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[28];
    let timer = Timer {
        event: c.gpr[29] as u16,
        delay: c.gpr[30],
    };
    let event = node.wrapping_add(20);
    let delay = node.wrapping_add(12);
    m.ram(event, 2)?;
    m.ram(delay, 4)?;
    m.write_u16(event, timer.event).unwrap();
    m.write_u32(delay, timer.delay).unwrap();
    c.gpr[4] = node;
    c.gpr[3] = c.gpr[31].wrapping_add(64);
    call(c, 0x801f_82d0, c.pc + 20)
}
pub(super) fn stop(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = TASK;
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = TASK + 64;
    Some(REMOVE)
}
