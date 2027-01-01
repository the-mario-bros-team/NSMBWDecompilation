//! Aligned-stack state scan, configuration read and nibble-table CRC32 blocks
//! (`0x801b_82f0..0x801b_8754`).

use super::*;

pub(super) fn scan_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old_sp = c.gpr[1];
    let rem_sp = old_sp & 0x1f;
    let off = (-384i16 as i32 as u32).wrapping_sub(rem_sp);
    let sp = old_sp.wrapping_add(off);
    m.ram(sp, 4)?;
    m.ram(sp.wrapping_add(0x20), 4)?;
    m.ram(old_sp.wrapping_add(4), 4)?;
    m.ram(old_sp.wrapping_sub(16), 16)?;

    let r11 = subfic(c, rem_sp, -384);
    m.write_u32(sp, old_sp).unwrap();
    m.write_u32(old_sp.wrapping_add(4), c.lr).unwrap();
    m.write_u32(old_sp.wrapping_sub(4), c.gpr[31]).unwrap();
    m.write_u32(old_sp.wrapping_sub(8), c.gpr[30]).unwrap();
    m.write_u32(old_sp.wrapping_sub(12), c.gpr[29]).unwrap();
    m.write_u32(old_sp.wrapping_sub(16), c.gpr[28]).unwrap();
    m.write_u32(sp.wrapping_add(0x20), 0).unwrap();

    let align = c.gpr[3] & 0x1f;
    c.gpr[1] = sp;
    c.gpr[11] = r11;
    c.gpr[12] = old_sp;
    c.gpr[0] = 0;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = 0;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    branch(c, (align as i32).cmp(&0), align == 0, 0x801b_834c, 72)
}

pub(super) fn scan_query(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28];
    let r3 = word(m, base.wrapping_add(4))?;
    let r4 = word(m, base.wrapping_add(8))?;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.gpr[5] = 0;
    c.gpr[6] = c.gpr[1].wrapping_add(32);
    call(c, 0x801d_6780, c.pc + 20)
}

pub(super) fn stack_word_eq_zero<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[1].wrapping_add(0x20))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, TARGET, 12)
}

pub(super) fn scan_loop_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28];
    let v = word(m, base.wrapping_add(0x98))?;
    c.ctr = 8;
    c.gpr[5] = 0;
    c.gpr[4] = 0;
    c.gpr[6] = base;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x801b_8410, 36)
}

pub(super) fn scan_loop_body(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[28].wrapping_add(c.gpr[4]);
    let v = word(m, ptr.wrapping_add(0x98))?;
    c.gpr[6] = ptr;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x801b_8410, 16)
}

pub(super) fn scan_loop_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    c.gpr[4] = c.gpr[4].wrapping_add(8);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_83b0 } else { c.pc + 12 })
}

pub(super) fn scan_store_none(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = c.gpr[29];
    let b = c.gpr[31];
    m.ram(a, 4)?;
    m.ram(b, 4)?;
    m.write_u32(a, 0).unwrap();
    m.write_u32(b, u32::MAX).unwrap();
    c.gpr[0] = u32::MAX;
    Some(0x801b_8498)
}

pub(super) fn aligned_pop<const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r10 = word(m, c.gpr[1])?;
    let lr = word(m, r10.wrapping_add(4))?;
    let mut saved = [0u32; 4];
    for r in FIRST..32 {
        saved[31 - r] = word(m, r10.wrapping_sub(((32 - r) * 4) as u32))?;
    }
    for r in FIRST..32 {
        c.gpr[r] = saved[31 - r];
    }
    c.gpr[10] = r10;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = r10;
    Some(lr & !3)
}

pub(super) fn config_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old_sp = c.gpr[1];
    let rem_sp = old_sp & 0x1f;
    let off = (-320i16 as i32 as u32).wrapping_sub(rem_sp);
    let sp = old_sp.wrapping_add(off);
    let r13 = c.gpr[13];
    let sda = [
        r13.wrapping_sub(0x4efc),
        r13.wrapping_sub(0x4f00),
        r13.wrapping_sub(0x4f08),
        r13.wrapping_sub(0x4f0c),
    ];
    m.ram(sp, 4)?;
    m.ram(old_sp.wrapping_add(4), 4)?;
    m.ram(old_sp.wrapping_sub(4), 4)?;
    for addr in sda {
        m.ram(addr, 4)?;
    }

    let r11 = subfic(c, rem_sp, -320);
    m.write_u32(sp, old_sp).unwrap();
    m.write_u32(old_sp.wrapping_add(4), c.lr).unwrap();
    m.write_u32(old_sp.wrapping_sub(4), c.gpr[31]).unwrap();
    m.write_u32(sda[0], 0).unwrap();
    m.write_u32(sda[1], 0).unwrap();
    m.write_u32(sda[2], 0).unwrap();
    m.write_u32(sda[3], 1).unwrap();

    c.gpr[1] = sp;
    c.gpr[11] = r11;
    c.gpr[12] = old_sp;
    c.gpr[3] = 0;
    c.gpr[0] = 1;
    call(c, 0x801d_6230, c.pc + 56)
}

pub(super) fn config_read(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[1].wrapping_add(64);
    c.gpr[3] = 0;
    call(c, 0x801d_64a0, c.pc + 12)
}

pub(super) fn config_call_scan(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    c.gpr[3] = sp.wrapping_add(64);
    c.gpr[4] = sp.wrapping_add(32);
    c.gpr[5] = sp.wrapping_add(36);
    call(c, 0x801b_82f0, c.pc + 16)
}

pub(super) fn crc32_entry(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = 0x802f_6a90;
    c.gpr[8] = u32::MAX;
    let len = c.gpr[4] as i32;
    branch(c, len.cmp(&0), len == 0, 0x801b_874c, 20)
}

pub(super) fn crc32_word_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let words = c.gpr[4] >> 2;
    c.gpr[0] = words;
    c.ctr = words;
    branch(c, (words as i32).cmp(&0), words == 0, 0x801b_8710, 12)
}

pub(super) fn crc32_body_lo(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3];
    let table = c.gpr[7];
    let r8 = c.gpr[8];

    let b0 = byte(m, src)?;
    let b1 = byte(m, src.wrapping_add(1))?;
    let b2 = byte(m, src.wrapping_add(2))?;
    let b3 = byte(m, src.wrapping_add(3))?;

    let t0 = word(m, table.wrapping_add(((r8 ^ b0) & 0xf) << 2))?;
    let r6 = (r8 >> 4) ^ t0;
    let t1 = word(m, table.wrapping_add(((r6 ^ (b0 >> 4)) & 0xf) << 2))?;
    let r8 = (r6 >> 4) ^ t1;

    let t2 = word(m, table.wrapping_add(((r8 ^ b1) & 0xf) << 2))?;
    let r6 = (r8 >> 4) ^ t2;
    let t3 = word(m, table.wrapping_add(((r6 ^ (b1 >> 4)) & 0xf) << 2))?;
    let r8 = (r6 >> 4) ^ t3;

    let t4 = word(m, table.wrapping_add(((r8 ^ b2) & 0xf) << 2))?;

    c.gpr[0] = t4;
    c.gpr[3] = src.wrapping_add(4);
    c.gpr[5] = b2 >> 4;
    c.gpr[6] = r8 >> 4;
    c.gpr[8] = r8;
    c.gpr[9] = b3;
    Some(c.pc + 128)
}

pub(super) fn crc32_body_hi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let table = c.gpr[7];
    let b3 = c.gpr[9];

    let r6 = c.gpr[6] ^ c.gpr[0];
    let t5 = word(m, table.wrapping_add(((r6 ^ c.gpr[5]) & 0xf) << 2))?;
    let r8 = (r6 >> 4) ^ t5;

    let t6 = word(m, table.wrapping_add(((r8 ^ b3) & 0xf) << 2))?;
    let r6 = (r8 >> 4) ^ t6;
    let r5 = b3 >> 4;
    let t7 = word(m, table.wrapping_add(((r6 ^ r5) & 0xf) << 2))?;
    let r8 = (r6 >> 4) ^ t7;

    c.gpr[0] = t7;
    c.gpr[5] = r5;
    c.gpr[6] = r6 >> 4;
    c.gpr[8] = r8;
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_8640 } else { c.pc + 72 })
}

pub(super) fn crc32_rem_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rem = c.gpr[4] & 3;
    c.gpr[4] = rem;
    branch(c, (rem as i32).cmp(&0), rem == 0, 0x801b_874c, 8)
}

pub(super) fn crc32_finish(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = !c.gpr[8];
    Some(c.lr & !3)
}
