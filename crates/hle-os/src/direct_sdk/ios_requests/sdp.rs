//! SDP service class lists and callback registration.
use super::*;

pub(super) fn sequence(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<192, 29>(c, m)?;
    let count = c.gpr[5];
    c.gpr[7] = 0;
    c.gpr[31] = c.gpr[1] + 8;
    c.gpr[30] = c.gpr[4];
    c.gpr[4] = 25;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = c.gpr[31];
    c.ctr = count;
    branch(c, count.cmp(&0), count == 0, 0x8022_0374, 60)
}

// The type prefix can overlap the source. The second load also sees
// the preceding high-byte store if the output is a RAM alias.
fn encode(m: &mut Mem, dst: u32, src: u32, tag: u32) -> Option<u32> {
    m.ram(dst, 3)?;
    m.ram(src, 2)?;
    m.write_u8(dst, tag as u8).unwrap();
    let first = half(m, src).unwrap();
    m.write_u8(dst + 1, (first >> 8) as u8).unwrap();
    let last = half(m, src).unwrap();
    m.write_u8(dst + 2, last as u8).unwrap();
    Some(last.into())
}

pub(super) fn item(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    encode(m, c.gpr[31], c.gpr[6], c.gpr[4])?;
    c.xer &= !guest_cpu::XER_CA;
    c.gpr[31] += 3;
    let n = c.gpr[31].wrapping_sub(c.gpr[3]);
    c.gpr[0] = n;
    branch(c, (n as i32).cmp(&77), n as i32 <= 77, 0x8022_0368, 40)
}

pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = c.gpr[7].wrapping_add(1);
    c.gpr[6] = c.gpr[6].wrapping_add(2);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x8022_030c } else { c.pc + 12 })
}

pub(super) fn add<const CLASSES: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let start = c.gpr[1].wrapping_add(8);
    let end = c.gpr[if CLASSES { 8 } else { 31 }];
    if CLASSES {
        c.gpr[4] = 1;
    } else {
        c.gpr[3] = c.gpr[29];
        c.gpr[4] = c.gpr[30];
    }
    c.gpr[5] = 6;
    c.gpr[6] = end.wrapping_sub(start);
    c.gpr[7] = start;
    call(c, 0x8021_ff38, c.pc + if CLASSES { 20 } else { 24 })
}

pub(super) fn classes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<176, 32>(c, m)?;
    let n = c.gpr[4] as i32;
    c.gpr[6] = 0;
    c.gpr[8] = c.gpr[1] + 8;
    branch(c, n.cmp(&0), n == 0, 0x8022_0500, 28)
}

pub(super) fn groups(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[4];
    c.gpr[7] = n.wrapping_add(65528);
    branch(c, n.cmp(&8), n <= 8, 0x8022_04c0, 16)
}

pub(super) fn remaining(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[6] & 65535;
    let count = c.gpr[4];
    c.gpr[7] = index;
    c.gpr[9] = 25;
    c.gpr[0] = count.wrapping_sub(index);
    c.ctr = c.gpr[0];
    branch(c, index.cmp(&count), index >= count, 0x8022_0500, 24)
}

pub(super) fn class(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[0] = encode(m, c.gpr[8], c.gpr[5], c.gpr[9])?;
    c.xer &= !guest_cpu::XER_CA;
    c.gpr[6] = c.gpr[6].wrapping_add(1);
    c.gpr[5] += 2;
    c.gpr[8] += 3;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { c.pc } else { c.pc + 40 })
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 0x4634;
    c.gpr[30] = 0x8034_c728;
    c.gpr[29] = 0x803d_0000;
    c.gpr[3] = 0x803d_5840;
    call(c, 0x8000_46b4, c.pc + 52)
}

struct Limits {
    mtu: u16,
    timeout: u16,
    attribute_bytes: u16,
    services: u16,
}

pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29].wrapping_add(0x5840);
    m.ram(p, 0x4630)?;
    let limits = Limits {
        mtu: 256,
        timeout: 65535,
        attribute_bytes: 240,
        services: 21,
    };
    m.write_u16(p + 4, limits.mtu).unwrap();
    m.write_u8(p + 2, 1).unwrap();
    m.write_u8(p + 32, 1).unwrap();
    m.write_u16(p + 34, limits.timeout).unwrap();
    m.write_u16(p + 0x462c, limits.attribute_bytes).unwrap();
    m.write_u16(p + 0x462e, limits.services).unwrap();
    c.gpr[31] = p;
    c.gpr[11] = limits.timeout.into();
    c.gpr[10] = limits.attribute_bytes.into();
    c.gpr[0] = limits.services.into();
    c.gpr[29] = 0;
    let name = c.gpr[30];
    c.gpr[3..10].copy_from_slice(&[0, name, 0, 0, 1, 0, 0]);
    call(c, 0x8020_78c8, c.pc + 88)
}

pub(super) fn ok<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 255;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, TARGET, 8)
}

pub(super) fn client(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let name = c.gpr[30];
    c.gpr[3..10].copy_from_slice(&[1, name, 0, 0, 1, 0, 0]);
    call(c, 0x8020_78c8, c.pc + 32)
}

pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31].wrapping_add(0x4604);
    let empty = c.gpr[29];
    let table = [
        0x8022_1b78,
        0x8022_1c3c,
        empty,
        0x8022_1dcc,
        0x8022_1f08,
        0x8022_2084,
        0x8022_2400,
        empty,
        0x8022_217c,
        empty,
    ];
    m.ram(p, 45)?;
    m.write_u8(p + 44, empty as u8).unwrap();
    for (i, &v) in table.iter().enumerate() {
        m.write_u32(p + 4 * i as u32, v).unwrap();
    }
    for (r, i) in (5..=11).zip([8, 6, 5, 4, 3, 1, 0]) {
        c.gpr[r] = table[i];
    }
    c.gpr[4] = p;
    c.gpr[3] = 1;
    call(c, 0x8021_2674, c.pc + 112)
}

pub(super) fn sort(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3];
    branch(c, n.cmp(&1), n <= 1, c.lr & !3, 8)
}
