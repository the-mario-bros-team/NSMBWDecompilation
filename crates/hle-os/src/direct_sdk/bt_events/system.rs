//! Connection hooks, event routing and the periodic timer list.
use super::*;
use guest_cpu::XER_CA;

const SYSTEM: u32 = HIGH + 0x16d8;
const CONFIG: u32 = 0x5d80;
const TRACE: u32 = 0x4ae8;

pub(super) fn register<const FIELD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, SYSTEM + FIELD, c.gpr[3])?;
    c.gpr[4] = SYSTEM;
    Some(c.lr & !3)
}
pub(super) fn connection(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(SYSTEM + 0x80, 4)?;
    push::<32, 29>(c, m)?;
    let target = word(m, SYSTEM + 0x80).unwrap();
    c.gpr[6] = SYSTEM;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, 0x801f_a4f8, 56)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = c.gpr[31];
    c.gpr[3] = 0;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 24)
}
pub(super) fn hook<const OFFSET: u32, const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, SYSTEM + OFFSET)?;
    c.gpr[3] = SYSTEM;
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, NEXT, 20)
}
pub(super) fn activity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, SYSTEM + 0x84)?;
    c.gpr[6] = c.gpr[5];
    c.gpr[0] = c.gpr[4];
    c.gpr[12] = target;
    branch(c, (target as i32).cmp(&0), target == 0, c.lr & !3, 28)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0x8c;
    c.gpr[31] = HIGH;
    c.gpr[3] = SYSTEM;
    call(c, 0x8000_46b4, c.pc + 36)
}
pub(super) fn timer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let config = word(m, c.gpr[13].wrapping_sub(CONFIG))?;
    c.gpr[5] = byte(m, config.wrapping_add(3))?;
    c.gpr[31] = c.gpr[31].wrapping_add(0x16d8);
    c.gpr[3] = c.gpr[31].wrapping_add(0x68);
    c.gpr[4] = 1000;
    call(c, 0x801f_a910, c.pc + 24)
}
pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let task = c.gpr[31].wrapping_add(0x7d);
    let slot = c.gpr[13].wrapping_sub(CONFIG);
    let trace = c.gpr[13].wrapping_sub(TRACE);
    m.ram(c.gpr[1], 24)?;
    m.ram(trace, 1)?;
    // Resolve the pointer after storing the task byte, including a store
    // through an uncached mirror. A bad trace pointer must allow a retry.
    let dest = &m.ram(task, 1)?[0];
    let src = m.ram(slot, 4)?;
    let mut raw: [u8; 4] = src.try_into().ok()?;
    if let Some(i) = src.iter().position(|b| std::ptr::eq(b, dest)) {
        raw[i] = c.gpr[3] as u8;
    }
    let config = u32::from_be_bytes(raw);
    let level = config.wrapping_add(4);
    m.ram(level, 1)?;
    m.write_u8(task, c.gpr[3] as u8).unwrap();
    let value = byte(m, level).unwrap();
    m.write_u8(trace, value as u8).unwrap();
    c.gpr[3] = config;
    pop::<16, 31>(c, m)
}
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[13].wrapping_sub(TRACE);
    m.ram(field, 1)?;
    push::<16, 30>(c, m)?;
    let level = byte(m, field).unwrap();
    c.gpr[0] = level;
    c.gpr[31] = 1;
    c.gpr[30] = c.gpr[3];
    branch(c, level.cmp(&4), level < 4, 0x801f_a76c, 40)
}
struct Event {
    code: u16,
    shutdown: u32,
}
pub(super) fn event(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = Event {
        code: half(m, c.gpr[30])?,
        shutdown: byte(m, SYSTEM + 0x7e)?,
    };
    c.gpr[3] = SYSTEM;
    c.gpr[4] = event.code.into();
    c.gpr[0] = event.shutdown;
    c.gpr[5] = u32::from(event.code >> 8);
    // Arithmetic right shift of a zero-extended halfword always clears CA.
    c.xer &= !XER_CA;
    branch(
        c,
        event.shutdown.cmp(&0),
        event.shutdown == 0,
        0x801f_a7a0,
        28,
    )
}
pub(super) fn valid(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[5] & 255;
    c.gpr[0] = index;
    branch(c, index.cmp(&26), index >= 26, 0x801f_a7d4, 12)
}
pub(super) fn handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let offset = (c.gpr[5] & 255) * 4;
    let handler = word(m, c.gpr[3].wrapping_add(offset))?;
    c.gpr[0] = offset;
    c.gpr[3] = handler;
    branch(c, (handler as i32).cmp(&0), handler == 0, 0x801f_a7d4, 16)
}
pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = word(m, c.gpr[3])?;
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[30];
    c.ctr = target;
    call(c, target & !3, c.pc + 16)
}
pub(super) fn consumed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    Some(0x801f_a7f4)
}
pub(super) fn paused(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, SYSTEM + 0x7c)?;
    c.gpr[3] = SYSTEM;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag != 0, c.lr & !3, 20)
}
pub(super) fn update(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(0x68);
    Some(0x801f_a95c)
}
pub(super) fn message(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let config = word(m, c.gpr[13].wrapping_sub(CONFIG))?;
    let task = byte(m, SYSTEM + 0x7d)?;
    let queue = byte(m, config.wrapping_add(2))?;
    c.gpr[4] = queue;
    c.gpr[6] = SYSTEM;
    c.gpr[5] = c.gpr[3];
    c.gpr[3] = task;
    Some(0x801f_7400)
}
pub(super) fn level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(TRACE), c.gpr[3])?;
    Some(c.lr & !3)
}
pub(super) fn list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801f_8220, c.pc + 40)
}
struct TimerSettings {
    period: u32,
    id: u8,
}
pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let settings = TimerSettings {
        period: c.gpr[30],
        id: c.gpr[31] as u8,
    };
    let dest = c.gpr[29].wrapping_add(12);
    m.ram(c.gpr[1], 40)?;
    m.ram(dest, 5)?;
    m.write_u32(dest, settings.period).unwrap();
    m.write_u8(dest + 4, settings.id).unwrap();
    pop::<32, 29>(c, m)
}
pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[3].wrapping_add(12);
    m.ram(field, 4)?;
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    c.gpr[4] = word(m, field).unwrap();
    call(c, 0x801f_8240, c.pc + 32)
}
pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = crate::direct_sdk::gki_records::timers::first_link(m, c.gpr[30])?;
    c.gpr[31] = ptr;
    branch(c, (ptr as i32).cmp(&0), ptr == 0, 0x801f_a9e8, 12)
}
pub(super) fn active(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[31] as i32;
    branch(c, ptr.cmp(&0), ptr != 0, 0x801f_a9f8, 8)
}
pub(super) fn stop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[30].wrapping_add(16))?;
    call(c, 0x801f_8190, c.pc + 8)
}
pub(super) fn buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[3];
    m.ram(slot, 4)?;
    push::<16, 31>(c, m)?;
    let ptr = word(m, slot).unwrap();
    c.gpr[0] = ptr;
    c.gpr[31] = slot;
    branch(c, (ptr as i32).cmp(&0), ptr == 0, 0x801f_ab20, 32)
}
pub(super) fn released(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 24)?;
    store(m, c.gpr[31], 0)?;
    pop::<16, 31>(c, m)
}
