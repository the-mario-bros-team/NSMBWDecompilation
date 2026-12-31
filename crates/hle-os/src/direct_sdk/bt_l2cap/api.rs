//! L2CAP service registration, configuration and outgoing data calls.
use super::*;

pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TRACE, 1)?;
    push::<32, 29>(c, m)?;
    let level = byte(m, TRACE).unwrap();
    c.gpr[0] = level;
    c.gpr[5] = BASE;
    c.gpr[31] = LOG;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    branch(c, level.cmp(&3), level < 3, 0x8021_26c0, 56)
}

pub(super) fn callback<const OFF: u32, const ZERO: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = word(m, c.gpr[30].wrapping_add(OFF))?;
    c.gpr[0] = dest;
    branch(
        c,
        (dest as i32).cmp(&0),
        (dest == 0) == ZERO,
        if ZERO { 0x8021_26f0 } else { 0x8021_2718 },
        12,
    )
}

pub(super) fn psm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = c.gpr[29] & 0x101;
    c.gpr[0] = bits;
    branch(c, bits.cmp(&1), bits == 1, 0x8021_274c, 12)
}

pub(super) fn service<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, TARGET, c.pc + 8)
}

pub(super) fn found(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[5] = p;
    branch(c, (p as i32).cmp(&0), p != 0, 0x8021_27a0, 12)
}

struct CallbackPair {
    first: u32,
    second: u32,
}

pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[30];
    let dest = c.gpr[5].wrapping_add(4);
    m.ram(src, 40)?;
    m.ram(dest, 40)?;
    m.ram(c.gpr[1], 40)?;
    // Load each pair before its stores, then let the next pair see both writes.
    for off in (0..40).step_by(8) {
        let pair = CallbackPair {
            first: word(m, src + off).unwrap(),
            second: word(m, src + off + 4).unwrap(),
        };
        m.write_u32(dest + off, pair.first).unwrap();
        m.write_u32(dest + off + 4, pair.second).unwrap();
        c.gpr[4] = pair.first;
    }
    c.gpr[3] = 1;
    pop::<32, 29>(c, m)
}

pub(super) fn respond(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, TRACE)?;
    c.gpr[8] = BASE;
    c.gpr[31] = LOG;
    c.gpr[0] = level;
    c.gpr.copy_within(3..8, 26);
    branch(c, level.cmp(&3), level < 3, 0x8021_2b24, 44)
}

pub(super) fn trace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let level = byte(m, TRACE)?;
    c.gpr[3] = BASE;
    c.gpr[0] = level;
    branch(c, level.cmp(&3), level < 3, 0x8021_2b5c, 16)
}

pub(super) fn lookup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    call(c, 0x8021_6aac, c.pc + 8)
}

pub(super) fn channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28];
    call(c, 0x8021_7f88, c.pc + 8)
}

pub(super) fn identifier(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id = byte(m, c.gpr[3].wrapping_add(54))?;
    let requested = c.gpr[27];
    c.gpr[5] = id;
    branch(c, id.cmp(&requested), id == requested, 0x8021_2c04, 12)
}

pub(super) fn accepted(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[29] as i32;
    branch(c, status.cmp(&0), status != 0, 0x8021_2c1c, 8)
}

pub(super) fn connect(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 21;
    c.gpr[5] = 0;
    call(c, DISPATCH, c.pc + 12)
}

pub(super) fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    call(c, 0x802d_cdbc, c.pc + 12)
}

pub(super) fn configure<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TRACE, 1)?;
    push::<16, 30>(c, m)?;
    let level = byte(m, TRACE).unwrap();
    c.gpr[0] = level;
    c.gpr[5] = BASE;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    branch(c, level.cmp(&3), level < 3, TARGET, 44)
}

pub(super) fn find<const CID: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[CID];
    c.gpr[3] = 0;
    call(c, 0x8021_7f88, c.pc + 12)
}

pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(36), 0)?;
    c.gpr[0] = 0;
    c.gpr[5] = c.gpr[31];
    c.gpr[4] = 23;
    call(c, DISPATCH, c.pc + 20)
}

pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dest = pop::<16, 30>(c, m)?;
    c.gpr[3] = 1;
    Some(dest)
}

pub(super) fn status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = half(m, c.gpr[31])?;
    c.gpr[0] = code.into();
    branch(c, code.cmp(&0), code != 0, 0x8021_2dc4, 12)
}

pub(super) fn issue<const SRC: usize, const EVENT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[SRC];
    c.gpr[4] = EVENT;
    call(c, DISPATCH, c.pc + 12)
}

pub(super) fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(TRACE, 1)?;
    push::<32, 28>(c, m)?;
    let level = byte(m, TRACE).unwrap();
    c.gpr[0] = level;
    c.gpr[5] = BASE;
    c.gpr[31] = LOG;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    branch(c, level.cmp(&3), level < 3, 0x8021_2f88, 60)
}

pub(super) fn has_channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[30] = p;
    branch(c, (p as i32).cmp(&0), p != 0, 0x8021_2fd4, 12)
}

pub(super) fn fits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = half(m, c.gpr[29].wrapping_add(2))?;
    let mtu = half(m, c.gpr[3].wrapping_add(58))?;
    c.gpr[4] = size.into();
    c.gpr[0] = mtu.into();
    branch(c, size.cmp(&mtu), size > mtu, 0x8021_300c, 16)
}

pub(super) fn congested(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = word(m, c.gpr[30].wrapping_add(16))?;
    let flag = byte(m, link.wrapping_add(65))?;
    c.gpr[0] = flag.wrapping_neg() | flag;
    c.gpr[3] = 1 + u32::from(flag != 0);
    Some(0x8021_3038)
}

pub(super) fn query(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let level = c.gpr[3];
    branch(c, level.cmp(&255), level == 255, 0x8021_3230, 8)
}

pub(super) fn level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, TRACE, c.gpr[3])?;
    c.gpr[4] = BASE;
    c.gpr[3] = byte(m, TRACE).unwrap();
    Some(c.lr & !3)
}
