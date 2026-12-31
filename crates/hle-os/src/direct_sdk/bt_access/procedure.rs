//! Device procedure state, name requests and controller handoffs.
use super::*;
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(LEVEL, 1)?;
    push::<32, 29>(c, m)?;
    let v = byte(m, LEVEL).unwrap();
    c.gpr[0] = v;
    c.gpr[4] = BTM;
    c.gpr[31] = NAMES;
    c.gpr[30] = c.gpr[3];
    branch(c, v.cmp(&4), v < 4, 0x8020_a104, 56)
}
pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(0x7f))?;
    test(c, v, false, 0x8020_a118, 12)
}
pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = half(m, c.gpr[30].wrapping_add(24))?;
    c.gpr[0] = handle.into();
    // The unsigned handle comparison writes CR1 and leaves CR0 live.
    let absent = handle == u16::MAX;
    let field = if absent { 2 } else { 8 };
    c.cr = (c.cr & !0x0f00_0000) | ((field | (c.xer >> 31)) << 24);
    Some(if absent { c.pc + 12 } else { 0x8020_a180 })
}
pub(super) fn named(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(0x76))?;
    test(c, v & 8, true, 0x8020_a210, 12)
}
pub(super) fn get_name(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30].wrapping_add(0x7f);
    let previous = byte(m, p)?;
    put(m, p, 3)?;
    c.gpr[29] = previous;
    c.gpr[0] = 3;
    c.gpr[3] = c.gpr[30].wrapping_add(28);
    c.gpr[4] = 0;
    c.gpr[5] = 2;
    c.gpr[6] = 30;
    c.gpr[7] = 0;
    call(c, 0x8020_58ec, c.pc + 36)
}
pub(super) fn requested(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v == 1, 0x8020_a1f0, 12)
}
pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(0x7f), c.gpr[29])?;
    c.gpr[0] = 0;
    Some(0x8020_a1f4)
}
pub(super) fn started(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    compare(c, std::cmp::Ordering::Greater);
    Some(c.pc + 12)
}
pub(super) fn wait(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(0x8020_a474)
}
pub(super) fn flags<const MARK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30].wrapping_add(0x76);
    let mut v = byte(m, p)?;
    if MARK {
        put(m, p, v | 8)?;
        v = byte(m, p).unwrap();
    }
    c.gpr[4] = v;
    test(c, v & 2, true, 0x8020_a2a0, if MARK { 24 } else { 12 })
}
pub(super) fn origin<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[30].wrapping_add(0x80))?;
    c.gpr[3] = v;
    branch(c, v.cmp(&0), v == 0, TARGET, 12)
}
pub(super) fn required<const BIT: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = byte(m, c.gpr[30].wrapping_add(0x81))?;
    test(c, flags & BIT, false, TARGET, 12)
}
pub(super) fn unassigned(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = half(m, c.gpr[30].wrapping_add(24))?;
    c.gpr[0] = handle.into();
    branch(
        c,
        handle.cmp(&u16::MAX),
        handle == u16::MAX,
        0x8020_a2a0,
        12,
    )
}
pub(super) fn submit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let handle = half(m, base.wrapping_add(24))?;
    put(m, base.wrapping_add(0x7f), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = handle.into();
    call(c, 0x8020_d5f8, c.pc + 16)
}
pub(super) fn submitted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    test(c, c.gpr[3] & 255, true, 0x8020_a298, 8)
}
pub(super) fn done<const BIT: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    test(c, c.gpr[4] & BIT, true, TARGET, 8)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30].wrapping_add(0x81);
    let flags = byte(m, p)?;
    m.ram(LEVEL, 1)?;
    put(m, p, flags & 0xc0)?;
    let v = byte(m, LEVEL).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = BTM;
    branch(c, v.cmp(&4), v < 4, 0x8020_a44c, 32)
}
pub(super) fn success(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = 0;
    Some(next)
}
