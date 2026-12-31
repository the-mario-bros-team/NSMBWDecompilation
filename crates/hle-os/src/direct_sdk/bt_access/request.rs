//! Incoming connection requests and remote name completion.
use super::*;
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x197a, 1)?;
    push::<32, 29>(c, m)?;
    let v = byte(m, BTM + 0x197a).unwrap();
    c.gpr[0] = v;
    c.gpr[5] = BTM;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    branch(c, v.cmp(&0), v == 0, 0x8020_88f0, 52)
}
pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = BTM;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = 6;
    c.gpr[3] = BTM + 0x27b4;
    call(c, COPY, c.pc + 24)
}
pub(super) fn class(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30];
    c.gpr[3] = c.gpr[31].wrapping_add(0x27ba);
    c.gpr[5] = 3;
    call(c, COPY, c.pc + 16)
}
pub(super) fn forward(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, 0x8021_471c, c.pc + 8)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, BTM + 0x1978, c.gpr[3])?;
    c.gpr[6] = BTM;
    c.gpr[4] = 255;
    c.gpr[5] = 6;
    c.gpr[3] = BTM + 0x1954;
    Some(0x8000_46b4)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x1978, 1)?;
    push::<16, 32>(c, m)?;
    let v = byte(m, BTM + 0x1978).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = BTM;
    branch(c, v.cmp(&3), v != 3, 0x8020_89d4, 32)
}
pub(super) fn name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[27] = p;
    c.gpr[28] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_8acc, 20)
}
pub(super) fn record(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    Some(0x8020_8b74)
}
pub(super) fn copy_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28];
    c.gpr[3] = c.gpr[31].wrapping_add(53);
    c.gpr[5] = 64;
    call(c, COPY, c.pc + 16)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(0x76);
    let flags = byte(m, p)? | 8;
    m.ram(BTM + 0x192c, 4)?;
    put(m, p, flags)?;
    let cb = word(m, BTM + 0x192c).unwrap();
    c.gpr[0] = flags;
    c.gpr[29] = BTM;
    c.gpr[28] = 0;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_8c0c, 36)
}
pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[29].wrapping_add(0x192c))?;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_8c0c, 12)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[28].wrapping_add(1);
    c.gpr[28] = i;
    c.gpr[29] = c.gpr[29].wrapping_add(4);
    branch(c, (i as i32).cmp(&2), (i as i32) < 2, 0x8020_8bec, 16)
}
pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(0x7f), 0)?;
    c.gpr[29] = 0;
    let status = c.gpr[30] as i32;
    branch(c, status.cmp(&0), status == 0, 0x8020_8d34, 16)
}
pub(super) fn result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[5] = v;
    branch(c, v.cmp(&1), v == 1, 0x8020_8d68, 12)
}
pub(super) fn callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[31].wrapping_add(4))?;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_8d68, 12)
}
