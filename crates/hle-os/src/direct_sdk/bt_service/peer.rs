//! Outbound L2CAP headers and peer configuration options.
use super::*;

pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, CONTEXT + 8)?;
    c.gpr[4] = CONTEXT + 8;
    c.gpr[0] = used;
    branch(c, used.cmp(&0), used == 0, 0x8021_6b5c, 20)
}

pub(super) fn handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = u32::from(half(m, c.gpr[4].wrapping_add(40))?);
    let wanted = c.gpr[3];
    c.gpr[0] = id;
    branch(c, id.cmp(&wanted), id != wanted, c.pc + 20, 12)
}

pub(super) fn selected(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[4];
    Some(c.lr & !3)
}

pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4].wrapping_add(92);
    let used = byte(m, p)?;
    c.gpr[0] = used;
    c.gpr[4] = p;
    branch(c, used.cmp(&0), used == 0, c.pc + 32, 12)
}

pub(super) fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr.copy_within(3..7, 28);
    c.gpr[3] = 2;
    call(c, 0x801f_7150, c.pc + 52)
}

struct SignalingHeader {
    handle: u32,
    length: u32,
    code: u8,
    identifier: u8,
}

pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    m.ram(p, 20)?;
    m.ram(c.gpr[1], 40)?;
    let h = SignalingHeader {
        handle: c.gpr[28] | 0x2000,
        length: c.gpr[29],
        code: c.gpr[30] as u8,
        identifier: c.gpr[31] as u8,
    };
    let acl = h.length.wrapping_add(8);
    let channel = h.length.wrapping_add(4);
    m.write_u16(p + 4, 0).unwrap();
    m.write_u16(p + 2, h.length.wrapping_add(12) as u16)
        .unwrap();
    for (off, value) in [(8, h.handle), (10, acl), (12, channel), (14, 1)] {
        m.write_u8(p + off, value as u8).unwrap();
        m.write_u8(p + off + 1, (value >> 8) as u8).unwrap();
    }
    m.write_u8(p + 16, h.code).unwrap();
    m.write_u8(p + 17, h.identifier).unwrap();
    m.write_u8(p + 18, h.length as u8).unwrap();
    m.write_u8(p + 19, (h.length >> 8) as u8).unwrap();
    c.gpr[8] = 0;
    c.gpr[5] = signed_high(c, channel);
    c.gpr[7] = ((h.handle as i32) >> 8) as u32;
    c.gpr[9] = acl;
    c.gpr[6] = ((acl as i32) >> 8) as u32;
    c.gpr[10] = channel;
    c.gpr[4] = 1;
    pop::<32, 28>(c, m)
}

// A stack save may overwrite even one byte of the owner pointer.
// Resolve the later address before committing any frame stores.
fn owner<const SIZE: u32, const FIRST: usize>(c: &Cpu, m: &Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(SIZE);
    m.ram(sp, SIZE as usize + 8)?;
    let src = m.ram(c.gpr[3].wrapping_add(16), 4)?;
    let mut bytes: [u8; 4] = src.try_into().ok()?;
    let saves = (FIRST..32).map(|i| (top - 4 * (32 - i) as u32, c.gpr[i]));
    for (dst, v) in [(sp, top), (top + 4, c.lr)].into_iter().chain(saves) {
        for (i, b) in m.ram(dst, 4)?.iter().enumerate() {
            if let Some(j) = src.iter().position(|s| std::ptr::eq(s, b)) {
                bytes[j] = v.to_be_bytes()[i];
            }
        }
    }
    Some(u32::from_be_bytes(bytes))
}

pub(super) fn connect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = owner::<32, 29>(c, m)?;
    let id = c.gpr[3].wrapping_add(54);
    let handle = link.wrapping_add(40);
    m.ram(handle, 2)?;
    m.ram(id, 1)?;
    push::<32, 29>(c, m)?;
    c.gpr.copy_within(3..6, 29);
    c.gpr[3] = half(m, handle).unwrap().into();
    c.gpr[6] = byte(m, id).unwrap();
    c.gpr[4] = 8;
    c.gpr[5] = 3;
    call(c, 0x8021_6bd4, c.pc + 60)
}

// Input is big endian. The low-byte store can affect the high-byte read.
fn copy_pair(m: &mut Mem, src: u32, dst: u32) -> u32 {
    m.write_u8(dst, half(m, src).unwrap() as u8).unwrap();
    let high = half(m, src).unwrap() >> 8;
    m.write_u8(dst + 1, high as u8).unwrap();
    high.into()
}

pub(super) fn reply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let slot = c.gpr[29];
    m.ram(p, 28)?;
    m.ram(slot, 24)?;
    copy_pair(m, slot + 20, p + 20);
    copy_pair(m, slot + 22, p + 22);
    let result = c.gpr[30];
    let status = c.gpr[31];
    m.write_u8(p + 24, result as u8).unwrap();
    m.write_u8(p + 25, (result >> 8) as u8).unwrap();
    m.write_u8(p + 26, status as u8).unwrap();
    m.write_u8(p + 27, (status >> 8) as u8).unwrap();
    c.gpr[6] = signed_high(c, result);
    c.gpr[0] = (status >> 8) & 255;
    c.gpr[5] = p;
    c.gpr[4] = 0;
    c.gpr[3] = word(m, slot + 16).unwrap();
    call(c, 0x8021_4f04, c.pc + 80)
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = owner::<16, 30>(c, m)?;
    let counter = link.wrapping_add(49);
    let id = c.gpr[3].wrapping_add(53);
    let mtu = c.gpr[4].wrapping_add(2);
    m.ram(counter, 1)?;
    m.ram(id, 1)?;
    m.ram(mtu, 1)?;
    push::<16, 30>(c, m)?;
    let old = byte(m, counter).unwrap();
    m.write_u8(counter, (old + 1) as u8).unwrap();
    m.write_u8(id, (old + 1) as u8).unwrap();
    let present = byte(m, mtu).unwrap();
    c.gpr[0] = present;
    c.gpr[7] = 0;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[6] = link;
    c.gpr[5] = old;
    branch(c, present.cmp(&0), present == 0, 0x8021_7034, 64)
}

pub(super) fn size<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let present = byte(m, c.gpr[4].wrapping_add(if FIRST { 32 } else { 6 }))?;
    c.gpr[7] = if FIRST {
        4
    } else {
        c.gpr[7].wrapping_add(4) & 65535
    };
    c.gpr[0] = present;
    branch(
        c,
        present.cmp(&0),
        present == 0,
        if FIRST { 0x8021_7048 } else { 0x8021_705c },
        if FIRST { 16 } else { 20 },
    )
}

pub(super) fn build<const REPLY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = word(m, c.gpr[3].wrapping_add(16))?;
    let id = byte(m, c.gpr[30].wrapping_add(if REPLY { 54 } else { 53 }))?;
    let handle = half(m, link.wrapping_add(40))?;
    let size = if REPLY {
        c.gpr[5].wrapping_add(6)
    } else {
        c.gpr[7].wrapping_add(4)
    };
    c.gpr[3] = handle.into();
    c.gpr[0] = size;
    c.gpr[6] = id;
    c.gpr[4] = size & 65535;
    c.gpr[5] = if REPLY { 5 } else { 4 };
    call(c, 0x8021_6bd4, c.pc + 28)
}

pub(super) fn allocated<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[5] = p;
    branch(c, (p as i32).cmp(&0), p != 0, TARGET, 12)
}

pub(super) fn options<const REPLY: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let cid = c.gpr[30].wrapping_add(22);
    let cfg = c.gpr[31];
    m.ram(p, if REPLY { 26 } else { 24 })?;
    m.ram(cid, 2)?;
    m.ram(cfg, 3)?;
    c.gpr[6] = copy_pair(m, cid, p + 20);
    m.write_u8(p + 22, 0).unwrap();
    m.write_u8(p + 23, 0).unwrap();
    if REPLY {
        copy_pair(m, cfg, p + 24);
    }
    let present = byte(m, cfg + 2).unwrap();
    c.gpr[0] = present;
    c.gpr[4] = p + if REPLY { 26 } else { 24 };
    c.xer &= !guest_cpu::XER_CA;
    branch(
        c,
        present.cmp(&0),
        present == 0,
        if REPLY { 0x8021_7410 } else { 0x8021_7118 },
        if REPLY { 68 } else { 48 },
    )
}

pub(super) fn option<const MTU: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[4];
    let src = c.gpr[31].wrapping_add(if MTU { 4 } else { 34 });
    let flag = c.gpr[31].wrapping_add(if MTU { 32 } else { 6 });
    m.ram(dst, 4)?;
    m.ram(src, 2)?;
    m.ram(flag, 1)?;
    m.write_u8(dst, if MTU { 1 } else { 2 }).unwrap();
    m.write_u8(dst + 1, 2).unwrap();
    copy_pair(m, src, dst + 2);
    let present = byte(m, flag).unwrap();
    if MTU {
        c.gpr[3] = 1;
    }
    c.gpr[0] = present;
    c.xer &= !guest_cpu::XER_CA;
    c.gpr[4] = dst + 4;
    branch(
        c,
        present.cmp(&0),
        present == 0,
        if MTU { 0x8021_7148 } else { 0x8021_7254 },
        if MTU { 52 } else { 48 },
    )
}

pub(super) fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[30].wrapping_add(16))?;
    c.gpr[4] = 0;
    call(c, 0x8021_4f04, c.pc + 12)
}

pub(super) fn response(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[4].wrapping_add(2);
    m.ram(field, 1)?;
    push::<16, 30>(c, m)?;
    let flag = byte(m, field).unwrap();
    c.gpr[0] = flag;
    c.gpr[5] = 0;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    branch(c, flag.cmp(&0), flag == 0, 0x8021_7318, 44)
}
