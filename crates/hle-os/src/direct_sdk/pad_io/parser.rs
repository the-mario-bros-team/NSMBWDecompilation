//! HID input dispatch and report buffer publication.
use super::*;

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = byte(m, c.gpr[4])?;
    let off = (c.gpr[3] & 255) << 2;
    let control = word(m, TABLE + off)?;
    let index = kind.wrapping_sub(32) & 255;
    c.gpr[5] = kind;
    c.gpr[31] = TABLE;
    c.gpr[30] = off;
    c.gpr[25] = c.gpr[3];
    c.gpr[0] = index;
    c.gpr[29] = control;
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = 0;
    branch(c, index.cmp(&31), index > 31, 0x801e_6ce8, 48)
}
pub(super) fn buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = word(m, c.gpr[31].wrapping_add(c.gpr[30]))?;
    let kind = byte(m, c.gpr[26])?;
    let sample = SampleBuffer::read(m, control, true)?;
    c.gpr[4] = control;
    c.gpr[28] = c.gpr[3];
    c.gpr[5] = kind;
    c.gpr[0] = sample.offset;
    c.gpr[3] = sample.base;
    c.gpr[24] = sample.data();
    branch(c, kind.cmp(&62), kind == 62, 0x801e_6c64, 36)
}
pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[24];
    c.gpr[4] = 0;
    c.gpr[5] = STRIDE;
    call(c, ZERO, c.pc + 16)
}
pub(super) fn dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = byte(m, c.gpr[26])?.wrapping_sub(32) << 2;
    let target = word(m, PARSERS.wrapping_add(off))?;
    c.gpr[4] = c.gpr[26];
    c.gpr[6] = PARSERS;
    c.gpr[3] = c.gpr[25];
    c.gpr[0] = off;
    c.gpr[5] = c.gpr[24];
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 44)
}
pub(super) fn status<const ERROR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[26], 1)?;
    if ERROR {
        put(m, c.gpr[24].wrapping_add(41), 0xfc)?;
    }
    let kind = byte(m, c.gpr[26]).unwrap();
    c.gpr[0] = kind;
    branch(
        c,
        kind.cmp(&62),
        kind == 62,
        0x801e_6ccc,
        if ERROR { 20 } else { 12 },
    )
}
pub(super) fn swap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = word(m, c.gpr[31].wrapping_add(c.gpr[30]))?;
    let addr = control.wrapping_add(SELECTOR);
    let next = u32::from(byte(m, addr)? == 0);
    put(m, addr, next)?;
    c.gpr[3] = c.gpr[28];
    c.gpr[0] = next;
    call(c, RESTORE, c.pc + 28)
}
pub(super) fn notify<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[25];
    call(c, TARGET, c.pc + 8)
}
pub(super) fn leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    c.gpr[3] = c.gpr[27];
    call(c, 0x802d_cdb4, c.pc + 12)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let control = word(m, slot(c))?;
    let base = control.wrapping_add(0x998);
    m.ram(base, 20)?;
    m.write_u32(base, 0).unwrap();
    m.write_u32(base + 4, 0).unwrap();
    m.write_u16(base + 8, 0).unwrap();
    m.write_u32(base + 12, 0).unwrap();
    m.write_u32(base + 16, 0).unwrap();
    c.gpr[4] = TABLE;
    c.gpr[3] = control;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
