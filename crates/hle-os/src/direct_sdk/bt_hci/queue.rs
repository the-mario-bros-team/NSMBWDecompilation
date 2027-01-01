//! Controller command credits, deferred packets and connection events.
use super::*;
use crate::direct_sdk::bt_commands::packet;
const PUSH: u32 = 0x801f_7670;
pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let p = c.gpr[3];
    c.gpr[31] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_acc0, 36)
}
pub(super) fn waiting(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = u32::from(half(m, HCI + 0x6c)?);
    c.gpr[3] = HCI;
    c.gpr[0] = n;
    branch(c, n.cmp(&0), n == 0, 0x8020_acc0, 20)
}
pub(super) fn enqueue(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[3].wrapping_add(0x64);
    call(c, PUSH, c.pc + 12)
}
pub(super) fn credits<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = packet::credits(m, HCI + 0x80)?;
    if CLEAR {
        c.gpr[31] = 0;
    }
    c.gpr[4] = HCI;
    c.gpr[0] = v;
    branch(
        c,
        v.cmp(&0),
        v != 0,
        0x8020_acf4,
        if CLEAR { 24 } else { 20 },
    )
}
pub(super) fn state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, STATE)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x8020_acf4, 20)
}
pub(super) fn refill(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4];
    let count = half(m, p.wrapping_add(0x6c))?;
    m.ram(p.wrapping_add(0x80), 2)?;
    let n = packet::refill(count);
    write_half(m, p.wrapping_add(0x80), n)?;
    c.gpr[0] = n;
    drain(c, m)
}
pub(super) fn drain(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x803d_0000;
    c.gpr[30] = HCI;
    Some(0x8020_adc0)
}
pub(super) fn pop_packet(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30].wrapping_add(0x64);
    call(c, 0x801f_78f0, c.pc + 8)
}
pub(super) fn received<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[REG] = p;
    branch(c, (p as i32).cmp(&0), p == 0, TARGET, 12)
}
pub(super) fn opcode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let packet = c.gpr[31];
    let offset = u32::from(half(m, packet.wrapping_add(4))?);
    let op = packet::opcode(m, packet, packet.wrapping_add(offset + 8))?;
    c.gpr[0] = op;
    c.gpr[3] = op & 255;
    branch(c, op.cmp(&0xc03), op == 0xc03, 0x8020_ada4, 36)
}
pub(super) fn special(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let op = c.gpr[0];
    branch(c, op.cmp(&0xc35), op == 0xc35, 0x8020_ada4, 8)
}
pub(super) fn allocate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, 0x801f_7150, c.pc + 8)
}
pub(super) fn header(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = 8;
    call(c, COPY, c.pc + 12)
}
struct PacketCopy {
    dst_offset: u16,
    src_offset: u16,
    length: u16,
}
pub(super) fn payload(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[29];
    let src = c.gpr[31];
    let body = PacketCopy {
        dst_offset: half(m, dst.wrapping_add(4))?,
        src_offset: half(m, src.wrapping_add(4))?,
        length: half(m, src.wrapping_add(2))?,
    };
    c.gpr[3] = dst.wrapping_add(u32::from(body.dst_offset) + 8);
    c.gpr[0] = body.src_offset.into();
    c.gpr[5] = body.length.into();
    c.gpr[4] = src.wrapping_add(u32::from(body.src_offset) + 8);
    call(c, COPY, c.pc + 32)
}
pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    packet::saved(m, c.gpr[29]);
    c.gpr[4] = c.gpr[29];
    c.gpr[3] = c.gpr[30].wrapping_add(0x70);
    call(c, PUSH, c.pc + 12)
}
pub(super) fn timer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30].wrapping_add(76);
    c.gpr[4] = 60;
    c.gpr[5] = 8;
    call(c, 0x801f_a320, c.pc + 16)
}
pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[30].wrapping_add(0x80);
    let credits = half(m, p)?;
    let remain = packet::send(credits);
    m.write_u16(p, remain as u16).unwrap();
    c.gpr[5] = credits.into();
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x2000;
    c.gpr[0] = remain;
    call(c, 0x801f_9b50, c.pc + 24)
}
pub(super) fn more<const CLEAR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = packet::credits(m, c.gpr[30].wrapping_add(0x80))?;
    if CLEAR {
        c.gpr[31] = 0;
    }
    c.gpr[0] = n;
    branch(
        c,
        n.cmp(&0),
        n != 0,
        0x8020_ad00,
        if CLEAR { 16 } else { 12 },
    )
}
pub(super) fn defer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = HCI + 0x64;
    c.gpr[4] = c.gpr[31];
    call(c, PUSH, c.pc + 20)
}
pub(super) fn connected(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 11)?;
    push::<48, 30>(c, m)?;
    let high = byte(m, p + 2).unwrap();
    let status = byte(m, p).unwrap();
    let low = byte(m, p + 1).unwrap();
    reverse::<6>(m, p + 3, c.gpr[1] + 8).unwrap();
    let kind = byte(m, p + 9).unwrap();
    let flags = byte(m, p + 10).unwrap();
    c.gpr[0] = kind;
    c.gpr[31] = status;
    c.gpr[4] = low | (high << 8);
    c.gpr[5] = low;
    c.gpr[30] = c.gpr[4] & 0xfff;
    c.gpr[6] = flags;
    branch(c, kind.cmp(&1), kind != 1, 0x8020_ae94, 108)
}
pub(super) fn report(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_933c, c.pc + 16)
}
pub(super) fn link(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, 0x8021_4870, c.pc + 16)
}
pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 10)?;
    push::<32, 32>(c, m)?;
    reverse::<6>(m, p, c.gpr[1] + 12).unwrap();
    let last = reverse::<3>(m, p + 6, c.gpr[1] + 8).unwrap();
    let kind = byte(m, p + 9).unwrap();
    c.gpr[0] = last;
    c.gpr[5] = kind;
    branch(c, kind.cmp(&1), kind != 1, 0x8020_af50, 96)
}
pub(super) fn forward(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(12);
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    call(c, 0x8020_885c, c.pc + 12)
}
