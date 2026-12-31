//! Vendor command submission and completion records.
use super::*;
const CALLBACK: u32 = BTM + 0x61c;
const BUSY: u32 = BTM + 0x650;
pub(super) fn arguments(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, LEVEL)?;
    c.gpr[7] = BTM;
    c.gpr.copy_within(3..7, 27);
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v < 4, 0x8020_3820, 36)
}
pub(super) fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BUSY)?;
    c.gpr[31] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v == 0, 0x8020_385c, 20)
}
pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let size = c.gpr[28].wrapping_add(11);
    c.gpr[0] = size;
    c.gpr[3] = size & 0xffff;
    call(c, 0x801f_6fb0, c.pc + 12)
}
pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = c.gpr[30];
    store(m, c.gpr[31].wrapping_add(0x61c), cb)?;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_3884, 12)
}
pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(0x650), 1)?;
    c.gpr[0] = 1;
    c.gpr.copy_within(27..30, 4);
    call(c, 0x8020_f254, c.pc + 24)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(CALLBACK, 4)?;
    m.ram(BUSY, 1)?;
    push::<288, 31>(c, m)?;
    let cb = word(m, CALLBACK).unwrap();
    m.write_u8(BUSY, 0).unwrap();
    m.write_u32(CALLBACK, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[6] = BTM;
    c.gpr[7] = c.gpr[3];
    c.gpr[3] = c.gpr[1] + 12;
    c.gpr[31] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_3920, 56)
}
struct CommandReply {
    opcode: u16,
    length: u16,
}
pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[1].wrapping_add(8);
    m.ram(p, 4)?;
    let reply = CommandReply {
        opcode: c.gpr[4] as u16,
        length: c.gpr[5] as u16,
    };
    m.write_u16(p, reply.opcode).unwrap();
    m.write_u16(p + 2, reply.length).unwrap();
    c.gpr[4] = c.gpr[7];
    call(c, COPY, c.pc + 16)
}
pub(super) fn notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[12] = c.gpr[31];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.ctr = c.gpr[31];
    call(c, c.ctr & !3, c.pc + 16)
}
pub(super) fn listener(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, BTM + 0x56c)?;
    c.gpr[4] = BTM;
    c.gpr[0] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_3958, 20)
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, BTM + 0x56c, c.gpr[3])?;
    c.gpr[4] = BTM;
    c.gpr[3] = 0;
    Some(c.lr & !3)
}
