//! Checked E1 nw4r::snd AxManager volume update, master clamp and callback append blocks.
use super::*;
use guest_cpu::fp;

pub(super) fn get_vol_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let r5 = word(m, base.wrapping_add(0x24))?;
    let r0 = word(m, base.wrapping_add(0x28))?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    store(m, sp, top)?;
    c.gpr[0] = r0;
    c.gpr[1] = sp;
    c.gpr[5] = r5;
    branch(
        c,
        (r0 as i32).cmp(&(r5 as i32)),
        (r0 as i32) < (r5 as i32),
        0x8026_0a9c,
        20,
    )
}

pub(super) fn lfs_branch<const BASE: usize, const FD: usize, const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let v = single(word(m, c.gpr[BASE].wrapping_add(OFF))?);
    c.fpr[FD] = [v, v];
    Some(TARGET)
}

pub(super) fn get_vol_ret(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[1] = c.gpr[1].wrapping_add(32);
    Some(c.lr & !3)
}

fn save_fpr_pair(m: &mut Mem, addr: u32, pair: [f64; 2]) {
    m.write_u64(addr, pair[0].to_bits()).unwrap();
    emit(m, addr.wrapping_add(8), pair[0]);
    emit(m, addr.wrapping_add(12), pair[1]);
}

pub(super) fn update_enter<const PROLOGUE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let top = c.gpr[1];
    let sp = if PROLOGUE { top.wrapping_sub(112) } else { top };
    let r2 = c.gpr[2];
    let obj = c.gpr[3];
    if PROLOGUE {
        m.ram(sp, 120)?;
    } else {
        m.ram(sp.wrapping_add(8), 104)?;
    }
    let a31 = r2.wrapping_sub(0x48a0);
    let a30 = r2.wrapping_sub(0x4898);
    let a29 = r2.wrapping_sub(0x48a8);
    let a28 = r2.wrapping_sub(0x48a4);
    m.ram(a31, 8)?;
    m.ram(a30, 4)?;
    m.ram(a29, 4)?;
    m.ram(a28, 4)?;
    m.ram(obj.wrapping_add(0x8c), 8)?;

    if PROLOGUE {
        m.write_u32(sp, top).unwrap();
        m.write_u32(sp.wrapping_add(0x74), c.lr).unwrap();
    }
    let r0_val = if PROLOGUE { 0x4330_0000 } else { c.gpr[0] };

    save_fpr_pair(m, sp.wrapping_add(0x60), c.fpr[31]);
    let f31_0 = double(m, a31).unwrap();
    save_fpr_pair(m, sp.wrapping_add(0x50), c.fpr[30]);
    let f30 = single(word(m, a30).unwrap());
    save_fpr_pair(m, sp.wrapping_add(0x40), c.fpr[29]);
    let f29 = single(word(m, a29).unwrap());
    save_fpr_pair(m, sp.wrapping_add(0x30), c.fpr[28]);
    let f28 = single(word(m, a28).unwrap());

    m.write_u32(sp.wrapping_add(0x2c), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(0x28), c.gpr[30]).unwrap();
    m.write_u32(sp.wrapping_add(0x24), c.gpr[29]).unwrap();
    m.write_u32(sp.wrapping_add(0x08), r0_val).unwrap();
    m.write_u32(sp.wrapping_add(0x10), r0_val).unwrap();

    let v3 = word(m, obj.wrapping_add(0x90)).unwrap();
    let v0 = word(m, obj.wrapping_add(0x8c)).unwrap();

    c.fpr[31][0] = f31_0;
    c.fpr[30] = [f30, f30];
    c.fpr[29] = [f29, f29];
    c.fpr[28] = [f28, f28];
    c.gpr[1] = sp;
    c.gpr[0] = v0;
    c.gpr[3] = v3;
    c.gpr[4] = 0;
    c.gpr[29] = obj;
    c.gpr[30] = 0;
    c.gpr[31] = obj;
    let next = if PROLOGUE { 116 } else { 100 };
    branch(
        c,
        (v3 as i32).cmp(&(v0 as i32)),
        (v3 as i32) >= (v0 as i32),
        0x8026_0b80,
        next,
    )
}

pub(super) fn aux_loop_check1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let r3 = word(m, base.wrapping_add(0x90))?;
    let r0 = word(m, base.wrapping_add(0x8c))?;
    c.gpr[3] = r3;
    c.gpr[4] = 0;
    c.gpr[0] = r0;
    branch(
        c,
        (r3 as i32).cmp(&(r0 as i32)),
        (r3 as i32) >= (r0 as i32),
        0x8026_0b80,
        20,
    )
}

pub(super) fn cmp_pair_ge<
    const BASE: usize,
    const OFF_A: u32,
    const OFF_B: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = c.gpr[BASE];
    let a = word(m, base.wrapping_add(OFF_A))?;
    let b = word(m, base.wrapping_add(OFF_B))?;
    c.gpr[3] = a;
    c.gpr[0] = b;
    branch(
        c,
        (a as i32).cmp(&(b as i32)),
        (a as i32) >= (b as i32),
        TARGET,
        16,
    )
}

pub(super) fn cmp_pair_lt<
    const BASE: usize,
    const OFF_A: u32,
    const OFF_B: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = c.gpr[BASE];
    let r3 = word(m, base.wrapping_add(OFF_A))?;
    let r0 = word(m, base.wrapping_add(OFF_B))?;
    c.gpr[3] = r3;
    c.gpr[0] = r0;
    branch(
        c,
        (r0 as i32).cmp(&(r3 as i32)),
        (r0 as i32) < (r3 as i32),
        TARGET,
        16,
    )
}

pub(super) fn aux_loop_step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next30 = c.gpr[30].wrapping_add(1);
    c.gpr[30] = next30;
    c.gpr[31] = c.gpr[31].wrapping_add(16);
    branch(
        c,
        (next30 as i32).cmp(&3),
        (next30 as i32) < 3,
        0x8026_0b50,
        16,
    )
}

pub(super) fn clamp_max(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f1 = single(word(m, c.gpr[2].wrapping_sub(0x48a4))?);
    let prod = fp::round_single(c.fpr[5][0] * fp::force25(c.fpr[0][0]));
    let cc = fp::compare(prod, f1);
    c.fpr[0] = [prod, prod];
    c.fpr[1] = [f1, f1];
    c.cr = (c.cr & 0x0fff_ffff) | (cc << 28);
    c.fpscr = (c.fpscr & !0xf000) | (cc << 12);
    Some(if cc & 4 == 0 { 0x8026_0e50 } else { c.pc + 16 })
}

pub(super) fn clamp_min(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f1 = single(word(m, c.gpr[2].wrapping_sub(0x48a8))?);
    let cc = fp::compare(c.fpr[0][0], f1);
    c.fpr[1] = [f1, f1];
    c.cr = (c.cr & 0x0fff_ffff) | (cc << 28);
    c.fpscr = (c.fpscr & !0xf000) | (cc << 12);
    Some(if cc & 8 == 0 { 0x8026_0e60 } else { c.pc + 12 })
}

pub(super) fn set_master_vol(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let scale = single(word(m, c.gpr[2].wrapping_sub(0x4898))?);
    let slot = c.gpr[1].wrapping_add(0x18);
    m.ram(slot, 8)?;
    let f1_0 = c.fpr[0][0];
    let prod = fp::round_single(if scale.is_nan() {
        scale
    } else {
        scale * fp::force25(f1_0)
    });
    let int_bits = fp::to_int_bits(prod, 1);
    m.write_u64(slot, int_bits).unwrap();
    c.fpr[1][0] = f1_0;
    c.fpr[0] = [f64::from_bits(int_bits), prod];
    c.gpr[3] = (int_bits as u32) & 0xffff;
    call(c, 0x801a_18f0, c.pc + 32)
}

pub(super) fn update_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(0x24), 0x54)?;
    for i in 28..=31usize {
        let off = 0x30 + (i as u32 - 28) * 16;
        let ps0 = double(m, sp.wrapping_add(off)).unwrap();
        let ps1 = single(word(m, sp.wrapping_add(off + 12)).unwrap());
        c.fpr[i] = [ps0, ps1];
    }
    c.gpr[31] = word(m, sp.wrapping_add(0x2c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x28)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x24)).unwrap();
    let saved = word(m, sp.wrapping_add(0x74)).unwrap();
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(112);
    Some(saved & !3)
}

pub(super) fn get_zero_buf(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(4))?;
    Some(c.lr & !3)
}

pub(super) fn append_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 40)
}

pub(super) fn append_body(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst0 = c.gpr[30].wrapping_add(8);
    let dst1 = c.gpr[1].wrapping_add(8);
    m.ram(dst0, 4)?;
    m.ram(dst1, 4)?;
    let r0 = c.gpr[29].wrapping_add(12);
    m.write_u32(dst0, c.gpr[31]).unwrap();
    m.write_u32(dst1, r0).unwrap();
    c.gpr[0] = r0;
    c.gpr[31] = c.gpr[3];
    c.gpr[5] = c.gpr[30];
    c.gpr[3] = c.gpr[29].wrapping_add(8);
    c.gpr[4] = dst1;
    call(c, 0x8022_9160, c.pc + 32)
}
