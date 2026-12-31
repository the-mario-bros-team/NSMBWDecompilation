//! AXFX reverb callback setup and sample writeback blocks.
use super::*;

pub(super) fn check_active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[4].wrapping_add(0x34))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_5c3c, 12)
}

pub(super) fn clear_active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] & !2;
    store(m, c.gpr[4].wrapping_add(0x34), v)?;
    c.gpr[0] = v;
    Some(0x801a_5e70)
}

pub(super) fn load_ptrs(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r4 = c.gpr[4];
    let r6 = word(m, r4.wrapping_add(0x48))?;
    let r10 = word(m, r4.wrapping_add(0x28))?;
    let r11 = word(m, r3)?;
    let r12 = word(m, r3.wrapping_add(4))?;
    let r31 = word(m, r3.wrapping_add(8))?;
    let (r24, ca) = add3(!r10, 128, 1);

    c.gpr[6] = r6;
    c.gpr[10] = r10;
    c.gpr[11] = r11;
    c.gpr[12] = r12;
    c.gpr[24] = r24;
    c.gpr[31] = r31;
    set_ca(c, ca);
    branch(c, (r6 as i32).cmp(&0), r6 == 0, 0x801a_5c68, 32)
}

pub(super) fn check_pre_delay(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[4].wrapping_add(0x4c))?;
    c.gpr[20] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_5c80, 12)
}

pub(super) fn begin_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = c.gpr[4];
    let idx = word(m, r4.wrapping_add(0xc))?;
    let flag = word(m, r4.wrapping_add(0x48))?;
    let off = idx << 2;
    let p0 = word(m, r4)?;
    let p1 = word(m, r4.wrapping_add(4))?;
    let p2 = word(m, r4.wrapping_add(8))?;
    let s0 = word(m, p0.wrapping_add(off))?;
    let s1 = word(m, p1.wrapping_add(off))?;
    let s2 = word(m, p2.wrapping_add(off))?;

    c.gpr[0] = 0;
    c.gpr[25] = 96;
    c.ctr = 96;
    c.gpr[23] = off;
    c.gpr[22] = p0;
    c.gpr[21] = p1;
    c.gpr[20] = p2;
    c.gpr[30] = s0;
    c.gpr[29] = s1;
    c.gpr[28] = s2;
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x801a_5d1c, 56)
}

pub(super) fn write_samples(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = c.gpr[4];
    let idx_addr = r4.wrapping_add(0xc);
    let gain_addr = r4.wrapping_add(0x2c);
    let pre_addr = r4.wrapping_add(0x4c);
    let dst0 = c.gpr[11];
    let dst1 = c.gpr[12];
    let dst2 = c.gpr[31];
    for addr in [idx_addr, gain_addr, pre_addr, dst0, dst1, dst2] {
        m.ram(addr, 4)?;
    }

    m.write_u32(idx_addr, c.gpr[0]).unwrap();
    let mut ca = false;
    for (sample, dst) in [(c.gpr[30], dst0), (c.gpr[29], dst1), (c.gpr[28], dst2)] {
        let gain = word(m, gain_addr).unwrap();
        let prod = sample.wrapping_mul(gain);
        let shifted = ((prod as i32) >> 7) as u32;
        ca = (prod as i32) < 0 && (prod & 0x7f) != 0;
        m.write_u32(dst, shifted).unwrap();
    }
    let pre = word(m, pre_addr).unwrap();

    c.gpr[11] = dst0.wrapping_add(4);
    c.gpr[12] = dst1.wrapping_add(4);
    c.gpr[31] = dst2.wrapping_add(4);
    c.gpr[25] = pre;
    set_ca(c, ca);
    branch(c, (pre as i32).cmp(&0), pre == 0, 0x801a_5e6c, 76)
}
