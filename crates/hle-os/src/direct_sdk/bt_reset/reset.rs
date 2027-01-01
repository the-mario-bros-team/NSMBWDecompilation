//! Controller initialization, reset callbacks and timer handling.
use super::*;
use crate::direct_sdk::bt_host::native;

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5d58);
    c.gpr[5] = 3;
    c.gpr[31] = BTM;
    c.gpr[3] = BTM + 0x648;
    call(c, COPY, c.pc + 40)
}
pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[31];
    m.ram(p, 0x27bf)?;
    m.write_u16(p + 0x64c, 0x1400).unwrap();
    for (off, kind) in [(0x584, 1), (0x5a0, 2), (0x5bc, 4)] {
        m.write_u32(p + off, kind).unwrap();
    }
    native::set_supported(m, p, 0xcc18).unwrap();
    m.write_u16(p + 0x656, 63).unwrap();
    m.write_u8(p + 0x27bd, 255).unwrap();
    m.write_u8(p + 0x27be, 255).unwrap();
    Phase {
        state: 0,
        retries: 5,
    }
    .write(m, p);
    c.gpr[3..13].copy_from_slice(&[p + 0x574, 1, 4, 0, 255, 63, 0xcc18, 4, 2, 1]);
    c.gpr[0] = 5;
    call(c, ARM, c.pc + 96)
}
pub(super) fn database(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    m.write_u8(c.gpr[1] + 8, 12).unwrap();
    c.gpr[0] = 12;
    call(c, 0x8020_4ef0, c.pc + 24)
}
pub(super) fn pending<const OFFSET: u32, const TARGET: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let cb = word(m, BTM + OFFSET)?;
    c.gpr[REG] = BTM;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, TARGET, 20)
}
pub(super) fn request(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x58c, 4)?;
    push::<16, 30>(c, m)?;
    let cb = word(m, BTM + 0x58c).unwrap();
    c.gpr[0] = cb;
    c.gpr[4] = BTM;
    c.gpr[30] = c.gpr[3];
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_2804, 44)
}
pub(super) fn arm(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x64e, 2)?;
    store(m, BTM + 0x58c, c.gpr[30])?;
    Phase {
        state: 0,
        retries: 5,
    }
    .write(m, BTM);
    c.gpr[31] = BTM;
    c.gpr[6] = 0;
    c.gpr[0] = 5;
    c.gpr[3] = BTM + 0x574;
    c.gpr[4] = 1;
    c.gpr[5] = 4;
    call(c, ARM, c.pc + 44)
}
pub(super) fn notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[31].wrapping_add(0x568))?;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8020_2854, 12)
}
pub(super) fn up(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = byte(m, BTM + 0x64e)?.wrapping_sub(5).leading_zeros();
    c.gpr[3] = n >> 5;
    c.gpr[0] = n;
    Some(c.lr & !3)
}
pub(super) fn channels(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x27c0, 1)?;
    push::<16, 30>(c, m)?;
    let v = byte(m, BTM + 0x27c0).unwrap();
    c.gpr[0] = v;
    c.gpr[7] = BTM;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    branch(c, v.cmp(&3), v < 3, 0x8020_2984, 48)
}
pub(super) fn supported(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let features = native::feature(m, BTM + 0x645)?;
    let v = features & 8;
    c.gpr[3] = BTM;
    c.gpr[4] = features;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), v != 0, 0x8020_29b4, 20)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BTM + 0x27bd)?;
    let start = c.gpr[30];
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&start), v != start, 0x8020_29d4, 20)
}
pub(super) fn last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[3].wrapping_add(0x27be))?;
    let end = c.gpr[31];
    c.gpr[0] = v;
    branch(c, v.cmp(&end), v == end, 0x8020_2a04, 12)
}
pub(super) fn done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pc = pop::<16, 30>(c, m)?;
    c.gpr[3] = 0;
    Some(pc)
}
pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3].wrapping_add(16);
    m.ram(p, 4)?;
    push::<16, 30>(c, m)?;
    let kind = word(m, p).unwrap();
    c.gpr[0] = kind;
    branch(c, kind.cmp(&1), kind != 1, 0x8020_2c70, 32)
}
pub(super) fn phase(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, BTM + 0x64e)?;
    c.gpr[6] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&2), v == 2, 0x8020_2bb0, 20)
}
pub(super) fn retry(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&4), v >= 4, 0x8020_2ca0, 8)
}
pub(super) fn complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(BTM + 0x27c0, 1)?;
    push::<16, 30>(c, m)?;
    let v = byte(m, BTM + 0x27c0).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = BTM;
    branch(c, v.cmp(&4), v < 4, 0x8020_2cf4, 40)
}
pub(super) fn state<const EQ: bool, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0x64e))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&0), (v == 0) == EQ, TARGET, 12)
}
pub(super) fn scan_defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    m.ram(base, 0x16a8)?;
    for (off, value) in [
        (0x16a0, 18),
        (0x16a2, 0x800),
        (0x16a4, 0),
        (0x169c, 18),
        (0x169e, 0x800),
        (0x16a6, 0),
    ] {
        m.write_u16(base + off, value).unwrap();
    }
    Phase {
        state: 2,
        retries: 4,
    }
    .write(m, base);
    c.gpr[6] = 18;
    c.gpr[5] = 0x800;
    c.gpr[4] = 0;
    c.gpr[0] = 4;
    c.gpr[3] = 2;
    Some(0x8020_2d7c)
}
pub(super) fn packet(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, 0x801f_7150, c.pc + 8)
}
pub(super) fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = BTM;
    c.gpr[5] = 3;
    c.gpr[3] = BTM + 0x648;
    c.gpr[4] = BTM + 0x648;
    call(c, COPY, c.pc + 24)
}
pub(super) fn starting<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    branch(c, v.cmp(&1), v == 1, TARGET, 8)
}
pub(super) fn write_class(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31].wrapping_add(0x648);
    call(c, 0x8020_e924, c.pc + 8)
}
pub(super) fn name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0x803d_0000;
    c.gpr[31] = BTM;
    c.xer &= !guest_cpu::XER_CA;
    compare(c, (BTM as i32).cmp(&0));
    Some(c.pc + 12)
}
pub(super) fn allocated(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[30] = p;
    branch(c, (p as i32).cmp(&0), p == 0, 0x8020_2e4c, 12)
}
pub(super) fn same(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, std::cmp::Ordering::Equal);
    Some(0x8020_2e40)
}
pub(super) fn write_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[31];
    call(c, 0x8020_e60c, c.pc + 12)
}
pub(super) fn parameters(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = byte(m, BTM + 32)?;
    let len = byte(m, BTM + 33)?;
    c.gpr[5] = len;
    c.gpr[3] = kind;
    c.gpr[4] = BTM + 34;
    call(c, 0x8020_7818, c.pc + 24)
}
