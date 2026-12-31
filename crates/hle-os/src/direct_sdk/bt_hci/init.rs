//! Core controller defaults, service records and GAP callback table.
use super::*;
const GAP: u32 = 0x803d_4340;
const CLEAR: u32 = 0x8000_46b4;
pub(super) fn core(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x8020_5bd4, c.pc + 16)
}
pub(super) fn clear<const IS_GAP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = if IS_GAP { 0x3ac } else { 0x84 };
    c.gpr[31] = 0x803d_0000;
    c.gpr[3] = if IS_GAP { GAP } else { HCI };
    call(c, CLEAR, c.pc + 36)
}
pub(super) fn limits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x1650);
    let dst = base.wrapping_add(0x7e);
    m.ram(c.gpr[1], 24)?;
    m.ram(dst, 4)?;
    m.write_u16(dst, 0x2a4).unwrap();
    m.write_u16(dst + 2, 1).unwrap();
    c.gpr[3] = base;
    c.gpr[4] = 0x2a4;
    pop::<16, 31>(c, m)
}
pub(super) fn record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<288, 30>(c, m)?;
    let sp = c.gpr[1];
    m.write_u32(sp + 16, 0).unwrap();
    m.write_u16(sp + 8, 0x1002).unwrap();
    c.gpr[0] = 0x1002;
    c.gpr[3] = sp + 20;
    c.gpr[4] = sp + 16;
    c.gpr[31] = 0;
    call(c, 0x8021_f5c0, c.pc + 48)
}
pub(super) fn result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 65535;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_ba14, 8)
}
pub(super) fn buffer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(22);
    c.gpr[30] = dst;
    c.gpr[4] = 0;
    c.gpr[3] = dst;
    c.gpr[5] = 250;
    call(c, CLEAR, c.pc + 20)
}
pub(super) fn attach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[1].wrapping_add(22);
    m.ram(p, 9)?;
    m.write_u16(p, 15).unwrap();
    m.write_u16(p + 2, 1).unwrap();
    m.write_u8(p + 8, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[1].wrapping_add(16);
    call(c, 0x8021_f260, c.pc + 32)
}
pub(super) fn service(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[1].wrapping_add(16))?;
    c.gpr[6] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 5;
    c.gpr[5] = 1;
    call(c, 0x8022_02d0, c.pc + 20)
}
pub(super) fn attribute(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[1].wrapping_add(12);
    m.ram(p, 8)?;
    m.write_u8(p, 0).unwrap();
    let handle = word(m, p + 4).unwrap();
    m.write_u8(p + 1, 1).unwrap();
    c.gpr[0] = 0x8001;
    c.gpr[4] = 0x8001;
    c.gpr[3] = handle;
    c.gpr[7] = p;
    c.gpr[5] = 1;
    c.gpr[6] = 2;
    call(c, 0x8021_ff38, c.pc + 48)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<288, 30>(c, m)?;
    c.gpr[3] = 1;
    Some(next)
}
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x4340);
    let p = base.wrapping_add(32);
    m.ram(p, 9)?;
    let open = 0x8020_c7e8;
    let close = 0x8020_c7f4;
    m.write_u32(p, open).unwrap();
    m.write_u32(p + 4, close).unwrap();
    m.write_u8(p + 8, 5).unwrap();
    c.gpr[5] = open;
    c.gpr[3] = close;
    c.gpr[4] = base;
    c.gpr[0] = 5;
    call(c, 0x8020_bad4, c.pc + 40)
}
pub(super) fn callbacks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handlers = [
        0x8020_bb44,
        0x8020_bcd0,
        0,
        0x8020_beac,
        0x8020_bfe8,
        0x8020_c1d4,
        0,
        0,
        0x8020_c3cc,
        0x8020_c4dc,
    ];
    let table = GAP + 0x84;
    m.ram(table, 40)?;
    for (i, addr) in handlers.into_iter().enumerate() {
        m.write_u32(table + 4 * i as u32, addr).unwrap();
    }
    c.gpr[10] = handlers[0];
    c.gpr[9] = GAP;
    c.gpr[8] = handlers[1];
    c.gpr[7] = handlers[3];
    c.gpr[6] = handlers[4];
    c.gpr[5] = handlers[5];
    c.gpr[4] = handlers[8];
    c.gpr[3] = handlers[9];
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
