//! Command completion and status messages.
use super::*;
use crate::direct_sdk::bt_commands::packet;
pub(super) fn command(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let op = c.gpr[3] as i32;
    c.gpr[6] = c.gpr[3];
    branch(c, op.cmp(&0xc14), op == 0xc14, 0x8020_b25c, 12)
}
pub(super) fn stored(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[4];
    Some(0x8020_3d1c)
}
pub(super) fn route<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = c.gpr[5];
    Some(TARGET)
}
pub(super) fn group(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let group = c.gpr[3] & 0xfc00;
    c.gpr[3] = group;
    c.gpr[0] = group;
    branch(c, group.cmp(&0xfc00), group != 0xfc00, c.lr & !3, 16)
}
pub(super) fn vendor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = c.gpr[6];
    Some(0x8020_38c8)
}
// Read the opcode only after publishing the command credits. The packet
// and the counter may refer to the same physical bytes.
fn publish(m: &mut Mem, p: u32) -> u32 {
    let credits = byte(m, p).unwrap();
    m.write_u16(HCI + 0x80, packet::complete(credits as u8))
        .unwrap();
    le(m, p + 1).unwrap()
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 3)?;
    m.ram(HCI + 0x80, 2)?;
    push::<32, 28>(c, m)?;
    let op = publish(m, p);
    c.gpr[0] = op;
    c.gpr[31] = HCI;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = p;
    c.gpr[3] = op & 255;
    c.gpr[30] = op;
    branch(c, op.cmp(&0xc03), op == 0xc03, 0x8020_b380, 80)
}
pub(super) fn special<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&0xc35), v == 0xc35, TARGET, 8)
}
pub(super) fn pop_packet<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG].wrapping_add(0x70);
    call(c, 0x801f_78f0, c.pc + 8)
}
pub(super) fn original(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let op = packet::opcode(m, c.gpr[3], c.gpr[3].wrapping_add(8))?;
    let expected = c.gpr[30];
    c.gpr[0] = op;
    c.gpr[4] = op & 255;
    branch(
        c,
        expected.cmp(&0xfc4c),
        expected != 0xfc4c,
        0x8020_b348,
        28,
    )
}
pub(super) fn matched(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (got, expected) = (c.gpr[0], c.gpr[30]);
    branch(c, got.cmp(&expected), got == expected, 0x8020_b348, 8)
}
pub(super) fn remaining<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[REG] = HCI;
    c.gpr[3] = HCI + 0x70;
    call(c, 0x801f_7a90, c.pc + 16)
}
pub(super) fn empty<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, TARGET, 8)
}
pub(super) fn cancel<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG].wrapping_add(76);
    call(c, 0x801f_a390, c.pc + 8)
}
pub(super) fn dispatch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let length = c.gpr[29].wrapping_sub(3);
    c.gpr[0] = length;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[28].wrapping_add(3);
    c.gpr[5] = length & 65535;
    call(c, 0x8020_b14c, c.pc + 20)
}
pub(super) fn drain(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x8020_ac78, c.pc + 8)
}
pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<48, 30>(c, m)?;
    let op = c.gpr[3] as i32;
    c.gpr[6] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    branch(c, op.cmp(&0x802), op == 0x802, 0x8020_b404, 36)
}
pub(super) fn power(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x8020_65ec, c.pc + 8)
}
pub(super) fn envelope(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 4)?;
    m.ram(HCI + 0x80, 2)?;
    let status = byte(m, p)?;
    let op = publish(m, p + 1);
    c.gpr[4] = HCI;
    c.gpr[29] = status;
    c.gpr[0] = op;
    c.gpr[31] = 0;
    c.gpr[27] = 0;
    c.gpr[3] = op & 255;
    c.gpr[28] = op;
    branch(c, op.cmp(&0xc03), op == 0xc03, 0x8020_b6a4, 56)
}
pub(super) fn saved(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let packet = c.gpr[3];
    let base = packet.wrapping_add(u32::from(half(m, packet.wrapping_add(4))?));
    let op = packet::opcode(m, packet, base.wrapping_add(8))?;
    let expected = c.gpr[28];
    c.gpr[0] = op;
    c.gpr[3] = op & 255;
    c.gpr[27] = base.wrapping_add(10);
    c.gpr[6] = op;
    branch(c, op.cmp(&expected), op == expected, 0x8020_b670, 40)
}
pub(super) fn deliver(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[27];
    call(c, 0x8020_b3bc, c.pc + 16)
}
pub(super) fn release(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, 0x801f_7240, c.pc + 8)
}
