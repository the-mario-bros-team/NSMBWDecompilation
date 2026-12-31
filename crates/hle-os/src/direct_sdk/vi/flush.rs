//! Move pending VI values into the shadow consumed at retrace.
use super::upload::{Pending, Shadow};
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = SCAN;
    call(c, 0x801b_1140, c.pc + 12)
}
pub(super) fn merge(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = get(c, m, 0x4e80)? | get(c, m, 0x4e90)?;
    let mut shadow = Shadow::read(c, m)?;
    let updates = Pending::read(c, m)?;
    write(c, m, 0x4e80, field);
    write(c, m, 0x4e90, 0);
    c.gpr[4] = shadow.high;
    c.gpr[5] = shadow.low;
    shadow.high |= updates.high;
    shadow.low |= updates.low;
    shadow.publish(c, m);
    c.gpr[30] = c.gpr[3];
    c.gpr[28] = c.gpr[31].wrapping_add(0x78);
    c.gpr[29] = c.gpr[31];
    c.gpr[0] = shadow.high;
    c.gpr[3] = shadow.low;
    c.gpr[27] = u32::MAX;
    Some(0x801b_dd7c)
}
pub(super) fn index(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let updates = Pending::read(c, m)?;
    let bit = updates.high.leading_zeros();
    c.gpr[0] = bit;
    c.gpr[3] = updates.low & c.gpr[27];
    branch(c, bit.cmp(&32), bit == 32, 0x801b_dd38, 24)
}
pub(super) fn submit<const LOWER: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let index = if LOWER {
        32 + c.gpr[3].leading_zeros()
    } else {
        c.gpr[0]
    };
    let offset = index << 1;
    let value = half(m, c.gpr[28].wrapping_add(offset))?;
    let addr = c.gpr[29].wrapping_add(offset);
    m.ram(addr, 2)?;
    m.write_u16(addr, value).unwrap();
    c.gpr[0] = value.into();
    c.gpr[3] = 0;
    c.gpr[4] = 1;
    c.gpr[5] = 63u32.wrapping_sub(index);
    carry(c, index <= 63);
    call(c, 0x802d_d1ec, 0x801b_dd5c)
}
pub(super) fn pending<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    Pending::read(c, m)?.check(c, m, CLEAR, 0x801b_dd8c, 0x801b_dd1c)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = word(m, c.gpr[31].wrapping_add(0x120))?;
    check_words(c, m, &[0x4e18, 0x4e1c, 0x4e54])?;
    write(c, m, 0x4e18, 1);
    write(c, m, 0x4e1c, 1);
    write(c, m, 0x4e54, buffer);
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 1;
    c.gpr[0] = buffer;
    call(c, 0x801b_1180, c.pc + 32)
}
