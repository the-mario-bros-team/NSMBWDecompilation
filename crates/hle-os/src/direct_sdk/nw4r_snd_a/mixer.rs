//! Checked E1 nw4r::snd DSP GQR setup, FX mixer wrappers and send-table setters.
use super::*;
use guest_cpu::SPR_GQR0;

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x5c30);
    m.ram(addr, 4)?;
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = word(m, addr).unwrap();
    call(c, 0x801a_b1c0, c.pc + 28)
}

pub(super) fn init_gqrs(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[SPR_GQR0 + 2] = 0x0004_0004;
    c.spr[SPR_GQR0 + 3] = 0x0005_0005;
    c.spr[SPR_GQR0 + 4] = 0x0006_0006;
    c.spr[SPR_GQR0 + 5] = 0x0007_0007;
    c.spr[SPR_GQR0 + 6] = 0x0507_0507;
    c.spr[SPR_GQR0 + 7] = 0x0807_0807;
    c.gpr[3] = 0x0007_0007;
    c.gpr[4] = 0x0807_0000;
    c.gpr[0] = 0x0807_0807;
    call(c, 0x801b_e010, c.pc + 76)
}

pub(super) fn init_default_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8034_10a8;
    Some(0x8025_ef88)
}

pub(super) fn tail_2047(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2047;
    Some(0x8024_d5e0)
}

pub(super) fn store_ptr_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], c.gpr[4])?;
    Some(c.lr & !3)
}

pub(super) fn deref_beqlr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[3])?;
    c.gpr[3] = v;
    branch(c, (v as i32).cmp(&0), v == 0, c.lr & !3, 12)
}

pub(super) fn clear_params(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[3];
    let fsrc = c.gpr[2].wrapping_sub(0x48e8);
    m.ram(base, 0x30)?;
    m.ram(fsrc, 4)?;
    m.write_u32(base, 0).unwrap();
    let fval = single(word(m, fsrc).unwrap());
    for off in [4u32, 8, 12, 16] {
        emit(m, base.wrapping_add(off), fval);
    }
    for off in [0x17u32, 0x16, 0x15, 0x14, 0x18, 0x19] {
        m.write_u8(base.wrapping_add(off), 0).unwrap();
    }
    for off in (0x1au32..0x30).step_by(2) {
        m.write_u16(base.wrapping_add(off), 0).unwrap();
    }
    c.gpr[0] = 0;
    c.fpr[0] = [fval, fval];
    Some(c.lr & !3)
}

pub(super) fn reset_fx_buf(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    store(m, base, 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = base.wrapping_add(4);
    c.gpr[4] = 64;
    Some(0x8024_a610)
}

pub(super) fn set_fx_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[4];
    m.ram(src, 4)?;
    push::<16, 32>(c, m)?;
    let v = word(m, src).unwrap();
    let dst = c.gpr[1].wrapping_add(8);
    m.write_u32(dst, v).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[3].wrapping_add(4);
    c.gpr[4] = dst;
    call(c, 0x801c_6870, c.pc + 32)
}

pub(super) fn fx_wrap_enter<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[3].wrapping_add(4);
    call(c, TARGET, c.pc + 28)
}

pub(super) fn fx_wrap_exit<const OR_BITS: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[31];
    let sp = c.gpr[1];
    let v = (word(m, ptr)? & !2) | OR_BITS;
    m.ram(sp, 24)?;
    m.write_u32(ptr, v).unwrap();
    pop::<16, 31>(c, m)
}

pub(super) fn check_first_ptr<const DST: usize, const FLAG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[3])?;
    c.gpr[DST] = v;
    c.gpr[FLAG] = 0;
    branch(c, (v as i32).cmp(&0), v == 0, TARGET, 16)
}

pub(super) fn li_one_cmp_zero<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 1;
    branch(c, Ordering::Greater, false, TARGET, 12)
}

pub(super) fn check_send_index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4];
    branch(c, v.cmp(&8), v >= 8, 0x8025_fdb8, 8)
}

pub(super) fn cmp_reg_ge_zero<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), v >= 0, TARGET, 8)
}

pub(super) fn store_send_neg1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[3].wrapping_add(4))?;
    put(m, ptr.wrapping_add(c.gpr[4]), 0xff)?;
    c.gpr[5] = ptr;
    c.gpr[0] = u32::MAX;
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn cmp_half_ge<const PTR: usize, const VAL: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let limit = u32::from(half(m, c.gpr[PTR])?);
    c.gpr[0] = limit;
    let v = c.gpr[VAL] as i32;
    branch(c, v.cmp(&(limit as i32)), v >= limit as i32, TARGET, 12)
}

pub(super) fn store_send_val(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[3].wrapping_add(4))?;
    put(m, ptr.wrapping_add(c.gpr[4]), c.gpr[5])?;
    c.gpr[6] = ptr;
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn store_main_send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[3].wrapping_add(4))?;
    put(m, ptr.wrapping_add(8), c.gpr[4])?;
    c.gpr[5] = ptr;
    c.gpr[3] = 1;
    Some(c.lr & !3)
}
