//! Peer data framing, queue boundaries and link credits.
use super::*;
use crate::direct_sdk::bt_commands::packet::{self, l2cap};

const BUFFERS: u32 = BASE + 0x1650;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[4] as i32;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    branch(c, p.cmp(&0), p == 0, 0x8021_45c0, 16)
}

pub(super) fn empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = half(m, c.gpr[3].wrapping_add(120))?;
    c.gpr[0] = n.into();
    branch(c, n.cmp(&0), n == 0, 0x8021_45c0, 12)
}

pub(super) fn supplied(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[4] as i32;
    branch(c, p.cmp(&0), p != 0, 0x8021_45d4, 8)
}

pub(super) fn dequeue<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG].wrapping_add(112);
    call(c, 0x801f_78f0, c.pc + 8)
}

pub(super) fn prepare<const POPPED: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if POPPED {
        c.gpr[28] = c.gpr[3];
    }
    c.gpr[31] = BUFFERS;
    c.gpr[30] = 0x8035_0000;
    c.gpr[29] = BASE;
    Some(0x8021_46fc)
}

pub(super) fn room(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = packet::report_offset(m, c.gpr[28])?;
    c.gpr[5] = n.into();
    branch(c, n.cmp(&9), n >= 9, 0x8021_4624, 12)
}

// Resolve the two dependent handle reads before publishing any bytes.
// Compare physical byte addresses because guest RAM has several mirrors.
struct FrameUpdate {
    fields: u32,
    length: u16,
    offset: u16,
}

impl FrameUpdate {
    fn predict<const N: usize>(
        &self,
        m: &Mem,
        addr: u32,
        extra: Option<(u32, u8)>,
    ) -> Option<[u8; N]> {
        let input = m.ram(addr, N)?;
        let fields = m.ram(self.fields, 4)?;
        let [a, b] = self.length.to_be_bytes();
        let [x, y] = self.offset.to_be_bytes();
        let new = [a, b, x, y];
        let mut bytes: [u8; N] = input.try_into().ok()?;
        for (i, b) in input.iter().enumerate() {
            if let Some(index) = fields.iter().position(|f| std::ptr::eq(f, b)) {
                bytes[i] = new[index];
            }
            if let Some((p, value)) = extra {
                if std::ptr::eq(&m.ram(p, 1)?[0], b) {
                    bytes[i] = value;
                }
            }
        }
        Some(bytes)
    }
}

pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let frame = c.gpr[28];
    let fields = frame.wrapping_add(2);
    let (length, offset) = l2cap::reserve(half(m, fields)?, c.gpr[5] as u16);
    let update = FrameUpdate {
        fields,
        length,
        offset,
    };
    let header = frame.wrapping_add(update.offset.into());
    let dest = header.wrapping_add(8);
    let owner = c.gpr[27].wrapping_add(16);
    let limit = c.gpr[31].wrapping_add(124);
    m.ram(dest, 2)?;
    m.ram(limit, 2)?;
    let first = u32::from_be_bytes(update.predict(m, owner, None)?).wrapping_add(40);
    let low = u16::from_be_bytes(update.predict(m, first, None)?) as u8;
    let second = u32::from_be_bytes(update.predict(m, owner, Some((dest, low)))?).wrapping_add(40);
    m.ram(second, 2)?;
    m.write_u16(fields + 2, update.offset).unwrap();
    m.write_u16(fields, update.length).unwrap();
    m.write_u8(dest, low).unwrap();
    let high = (half(m, second).unwrap() >> 8) as u8 | 32;
    m.write_u8(dest + 1, high).unwrap();
    l2cap::outgoing::<2>(m, frame);
    let max = half(m, limit).unwrap();
    let size = half(m, fields).unwrap();
    c.gpr[0] = max.into();
    c.gpr[5] = header;
    c.gpr[4] = size.into();
    c.gpr[3] = dest + 2;
    c.xer &= !guest_cpu::XER_CA;
    branch(c, size.cmp(&max), size <= max, 0x8021_4690, 84)
}

pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let size = c.gpr[28].wrapping_add(2);
    let cid = c.gpr[27].wrapping_add(22);
    let owner = c.gpr[27].wrapping_add(16);
    m.ram(p, 6)?;
    m.ram(size, 2)?;
    m.ram(cid, 2)?;
    m.ram(owner, 4)?;
    let (len, total) = if l2cap::overlaps(m, p, 6, size, 2) || l2cap::overlaps(m, p, 6, cid, 2) {
        // Each store can replace the source of the next byte.
        m.write_u8(p, c.gpr[4] as u8).unwrap();
        m.write_u8(p + 1, (half(m, size).unwrap() >> 8) as u8)
            .unwrap();
        m.write_u8(p + 2, half(m, size).unwrap().wrapping_sub(4) as u8)
            .unwrap();
        let len = half(m, size).unwrap();
        m.write_u8(p + 3, (len.wrapping_sub(4) >> 8) as u8).unwrap();
        m.write_u8(p + 4, native::remote_cid(m, c.gpr[27]).unwrap() as u8)
            .unwrap();
        m.write_u8(
            p + 5,
            (native::remote_cid(m, c.gpr[27]).unwrap() >> 8) as u8,
        )
        .unwrap();
        let total = u32::from(half(m, size).unwrap()) + 4;
        m.write_u16(size, total as u16).unwrap();
        (len, total)
    } else {
        let len = packet::report_length(m, c.gpr[28]).unwrap();
        let (mut bytes, stored) = l2cap::frame(len, native::remote_cid(m, c.gpr[27]).unwrap());
        // The low byte survived the dispatch in r4. The remaining
        // fields were loaded from the live buffer in this block.
        bytes[0] = c.gpr[4] as u8;
        for (i, b) in bytes.into_iter().enumerate() {
            m.write_u8(p + i as u32, b).unwrap();
        }
        m.write_u16(size, stored).unwrap();
        (len, u32::from(len) + 4)
    };
    l2cap::outgoing::<8>(m, c.gpr[28]);
    c.gpr[0] = total;
    c.gpr[3] = native::owner(m, c.gpr[27]).unwrap();
    c.gpr[4] = 0;
    c.gpr[5] = c.gpr[28];
    c.gpr[6] = len.into();
    c.xer &= !guest_cpu::XER_CA;
    call(c, 0x8021_4f04, c.pc + 96)
}

pub(super) fn queued<const POPPED: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if POPPED {
        c.gpr[28] = c.gpr[3];
    }
    let p = c.gpr[28] as i32;
    branch(
        c,
        p.cmp(&0),
        p != 0,
        0x8021_45e8,
        if POPPED { 12 } else { 8 },
    )
}

pub(super) fn lower(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[4].wrapping_add(2);
    m.ram(field, 2)?;
    m.ram(BUFFERS + 126, 2)?;
    push::<16, 32>(c, m)?;
    let size = packet::report_length(m, c.gpr[4]).unwrap();
    let limit = half(m, BUFFERS + 126).unwrap();
    c.gpr[0] = c.gpr[4];
    c.gpr[6] = BUFFERS;
    c.gpr[7] = size.into();
    c.gpr[5] = limit.into();
    branch(c, size.cmp(&limit), size > limit, 0x8021_4e60, 40)
}

pub(super) fn credits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (window, global, left) = native::send(m, c.gpr[3])?;
    c.gpr[3] = c.gpr[0];
    c.gpr[4..8].copy_from_slice(&[0x2100, global, TRACE, window]);
    c.gpr[0] = left;
    call(c, 0x801f_9b50, c.pc + 56)
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = finish::<16>(c, m)?;
    c.gpr[3] = 1;
    Some(dest)
}
