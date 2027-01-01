//! NAND initialization, title directory, type queries and completion.
use super::*;
pub(super) const HOME: u32 = 0x8039_5de0;

pub(super) fn initialized(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = word(m, c.gpr[13].wrapping_sub(STATUS))?;
    c.gpr[0] = status.wrapping_sub(2).leading_zeros();
    c.gpr[3] = u32::from(status == 2);
    Some(c.lr & !3)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 30>(c, m)?;
    c.gpr[31] = STATE;
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(STATUS))? as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&1), v != 1, 0x801d_a898, 12)
}

pub(super) fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x801d_a974)
}

pub(super) fn set<const VALUE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(STATUS), VALUE)?;
    c.gpr[0] = VALUE;
    call(c, 0x801b_1180, c.pc + 12)
}

pub(super) fn check<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rc = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[3];
    branch(c, rc.cmp(&0), rc != 0, TARGET, 12)
}

pub(super) fn title(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801d_66e0, c.pc + 8)
}

pub(super) fn home(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[1].wrapping_add(8);
    let high = word(m, addr)?;
    let low = word(m, addr.wrapping_add(4))?;
    c.gpr[5] = HOME;
    c.gpr[3] = high;
    c.gpr[4] = low;
    call(c, 0x801d_6640, c.pc + 20)
}

pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = HOME;
    c.gpr[3] = c.gpr[31].wrapping_add(96);
    call(c, STRCPY, c.pc + 16)
}

pub(super) fn register(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0xa0);
    call(c, 0x801b_32d0, c.pc + 8)
}

pub(super) fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x5ff8))?;
    call(c, 0x801a_b1c0, c.pc + 8)
}

pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[4];
    call(c, ERROR, c.pc + 24)
}

pub(super) fn query(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    c.gpr[31] = c.gpr[7];
    call(c, STRLEN, c.pc + 24)
}

pub(super) fn buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    zero_path(m, c.gpr[1].wrapping_add(16))?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[27];
    call(c, STRLEN, c.pc + 76)
}

pub(super) fn resolve(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = CURRENT_DIR;
    c.gpr[5] = c.gpr[27];
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    call(c, 0x801d_a370, c.pc + 20)
}

pub(super) fn private(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = STATE + 0xbc;
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    c.gpr[5] = 9;
    call(c, STRNCMP, c.pc + 20)
}

pub(super) fn allowed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    compare(c, 0.cmp(&0));
    Some(0x801d_ae00)
}

pub(super) fn directory(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = c.gpr[1].wrapping_add(8);
    store(m, count, 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[1].wrapping_add(16);
    c.gpr[5] = count;
    c.gpr[4] = 0;
    call(c, 0x8022_6940, c.pc + 24)
}

pub(super) fn file(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30], 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = 0;
    c.gpr[11] = c.gpr[1].wrapping_add(112);
    call(c, 0x802d_cdc0, c.pc + 20)
}

pub(super) fn get_type(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(STATUS);
    m.ram(addr, 4)?;
    push::<16, 32>(c, m)?;
    let v = word(m, addr).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&2), v == 2, 0x801d_ae90, 24)
}

pub(super) fn submit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5..8].fill(0);
    call(c, 0x801d_ab90, c.pc + 16)
}
