//! Discovery database initialization and local device identity attributes.
use super::*;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[27] = p;
    c.gpr[26] = c.gpr[4];
    c.gpr.copy_within(5..9, 28);
    branch(c, (p as i32).cmp(&0), p == 0, 0x8021_ec78, 32)
}

pub(super) fn minimum(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[4];
    branch(c, n.cmp(&108), n < 108, 0x8021_ec78, 8)
}

pub(super) fn attributes(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[7];
    branch(c, n.cmp(&12), n > 12, 0x8021_ec78, 8)
}

pub(super) fn uuids(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[5];
    branch(c, n.cmp(&3), n <= 3, 0x8021_ecb4, 8)
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[26];
    c.gpr[4] = 0;
    call(c, 0x8000_46b4, c.pc + 12)
}

struct DiscoverySpace {
    capacity: u32,
    cursor: u32,
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[27];
    m.ram(p, 108)?;
    let db = DiscoverySpace {
        capacity: c.gpr[26].wrapping_sub(108),
        cursor: p + 108,
    };
    m.write_u32(p, db.capacity).unwrap();
    m.write_u32(p + 4, db.capacity).unwrap();
    m.write_u32(p + 8, 0).unwrap();
    m.write_u32(p + 104, db.cursor).unwrap();
    c.gpr[5] = db.capacity;
    c.gpr[0] = db.cursor;
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    let n = c.gpr[28] as i32;
    branch(c, n.cmp(&0), n == 0, 0x8021_eebc, 40)
}

pub(super) fn groups(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[28];
    c.gpr[3] = n.wrapping_add(65528);
    branch(c, n.cmp(&8), n <= 8, 0x8021_ee68, 16)
}

pub(super) fn remaining(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[4] & 65535;
    let n = c.gpr[28];
    c.gpr[3] = index;
    c.gpr[0] = n.wrapping_sub(index);
    c.ctr = c.gpr[0];
    branch(c, index.cmp(&n), index >= n, 0x8021_eebc, 20)
}

pub(super) fn copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[29];
    let base = c.gpr[27].wrapping_add((c.gpr[4] & 65535) * 20);
    let dst = base.wrapping_add(16);
    m.ram(src, 20)?;
    m.ram(dst, 20)?;
    // Each pair is sampled before either store. The next pair sees both.
    for off in [0, 8] {
        let a = word(m, src + off).unwrap();
        let b = word(m, src + off + 4).unwrap();
        m.write_u32(dst + off, a).unwrap();
        m.write_u32(dst + off + 4, b).unwrap();
        c.gpr[3] = a;
    }
    let last = word(m, src + 16).unwrap();
    m.write_u32(dst + 16, last).unwrap();
    c.gpr[0] = last;
    c.gpr[5] = base;
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    c.gpr[29] = src + 20;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { c.pc } else { c.pc + 64 })
}

pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[27].wrapping_add(12);
    m.ram(dst, 2)?;
    m.write_u16(dst, c.gpr[28] as u16).unwrap();
    let n = c.gpr[30] as i32;
    c.gpr[5] = 0;
    branch(c, n.cmp(&0), n == 0, 0x8021_ef78, 16)
}

pub(super) fn sort(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[27];
    call(c, 0x8022_4244, c.pc + 12)
}

pub(super) fn finish_db(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[27].wrapping_add(76);
    m.ram(dst, 2)?;
    m.write_u16(dst, c.gpr[30] as u16).unwrap();
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, c.pc + 16)
}

pub(super) fn device(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out = c.gpr[4];
    m.ram(out, 4)?;
    push::<32, 28>(c, m)?;
    m.write_u16(c.gpr[1] + 12, 0x1200).unwrap();
    m.write_u32(out, 0).unwrap();
    c.gpr[0] = 0x1200;
    c.gpr[31] = 0;
    c.gpr[29] = c.gpr[3];
    c.gpr[28] = out;
    let p = c.gpr[3] as i32;
    branch(c, p.cmp(&0), p != 0, 0x8021_f2a4, 60)
}

pub(super) fn primary<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let primary = byte(m, c.gpr[REG].wrapping_add(8))?;
    c.gpr[0] = primary;
    branch(c, primary.cmp(&1), primary != 1, TARGET, 12)
}

pub(super) fn existing(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = word(m, LAST)?;
    c.gpr[3] = SDP;
    c.gpr[30] = handle;
    branch(c, (handle as i32).cmp(&0), handle == 0, 0x8021_f2c8, 20)
}

pub(super) fn found<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let handle = c.gpr[3];
    c.gpr[30] = handle;
    branch(
        c,
        (handle as i32).cmp(&0),
        (handle == 0) == ZERO,
        TARGET,
        12,
    )
}

pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[28], c.gpr[30])?;
    c.gpr[3] = c.gpr[30];
    c.gpr[5] = c.gpr[1].wrapping_add(12);
    c.gpr[4] = 1;
    call(c, 0x8022_03a8, c.pc + 20)
}

pub(super) fn ok(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3] & 255;
    c.gpr[0] = n;
    branch(c, n.cmp(&0), n != 0, c.pc + 12, 8)
}

pub(super) fn status<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[31] as i32;
    branch(c, code.cmp(&0), (code == 0) == ZERO, TARGET, 8)
}

pub(super) fn text<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = byte(m, c.gpr[29].wrapping_add(OFFSET))? as i8;
    c.gpr[0] = ch as u32;
    branch(c, ch.cmp(&0), ch == 0, c.pc + 80, 12)
}

pub(super) fn spec(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(8);
    m.ram(dst, 2)?;
    m.write_u8(dst, 0).unwrap();
    m.write_u8(dst + 1, 9).unwrap();
    c.gpr[3] = c.gpr[30];
    c.gpr[0] = 9;
    c.gpr[7] = dst;
    c.gpr[4] = 0x200;
    c.gpr[5] = 1;
    c.gpr[6] = 2;
    call(c, ADD, c.pc + 40)
}

pub(super) fn field<const OFFSET: u32, const ID: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[29].wrapping_add(OFFSET);
    let dst = c.gpr[1].wrapping_add(8);
    let first = half(m, src)?;
    m.ram(dst, 2)?;
    m.write_u8(dst, (first >> 8) as u8).unwrap();
    let last = half(m, src).unwrap();
    m.write_u8(dst + 1, last as u8).unwrap();
    c.gpr[0] = last.into();
    c.gpr[7] = dst;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = ID;
    c.gpr[5] = 1;
    c.gpr[6] = 2;
    c.xer &= !guest_cpu::XER_CA;
    call(c, ADD, c.pc + 44)
}

pub(super) fn boolean(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[7] = c.gpr[29].wrapping_add(8);
    c.gpr[4..7].copy_from_slice(&[0x204, 5, 1]);
    call(c, ADD, c.pc + 24)
}

pub(super) fn commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    store(m, LAST, c.gpr[30])?;
    c.gpr[3] = c.gpr[31];
    pop::<32, 28>(c, m)
}

pub(super) fn lookup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[4], 4)?;
    push::<32, 28>(c, m)?;
    let handle = word(m, c.gpr[4]).unwrap();
    c.gpr[0] = handle;
    c.gpr[31] = 9;
    c.gpr[29] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    branch(c, (handle as i32).cmp(&0), handle != 0, 0x8021_f604, 52)
}

pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handle = word(m, LAST)?;
    store(m, c.gpr[4], handle)?;
    c.gpr[3] = word(m, c.gpr[4]).unwrap();
    c.gpr[0] = handle;
    call(c, 0x8021_fca8, c.pc + 24)
}

pub(super) fn missing(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(c.gpr[1], 40)?;
    store(m, c.gpr[28], 0)?;
    c.gpr[3] = c.gpr[31];
    pop::<32, 28>(c, m)
}

pub(super) fn query(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let level = c.gpr[3];
    branch(c, level.cmp(&255), level == 255, 0x8021_fa84, 8)
}

pub(super) fn level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, SDP + 0x4630, c.gpr[3])?;
    c.gpr[4] = SDP;
    c.gpr[3] = byte(m, SDP + 0x4630).unwrap();
    Some(c.lr & !3)
}
