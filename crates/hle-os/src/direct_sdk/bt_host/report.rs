//! Remote feature completion, packet type selection and link notifications.
use super::*;
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[3], 1)?;
    push::<32, 28>(c, m)?;
    let status = byte(m, c.gpr[3]).unwrap();
    c.gpr[0] = status;
    c.gpr[4] = BTM;
    c.gpr[31] = FIRST;
    branch(c, status.cmp(&0), status != 0, 0x8020_1074, 52)
}
struct HandleBytes {
    high: u8,
    low: u8,
}
pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let wire = HandleBytes {
        high: byte(m, p.wrapping_add(2))? as u8,
        low: byte(m, p.wrapping_add(1))? as u8,
    };
    let flag = active(m, c.gpr[31])?;
    c.gpr[4] = u16::from_le_bytes([wire.low, wire.high]).into();
    c.gpr[5] = wire.low.into();
    c.gpr[0] = flag;
    c.ctr = 4;
    branch(c, flag.cmp(&0), flag == 0, 0x8020_106c, 40)
}
pub(super) fn matches(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = u32::from(half(m, c.gpr[31])?);
    let wanted = c.gpr[4];
    c.gpr[0] = handle;
    branch(c, handle.cmp(&wanted), handle != wanted, 0x8020_106c, 12)
}
pub(super) fn features(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3].wrapping_add(3);
    let dst = c.gpr[31].wrapping_add(0x110);
    m.ram(src, 8)?;
    m.ram(dst, 8)?;
    // A previous store may change the next source byte.
    for i in 0..8 {
        let v = byte(m, src + i).unwrap();
        m.write_u8(dst + i, v as u8).unwrap();
        c.gpr[0] = v;
    }
    c.gpr[3] = c.gpr[4];
    call(c, FIND, c.pc + 72)
}
pub(super) fn save(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31].wrapping_add(0x110);
    c.gpr[5] = 8;
    c.gpr[3] = c.gpr[3].wrapping_add(0x77);
    call(c, COPY, c.pc + 16)
}
struct PacketTypes {
    mask: u16,
    level: u32,
}
pub(super) fn packet_types(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let types = PacketTypes {
        mask: half(m, BTM + 0x654)?,
        level: byte(m, BTM + 0x636)?,
    };
    c.gpr[3] = types.level;
    c.gpr[0] = !0x3306;
    c.gpr[5] = types.mask.into();
    c.gpr[4] = c.gpr[5] & 0xcc18;
    c.gpr[30] = c.gpr[4] & c.gpr[0];
    branch(c, types.level.cmp(&3), types.level < 3, 0x8020_0f60, 36)
}
pub(super) fn extended(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, BTM + 0x27c0)?;
    c.gpr[0] = level;
    c.gpr[30] = (c.gpr[4] | (c.gpr[5] & 0x3306)) & 0xffff;
    c.gpr[3] = BTM;
    branch(c, level.cmp(&4), level < 4, 0x8020_0f8c, 32)
}
pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = half(m, c.gpr[31])?.into();
    c.gpr[4] = c.gpr[30] & 0xffff;
    call(c, 0x8020_d568, c.pc + 12)
}
pub(super) fn status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_0fa4, 8)
}
pub(super) fn policy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(2);
    m.ram(p, 2)?;
    m.ram(BTM + 0x4c4, 2)?;
    m.write_u16(p, c.gpr[30] as u16).unwrap();
    let v = u32::from(half(m, BTM + 0x4c4).unwrap());
    c.gpr[4] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_0fc4, 24)
}
pub(super) fn apply(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(8);
    c.gpr[4] = c.gpr[4].wrapping_add(0x4c4);
    call(c, 0x8020_0ad8, c.pc + 12)
}
pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let timeout = half(m, BTM + 0x4c6)?;
    let flag = active(m, FIRST)?;
    c.gpr[3] = BTM;
    c.gpr[30] = 0;
    c.gpr[28] = timeout.into();
    c.gpr[29] = FIRST;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag == 0, 0x8020_1000, 32)
}
pub(super) fn compare(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(8);
    c.gpr[4] = c.gpr[31].wrapping_add(8);
    c.gpr[5] = 6;
    call(c, COMPARE, c.pc + 16)
}
pub(super) fn role(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29];
    m.ram(p.wrapping_add(0x10e), 2)?;
    m.ram(p.wrapping_add(0x11a), 1)?;
    m.write_u16(p.wrapping_add(0x10e), c.gpr[28] as u16)
        .unwrap();
    let role = byte(m, p.wrapping_add(0x11a)).unwrap();
    c.gpr[0] = role;
    branch(c, role.cmp(&0), role != 0, 0x8020_1038, 16)
}
pub(super) fn set_timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = half(m, c.gpr[29])?.into();
    c.gpr[4] = c.gpr[28];
    call(c, 0x8020_ea68, c.pc + 12)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = word(m, BTM + 0x4c8)?;
    c.gpr[3] = BTM;
    c.gpr[12] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_1074, 20)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let slot = c.gpr[31];
    c.gpr[3] = slot.wrapping_add(8);
    c.gpr[4] = slot.wrapping_add(14);
    c.gpr[5] = slot.wrapping_add(17);
    c.gpr[6] = slot.wrapping_add(0x110);
    c.gpr[7] = 1;
    c.ctr = c.gpr[12];
    call(c, c.ctr & !3, c.pc + 28)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[31].wrapping_add(STRIDE);
    count_down(c, 0x8020_0eb8, 8)
}
