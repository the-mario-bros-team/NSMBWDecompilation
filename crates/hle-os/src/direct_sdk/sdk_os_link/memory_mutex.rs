//! Checked E1 `RealMode`, `__OSInitMemoryProtection`, `OSInitMutex`,
//! `OSTryLockMutex` and `OSWaitCond` blocks (`0x801b_2bc0..0x801b_3230`).

use super::*;
use crate::direct_sdk::{mutex, OsMutex, OsThreadLocks};
use guest_cpu::{MSR_FP_FORCE, SPR_SRR0, SPR_SRR1};

const RFI_MASK: u32 = 0x87c0_ff73;

pub(super) fn real_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let srr0 = c.gpr[3] & 0x3fff_ffff;
    let srr1 = (c.msr & !MSR_FP_FORCE) & !0x30;
    c.spr[SPR_SRR0] = srr0;
    c.gpr[3] = srr1;
    c.spr[SPR_SRR1] = srr1;
    c.msr = (c.msr & !RFI_MASK) | (srr1 & RFI_MASK);
    Some(srr0 & !3)
}

pub(super) fn config_mem_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(0x8000_3100, 8)?;
    push::<16, 30>(c, m)?;
    let r31 = word(m, 0x8000_3104).unwrap();
    let r0 = word(m, 0x8000_3100).unwrap();
    c.gpr[4] = 0x8000_0000;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = r31;
    c.gpr[0] = r0;
    branch(c, r31.cmp(&r0), r31 >= r0, 0x801b_2c30, 44)
}

pub(super) fn cmpl_lis_gt<const R: usize, const IMM: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[0] = IMM;
    let v = c.gpr[R];
    branch(c, v.cmp(&IMM), v > IMM, TARGET, 12)
}

pub(super) fn check_mem2_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = word(m, 0x8000_311c)?;
    let r3 = word(m, 0x8000_3120)?;
    c.gpr[0] = 0x0400_0000;
    c.gpr[4] = r4;
    c.gpr[3] = r3;
    branch(c, r4.cmp(&0x0400_0000), r4 > 0x0400_0000, 0x801b_2ca8, 24)
}

pub(super) fn check_magic(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r0 = c.gpr[30].wrapping_add(0xfff5_0000);
    c.gpr[0] = r0;
    branch(c, r0.cmp(&0xa2cf), r0 != 0xa2cf, 0x801b_2ce0, 12)
}

pub(super) fn mem_prot_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let flag = c.gpr[13].wrapping_sub(0x4fa0);
    m.ram(sp, 24)?;
    m.ram(flag, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top.wrapping_add(4), c.lr).unwrap();
    let r0 = word(m, flag).unwrap();
    m.write_u32(sp.wrapping_add(0xc), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(0x8), c.gpr[30]).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 != 0, 0x801b_2e04, 32)
}

pub(super) fn mem_prot_hw(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u16(0xcc00_4020, 0).ok()?;
    m.write_u16(0xcc00_4010, 255).ok()?;
    c.gpr[4] = 0xcc00_0000;
    c.gpr[0] = 255;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 0xf000_0000;
    call(c, 0x801b_1510, c.pc + 32)
}

pub(super) fn set_mem_handler<const INIT_R31: bool, const IRQ: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    if INIT_R31 {
        c.gpr[31] = 0x801b_0000;
    }
    c.gpr[3] = IRQ;
    c.gpr[4] = c.gpr[31].wrapping_add(9760);
    call(c, 0x801b_11b0, c.pc + if INIT_R31 { 16 } else { 12 })
}

pub(super) fn mem_prot_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4fa0), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn mutex_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_4b20, c.pc + 24)
}

pub(super) fn mutex_init_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    m.ram(r31.wrapping_add(8), 8)?;
    m.ram(c.gpr[1], 24)?;
    m.write_u32(r31.wrapping_add(8), 0).unwrap();
    m.write_u32(r31.wrapping_add(0xc), 0).unwrap();
    pop::<16, 31>(c, m)
}

pub(super) fn trylock_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn save_irq_get_thread(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_4b30, c.pc + 8)
}

pub(super) fn trylock_claim(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r29 = c.gpr[29];
    let r3 = c.gpr[3];
    m.ram(r29.wrapping_add(8), 8)?;
    m.ram(r3.wrapping_add(0x2f8), 4)?;
    let (owner, next_count) = if let Some(mut lock) = OsMutex::observe(m, r29) {
        lock.acquire(Some(r3));
        (lock.owner, lock.count)
    } else {
        (r3, word(m, r29.wrapping_add(0xc)).unwrap().wrapping_add(1))
    };
    m.write_u32(r29.wrapping_add(8), owner).unwrap();
    m.write_u32(r29.wrapping_add(0xc), next_count).unwrap();
    let tail = OsThreadLocks::observe(m, r3)
        .map(|t| t.tail)
        .unwrap_or_else(|| word(m, r3.wrapping_add(0x2f8)).unwrap());
    c.gpr[0] = next_count;
    c.gpr[4] = tail;
    branch(c, (tail as i32).cmp(&0), tail != 0, 0x801b_30d8, 28)
}

pub(super) fn trylock_link_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r4 = c.gpr[4];
    let r29 = c.gpr[29];
    m.ram(r4.wrapping_add(0x10), 4)?;
    m.ram(r29.wrapping_add(0x10), 8)?;
    m.ram(r3.wrapping_add(0x2f8), 4)?;
    m.write_u32(r4.wrapping_add(0x10), r29).unwrap();
    m.write_u32(r29.wrapping_add(0x14), r4).unwrap();
    m.write_u32(r29.wrapping_add(0x10), 0).unwrap();
    m.write_u32(r3.wrapping_add(0x2f8), r29).unwrap();
    c.gpr[0] = 0;
    c.gpr[30] = 1;
    Some(0x801b_3114)
}

pub(super) fn trylock_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ret = c.gpr[30];
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = ret;
    Some(next)
}

pub(super) fn wait_cond_save(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    call(c, 0x801b_1140, c.pc + 12)
}

pub(super) fn wait_cond_check_owner(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = OsMutex::observe(m, c.gpr[28])
        .map(|lock| lock.owner)
        .or_else(|| word(m, c.gpr[28].wrapping_add(8)))?;
    let r3 = c.gpr[3];
    c.gpr[0] = r0;
    c.gpr[30] = r3;
    branch(c, r0.cmp(&r3), r0 != r3, 0x801b_320c, 16)
}

pub(super) fn wait_cond_unlink_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[28];
    let (r4, r29, r5) = if let Some(lock) = OsMutex::observe(m, r28) {
        (lock.next, lock.count, lock.prev)
    } else {
        (
            word(m, r28.wrapping_add(0x10))?,
            word(m, r28.wrapping_add(0xc))?,
            word(m, r28.wrapping_add(0x14))?,
        )
    };
    store(m, r28.wrapping_add(0xc), 0)?;
    c.gpr[0] = 0;
    c.gpr[4] = r4;
    c.gpr[29] = r29;
    c.gpr[5] = r5;
    branch(c, (r4 as i32).cmp(&0), r4 != 0, 0x801b_31ac, 28)
}

pub(super) fn wait_cond_set_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(0x2f8), c.gpr[5])?;
    Some(0x801b_31b0)
}

pub(super) fn wait_cond_set_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(0x2f4), c.gpr[4])?;
    Some(0x801b_31c4)
}

pub(super) fn wait_cond_clear_owner(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[28];
    let r3 = c.gpr[3];
    m.ram(r28.wrapping_add(8), 4)?;
    m.ram(r3.wrapping_add(0x2d0), 8)?;
    m.write_u32(r28.wrapping_add(8), 0).unwrap();
    let (current, base) = mutex::priorities(m, r3).unwrap();
    let (r4, r0) = (current as u32, base as u32);
    c.gpr[4] = r4;
    c.gpr[0] = r0;
    branch(
        c,
        (r4 as i32).cmp(&(r0 as i32)),
        (r4 as i32) >= (r0 as i32),
        0x801b_31e8,
        24,
    )
}

pub(super) fn wait_cond_restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[28].wrapping_add(0xc), c.gpr[29])?;
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, c.pc + 12)
}
