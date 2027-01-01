//! Link requests, connection completion and timeouts.
use super::*;

pub(super) fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = 2;
    call(c, 0x801f_7150, c.pc + 36)
}

pub(super) fn found<const DEST: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[DEST] = p;
    branch(c, (p as i32).cmp(&0), (p == 0) == ZERO, TARGET, 12)
}

pub(super) fn lookup<const SRC: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[SRC];
    call(c, TARGET, c.pc + 8)
}

pub(super) fn accept(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let role = c.gpr[3];
    native::set_role(m, c.gpr[31], role)?;
    c.gpr[0] = role;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = role & 255;
    call(c, 0x8020_cfe8, c.pc + 24)
}

pub(super) fn arm(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    native::set_link_state(m, c.gpr[31], 3)?;
    c.gpr[0] = 3;
    c.gpr[3] = c.gpr[31].wrapping_add(16);
    c.gpr[4] = 2;
    c.gpr[5] = 60;
    call(c, 0x801f_a320, c.pc + 24)
}

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<48, 28>(c, m)?;
    m.write_u8(c.gpr[1] + 14, c.gpr[3] as u8).unwrap();
    c.gpr.copy_within(3..6, 28);
    c.gpr[4] = c.gpr[5];
    c.gpr[5] = 6;
    c.gpr[3] = c.gpr[1] + 8;
    call(c, 0x8000_4364, c.pc + 60)
}

pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8021_6aac, c.pc + 8)
}

pub(super) fn connecting(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = native::link_state(m, c.gpr[3])?;
    c.gpr[5] = state;
    branch(c, (state as i32).cmp(&3), state == 3, 0x8021_4948, 12)
}

pub(super) fn assign(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = c.gpr[1].wrapping_add(14);
    m.ram(status, 1)?;
    native::set_handle(m, c.gpr[3], c.gpr[29] as u16)?;
    let code = byte(m, status).unwrap();
    c.gpr[0] = code;
    branch(c, code.cmp(&0), code != 0, 0x8021_4a2c, 16)
}

pub(super) fn connected(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    native::set_link_state(m, c.gpr[3], 4)?;
    c.gpr[0] = 4;
    c.gpr[3] = c.gpr[30];
    call(c, 0x8020_2460, c.pc + 16)
}

pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let role = native::role(m, c.gpr[31])?;
    let p = c.gpr[5];
    c.gpr[7] = role;
    c.gpr[4] = p.wrapping_add(34);
    c.gpr[6] = c.gpr[29];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[5] = p.wrapping_add(53);
    call(c, 0x8020_0310, c.pc + 24)
}

pub(super) fn schedule(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x8021_67ac, c.pc + 8)
}

pub(super) fn stop(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(16);
    call(c, 0x801f_a390, c.pc + 8)
}

pub(super) fn head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[30] = native::head(m, c.gpr[31])?;
    Some(0x8021_49d4)
}

pub(super) fn more(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[30] as i32;
    branch(c, p.cmp(&0), p != 0, 0x8021_49c0, 8)
}

pub(super) fn test_field<
    const SRC: usize,
    const OFFSET: u32,
    const DEST: usize,
    const VALUE: i32,
    const EQ: bool,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = match OFFSET {
        4 => native::link_state(m, c.gpr[SRC])?,
        8 => native::head(m, c.gpr[SRC])?,
        _ => word(m, c.gpr[SRC].wrapping_add(OFFSET))?,
    };
    c.gpr[DEST] = field;
    let order = (field as i32).cmp(&VALUE);
    branch(c, order, order.is_eq() == EQ, TARGET, 12)
}

pub(super) fn restart(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(16);
    c.gpr[4] = 2;
    c.gpr[5] = 60;
    call(c, 0x801f_a320, c.pc + 16)
}

pub(super) fn success(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = pop::<48, 28>(c, m)?;
    c.gpr[3] = 1;
    Some(dest)
}

pub(super) fn checked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 30>(c, m)?;
    m.write_u8(c.gpr[1] + 14, c.gpr[5] as u8).unwrap();
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = c.gpr[5];
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = c.gpr[1] + 8;
    c.gpr[5] = 6;
    call(c, 0x8000_4364, c.pc + 48)
}

pub(super) fn channels(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let first = native::head(m, c.gpr[3])?;
    c.gpr[0] = u32::from(c.gpr[30] == 0);
    c.gpr[3] = first;
    c.gpr[31] = c.gpr[0].wrapping_neg();
    Some(0x8021_4b3c)
}

pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = native::next(m, c.gpr[3])?;
    c.gpr[0] = c.gpr[31].wrapping_add(8);
    c.gpr[30] = next;
    c.gpr[4] = c.gpr[0] & 255;
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, DISPATCH, c.pc + 20)
}

pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[30];
    c.gpr[3] = p;
    branch(c, (p as i32).cmp(&0), p != 0, 0x8021_4b24, 12)
}

pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3].wrapping_add(4);
    m.ram(p, 4)?;
    push::<16, 30>(c, m)?;
    let state = native::link_state(m, c.gpr[3]).unwrap();
    c.gpr[0] = state;
    c.gpr[30] = c.gpr[3];
    branch(c, (state as i32).cmp(&2), state == 2, 0x8021_4cc4, 36)
}

pub(super) fn mode<const VALUE: i32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, TARGET, 8)
}

pub(super) fn flush(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x8021_4f04, c.pc + 16)
}
