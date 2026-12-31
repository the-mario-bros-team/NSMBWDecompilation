//! Startup state, allocator hooks, channel control and completion callbacks.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4b50);
    m.ram(flag, 4)?;
    push::<16, 31>(c, m)?;
    let value = word(m, flag).unwrap() as i32;
    c.gpr[0] = value as u32;
    c.gpr[31] = STATE;
    branch(c, value.cmp(&0), value == 0, 0x801f_31bc, 36)
}
pub(super) fn label<const ADDRESS: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    trace(c, ADDRESS, 12)
}
pub(super) fn configure<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[13].wrapping_sub(0x4b43))?;
    call(c, TARGET, c.pc + 8)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let fields = [0, 4, 8, 0x6f0, 0x6ec];
    for offset in fields {
        m.ram(base.wrapping_add(offset), 4)?;
    }
    let phase = base.wrapping_add(16);
    m.ram(phase, 1)?;
    for offset in fields {
        m.write_u32(base.wrapping_add(offset), 0).unwrap();
    }
    m.write_u8(phase, 1).unwrap();
    c.gpr[3] = 0;
    c.gpr[0] = 1;
    call(c, 0x801d_b840, c.pc + 36)
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[13].wrapping_sub(0x4b38))? as i32;
    c.gpr[0] = value as u32;
    branch(c, value.cmp(&0), value == 0, 0x801f_323c, 12)
}
pub(super) fn create(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0x710);
    call(c, 0x801a_b2e0, c.pc + 8)
}
pub(super) fn schedule(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ticks = ticks_per_ms(m)?;
    c.gpr[5] = c.gpr[3];
    c.gpr[9] = 0x801f_2ca0;
    c.gpr[0] = ticks;
    c.gpr[6] = c.gpr[4];
    c.gpr[3] = c.gpr[31].wrapping_add(0x710);
    c.gpr[7] = 0;
    c.gpr[8] = ticks * 10;
    call(c, 0x801a_b5b0, c.pc + 60)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pending = c.gpr[13].wrapping_sub(0x4b1c);
    m.ram(c.gpr[1], 24)?;
    m.ram(pending, 1)?;
    store(m, c.gpr[13].wrapping_sub(0x4b50), 1)?;
    m.write_u8(pending, 0).unwrap();
    c.gpr[3] = 1;
    pop::<16, 31>(c, m)
}

pub(super) fn allocators(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, DISABLE, c.pc + 32)
}
struct Allocators {
    allocate: u32,
    release: u32,
}
pub(super) fn bind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let hooks = Allocators {
        allocate: c.gpr[30],
        release: c.gpr[31],
    };
    m.ram(STATE + 0x6f4, 8)?;
    m.write_u32(STATE + 0x6f4, hooks.allocate).unwrap();
    m.write_u32(STATE + 0x6f8, hooks.release).unwrap();
    c.gpr[4] = STATE;
    call(c, RESTORE, c.pc + 20)
}
pub(super) fn query(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    call(c, DISABLE, c.pc + 20)
}
pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = byte(m, STATE + 0x708)?;
    c.gpr[4] = STATE;
    call(c, RESTORE, c.pc + 16)
}
pub(super) fn signed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[31] as i8;
    let target = pop::<16, 31>(c, m)?;
    c.gpr[3] = value as u32;
    Some(target)
}
pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 32>(c, m)?;
    c.gpr[7] = STATE;
    c.gpr[8] = c.gpr[3];
    let value = c.gpr[4] as i32;
    branch(c, value.cmp(&0), value <= 0, 0x801f_35ec, 32)
}
pub(super) fn positive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[1].wrapping_add(16), 2)?;
    c.gpr[0] = 2;
    Some(0x801f_35f4)
}

struct Request {
    minimum: u16,
    maximum: u16,
    enabled: u16,
    reserved: u16,
}
pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = c.gpr[1].wrapping_add(8);
    let field = c.gpr[7].wrapping_add(0x70a);
    m.ram(dest, 8)?;
    m.ram(field, 1)?;
    let value = c.gpr[4] as u16;
    let request = Request {
        minimum: value,
        maximum: value,
        enabled: 1,
        reserved: 0,
    };
    m.write_u16(dest, request.minimum).unwrap();
    // This byte can alias either side of the first store through a RAM mirror.
    let channel = byte(m, field).unwrap();
    m.write_u16(dest + 2, request.maximum).unwrap();
    m.write_u16(dest + 4, request.enabled).unwrap();
    m.write_u16(dest + 6, request.reserved).unwrap();
    c.gpr[6] = 1;
    c.gpr[0] = 0;
    c.gpr[5] = dest;
    c.gpr[3] = channel;
    c.gpr[4] = c.gpr[8];
    call(c, 0x8020_5cec, c.pc + 40)
}
pub(super) fn begin_swap<const LABEL: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[4] = 0x8034_0000;
    c.gpr[30] = c.gpr[3];
    trace(c, LABEL, 36)
}
pub(super) fn swap<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = word(m, STATE + OFFSET)?;
    store(m, STATE + OFFSET, c.gpr[30])?;
    c.gpr[4] = STATE;
    c.gpr[31] = old;
    call(c, RESTORE, c.pc + 20)
}
pub(super) fn previous(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = c.gpr[31];
    let target = pop::<16, 30>(c, m)?;
    c.gpr[3] = old;
    Some(target)
}

pub(super) fn channel(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[4] = 0x8034_0000;
    c.gpr[31] = 0;
    c.gpr[30] = STATE;
    c.gpr[29] = c.gpr[3];
    trace(c, 0x8034_67d0, 52)
}
pub(super) fn valid(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let number = c.gpr[29] & 255;
    c.gpr[0] = number;
    branch(c, number.cmp(&13), number <= 13, 0x801f_3aec, 12)
}
pub(super) fn active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[30] = byte(m, c.gpr[30].wrapping_add(0x708))? as i8 as u32;
    call(c, RESTORE, c.pc + 12)
}
pub(super) fn check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30];
    branch(c, value.cmp(&3), value != 3, 0x801f_3b68, 8)
}
pub(super) fn number(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let number = c.gpr[29] as i8;
    c.gpr[3] = number as u32;
    branch(c, number.cmp(&0), number != 0, 0x801f_3b18, 8)
}
pub(super) fn all(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 255;
    c.gpr[4] = 255;
    Some(0x801f_3b40)
}
pub(super) fn apply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[0] & 255;
    c.gpr[4] &= 255;
    call(c, 0x8020_2930, c.pc + 12)
}
pub(super) fn report(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[3];
    c.gpr[4] = c.gpr[3] & 255;
    trace(c, 0x8034_67e8, 20)
}
pub(super) fn success(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = pop::<32, 29>(c, m)?;
    c.gpr[3] = 1;
    Some(target)
}
pub(super) fn reboot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    trace(c, 0x8034_683c, 24)
}

struct Progress {
    sent: u32,
    total: u32,
}
pub(super) fn received(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4b2b);
    m.ram(addr, 2)?;
    push::<288, 29>(c, m)?;
    let progress = Progress {
        sent: byte(m, addr).unwrap(),
        total: byte(m, addr + 1).unwrap(),
    };
    c.gpr[31] = STRINGS;
    c.gpr[5] = progress.sent;
    c.gpr[0] = progress.total;
    branch(
        c,
        progress.total.cmp(&progress.sent),
        progress.total != progress.sent,
        0x801f_3d18,
        48,
    )
}
pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    trace(c, c.gpr[31].wrapping_add(0x8b0), 8)
}
pub(super) fn restart(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x801f_3cb0;
    call(c, 0x8020_27d0, c.pc + 12)
}
pub(super) fn response(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<544, 29>(c, m)?;
    c.gpr[31] = STRINGS;
    let status = c.gpr[3] as i32;
    branch(c, status.cmp(&0), status == 0, 0x801f_3ff0, 40)
}
pub(super) fn bounds(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = word(m, c.gpr[13].wrapping_sub(0x4b24))?;
    let end = word(m, c.gpr[13].wrapping_sub(0x4b20))?;
    c.gpr[4] = start;
    c.gpr[0] = end;
    branch(c, end.cmp(&start), end != start, 0x801f_3e88, 16)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = byte(m, c.gpr[31].wrapping_add(0x1a4))?;
    let addr = c.gpr[13].wrapping_sub(0x4b2b);
    m.ram(addr, 2)?;
    m.write_u8(addr, 0).unwrap();
    m.write_u8(addr + 1, n as u8).unwrap();
    c.gpr[3] = n;
    c.gpr[0] = 19;
    branch(c, n.cmp(&19), n >= 19, 0x801f_3e28, 28)
}
pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(0x108);
    put(m, addr, c.gpr[3])?;
    c.gpr[0] = c.gpr[3];
    c.gpr[30] = c.gpr[3] & 255;
    c.gpr[4] = c.gpr[31].wrapping_add(0x1a5);
    c.gpr[29] = c.gpr[30] * 13;
    c.gpr[3] = addr + 1;
    c.gpr[5] = c.gpr[29];
    call(c, 0x8000_4364, c.pc + 36)
}
pub(super) fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4b2b);
    let count = byte(m, addr)?.wrapping_add(c.gpr[30]);
    put(m, addr, count)?;
    c.gpr[0] = count;
    trace(c, c.gpr[31].wrapping_add(0x8c0), 20)
}
pub(super) fn submit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0xfc4f;
    c.gpr[0] = c.gpr[29].wrapping_add(1);
    c.gpr[6] = 0x801f_3ce0;
    c.gpr[4] = c.gpr[0] & 255;
    c.gpr[5] = c.gpr[1].wrapping_add(0x108);
    call(c, 0x8020_37cc, c.pc + 36)
}
