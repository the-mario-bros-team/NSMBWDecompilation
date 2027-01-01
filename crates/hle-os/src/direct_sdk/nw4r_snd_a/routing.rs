//! Checked E1 nw4r::snd FX routing table initialization and bus copy loops.
use super::*;

pub(super) fn init_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    m.ram(base, 16)?;
    m.write_u16(base, c.gpr[6] as u16).unwrap();
    m.write_u16(base.wrapping_add(2), c.gpr[8] as u16).unwrap();
    m.write_u32(base.wrapping_add(4), c.gpr[4]).unwrap();
    m.write_u32(base.wrapping_add(8), c.gpr[5]).unwrap();
    m.write_u32(base.wrapping_add(12), c.gpr[7]).unwrap();
    c.gpr[31] = base;
    c.gpr[10] = 0;
    c.gpr[9] = 0;
    c.gpr[6] = u32::MAX;
    Some(0x8025_f740)
}

pub(super) fn clear_entry_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let ptr = word(m, r3.wrapping_add(12))?;
    let dst = ptr.wrapping_add(c.gpr[9]);
    let count_addr = r3.wrapping_add(2);
    m.ram(dst, 9)?;
    m.ram(count_addr, 2)?;
    let b = c.gpr[6] as u8;
    m.write_u8(dst.wrapping_add(8), b).unwrap();
    m.write_u8(dst, b).unwrap();
    for off in 1..8u32 {
        m.write_u8(dst.wrapping_add(off), b).unwrap();
    }
    let limit = u32::from(half(m, count_addr).unwrap());
    let next10 = c.gpr[10].wrapping_add(1);
    c.gpr[0] = limit;
    c.gpr[4] = dst;
    c.gpr[9] = c.gpr[9].wrapping_add(12);
    c.gpr[10] = next10;
    branch(c, next10.cmp(&limit), next10 < limit, 0x8025_f70c, 64)
}

pub(super) fn clear_entry_test(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let limit = u32::from(half(m, c.gpr[3].wrapping_add(2))?);
    c.gpr[0] = limit;
    branch(c, c.gpr[10].cmp(&limit), c.gpr[10] < limit, 0x8025_f70c, 12)
}

pub(super) fn setup_defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (r3, sp) = (c.gpr[3], c.gpr[1]);
    let slot = r3.wrapping_add(12);
    let p1 = word(m, slot)?;
    let w0 = word(m, c.gpr[2].wrapping_sub(0x48d0))?;
    m.ram(p1, 1)?;
    let p2 = word_after(m, slot, &[(p1, &[0])])?;
    let p2_b = p2.wrapping_add(1);
    let sp14 = sp.wrapping_add(0x14);
    m.ram(sp14, 4)?;
    m.ram(p2_b, 1)?;
    let w0_bytes = w0.to_be_bytes();
    let p3 = word_after(m, slot, &[(p1, &[0]), (sp14, &w0_bytes), (p2_b, &[2])])?;
    let p3_b = p3.wrapping_add(8);
    m.ram(p3_b, 1)?;
    for off in [0xa0u32, 0x5c, 0x18, 0xe4] {
        m.ram(sp.wrapping_add(off), 4)?;
    }
    m.write_u8(p1, 0).unwrap();
    m.write_u32(sp14, w0).unwrap();
    m.write_u8(p2_b, 2).unwrap();
    m.write_u8(p3_b, 0xff).unwrap();
    for off in [0xa0u32, 0x5c, 0x18, 0xe4] {
        m.write_u32(sp.wrapping_add(off), 0).unwrap();
    }
    c.gpr[0] = w0;
    c.gpr[3] = sp.wrapping_add(232);
    c.gpr[4] = 64;
    c.gpr[5] = p3;
    c.gpr[6] = u32::MAX;
    c.gpr[7] = 2;
    c.gpr[29] = 0;
    call(c, 0x8024_a610, c.pc + 72)
}

pub(super) fn zero_stack_buf<const FLAG_OFF: u32, const BUF_OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let sp = c.gpr[1];
    store(m, sp.wrapping_add(FLAG_OFF), c.gpr[29])?;
    c.gpr[3] = sp.wrapping_add(BUF_OFF);
    c.gpr[4] = 64;
    call(c, 0x8024_a610, c.pc + 16)
}

pub(super) fn load_base_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[2].wrapping_sub(0x48d4))?;
    let dst = c.gpr[1].wrapping_add(16);
    store(m, dst, v)?;
    c.gpr[29] = v;
    c.gpr[3] = c.gpr[1].wrapping_add(232);
    c.gpr[4] = dst;
    call(c, 0x801c_6870, c.pc + 20)
}

pub(super) fn set_scale_call<const BUF_OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let v = single(word(m, c.gpr[2].wrapping_sub(0x48cc))?);
    c.fpr[1] = [v, v];
    c.fpr[2][0] = v;
    c.fpr[3][0] = v;
    c.gpr[3] = c.gpr[1].wrapping_add(BUF_OFF);
    call(c, 0x801c_66e0, c.pc + 20)
}

pub(super) fn set_delay_call<const FLAG_OFF: u32, const BUF_OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let f1 = single(word(m, c.gpr[2].wrapping_sub(0x48e0))?);
    let f2 = single(word(m, c.gpr[2].wrapping_sub(0x48c8))?);
    let faddr = c.gpr[1].wrapping_add(FLAG_OFF);
    let v = word(m, faddr)? & !2;
    m.write_u32(faddr, v).unwrap();
    c.fpr[1] = [f1, f1];
    c.fpr[2] = [f2, f2];
    c.fpr[3][0] = f1;
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[1].wrapping_add(BUF_OFF);
    call(c, 0x801c_6710, c.pc + 32)
}

pub(super) fn set_bus0_stage1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let faddr = c.gpr[1].wrapping_add(0xe4);
    let v = (word(m, faddr)? & !2) | 1;
    let f1 = single(word(m, c.gpr[2].wrapping_sub(0x48c4))?);
    m.write_u32(faddr, v).unwrap();
    c.fpr[1] = [f1, f1];
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[1].wrapping_add(232);
    c.gpr[4] = 0;
    call(c, 0x801c_6470, c.pc + 32)
}

pub(super) fn set_bus0_stage2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let faddr = c.gpr[1].wrapping_add(0xe4);
    let v = (word(m, faddr)? & !2) | 1;
    let f1 = single(word(m, c.gpr[2].wrapping_sub(0x48c0))?);
    let f2 = single(word(m, c.gpr[2].wrapping_sub(0x48d8))?);
    m.write_u32(faddr, v).unwrap();
    c.fpr[1] = [f1, f1];
    c.fpr[2] = [f2, f2];
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[1].wrapping_add(232);
    c.gpr[4] = 0;
    call(c, 0x801c_6610, c.pc + 36)
}

pub(super) fn mark_and_copy<
    const FLAG_OFF: u32,
    const BUF_OFF: u32,
    const ARG_OFF: u32,
    const OR_BITS: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let sp = c.gpr[1];
    let faddr = sp.wrapping_add(FLAG_OFF);
    let aaddr = sp.wrapping_add(ARG_OFF);
    let v = (word(m, faddr)? & !2) | OR_BITS;
    m.ram(aaddr, 4)?;
    m.write_u32(aaddr, c.gpr[29]).unwrap();
    m.write_u32(faddr, v).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = sp.wrapping_add(BUF_OFF);
    c.gpr[4] = aaddr;
    call(c, 0x801c_6870, c.pc + 32)
}

pub(super) fn set_bus2_filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (r2, sp) = (c.gpr[2], c.gpr[1]);
    let faddr = sp.wrapping_add(0x5c);
    let f1 = single(word(m, r2.wrapping_sub(0x48e0))?);
    let v = (word(m, faddr)? & !1) | 0xa;
    let f3 = single(word(m, r2.wrapping_sub(0x48dc))?);
    let a4 = r2.wrapping_sub(0x48bc);
    let a6 = r2.wrapping_sub(0x48b8);
    m.ram(a4, 4)?;
    m.ram(a6, 4)?;
    m.write_u32(faddr, v).unwrap();
    let f4 = single(word(m, a4).unwrap());
    let f6 = single(word(m, a6).unwrap());
    c.fpr[1] = [f1, f1];
    c.fpr[2][0] = f1;
    c.fpr[3] = [f3, f3];
    c.fpr[4] = [f4, f4];
    c.fpr[5][0] = f1;
    c.fpr[6] = [f6, f6];
    c.gpr[0] = v;
    c.gpr[3] = sp.wrapping_add(96);
    call(c, 0x801c_6430, c.pc + 48)
}

pub(super) fn finish_bus_flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (sp, p31) = (c.gpr[1], c.gpr[31]);
    let a5c = sp.wrapping_add(0x5c);
    let a18 = sp.wrapping_add(0x18);
    let v3 = (word(m, a5c)? & !1) | 6;
    let v0 = word(m, a18)? & !4;
    m.ram(p31, 2)?;
    m.write_u32(a5c, v3).unwrap();
    m.write_u32(a18, v0).unwrap();
    let count = u32::from(half(m, p31).unwrap());
    c.gpr[3] = v3;
    c.gpr[0] = count;
    branch(c, (count as i32).cmp(&0), count == 0, 0x8025_f97c, 40)
}

pub(super) fn check_slot_ptr<const SLOT_OFF: u32, const STACK_OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = word(m, c.gpr[31].wrapping_add(4))?;
    let cmp = c.gpr[1].wrapping_add(STACK_OFF);
    let ptr = base.wrapping_add(SLOT_OFF);
    if SLOT_OFF != 0 {
        c.gpr[3] = base;
    }
    c.gpr[4] = ptr;
    c.gpr[0] = cmp;
    let next = if SLOT_OFF != 0 { 20 } else { 16 };
    branch(c, ptr.cmp(&cmp), ptr == cmp, TARGET, next)
}

pub(super) fn copy_slot<const FLAG_OFF: u32, const BUF_OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let dst = c.gpr[4];
    let v = word(m, c.gpr[1].wrapping_add(FLAG_OFF))?;
    store(m, dst, v)?;
    c.gpr[0] = v;
    c.gpr[3] = dst.wrapping_add(4);
    c.gpr[4] = c.gpr[1].wrapping_add(BUF_OFF);
    c.gpr[5] = 64;
    call(c, 0x8024_a530, c.pc + 24)
}

pub(super) fn copy_four_and_cmp<const OFF: u32, const LIMIT: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let (r31, sp) = (c.gpr[31], c.gpr[1]);
    let dst = word(m, r31.wrapping_add(8))?;
    let src = sp.wrapping_add(0x14);
    let out = dst.wrapping_add(OFF);
    m.ram(src, 4)?;
    m.ram(out, 4)?;
    m.ram(r31, 2)?;
    for k in 0..4u32 {
        let b = byte(m, src.wrapping_add(k)).unwrap() as u8;
        m.write_u8(out.wrapping_add(k), b).unwrap();
    }
    let count = u32::from(half(m, r31).unwrap());
    c.gpr[3] = dst;
    c.gpr[0] = count;
    branch(c, count.cmp(&LIMIT), count <= LIMIT, TARGET, 48)
}

pub(super) fn copy_bus2_and_init_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (r31, sp) = (c.gpr[31], c.gpr[1]);
    let dst = word(m, r31.wrapping_add(8))?;
    let src = sp.wrapping_add(0x14);
    let out = dst.wrapping_add(8);
    m.ram(src, 4)?;
    m.ram(out, 4)?;
    let mut last = 0u32;
    for k in 0..4u32 {
        let b = byte(m, src.wrapping_add(k)).unwrap();
        m.write_u8(out.wrapping_add(k), b as u8).unwrap();
        last = b;
    }
    let r26 = byte(m, src.wrapping_add(1)).unwrap();
    let r25 = byte(m, src.wrapping_add(2)).unwrap();
    let r24 = byte(m, src.wrapping_add(3)).unwrap();
    let r30 = byte(m, src).unwrap();
    c.gpr[0] = last;
    c.gpr[3] = dst;
    c.gpr[23] = 3;
    c.gpr[24] = r24;
    c.gpr[25] = r25;
    c.gpr[26] = r26;
    c.gpr[27] = 12;
    c.gpr[28] = 204;
    c.gpr[29] = sp.wrapping_add(24);
    c.gpr[30] = r30;
    Some(0x8025_faa4)
}

pub(super) fn loop_check_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, c.gpr[31].wrapping_add(4))?;
    let ptr = base.wrapping_add(c.gpr[28]);
    c.gpr[0] = base;
    c.gpr[4] = ptr;
    branch(c, ptr.cmp(&c.gpr[29]), ptr == c.gpr[29], 0x8025_fa80, 16)
}

pub(super) fn loop_copy_and_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    let base = word(m, r31.wrapping_add(8))?;
    let dst = base.wrapping_add(c.gpr[27]);
    m.ram(dst, 4)?;
    m.ram(r31, 2)?;
    m.write_u8(dst, c.gpr[30] as u8).unwrap();
    m.write_u8(dst.wrapping_add(1), c.gpr[26] as u8).unwrap();
    m.write_u8(dst.wrapping_add(2), c.gpr[25] as u8).unwrap();
    m.write_u8(dst.wrapping_add(3), c.gpr[24] as u8).unwrap();
    let limit = u32::from(half(m, r31).unwrap());
    let next23 = c.gpr[23].wrapping_add(1);
    c.gpr[0] = limit;
    c.gpr[3] = dst;
    c.gpr[23] = next23;
    c.gpr[27] = c.gpr[27].wrapping_add(4);
    c.gpr[28] = c.gpr[28].wrapping_add(68);
    branch(c, next23.cmp(&limit), next23 < limit, 0x8025_fa58, 48)
}

pub(super) fn loop_test(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let limit = u32::from(half(m, c.gpr[31])?);
    c.gpr[0] = limit;
    branch(c, c.gpr[23].cmp(&limit), c.gpr[23] < limit, 0x8025_fa58, 12)
}
