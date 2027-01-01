//! Checked E1 `OSCreateThread`, `OSResumeThread`, `OSSuspendThread`,
//! `OSSleepThread` and `OSGetThreadPriority` blocks (`0x801b_5130..0x801b_5f78`).

use super::{branch, call, pop, push, store, threads, word, Cpu, Mem, OsThread};
use crate::direct_sdk::OsThreadLocks;
use guest_cpu::XER_CA;
use std::cmp::Ordering;

pub(super) fn create_save_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[26] = c.gpr[5];
    c.gpr[27] = c.gpr[6];
    c.gpr[28] = c.gpr[7];
    let prio = c.gpr[8] as i32;
    branch(c, prio.cmp(&0), prio < 0, 0x801b_5164, 24)
}

pub(super) fn create_check_prio(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let prio = c.gpr[8] as i32;
    branch(c, prio.cmp(&31), prio <= 31, 0x801b_516c, 8)
}

pub(super) fn create_init_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[3];
    let sp_aligned = c.gpr[6] & !7;
    let frame = sp_aligned.wrapping_sub(8);
    let attr = c.gpr[9] & 1;
    let prio = c.gpr[8];
    m.ram(t.wrapping_add(0x2c8), 0x14)?;
    m.ram(t.wrapping_add(0x2e8), 0x14)?;
    m.ram(frame, 8)?;
    super::initialize_thread(m, t, Some((prio as i32, attr as u16)));
    m.write_u32(frame, 0).unwrap();
    m.write_u32(frame.wrapping_add(4), 0).unwrap();
    c.gpr[0] = attr;
    c.gpr[5] = frame;
    c.gpr[6] = sp_aligned;
    c.gpr[7] = 1;
    c.gpr[29] = u32::MAX;
    c.gpr[30] = 0;
    call(c, 0x801a_cfb0, 0x801b_51bc)
}

pub(super) fn create_setup_stack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[31];
    let bottom = c.gpr[27].wrapping_sub(c.gpr[28]);
    let a_lr = t.wrapping_add(0x84);
    let a_arg = t.wrapping_add(0xc);
    let a_stk = t.wrapping_add(0x304);
    m.ram(a_lr, 4)?;
    m.ram(a_arg, 4)?;
    m.ram(a_stk, 0x14)?;
    m.ram(bottom, 4)?;
    m.write_u32(a_lr, 0x801b_53a0).unwrap();
    m.write_u32(a_arg, c.gpr[26]).unwrap();
    m.write_u32(a_stk, c.gpr[27]).unwrap();
    m.write_u32(a_stk + 4, bottom).unwrap();
    m.write_u32(bottom, 0xdead_babe).unwrap();
    let z = c.gpr[30];
    m.write_u32(a_stk + 8, z).unwrap();
    m.write_u32(a_stk + 12, z).unwrap();
    m.write_u32(a_stk + 16, z).unwrap();
    c.gpr[0] = 0xdead_babe;
    c.gpr[3] = 0xdeae_0000;
    c.gpr[4] = bottom;
    call(c, 0x801b_1140, 0x801b_51f4)
}

pub(super) fn create_check_prof(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = 0x8038_e590;
    let enabled = word(m, base + 0x40)? as i32;
    c.gpr[4] = base;
    c.gpr[0] = enabled as u32;
    branch(c, enabled.cmp(&0), enabled == 0, 0x801b_534c, 20)
}

pub(super) fn create_check_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tail = threads::queue_tail(m, 0x8000_00dc)? as i32;
    c.gpr[4] = 0x8000_0000;
    c.gpr[5] = tail as u32;
    branch(c, tail.cmp(&0), tail != 0, 0x801b_5364, 16)
}

pub(super) fn create_link_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = c.gpr[5];
    let t = c.gpr[31];
    let a_prev_next = prev.wrapping_add(0x2fc);
    let a_t_link = t.wrapping_add(0x2fc);
    m.ram(a_prev_next, 4)?;
    m.ram(a_t_link, 8)?;
    m.ram(0x8000_00e0, 4)?;
    m.write_u32(a_prev_next, t).unwrap();
    m.write_u32(a_t_link + 4, prev).unwrap();
    m.write_u32(a_t_link, 0).unwrap();
    m.write_u32(0x8000_00e0, t).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = 0x8000_0000;
    call(c, 0x801b_1180, 0x801b_5380)
}

pub(super) fn create_leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdbc, 0x801b_538c)
}

pub(super) fn save_r29_disable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn resume_dec_suspend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29].wrapping_add(0x2cc);
    let old = super::suspension(m, c.gpr[29])?;
    let next = old.wrapping_sub(1);
    m.write_u32(addr, next).unwrap();
    c.xer = (c.xer & !XER_CA) | if old != 0 { XER_CA } else { 0 };
    c.gpr[30] = old;
    c.gpr[31] = c.gpr[3];
    c.gpr[0] = next;
    let s = next as i32;
    branch(c, s.cmp(&0), s >= 0, 0x801b_58a0, 20)
}

pub(super) fn check_state<const VAL: i32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let state = super::state(m, c.gpr[29])?;
    c.gpr[0] = state;
    branch(c, (state as i32).cmp(&VAL), state as i32 == VAL, TARGET, 12)
}

pub(super) fn resume_load_prio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[29];
    let prio = base_priority(m, t)?;
    let mutex = OsThreadLocks::observe(m, t)
        .map(|r| r.head)
        .or_else(|| word(m, t.wrapping_add(0x2f4)))?;
    c.gpr[5] = prio;
    c.gpr[4] = mutex;
    Some(0x801b_58e8)
}

pub(super) fn resume_check_mutex(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let s = c.gpr[4] as i32;
    branch(c, s.cmp(&0), s != 0, 0x801b_58c8, 8)
}

pub(super) fn check_resched(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[13].wrapping_sub(0x4f7c))? as i32;
    c.gpr[0] = flag as u32;
    branch(c, flag.cmp(&0), flag == 0, c.pc + 20, 12)
}

pub(super) fn call_select_thread(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x801b_4ea0, c.pc + 8)
}

pub(super) fn resume_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = c.gpr[30];
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = count;
    Some(next)
}

pub(super) fn suspend_inc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[29].wrapping_add(0x2cc);
    let old = super::suspension(m, c.gpr[29])?;
    let next = old.wrapping_add(1);
    m.write_u32(addr, next).unwrap();
    c.gpr[30] = old;
    c.gpr[31] = c.gpr[3];
    c.gpr[0] = next;
    let s = old as i32;
    branch(c, s.cmp(&0), s != 0, 0x801b_5c64, 24)
}

pub(super) fn suspend_running(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_resched = c.gpr[13].wrapping_sub(0x4f7c);
    let a_state = c.gpr[29].wrapping_add(0x2c8);
    m.ram(a_resched, 4)?;
    m.ram(a_state, 2)?;
    m.write_u32(a_resched, 1).unwrap();
    m.write_u16(a_state, 1).unwrap();
    c.gpr[0] = 1;
    Some(0x801b_5c50)
}

pub(super) fn sleep_setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cur = word(m, 0x8000_00e4)?;
    let a_state = cur.wrapping_add(0x2c8);
    let a_q = cur.wrapping_add(0x2dc);
    let q = c.gpr[30];
    m.ram(a_state, 2)?;
    m.ram(a_q, 4)?;
    m.ram(q, 4)?;
    m.write_u16(a_state, 4).unwrap();
    m.write_u32(a_q, q).unwrap();
    let head = threads::queue_head(m, q).unwrap();
    c.gpr[0] = 4;
    c.gpr[4] = cur;
    c.gpr[5] = head;
    c.gpr[31] = c.gpr[3];
    Some(0x801b_5cd4)
}

pub(super) fn sleep_check_r5<const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let s = c.gpr[5] as i32;
    branch(c, s.cmp(&0), (s == 0) == ZERO, TARGET, 8)
}

pub(super) fn sleep_load_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tail = threads::queue_tail(m, c.gpr[30])? as i32;
    c.gpr[3] = tail as u32;
    branch(c, tail.cmp(&0), tail != 0, 0x801b_5d08, 12)
}

pub(super) fn sleep_store_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30], c.gpr[4])?;
    Some(0x801b_5d0c)
}

pub(super) fn sleep_link_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[4];
    let q = c.gpr[30];
    let a_link = t.wrapping_add(0x2e0);
    let a_tail = q.wrapping_add(4);
    m.ram(a_link, 8)?;
    m.ram(a_tail, 4)?;
    let (prev, next, last) = OsThread::append(t, c.gpr[3], 0);
    m.write_u32(a_link + 4, prev).unwrap();
    m.write_u32(a_link, next).unwrap();
    m.write_u32(a_tail, last).unwrap();
    c.gpr[0] = 0;
    Some(0x801b_5d44)
}

pub(super) fn sleep_mark_resched(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f7c), 1)?;
    c.gpr[0] = 1;
    branch(c, Ordering::Greater, false, 0x801b_5d60, 20)
}

fn base_priority(m: &Mem, t: u32) -> Option<u32> {
    OsThread::observe(m, t)
        .map(|r| r.base_priority as u32)
        .or_else(|| word(m, t.wrapping_add(0x2d4)))
}

pub(super) fn get_priority(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = base_priority(m, c.gpr[3])?;
    Some(c.lr & !3)
}
