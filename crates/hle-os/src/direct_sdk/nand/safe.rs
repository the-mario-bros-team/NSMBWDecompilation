//! Recorded safe-file open and close states. File handles are guest words.
use super::*;

pub(super) fn simple(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = 0;
    c.gpr[9] = 1;
    Some(0x801d_9960)
}

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[25] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    c.gpr[30] = c.gpr[7];
    c.gpr[26] = c.gpr[8];
    c.gpr[31] = c.gpr[9];
    call(c, INITIALIZED, c.pc + 32)
}

pub(super) fn size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let low = c.gpr[30] & 0x3fff;
    c.gpr[0] = low;
    branch(c, low.cmp(&0), low == 0, 0x801d_99bc, 8)
}

pub(super) fn path(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let file = c.gpr[28];
    let access = file.wrapping_add(0x88);
    m.ram(access, 2)?;
    m.write_u8(access, c.gpr[27] as u8).unwrap();
    m.write_u8(access + 1, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = c.gpr[25];
    c.gpr[3] = file.wrapping_add(8);
    call(c, ABSOLUTE, c.pc + 24)
}

pub(super) fn mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let access = c.gpr[27];
    branch(c, access.cmp(&1), access != 1, 0x801d_9a48, 8)
}

pub(super) fn read_only(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28].wrapping_add(8);
    c.gpr[4] = 1;
    call(c, 0x8022_75a0, c.pc + 12)
}

pub(super) fn error(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rc = c.gpr[3] as i32;
    branch(c, rc.cmp(&0), rc < 0, 0x801d_9a40, 8)
}

pub(super) fn opened(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[28].wrapping_add(0x89);
    m.ram(state, 1)?;
    store(m, c.gpr[28], c.gpr[3])?;
    m.write_u8(state, 2).unwrap();
    c.gpr[0] = 2;
    let simple = c.gpr[31] as i32;
    branch(c, simple.cmp(&0), simple != 0, 0x801d_9a30, 20)
}

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[28].wrapping_add(0x8a), 5)?;
    c.gpr[0] = 5;
    c.gpr[3] = 0;
    Some(0x801d_9cf0)
}

pub(super) fn simple_close(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 1;
    Some(0x801d_9d20)
}

pub(super) fn prepare_close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<96, 29>(c, m)?;
    zero_path(m, c.gpr[1] + 8).unwrap();
    c.gpr[0] = 0;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, INITIALIZED, c.pc + 104)
}

pub(super) fn simple_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[0];
    branch(c, mode.cmp(&5), mode != 5, 0x801d_9dbc, 8)
}

pub(super) fn access(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = byte(m, c.gpr[29].wrapping_add(0x88))?;
    c.gpr[3] = mode;
    branch(c, mode.cmp(&1), mode != 1, 0x801d_9e0c, 12)
}

pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[29])?;
    call(c, 0x8022_7a40, c.pc + 8)
}

pub(super) fn closed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[29].wrapping_add(0x89), 7)?;
    c.gpr[0] = 7;
    let simple = c.gpr[30] as i32;
    branch(c, simple.cmp(&0), simple != 0, 0x801d_9dfc, 16)
}

pub(super) fn finish_close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[29].wrapping_add(0x8a), 6)?;
    c.gpr[0] = 6;
    call(c, ERROR, c.pc + 12)
}
