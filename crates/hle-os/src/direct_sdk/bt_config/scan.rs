//! Shared inquiry scan, page scan and inquiry mode checks.
use super::*;
pub(super) fn start<const SAVE: usize, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, SAVE>(c, m)?;
    let mode = c.gpr[3];
    c.gpr[SAVE] = mode;
    branch(
        c,
        (mode as i32).cmp(&0),
        mode == 0,
        TARGET,
        if SAVE == 30 { 32 } else { 28 },
    )
}
pub(super) fn one<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    branch(c, v.cmp(&1), v == 1, TARGET, 8)
}
pub(super) fn supported<const BIT: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = crate::direct_sdk::bt_host::native::feature(m, BTM + 0x643)?;
    c.gpr[REG] = BTM;
    masked(c, v & BIT, true, TARGET, 20)
}
pub(super) fn cached<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let saved = u32::from(half(m, c.gpr[31].wrapping_add(OFFSET))?);
    let mode = c.gpr[3];
    c.gpr[0] = saved;
    branch(c, mode.cmp(&saved), mode == saved, TARGET, 12)
}
pub(super) fn low<const SET: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    masked(c, c.gpr[3] & 255, SET, TARGET, 8)
}
pub(super) fn send<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30] & 255;
    call(c, TARGET, c.pc + 8)
}
pub(super) fn save<const OFFSET: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    write_half(m, c.gpr[31].wrapping_add(OFFSET), c.gpr[30])?;
    Some(TARGET)
}
pub(super) fn inquiry(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    call(c, 0x8020_f1f4, c.pc + 8)
}
