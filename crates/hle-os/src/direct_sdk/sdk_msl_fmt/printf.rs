//! Checked E1 `__FileWrite`, `__StringWrite`, `vprintf`, `snprintf` and
//! `sprintf` blocks (`0x802e_149c..0x802e_18ac`).

use super::{branch, call, pop, push, put, word, Cpu, Mem};

pub(super) fn file_write_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let file = c.gpr[3];
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = file;
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = 1;
    c.gpr[6] = file;
    call(c, 0x802d_e614, 0x802e_14c8)
}

pub(super) fn file_write_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let expected = c.gpr[31];
    let actual = c.gpr[3];
    branch(c, expected.cmp(&actual), expected != actual, 0x802e_14d4, 8)
}

pub(super) fn file_write_exit<const ZERO: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ret = if ZERO { 0 } else { c.gpr[30] };
    let next = pop::<16, 30>(c, m)?;
    c.gpr[3] = ret;
    Some(next)
}

pub(super) fn string_write_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[3];
    m.ram(dst.wrapping_add(4), 4)?;
    m.ram(dst.wrapping_add(8), 4)?;
    push::<16, 30>(c, m)?;
    let written = word(m, dst.wrapping_add(8)).unwrap();
    let max = word(m, dst.wrapping_add(4)).unwrap();
    let sum = written.wrapping_add(c.gpr[5]);
    c.gpr[30] = dst;
    c.gpr[6] = written;
    c.gpr[7] = max;
    c.gpr[0] = sum;
    c.gpr[31] = max.wrapping_sub(written);
    branch(c, sum.cmp(&max), sum > max, 0x802e_1528, 48)
}

pub(super) fn string_write_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buf = word(m, c.gpr[3])?;
    let n = c.gpr[5];
    c.gpr[31] = n;
    c.gpr[0] = buf;
    c.gpr[5] = n;
    c.gpr[3] = buf.wrapping_add(c.gpr[6]);
    call(c, 0x8000_4364, 0x802e_1538)
}

pub(super) fn string_write_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[30].wrapping_add(8);
    let sp = c.gpr[1];
    let updated = word(m, slot)?.wrapping_add(c.gpr[31]);
    m.ram(sp, 24)?;
    m.write_u32(slot, updated).unwrap();
    c.gpr[3] = 1;
    pop::<16, 30>(c, m)
}

pub(super) fn vprintf_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = 0x8035_0a18;
    c.gpr[3] = 0x8035_0a68;
    c.gpr[4] = u32::MAX;
    call(c, 0x802e_44f8, 0x802e_1594)
}

pub(super) fn vprintf_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v < 0, 0x802e_15a4, 8)
}

pub(super) fn vprintf_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x802e_149c;
    c.gpr[4] = c.gpr[31].wrapping_add(80);
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = c.gpr[30];
    c.gpr[7] = 0;
    call(c, 0x802e_0bf0, 0x802e_15c0)
}

pub(super) fn snprintf_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<0x90, 28>(c, m)?;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    Some(if !c.cr_bit(6) {
        0x802e_1730
    } else {
        0x802e_1710
    })
}

pub(super) fn snprintf_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(0x08), 32)?;
    m.ram(sp.wrapping_add(0x68), 24)?;
    let (r3, r4, r5, r6, r7, r8, r9, r10) = (
        c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6], c.gpr[7], c.gpr[8], c.gpr[9], c.gpr[10],
    );
    let r0 = sp.wrapping_add(0x08);
    let r12 = sp.wrapping_add(0x98);
    for (i, val) in [r3, r4, r5, r6, r7, r8, r9, r10].into_iter().enumerate() {
        m.write_u32(sp.wrapping_add(0x08 + i as u32 * 4), val)
            .unwrap();
    }
    m.write_u32(sp.wrapping_add(0x68), r3).unwrap();
    m.write_u32(sp.wrapping_add(0x6c), r4).unwrap();
    m.write_u32(sp.wrapping_add(0x70), 0).unwrap();
    m.write_u32(sp.wrapping_add(0x74), 0x0300_0000).unwrap();
    m.write_u32(sp.wrapping_add(0x78), r12).unwrap();
    m.write_u32(sp.wrapping_add(0x7c), r0).unwrap();
    c.gpr[0] = r0;
    c.gpr[3] = 0x802e_14f4;
    c.gpr[4] = sp.wrapping_add(0x68);
    c.gpr[6] = sp.wrapping_add(0x74);
    c.gpr[7] = 0;
    c.gpr[11] = 0x802e_0000;
    c.gpr[12] = r12;
    c.gpr[30] = 0x0300_0000;
    c.gpr[31] = 0;
    call(c, 0x802e_0bf0, 0x802e_1794)
}

pub(super) fn sprintf_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<0xa0, 27>(c, m)?;
    c.gpr[27] = c.gpr[3];
    Some(if !c.cr_bit(6) {
        0x802e_1814
    } else {
        0x802e_17f4
    })
}

pub(super) fn sprintf_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(0x08), 32)?;
    m.ram(sp.wrapping_add(0x68), 24)?;
    let (r3, r4, r5, r6, r7, r8, r9, r10) = (
        c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6], c.gpr[7], c.gpr[8], c.gpr[9], c.gpr[10],
    );
    let r0 = sp.wrapping_add(0x08);
    let r12 = sp.wrapping_add(0xa8);
    let va = sp.wrapping_add(0x74);
    for (i, val) in [r3, r4, r5, r6, r7, r8, r9, r10].into_iter().enumerate() {
        m.write_u32(sp.wrapping_add(0x08 + i as u32 * 4), val)
            .unwrap();
    }
    m.write_u32(sp.wrapping_add(0x68), r3).unwrap();
    m.write_u32(sp.wrapping_add(0x6c), u32::MAX).unwrap();
    m.write_u32(sp.wrapping_add(0x70), 0).unwrap();
    m.write_u32(sp.wrapping_add(0x74), 0x0200_0000).unwrap();
    m.write_u32(sp.wrapping_add(0x78), r12).unwrap();
    m.write_u32(sp.wrapping_add(0x7c), r0).unwrap();
    c.gpr[0] = r0;
    c.gpr[3] = 0x802e_14f4;
    c.gpr[4] = sp.wrapping_add(0x68);
    c.gpr[5] = r4;
    c.gpr[6] = va;
    c.gpr[7] = 0;
    c.gpr[11] = 0x802e_0000;
    c.gpr[12] = r12;
    c.gpr[28] = va;
    c.gpr[29] = 0x0200_0000;
    c.gpr[30] = u32::MAX;
    c.gpr[31] = 0;
    call(c, 0x802e_0bf0, 0x802e_1880)
}

pub(super) fn check_term_bounds<const LIMIT_REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let a = c.gpr[3];
    let b = c.gpr[LIMIT_REG];
    branch(c, a.cmp(&b), a >= b, TARGET, 8)
}

pub(super) fn store_nul_b<const BASE_REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    put(m, c.gpr[BASE_REG].wrapping_add(c.gpr[3]), c.gpr[31])?;
    Some(TARGET)
}
