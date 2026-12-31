//! Mode change callbacks and synchronous link state.
use super::*;
pub(super) fn lookup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..7, 25);
    c.gpr[3] = c.gpr[4];
    call(c, 0x8020_028c, c.pc + 24)
}
pub(super) fn index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[3] & 255;
    c.gpr[29] = i;
    branch(c, i.cmp(&4), i >= 4, 0x8020_68ac, 12)
}
pub(super) fn link(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[29].wrapping_mul(STRIDE);
    let mode = c.gpr[27] as i32;
    c.gpr[30] = offset;
    c.gpr[24] = BTM;
    c.gpr[31] = BTM.wrapping_add(offset);
    branch(c, mode.cmp(&0), mode != 0, 0x8020_6740, 24)
}
pub(super) fn store_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = BTM.wrapping_add(c.gpr[29].wrapping_mul(SIZE));
    let dst = base.wrapping_add(0x4ea);
    let mode = c.gpr[27];
    m.ram(dst, 3)?;
    m.write_u8(dst + 2, mode as u8).unwrap();
    m.write_u16(dst, c.gpr[28] as u16).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = BTM;
    c.gpr[4] = base;
    branch(c, (mode as i32).cmp(&0), mode != 0, 0x8020_6774, 36)
}
pub(super) fn range(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[27] as i32;
    c.gpr[5] = c.gpr[4].wrapping_add(0x4d6);
    branch(c, v.cmp(&0), v != 0, 0x8020_6790, 12)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[4].wrapping_add(0x4ed))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x8020_67ac, 12)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BTM + 0x558)? & 2;
    c.gpr[24] = BTM;
    c.gpr[29] = 0;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_67e0, 24)
}
pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[24].wrapping_add(0x558))? & 2;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_67e0, 12)
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[24].wrapping_add(0x554))?;
    c.gpr[12] = cb;
    c.gpr[4] = c.gpr[27];
    c.gpr[5] = c.gpr[28];
    c.gpr[6] = c.gpr[25];
    c.gpr[3] = c.gpr[31].wrapping_add(60);
    c.ctr = cb;
    call(c, cb & !3, c.pc + 28)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[29].wrapping_add(1);
    c.gpr[29] = i;
    c.gpr[24] = c.gpr[24].wrapping_add(8);
    branch(c, (i as i32).cmp(&2), (i as i32) < 2, 0x8020_67b8, 16)
}
pub(super) fn check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = BTM.wrapping_add(c.gpr[30]);
    let v = byte(m, p.wrapping_add(0x14f))?;
    c.gpr[3] = BTM;
    c.gpr[28] = p;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x8020_68ac, 24)
}
pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = 0x802f_7050;
    let settings = [
        word(m, src)?,
        word(m, src + 4)?,
        word(m, src + 8)?,
        word(m, src + 12)?,
    ];
    m.ram(BTM + 0x18f6, 20)?;
    m.write_u16(BTM + 0x18f6, u16::MAX).unwrap();
    for (i, v) in settings.into_iter().enumerate() {
        m.write_u32(BTM + 0x18f8 + i as u32 * 4, v).unwrap();
        c.gpr[6 - i] = v;
    }
    m.write_u8(BTM + 0x1909, 2).unwrap();
    c.gpr[7] = BTM;
    c.gpr[8] = 65535;
    c.gpr[0] = 2;
    Some(c.lr & !3)
}
pub(super) fn unpark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = BTM + 0x1854;
    let state = u32::from(half(m, p + 8)?);
    c.gpr[28] = BTM;
    c.gpr.copy_within(3..6, 23);
    c.gpr[27] = 0;
    c.gpr[26] = p;
    c.gpr[30] = 0xd0000;
    c.gpr[31] = 0x8035_0000;
    c.gpr[21] = 0x8035_0000;
    c.gpr[22] = 3;
    c.gpr[0] = state;
    branch(c, state.cmp(&6), state != 6, 0x8020_6c48, 56)
}
pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[26].wrapping_add(8))?);
    c.gpr[0] = v;
    branch(c, v.cmp(&6), v != 6, 0x8020_6c48, 12)
}
pub(super) fn step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[27].wrapping_add(1);
    c.gpr[27] = i;
    c.gpr[26] = c.gpr[26].wrapping_add(52);
    branch(c, i.cmp(&3), i < 3, 0x8020_6b24, 16)
}
