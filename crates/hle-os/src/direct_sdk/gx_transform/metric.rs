//! Graphics performance counter selection and reset commands.
use super::*;

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let id = word(m, gx.wrapping_add(0x5ec))?;
    let index = id.wrapping_sub(11);
    c.gpr[5] = gx;
    c.gpr[6] = id;
    c.gpr[0] = index;
    branch(c, index.cmp(&15), index <= 15, 0x801c_9e70, 20)
}
pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[6];
    branch(c, id.cmp(&10), id <= 10, 0x801c_9e50, 8)
}
pub(super) fn reset_first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    xf(m, 0x1006);
    m.write_u32(FIFO, 0).unwrap();
    c.gpr[7] = DEVICE;
    c.gpr[0] = 0;
    c.gpr[6] = 0x1006;
    Some(0x801c_9e9c)
}
pub(super) fn second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = word(m, c.gpr[5].wrapping_add(0x5f0))?;
    c.gpr[6] = id;
    branch(c, id.cmp(&8), id <= 8, 0x801c_9ec8, 12)
}
pub(super) fn reset_second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    bp(m, 0x6700_0000);
    c.gpr[6] = DEVICE;
    c.gpr[0] = 0x6700_0000;
    Some(0x801c_9f18)
}
pub(super) fn set<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (id, offset, limit, target) = if FIRST {
        (c.gpr[3], 0x5ec, 34, 0x801c_a33c)
    } else {
        (c.gpr[4], 0x5f0, 21, 0x801c_a630)
    };
    store(m, c.gpr[5].wrapping_add(offset), id)?;
    branch(c, id.cmp(&limit), id > limit, target, 12)
}
pub(super) fn marker(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[5].wrapping_add(2);
    m.ram(addr, 2)?;
    m.write_u16(addr, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cp = word(m, c.gpr[13].wrapping_sub(0x4dec))?;
    let addr = cp.wrapping_add(4);
    if cp != 0xcc00_0000 {
        m.ram(addr, 2)?;
    }
    m.write_u16(addr, 4).unwrap();
    c.gpr[3] = cp;
    c.gpr[0] = 4;
    Some(c.lr & !3)
}
