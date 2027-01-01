//! ACL framing, link ownership and channel pool initialization.
use super::*;
use crate::direct_sdk::bt_commands::packet::{self, l2cap};

const CHANNEL_SIZE: u32 = 124;

pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let packet = c.gpr[3];
    let header = packet.wrapping_add(half(m, packet.wrapping_add(4))?.into());
    let fields = header.wrapping_add(8);
    m.ram(fields, 4)?;
    m.ram(native::CURRENT, 4)?;
    l2cap::clear_layer(m, packet)?;
    let acl = l2cap::inspect(m, packet, fields).unwrap();
    let length = little(m, fields + 2).unwrap();
    native::set_receiving(m, 0);
    c.gpr[0] = length.into();
    c.gpr[6] = 0;
    c.gpr[24] = BASE;
    c.gpr[7] = header;
    c.gpr[28] = packet;
    c.gpr[3] = acl.connection.into();
    c.gpr[25] = CONTEXT;
    c.gpr[4] = acl.raw.into();
    c.gpr[5] = acl.raw as u8 as u32;
    c.gpr[31] = length.into();
    c.gpr[27] = acl.kind.into();
    call(c, 0x8021_6b34, c.pc + 80)
}

pub(super) fn fragment(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[27];
    branch(c, kind.cmp(&2), kind != 2, 0x8021_552c, 8)
}

pub(super) fn prior(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = native::pending(m, c.gpr[3])?;
    c.gpr[0] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8021_5514, 12)
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(native::CURRENT, 4)?;
    native::attach(m, c.gpr[26], c.gpr[28])?;
    native::set_receiving(m, c.gpr[26]);
    c.gpr[3] = CONTEXT;
    c.gpr[30] = c.gpr[28];
    Some(0x8021_5604)
}

pub(super) fn available(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let packet = c.gpr[30] as i32;
    branch(c, packet.cmp(&0), packet != 0, 0x8021_5614, 8)
}

pub(super) fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdb4, c.pc + 12)
}

pub(super) fn current(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = native::receiving(m)?;
    c.gpr[3] = CONTEXT;
    c.gpr[6] = link;
    branch(c, (link as i32).cmp(&0), link == 0, 0x8021_5650, 20)
}

pub(super) fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = native::pending(m, c.gpr[6])?;
    c.gpr[4] = p;
    branch(c, (p as i32).cmp(&0), p != 0, 0x8021_5658, 12)
}

pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4];
    let (remaining, length) = l2cap::complete(m, p)?;
    c.gpr[0] = remaining as u32;
    c.gpr[3] = length.into();
    c.gpr[5] = length as u8 as u32;
    c.gpr[4] = u32::from(length >> 8);
    let order = i32::from(length).cmp(&remaining);
    branch(c, order, !order.is_gt(), 0x8021_568c, 44)
}

pub(super) fn release(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    native::attach(m, c.gpr[6], 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[4];
    call(c, 0x8021_6aac, c.pc + 28)
}

pub(super) fn role(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(CONTEXT + 8, 1)?;
    native::set_role(m, c.gpr[3], c.gpr[30])?;
    let active = native::link_active(m, CONTEXT + 8).unwrap();
    c.gpr[3] = CONTEXT;
    c.gpr[30] = 0;
    c.gpr[31] = CONTEXT + 8;
    c.gpr[0] = active;
    branch(c, active.cmp(&0), active == 0, 0x8021_56f4, 32)
}

pub(super) fn connecting(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = native::link_state(m, c.gpr[31])?;
    c.gpr[0] = state;
    branch(c, (state as i32).cmp(&2), state != 2, 0x8021_56f4, 12)
}

pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[30].wrapping_add(1);
    c.gpr[30] = index;
    c.gpr[31] = c.gpr[31].wrapping_add(92);
    branch(
        c,
        (index as i32).cmp(&4),
        (index as i32) < 4,
        0x8021_56d4,
        16,
    )
}

pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0x7e8;
    c.gpr[31] = BASE;
    c.gpr[3] = CONTEXT;
    call(c, 0x8000_46b4, c.pc + 36)
}

// The free list spans two separately dispatched blocks. The second
// block consumes the live pointers and offsets left by the first.
pub(super) fn first_links(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x4c40);
    let head = base.wrapping_add(0x178);
    m.ram(head, 3 * CHANNEL_SIZE as usize + 12)?;
    for i in 0..4 {
        let p = head + i * CHANNEL_SIZE;
        native::chain(m, p, p + CHANNEL_SIZE);
    }
    c.gpr[0] = 8;
    c.gpr[3..12].copy_from_slice(&[
        7 * CHANNEL_SIZE,
        7,
        head,
        6 * CHANNEL_SIZE,
        9,
        head + 5 * CHANNEL_SIZE,
        5 * CHANNEL_SIZE,
        head + 4 * CHANNEL_SIZE,
        base,
    ]);
    Some(c.pc + 128)
}

pub(super) fn last_links(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[11];
    let trace = c.gpr[31].wrapping_add(0x4c40);
    m.ram(base, 0x7bc)?;
    m.ram(trace, 1)?;
    m.ram(c.gpr[1], 24)?;
    let first = base + 0x178;
    let offset = c.gpr[0].wrapping_mul(CHANNEL_SIZE);
    let tail = [
        c.gpr[8],
        first.wrapping_add(c.gpr[6]),
        first.wrapping_add(c.gpr[3]),
        first.wrapping_add(offset),
        first.wrapping_add(c.gpr[7].wrapping_mul(CHANNEL_SIZE)),
    ];
    for (i, next) in tail.into_iter().enumerate() {
        native::chain(m, base + 0x368 + i as u32 * CHANNEL_SIZE, next);
    }
    m.write_u32(base + 0x7b0, c.gpr[5]).unwrap();
    m.write_u32(base + 0x7b4, base + 0x5d4).unwrap();
    m.write_u8(base + 1, 0).unwrap();
    m.write_u16(base + 0x7ba, 2).unwrap();
    m.write_u8(trace, 0).unwrap();
    c.gpr[6] = tail[4];
    c.gpr[4] = base + 0x5d4;
    c.gpr[8] = tail[3];
    c.gpr[9] = offset;
    c.gpr[10] = tail[2];
    c.gpr[3] = 0;
    pop::<16, 31>(c, m)
}

pub(super) fn inspect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let header = p.wrapping_add(packet::report_offset(m, p)?.into());
    let acl = l2cap::inspect(m, p, header.wrapping_add(8))?;
    c.gpr[0] = acl.raw.into();
    c.gpr[30] = 0x8034_b3f8;
    c.gpr[27] = p;
    c.gpr[28] = 0;
    c.gpr[31] = header;
    c.gpr[3] = acl.raw as u8 as u32;
    c.gpr[5] = acl.kind.into();
    c.gpr[26] = acl.connection.into();
    branch(c, acl.kind.cmp(&2), acl.kind == 2, 0x8021_5a34, 56)
}

pub(super) fn find_link(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    call(c, 0x8021_6b34, c.pc + 8)
}

pub(super) fn unpack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (total, length, channel) = l2cap::unpack(m, c.gpr[27], c.gpr[31].wrapping_add(10))?;
    c.gpr[4] = length as u8 as u32;
    c.gpr[5] = u32::from(length >> 8);
    c.gpr[0] = length.into();
    c.gpr[6] = total as u8 as u32;
    c.gpr[25] = total.into();
    c.gpr[26] = channel.into();
    c.gpr[24] = length.into();
    branch(c, channel.cmp(&2), channel <= 2, 0x8021_5ba8, 80)
}

pub(super) fn channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[26];
    call(c, 0x8021_7f88, c.pc + 8)
}

pub(super) fn short(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[25];
    branch(c, n.cmp(&4), n < 4, 0x8021_5bc8, 8)
}

pub(super) fn consume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = l2cap::consume(m, c.gpr[27], c.gpr[25] as u16)?;
    let size = c.gpr[25].wrapping_sub(4);
    c.gpr[3] = old;
    c.gpr[4] = size;
    c.gpr[0] = old + 4;
    Some(0x8021_5bf4)
}

pub(super) fn validate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[4] & 65535;
    let expected = c.gpr[24];
    c.gpr[6] = len;
    branch(c, expected.cmp(&len), expected == len, 0x8021_5c30, 12)
}

pub(super) fn route<const CID: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[26];
    branch(c, id.cmp(&CID), id != CID, TARGET, 8)
}

pub(super) fn commands(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[5] = c.gpr[24];
    c.gpr[4] = c.gpr[31].wrapping_add(16);
    call(c, 0x8021_5cec, c.pc + 16)
}

pub(super) fn free(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    call(c, 0x801f_7240, c.pc + 8)
}

pub(super) fn known(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[28] as i32;
    branch(c, p.cmp(&0), p != 0, 0x8021_5cc4, 8)
}

pub(super) fn dispatch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[5] = c.gpr[27];
    c.gpr[4] = 19;
    call(c, 0x8021_3240, c.pc + 16)
}
