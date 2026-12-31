//! L2CAP channel and service lookups and RFCOMM registration.
use super::*;
const SERVICES: u32 = CONTEXT + 0x650;
const RFCOMM: u32 = 0x803d_5428;

pub(super) fn bounds(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let id = c.gpr[4];
    c.gpr[5] = 0;
    branch(c, id.cmp(&64), id < 64, 0x8021_7fdc, 12)
}

pub(super) fn slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = CONTEXT + (c.gpr[4].wrapping_sub(64) & 65535) * 124;
    let used = byte(m, base + 0x178)?;
    c.gpr[0] = used;
    c.gpr[4] = base;
    c.gpr[5] = base + 0x178;
    branch(c, used.cmp(&0), used != 0, 0x8021_7fc4, 40)
}

pub(super) fn owner(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = word(m, c.gpr[5].wrapping_add(16))?;
    let link = c.gpr[3];
    c.gpr[0] = p;
    branch(c, link.cmp(&p), link == p, 0x8021_7fdc, 12)
}

pub(super) fn channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[5];
    Some(c.lr & !3)
}

pub(super) fn first<const ALLOC: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, SERVICES)?;
    c.gpr[4] = SERVICES;
    c.gpr[0] = used;
    c.gpr[5] = 0;
    c.ctr = if ALLOC { 8 } else { 2 };
    branch(
        c,
        used.cmp(&0),
        (used != 0) == ALLOC,
        if ALLOC { 0x8021_801c } else { 0x8021_8078 },
        36,
    )
}

pub(super) fn occupied(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, c.gpr[4])?;
    c.gpr[0] = used;
    branch(c, used.cmp(&0), used != 0, 0x8021_801c, 12)
}

pub(super) fn claim(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4];
    m.ram(p, 4)?;
    m.write_u8(p, 1).unwrap();
    m.write_u16(p + 2, c.gpr[3] as u16).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = p;
    Some(c.lr & !3)
}

pub(super) fn advance<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    c.gpr[4] = c.gpr[4].wrapping_add(44);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { TARGET } else { c.pc + 12 })
}

pub(super) fn psm(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = u32::from(half(m, c.gpr[4].wrapping_add(2))?);
    let wanted = c.gpr[3];
    c.gpr[0] = id;
    branch(c, id.cmp(&wanted), id != wanted, 0x8021_8078, 12)
}

pub(super) fn next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[4].wrapping_add(44);
    let used = byte(m, p)?;
    c.gpr[0] = used;
    c.gpr[4] = p;
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    branch(c, used.cmp(&0), used == 0, c.pc + 36, 16)
}

pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(c.lr & !3)
}

pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[4].wrapping_add(2);
    m.ram(field, 1)?;
    push::<16, 30>(c, m)?;
    let present = byte(m, field).unwrap();
    c.gpr[0] = present;
    branch(c, present.cmp(&0), present == 0, 0x8021_82bc, 32)
}

pub(super) fn mtu(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = half(m, c.gpr[4].wrapping_add(4))?;
    let dst = c.gpr[3].wrapping_add(56);
    m.ram(dst, 2)?;
    m.write_u16(dst, value).unwrap();
    c.gpr[0] = value.into();
    branch(c, value.cmp(&0x69b), value <= 0x69b, 0x8021_82bc, 16)
}

pub(super) fn has_flush(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = half(m, c.gpr[4].wrapping_add(34))?;
    c.gpr[0] = value.into();
    branch(c, value.cmp(&0), value == 0, 0x8021_8378, 12)
}

pub(super) fn flush(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    let owner = word(m, p.wrapping_add(16))?;
    let dst = p.wrapping_add(60);
    let src = c.gpr[4].wrapping_add(34);
    let limit = owner.wrapping_add(50);
    m.ram(dst, 2)?;
    m.ram(src, 2)?;
    m.ram(limit, 2)?;
    m.write_u16(dst, c.gpr[0] as u16).unwrap();
    let requested = half(m, src).unwrap();
    let current = half(m, limit).unwrap();
    c.gpr[31] = owner;
    c.gpr[3] = requested.into();
    c.gpr[0] = current.into();
    branch(
        c,
        requested.cmp(&current),
        requested >= current,
        0x8021_8378,
        24,
    )
}

pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(CONTEXT + 8, 1)?;
    push::<16, 30>(c, m)?;
    let used = byte(m, CONTEXT + 8).unwrap();
    c.gpr[0] = used;
    c.gpr[3] = CONTEXT;
    c.gpr[31] = 0;
    c.gpr[30] = CONTEXT + 8;
    branch(c, used.cmp(&0), used == 0, 0x8021_8414, 48)
}

pub(super) fn walk(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[31].wrapping_add(1);
    c.gpr[31] = n;
    c.gpr[30] = c.gpr[30].wrapping_add(92);
    branch(c, (n as i32).cmp(&4), (n as i32) < 4, 0x8021_83f4, 16)
}

pub(super) fn clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = 0x803d_0000;
    c.gpr[3..6].copy_from_slice(&[RFCOMM, 0, 0x418]);
    call(c, 0x8000_46b4, c.pc + 36)
}

pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(0x5428);
    m.ram(p, 0x415)?;
    m.write_u8(p + 0x65, 1).unwrap();
    m.write_u8(p + 0x414, 5).unwrap();
    c.gpr[3] = p;
    c.gpr[4] = 1;
    c.gpr[0] = 5;
    call(c, 0x8021_a1c0, c.pc + 24)
}

pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = RFCOMM + 20;
    let callbacks = [
        0x8021_a23c,
        0x8021_a2c8,
        0,
        0x8021_a3cc,
        0x8021_a4d4,
        0x8021_a5e0,
        0,
        0x8021_a5dc,
        0x8021_a704,
        0x8021_a9a4,
    ];
    m.ram(table, 40)?;
    for (i, &target) in callbacks.iter().enumerate() {
        m.write_u32(table + i as u32 * 4, target).unwrap();
    }
    c.gpr[3] = 3;
    c.gpr[4] = table;
    for (reg, index) in (5..=11).zip([9, 8, 7, 5, 4, 3, 1]) {
        c.gpr[reg] = callbacks[index];
    }
    c.gpr[0] = 0;
    Some(0x8021_2674)
}
