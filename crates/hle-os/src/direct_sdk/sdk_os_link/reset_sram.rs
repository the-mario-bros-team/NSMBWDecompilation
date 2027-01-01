//! Checked E1 `OSRegisterShutdownFunction`, `OSGetResetCode`, `__OSInitSram`
//! and `UnlockSram` blocks (`0x801b_32d0..0x801b_4300`).

use super::*;

const SRAM: u32 = 0x8038_e8e0;

pub(super) fn shutdown_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = word(m, c.gpr[13].wrapping_sub(0x4f88))?;
    Some(0x801b_32dc)
}

pub(super) fn shutdown_iter<const STEP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r5 = if STEP {
        word(m, c.gpr[5].wrapping_add(8))?
    } else {
        c.gpr[5]
    };
    c.gpr[5] = r5;
    branch(
        c,
        (r5 as i32).cmp(&0),
        r5 == 0,
        0x801b_32f4,
        if STEP { 12 } else { 8 },
    )
}

pub(super) fn shutdown_cmp_prio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = word(m, c.gpr[5].wrapping_add(4))?;
    let r0 = word(m, c.gpr[3].wrapping_add(4))?;
    c.gpr[4] = r4;
    c.gpr[0] = r0;
    branch(c, r4.cmp(&r0), r4 <= r0, 0x801b_32d8, 16)
}

pub(super) fn shutdown_check_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = word(m, c.gpr[13].wrapping_sub(0x4f88).wrapping_add(4))?;
    c.gpr[4] = r4;
    branch(c, (r4 as i32).cmp(&0), r4 != 0, 0x801b_3314, 16)
}

pub(super) fn shutdown_set_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f88), c.gpr[3])?;
    Some(0x801b_3318)
}

pub(super) fn shutdown_append_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let prev = c.gpr[4];
    let queue = c.gpr[13].wrapping_sub(0x4f88);
    m.ram(r3.wrapping_add(8), 8)?;
    m.ram(queue.wrapping_add(4), 4)?;
    m.write_u32(r3.wrapping_add(0xc), prev).unwrap();
    m.write_u32(r3.wrapping_add(8), 0).unwrap();
    m.write_u32(queue.wrapping_add(4), r3).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = queue;
    Some(c.lr & !3)
}

pub(super) fn shutdown_insert_before(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r5 = c.gpr[5];
    m.ram(r3.wrapping_add(8), 8)?;
    m.ram(r5.wrapping_add(0xc), 4)?;
    m.write_u32(r3.wrapping_add(8), r5).unwrap();
    let r4 = word(m, r5.wrapping_add(0xc)).unwrap();
    m.write_u32(r5.wrapping_add(0xc), r3).unwrap();
    m.write_u32(r3.wrapping_add(0xc), r4).unwrap();
    c.gpr[4] = r4;
    branch(c, (r4 as i32).cmp(&0), r4 != 0, 0x801b_3350, 24)
}

pub(super) fn shutdown_ret_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f88), c.gpr[3])?;
    Some(c.lr & !3)
}

pub(super) fn shutdown_ret_prev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[4].wrapping_add(8), c.gpr[3])?;
    Some(c.lr & !3)
}

pub(super) fn reset_code_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, 0x8038_e520)?;
    c.gpr[3] = 0x8039_0000;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 == 0, 0x801b_3cb0, 16)
}

pub(super) fn reset_code_read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = m.read_u32(0xcc00_3024).ok()?;
    c.gpr[0] = r0;
    c.gpr[3] = r0 >> 3;
    Some(c.lr & !3)
}

pub(super) fn sram_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(SRAM + 0x44, 8)?;
    push::<32, 30>(c, m)?;
    m.write_u32(SRAM + 0x44, 0).unwrap();
    m.write_u32(SRAM + 0x48, 0).unwrap();
    c.gpr[4] = 64;
    c.gpr[0] = 0;
    c.gpr[30] = SRAM;
    c.gpr[3] = SRAM;
    call(c, 0x801a_c440, c.pc + 52)
}

pub(super) fn exi_call3<const R5: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 1;
    c.gpr[5] = R5;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn sram_exi_cmd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buf = c.gpr[1].wrapping_add(8);
    store(m, buf, 0x2000_0100)?;
    c.gpr[0] = 0x2000_0100;
    c.gpr[3] = 0;
    c.gpr[4] = buf;
    c.gpr[5] = 4;
    c.gpr[6] = 1;
    c.gpr[7] = 0;
    call(c, 0x801b_8b20, c.pc + 36)
}

pub(super) fn sram_exi_sync1(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r0 = c.gpr[3].leading_zeros();
    c.gpr[0] = r0;
    c.gpr[3] = 0;
    c.gpr[31] = r0 >> 5;
    call(c, 0x801b_8f50, c.pc + 16)
}

pub(super) fn sram_exi_dma(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[4] = c.gpr[30];
    c.gpr[3] = 0;
    c.gpr[30] = c.gpr[31] | bit;
    c.gpr[5] = 64;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, 0x801b_8e50, c.pc + 36)
}

pub(super) fn exi_accum<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[3] = 0;
    c.gpr[30] |= bit;
    call(c, TARGET, c.pc + 20)
}

pub(super) fn sram_finish_read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[30].leading_zeros() >> 5;
    m.ram(SRAM + 0x40, 16)?;
    m.write_u32(SRAM + 0x4c, r3).unwrap();
    m.write_u32(SRAM + 0x40, 64).unwrap();
    c.gpr[3] = r3;
    c.gpr[31] = SRAM;
    c.gpr[0] = 64;
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn sram_read_flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    m.ram(r31.wrapping_add(0x3c), 2)?;
    m.ram(r31.wrapping_add(0x44), 8)?;
    m.write_u32(r31.wrapping_add(0x44), c.gpr[3]).unwrap();
    m.write_u32(r31.wrapping_add(0x48), 1).unwrap();
    let r30 = u32::from(half(m, r31.wrapping_add(0x3c)).unwrap());
    c.gpr[0] = 1;
    c.gpr[30] = r30;
    c.gpr[3] = 0;
    c.gpr[4] = 20;
    call(c, 0x801b_4020, c.pc + 32)
}

pub(super) fn mask_cmpli<const MASK: u32, const IMM: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let r0 = c.gpr[30] & MASK;
    c.gpr[0] = r0;
    branch(c, r0.cmp(&IMM), (r0 == IMM) == EQ, TARGET, 12)
}

pub(super) fn sram_relock_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, SRAM + 0x48)?;
    c.gpr[4] = SRAM;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 == 0, 0x801b_3fc8, 20)
}

pub(super) fn sram_verify_flags(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = c.gpr[4];
    m.ram(r4.wrapping_add(0x3c), 2)?;
    m.ram(r4.wrapping_add(0x44), 8)?;
    m.write_u32(r4.wrapping_add(0x44), c.gpr[3]).unwrap();
    m.write_u32(r4.wrapping_add(0x48), 1).unwrap();
    let r0 = u32::from(half(m, r4.wrapping_add(0x3c)).unwrap());
    let r3 = c.gpr[30] & 0xffff;
    c.gpr[5] = r4.wrapping_add(20);
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    branch(c, r3.cmp(&r0), r3 != r0, 0x801b_3ff8, 32)
}

pub(super) fn sram_unlock_no_commit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 20;
    call(c, 0x801b_4020, c.pc + 12)
}

pub(super) fn unlock_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v == 0, 0x801b_42c8, 32)
}

pub(super) fn unlock_release(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(SRAM + 0x44, 8)?;
    m.write_u32(SRAM + 0x48, 0).unwrap();
    let r3 = word(m, SRAM + 0x44).unwrap();
    c.gpr[31] = SRAM;
    c.gpr[0] = 0;
    c.gpr[3] = r3;
    call(c, 0x801b_1180, c.pc + 24)
}

pub(super) fn unlock_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = word(m, c.gpr[31].wrapping_add(0x4c))?;
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = r3;
    Some(next)
}
