//! ACL defaults, allocation and link table walks.
use super::*;
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x4c6, 2)?;
    m.ram(BTM + 0x27bf, 1)?;
    m.write_u16(BTM + 0x4c6, 32000).unwrap();
    m.write_u8(BTM + 0x27bf, 255).unwrap();
    c.gpr[3] = BTM;
    c.gpr[4] = 32000;
    c.gpr[0] = 255;
    Some(c.lr & !3)
}
pub(super) fn created(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = active(m, FIRST)?;
    c.gpr[8] = BTM;
    c.gpr[30] = c.gpr[3];
    c.gpr.copy_within(4..8, 25);
    c.gpr[29] = FIRST;
    c.gpr[31] = 0;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x8020_0370, 48)
}
pub(super) fn empty<const SLOT: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = active(m, c.gpr[SLOT])?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, TARGET, 12)
}
pub(super) fn compare_peer<const SLOT: usize, const ADDRESS: usize>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[4] = c.gpr[ADDRESS];
    c.gpr[3] = c.gpr[SLOT].wrapping_add(8);
    c.gpr[5] = 6;
    call(c, COMPARE, c.pc + 16)
}
pub(super) fn advance<const SLOT: usize, const INDEX: usize, const LOOP: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let i = c.gpr[INDEX].wrapping_add(1);
    c.gpr[INDEX] = i;
    c.gpr[SLOT] = c.gpr[SLOT].wrapping_add(STRIDE);
    branch(c, i.cmp(&4), i < 4, LOOP, 16)
}
pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 0;
    compare(c, std::cmp::Ordering::Equal);
    Some(0x8020_03d8)
}
pub(super) fn first_free(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = active(m, FIRST)?;
    c.gpr[3] = BTM;
    c.gpr[0] = flag;
    c.gpr[4] = 0;
    c.gpr[31] = FIRST;
    c.ctr = 4;
    branch(c, flag.cmp(&0), flag != 0, 0x8020_0600, 36)
}
pub(super) fn occupied(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = active(m, c.gpr[31])?;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag != 0, 0x8020_0600, 12)
}
struct NewLink {
    handle: u16,
    role: u8,
    index: u8,
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 0x11b)?;
    let link = NewLink {
        handle: c.gpr[27] as u16,
        role: c.gpr[28] as u8,
        index: c.gpr[4] as u8,
    };
    m.write_u8(p + 0x119, 1).unwrap();
    m.write_u16(p, link.handle).unwrap();
    m.write_u8(p + 0x11a, link.role).unwrap();
    m.write_u16(p + 4, 0).unwrap();
    c.gpr[3] = link.index.into();
    c.gpr[0] = 0;
    call(c, 0x8020_5fec, c.pc + 32)
}
pub(super) fn copy<const SRC: usize, const OFFSET: u32, const SIZE: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[4] = c.gpr[SRC];
    c.gpr[3] = c.gpr[31].wrapping_add(OFFSET);
    c.gpr[5] = SIZE;
    call(c, COPY, c.pc + 16)
}
pub(super) fn handle<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = half(m, c.gpr[31])?.into();
    call(c, TARGET, c.pc + 8)
}
pub(super) fn device(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    call(c, FIND, c.pc + 8)
}
pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[5] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_05f4, 12)
}
pub(super) fn features<const START: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let i = if START { 0 } else { c.gpr[6] & 255 };
    let p = c.gpr[3].wrapping_add(i);
    let feature = byte(m, p.wrapping_add(0x77))?;
    if START {
        c.gpr[6] = 0;
        c.ctr = 8;
    }
    c.gpr[4] = p;
    c.gpr[0] = feature;
    branch(
        c,
        feature.cmp(&0),
        feature == 0,
        0x8020_05ec,
        if START { 32 } else { 20 },
    )
}
pub(super) fn next_feature(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = c.gpr[6].wrapping_add(1);
    count_down(c, 0x8020_048c, 8)
}
pub(super) fn next_slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    c.gpr[31] = c.gpr[31].wrapping_add(STRIDE);
    count_down(c, 0x8020_03f0, 12)
}
pub(super) fn down(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    active(m, FIRST)?;
    push::<16, 30>(c, m)?;
    let flag = active(m, FIRST).unwrap();
    c.gpr[0] = flag;
    c.gpr[3] = BTM;
    c.gpr[31] = FIRST;
    c.gpr[30] = 0;
    branch(c, flag.cmp(&0), flag == 0, 0x8020_0724, 48)
}
