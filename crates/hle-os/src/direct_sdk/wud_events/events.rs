//! Wireless stack notifications, record cursors and power events.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = STRINGS;
    c.gpr[31] = STATE;
    c.gpr[25] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = STATE;
    trace(c, STRINGS + 0xa7c, 36)
}
pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[25];
    branch(c, kind.cmp(&8), kind > 8, 0x801f_579c, 8)
}
fn copy(c: &mut Cpu, dst: u32, src: u32, len: u32, bytes: u32) -> Option<u32> {
    c.gpr[3] = dst;
    c.gpr[4] = src;
    c.gpr[5] = len;
    call(c, 0x8000_4364, c.pc + bytes)
}
pub(super) fn copy_local(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    copy(c, c.gpr[29].wrapping_add(0x702), c.gpr[28], 6, 16)
}
pub(super) fn local(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = Address::read(m, c.gpr[29].wrapping_add(0x702))?;
    addr.publish(c, 4);
    trace(c, c.gpr[30].wrapping_add(0xaa8), 32)
}
pub(super) fn install(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x801f_6480;
    c.gpr[3] = 18;
    call(c, 0x801f_f5a0, c.pc + 16)
}
pub(super) fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[29].wrapping_add(15), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[29].wrapping_add(0x710);
    call(c, 0x801a_b2e0, c.pc + 16)
}
pub(super) fn schedule(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ticks = ticks_per_ms(m)?;
    c.gpr[5] = c.gpr[3];
    c.gpr[9] = 0x801f_1f00;
    c.gpr[0] = ticks;
    c.gpr[6] = c.gpr[4];
    c.gpr[3] = c.gpr[29].wrapping_add(0x710);
    c.gpr[7] = 0;
    c.gpr[8] = ticks * 10;
    call(c, 0x801a_b5b0, c.pc + 60)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[29].wrapping_add(0x708), 2)?;
    c.gpr[0] = 2;
    Some(0x801f_579c)
}
pub(super) fn remote(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Address::read(m, c.gpr[28])?.publish(c, 4);
    trace(c, c.gpr[30].wrapping_add(0xbd0), 32)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[27] = byte(m, c.gpr[31].wrapping_add(0x6e5))?;
    c.gpr[4] = c.gpr[31];
    call(c, RESTORE, c.pc + 12)
}
pub(super) fn full(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[27];
    branch(c, n.cmp(&4), n != 4, 0x801f_5604, 8)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = byte(m, c.gpr[26].wrapping_add(89))?;
    c.gpr[0] = state;
    c.gpr[3] = 3;
    branch(c, state.cmp(&2), state != 2, 0x801f_5618, 16)
}
pub(super) fn opened(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = c.gpr[29].wrapping_add(0x6e5);
    m.ram(count, 1)?;
    put(m, c.gpr[26].wrapping_add(89), c.gpr[3])?;
    let old = byte(m, count).unwrap();
    m.write_u8(count, (old + 1) as u8).unwrap();
    c.gpr[3] = old;
    c.gpr[0] = old + 1;
    Some(0x801f_579c)
}
pub(super) fn kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let event = byte(m, c.gpr[3])?;
    c.gpr[0] = event;
    c.gpr[30] = STRINGS;
    c.gpr[4] = 0x803a_0000;
    c.gpr[26] = c.gpr[3];
    c.gpr[28] = STATE;
    branch(c, event.cmp(&1), event == 1, 0x801f_5d20, 32)
}
pub(super) fn records(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[26].wrapping_add(2);
    c.gpr[27] = 0;
    c.gpr[22] = 1;
    c.gpr[23] = 3;
    c.gpr[24] = 10;
    c.gpr[25] = 6;
    Some(0x801f_5f48)
}
pub(super) fn peer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = Address::read(m, c.gpr[29])?;
    c.gpr[31] = c.gpr[3];
    addr.publish(c, 4);
    trace(c, c.gpr[30].wrapping_add(0xe9c), 36)
}
pub(super) fn payload(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[29].wrapping_add(6);
    let dst = c.gpr[1].wrapping_add(8);
    m.ram(src, 16)?;
    m.ram(dst, 36)?;
    // Nine stack arguments are expanded first. The seven register arguments
    // see the resulting bytes when a stack frame overlaps the source.
    let mut last = 0;
    for i in 0..9 {
        last = byte(m, src + 7 + i).unwrap();
        m.write_u32(dst + i * 4, last).unwrap();
    }
    c.gpr[0] = last;
    for i in 0..7 {
        c.gpr[4 + i] = byte(m, src + i as u32).unwrap();
    }
    trace(c, c.gpr[30].wrapping_add(0xec8), 108)
}
pub(super) fn present(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[31] as i32;
    branch(c, ptr.cmp(&0), ptr != 0, 0x801f_5edc, 8)
}
pub(super) fn copy_peer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    copy(c, c.gpr[31].wrapping_add(64), c.gpr[29], 6, 16)
}
pub(super) fn copy_data(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    copy(
        c,
        c.gpr[31].wrapping_add(70),
        c.gpr[29].wrapping_add(6),
        16,
        16,
    )
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = byte(m, c.gpr[31].wrapping_add(92))?;
    c.gpr[0] = status;
    branch(c, status.cmp(&2), status != 2, 0x801f_5f0c, 12)
}
pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(92), c.gpr[23])?;
    copy(c, c.gpr[28].wrapping_add(0x6fc), c.gpr[29], 6, 20)
}
pub(super) fn saved(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Address::read(m, c.gpr[28].wrapping_add(0x6fc))?.publish(c, 4);
    trace(c, c.gpr[30].wrapping_add(0xf48), 32)
}
pub(super) fn cursor<const ADVANCE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = byte(m, c.gpr[26].wrapping_add(1))?;
    if ADVANCE {
        c.gpr[29] = c.gpr[29].wrapping_add(22);
        c.gpr[27] = c.gpr[27].wrapping_add(1);
    }
    c.gpr[0] = count;
    let index = c.gpr[27] as i32;
    branch(
        c,
        index.cmp(&(count as i32)),
        index < (count as i32),
        0x801f_5d48,
        if ADVANCE { 20 } else { 12 },
    )
}
struct Completion {
    status: u32,
    capacity: u16,
    used: u16,
}
pub(super) fn completion(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[26];
    let result = Completion {
        status: byte(m, base.wrapping_add(1))?,
        capacity: half(m, base.wrapping_add(2))?,
        used: half(m, base.wrapping_add(4))?,
    };
    c.gpr[4] = result.status;
    c.gpr[5] = result.capacity.into();
    c.gpr[6] = result.used.into();
    trace(c, c.gpr[30].wrapping_add(0xf94), 20)
}
pub(super) fn idle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[28].wrapping_add(14), 0)?;
    c.gpr[0] = 0;
    Some(0x801f_600c)
}
pub(super) fn power(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = STRINGS;
    c.gpr[30] = c.gpr[6];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    trace(c, STRINGS + 0x1054, 56)
}
pub(super) fn report(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30];
    trace(c, c.gpr[31].wrapping_add(0x1078), 12)
}
pub(super) fn device<const UPDATE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = Address::read(m, c.gpr[30].wrapping_add(64))?;
    let field = c.gpr[30].wrapping_add(89);
    c.gpr[10] = if UPDATE {
        put(m, field, 9)?;
        c.gpr[0] = 9;
        9
    } else {
        byte(m, field)?
    };
    addr.publish(c, 4);
    trace(
        c,
        c.gpr[31].wrapping_add(0x10d0),
        if UPDATE { 44 } else { 36 },
    )
}
