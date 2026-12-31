//! Cache initialization, fiber switches and FPU exception handler (`0x801a_c990..0x801a_d3a8`).

use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, SPR_SRR0, SPR_SRR1};

const RFI_MASK: u32 = 0x87c0_ff73;

pub(super) fn cache_init_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = 0x8033_27f0;
    call(c, 0x801a_9b40, c.pc + 32)
}

pub(super) fn test_bit<const MASK: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let bits = c.gpr[3] & MASK;
    c.gpr[0] = bits;
    branch(c, (bits as i32).cmp(&0), bits != 0, TARGET, 8)
}

pub(super) fn install_l2_handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[4] = 0x801a_c840;
    call(c, 0x801a_d610, c.pc + 16)
}

pub(super) fn cache_report_arg(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(516);
    c.cr &= !(1 << 25);
    Some(c.pc + 8)
}

pub(super) fn get_stack_pointer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1];
    Some(c.lr & !3)
}

pub(super) fn switch_fiber<const FN: usize, const STACK: usize, const SAVE: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let old_sp = c.gpr[1];
    let new_sp = c.gpr[STACK].wrapping_sub(8);
    let lr_slot = old_sp.wrapping_add(4);
    m.ram(new_sp, 4)?;
    m.ram(lr_slot, 4)?;
    m.write_u32(new_sp, old_sp).unwrap();
    m.write_u32(lr_slot, c.lr).unwrap();
    let target = c.gpr[FN] & !3;
    c.gpr[0] = c.lr;
    c.gpr[SAVE] = old_sp;
    c.gpr[STACK] = new_sp;
    c.gpr[1] = new_sp;
    call(c, target, c.pc + 28)
}

pub(super) fn switch_fiber_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old_sp = word(m, c.gpr[1])?;
    let saved_lr = word(m, old_sp.wrapping_add(4))?;
    c.gpr[5] = old_sp;
    c.gpr[0] = saved_lr;
    c.lr = saved_lr;
    c.gpr[1] = old_sp;
    Some(saved_lr & !3)
}

pub(super) fn fpu_exc_enable_fp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let msr = (c.msr & !MSR_FP_FORCE) | MSR_FP;
    c.gpr[5] = msr;
    c.msr = msr;
    Some(c.pc + 16)
}

pub(super) fn fpu_exc_claim_owner(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctx = c.gpr[4];
    let saved_msr = word(m, ctx.wrapping_add(0x19c))?;
    let owner = word(m, 0x8000_00d8)?;
    store(m, 0x8000_00d8, ctx)?;
    c.spr[SPR_SRR1] = saved_msr | MSR_FP;
    c.gpr[3] = 0x8000_0000;
    c.gpr[5] = owner;
    branch(
        c,
        (owner as i32).cmp(&(ctx as i32)),
        owner == ctx,
        0x801a_d310,
        32,
    )
}

pub(super) fn fpu_exc_check_prev(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let prev = c.gpr[5] as i32;
    branch(c, prev.cmp(&0), prev == 0, 0x801a_d30c, 8)
}

pub(super) fn fpu_exc_rfi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctx = c.gpr[4];
    let gprs = ctx.wrapping_add(0x0c);
    let ctrl = ctx.wrapping_add(0x80);
    let srr0_addr = ctx.wrapping_add(0x198);
    let state_addr = ctx.wrapping_add(0x1a2);
    m.ram(gprs, 12)?;
    m.ram(ctrl, 16)?;
    m.ram(srr0_addr, 4)?;
    m.ram(state_addr, 2)?;
    let cr = word(m, ctrl).unwrap();
    let lr = word(m, ctrl + 4).unwrap();
    let srr0 = word(m, srr0_addr).unwrap();
    let ctr = word(m, ctrl + 8).unwrap();
    let xer = word(m, ctrl + 12).unwrap();
    let state = half(m, state_addr).unwrap() & !2;
    m.write_u16(state_addr, state).unwrap();
    let r5 = word(m, gprs + 8).unwrap();
    let r3 = word(m, gprs).unwrap();
    let r4 = word(m, gprs + 4).unwrap();
    c.cr = cr;
    c.lr = lr;
    c.spr[SPR_SRR0] = srr0;
    c.ctr = ctr;
    c.xer = xer;
    c.gpr[5] = r5;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.msr = (c.msr & !RFI_MASK) | (c.spr[SPR_SRR1] & RFI_MASK);
    Some(srr0 & !3)
}

pub(super) fn context_init_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[3] = 7;
    c.gpr[4] = 0x801a_d2d0;
    call(c, 0x801a_b020, c.pc + 28)
}

pub(super) fn context_init_clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, 0x8000_00d8, 0)?;
    c.gpr[4] = 0x8000_0000;
    c.gpr[0] = 0;
    c.gpr[3] = 0x8033_2be0;
    c.cr &= !(1 << 25);
    Some(c.pc + 24)
}
