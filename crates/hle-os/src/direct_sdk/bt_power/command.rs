//! Power command submission and completion.
use super::*;
pub(super) fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<48, 28>(c, m)?;
    let offset = c.gpr[4].wrapping_mul(SIZE);
    let p = POOL.wrapping_add(offset);
    c.gpr[0] = offset;
    c.gpr[6] = c.gpr[1] + 8;
    c.gpr[31] = 0;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    c.gpr[28] = p;
    c.gpr[4] = p;
    call(c, 0x8020_6258, c.pc + 76)
}
pub(super) fn changed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let previous = byte(m, c.gpr[28].wrapping_add(32))?;
    let mode = c.gpr[3] & 255;
    put(m, c.gpr[1].wrapping_add(16), mode)?;
    c.gpr[4] = previous;
    c.gpr[0] = mode;
    branch(c, previous.cmp(&mode), previous != mode, 0x8020_6448, 20)
}
pub(super) fn flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[28].wrapping_add(33), c.gpr[31])?;
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_6468, 12)
}
pub(super) fn previous(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[28].wrapping_add(32))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_6468, 12)
}
pub(super) fn packet(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, 0x801f_7150, c.pc + 8)
}
pub(super) fn allocated(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[31] = p;
    branch(c, (p as i32).cmp(&0), p != 0, 0x8020_6484, 12)
}
pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[28].wrapping_add(33))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x8020_6498, 12)
}
pub(super) fn activate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = byte(m, c.gpr[1].wrapping_add(16))?;
    m.ram(ACTIVE, 2)?;
    m.write_u8(ACTIVE, c.gpr[30] as u8).unwrap();
    m.write_u8(ACTIVE + 1, c.gpr[29] as u8).unwrap();
    c.gpr[0] = mode;
    c.gpr[4] = BTM;
    branch(c, mode.cmp(&2), mode == 2, 0x8020_6554, 28)
}
struct SniffRequest {
    maximum: u16,
    minimum: u16,
    attempt: u16,
    handle: u16,
    timeout: u16,
}
pub(super) fn sniff(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[1];
    let offset = c.gpr[30].wrapping_mul(STRIDE);
    let req = SniffRequest {
        maximum: half(m, p.wrapping_add(8))?,
        minimum: half(m, p.wrapping_add(10))?,
        attempt: half(m, p.wrapping_add(12))?,
        handle: half(m, c.gpr[4].wrapping_add(offset).wrapping_add(52))?,
        timeout: half(m, p.wrapping_add(14))?,
    };
    c.gpr[0] = offset;
    c.gpr[3] = c.gpr[31];
    c.gpr[4..9].copy_from_slice(&[
        req.handle.into(),
        req.maximum.into(),
        req.minimum.into(),
        req.attempt.into(),
        req.timeout.into(),
    ]);
    call(c, 0x8020_dce4, c.pc + 36)
}
pub(super) fn submitted(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, ACTIVE)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v != 4, 0x8020_65c8, 20)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(ACTIVE, 1)?;
    push::<16, 32>(c, m)?;
    let v = byte(m, ACTIVE).unwrap();
    c.gpr[0] = v;
    c.gpr[4] = BTM;
    branch(c, v.cmp(&4), v >= 4, 0x8020_668c, 32)
}
pub(super) fn slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let offset = c.gpr[0].wrapping_mul(SIZE);
    let v = c.gpr[3] as i32;
    c.gpr[0] = offset;
    c.gpr[5] = c.gpr[4].wrapping_add(offset);
    branch(c, v.cmp(&0), v != 0, 0x8020_662c, 16)
}
pub(super) fn wait(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[5].wrapping_add(0x4ec), 4)?;
    c.gpr[0] = 4;
    c.gpr[4] = 4;
    Some(0x8020_6630)
}
pub(super) fn source(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, ACTIVE + 1)?;
    c.gpr[7] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&128), v == 128, 0x8020_667c, 20)
}
pub(super) fn listener(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7].wrapping_add((c.gpr[0] & 255) * 8);
    let v = byte(m, p.wrapping_add(0x558))? & 2;
    c.gpr[0] = v;
    c.gpr[5] = p;
    branch(c, v.cmp(&0), v == 0, 0x8020_667c, 20)
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[7];
    let offset = byte(m, p.wrapping_add(0x564))? * STRIDE;
    let cb = word(m, c.gpr[5].wrapping_add(0x554))?;
    c.gpr[0] = offset;
    c.gpr[6] = c.gpr[3];
    c.gpr[12] = cb;
    c.gpr[5] = 0;
    c.gpr[3] = p.wrapping_add(offset + 60);
    c.ctr = cb;
    call(c, cb & !3, c.pc + 36)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1].wrapping_add(20), 4)?;
    put(m, ACTIVE, 4)?;
    c.gpr[3] = BTM;
    finish::<16>(c, m)
}
