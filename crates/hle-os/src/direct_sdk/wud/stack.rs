//! Stack discovery, device scan and local version reporting.
use super::*;

pub(super) fn alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[4] = 0x8034_0000;
    trace(c, STRINGS + 0x21c, 32)
}
pub(super) fn invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let callback = word(m, STATE + 0x6f4)?;
    c.gpr[4] = STATE;
    c.gpr[3] = c.gpr[31];
    c.gpr[12] = callback;
    c.ctr = callback;
    call(c, callback & !3, c.pc + 24)
}
pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let search = byte(m, STATE + 14)?;
    c.gpr[3] = 0x803a_0000;
    c.gpr[28] = STATE;
    c.gpr[0] = search;
    branch(c, search.cmp(&0), search != 0, 0x801f_1d90, 20)
}
pub(super) fn first(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = 0;
    c.gpr[29] = 0;
    call(c, DISABLE, c.pc + 12)
}
pub(super) fn bank(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[27];
    branch(c, index.cmp(&9), index > 9, 0x801f_1ce8, 8)
}
pub(super) fn main_slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28].wrapping_add(c.gpr[29]);
    c.gpr[31] = c.gpr[4].wrapping_add(MAIN);
    Some(0x801f_1cf8)
}
pub(super) fn extra_slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[27].wrapping_sub(10).wrapping_mul(STRIDE);
    c.gpr[4] = c.gpr[28].wrapping_add(c.gpr[0]);
    c.gpr[31] = c.gpr[4].wrapping_add(EXTRA);
    call(c, RESTORE, c.pc + 20)
}
pub(super) fn occupied(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, c.gpr[31].wrapping_add(89))?;
    c.gpr[0] = used;
    branch(c, used.cmp(&0), used == 0, 0x801f_1d78, 12)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = byte(m, c.gpr[31].wrapping_add(92))?;
    c.gpr[0] = status;
    branch(c, status.cmp(&1), status != 1, 0x801f_1d3c, 12)
}
pub(super) fn skip(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[0];
    branch(c, status.cmp(&3), status == 3, 0x801f_1d78, 8)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[27].wrapping_add(1);
    c.gpr[29] = c.gpr[29].wrapping_add(STRIDE);
    let index = c.gpr[27] as i32;
    branch(c, index.cmp(&16), index < 16, 0x801f_1cd0, 16)
}
pub(super) fn complete(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 3;
    Some(0x801f_1d94)
}
pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(STATE + 15, 1)?;
    push::<32, 30>(c, m)?;
    c.gpr[31] = STRINGS;
    c.gpr[30] = STATE;
    c.gpr[0] = byte(m, STATE + 15).unwrap();
    let mode = c.gpr[0];
    branch(c, mode.cmp(&1), mode == 1, 0x801f_1df4, 48)
}
pub(super) fn phase<const VALUE: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[0] as i32;
    branch(c, mode.cmp(&VALUE), mode == VALUE, TARGET, 8)
}
pub(super) fn enabled(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = word(m, c.gpr[30].wrapping_add(0x740))?;
    c.gpr[0] = flags;
    branch(c, flags.cmp(&1), flags != 1, 0x801f_1e18, 12)
}
pub(super) fn discover(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(14), 1)?;
    c.gpr[0] = 1;
    c.gpr[4] = 0x801f_5cd0;
    c.gpr[3] = 0;
    call(c, 0x8020_3aa4, c.pc + 24)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(15), 2)?;
    c.gpr[0] = 2;
    Some(0x801f_1edc)
}
pub(super) fn checked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(15), c.gpr[3])?;
    Some(0x801f_1edc)
}
pub(super) fn search(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let search = byte(m, c.gpr[30].wrapping_add(14))?;
    c.gpr[0] = search;
    branch(c, search.cmp(&0), search != 0, 0x801f_1ed4, 12)
}
pub(super) fn stop(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30].wrapping_add(0x710);
    call(c, 0x801a_b640, c.pc + 8)
}
pub(super) fn version(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_36c8, c.pc + 8)
}
// Read only the field for this trace boundary, even on a page edge.
pub(super) fn report<const FIELD: u32, const LABEL: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = c.gpr[1].wrapping_add(FIELD);
    c.gpr[4] = if FIELD == 8 || FIELD == 12 {
        byte(m, a)?
    } else {
        half(m, a)? as u32
    };
    trace(c, c.gpr[31].wrapping_add(LABEL), 12)
}
pub(super) fn revision(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = half(m, c.gpr[1].wrapping_add(10))? as u32;
    c.gpr[4] = c.gpr[0] & 0xfff;
    trace(c, c.gpr[31].wrapping_add(0x59c), 16)
}
pub(super) fn firmware(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let revision = half(m, c.gpr[1].wrapping_add(10))? as u32 & 0xfff;
    c.gpr[0] = revision;
    branch(c, revision.cmp(&0xa7), revision != 0xa7, 0x801f_1ec8, 16)
}
pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 4;
    Some(0x801f_1ed8)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    put(m, c.gpr[30].wrapping_add(15), c.gpr[0])?;
    pop::<32, 30>(c, m)
}
pub(super) fn alarm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = 0x803a_5080;
    c.gpr[7] = 0x801f_1db0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    Some(0x801a_cf50)
}
