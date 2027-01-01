//! Checked E1 thread queue, scheduler lock, run-queue and priority blocks
//! (`0x801b_4b20..0x801b_50e4`).

use super::{branch, call, pop, push, store, threads, word, Cpu, Mem, OsThread};
use guest_cpu::XER_CA;

pub(super) fn init_queue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = c.gpr[3];
    m.ram(q, 8)?;
    m.write_u32(q + 4, 0).unwrap();
    m.write_u32(q, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn current_thread(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, 0x8000_00e4)?;
    Some(c.lr & !3)
}

pub(super) fn sched_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    call(c, 0x801b_1140, c.pc + 20)
}

pub(super) fn sched_adjust<const DELTA: i32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4f80);
    let old = word(m, addr)?;
    let next = old.wrapping_add(DELTA as u32);
    m.write_u32(addr, next).unwrap();
    c.gpr[31] = old;
    c.gpr[0] = next;
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn sched_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = c.gpr[31];
    let next = pop::<16, 31>(c, m)?;
    c.gpr[3] = prev;
    Some(next)
}

pub(super) fn unset_run_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[3];
    let (q, next, prev) = if let Some(task) = OsThread::observe(m, t) {
        (task.queue, task.link_next, task.link_prev)
    } else {
        let a = t.wrapping_add(0x2dc);
        m.ram(a, 12)?;
        (word(m, a)?, word(m, a + 4)?, word(m, a + 8)?)
    };
    c.gpr[4] = q;
    c.gpr[5] = next;
    c.gpr[6] = prev;
    let s = next as i32;
    branch(c, s.cmp(&0), s != 0, 0x801b_4c0c, 20)
}

pub(super) fn unset_run_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[4].wrapping_add(4), c.gpr[6])?;
    Some(0x801b_4c10)
}

pub(super) fn unset_run_check_prev(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let s = c.gpr[6] as i32;
    branch(c, s.cmp(&0), s != 0, 0x801b_4c20, 8)
}

pub(super) fn unset_run_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[4], c.gpr[5])?;
    Some(0x801b_4c24)
}

pub(super) fn unset_run_empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = threads::queue_head(m, c.gpr[4])? as i32;
    c.gpr[0] = head as u32;
    branch(c, head.cmp(&0), head != 0, 0x801b_4c4c, 12)
}

pub(super) fn unset_run_clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let t = c.gpr[3];
    let a_q = t.wrapping_add(0x2dc);
    let a_mask = c.gpr[13].wrapping_sub(0x4f78);
    let prio = threads::run_priority(m, t)?;
    let mask = word(m, a_mask)?;
    m.ram(a_q, 4)?;
    let bit = OsThread::run_bit(1, prio);
    m.write_u32(a_mask, mask & !bit).unwrap();
    m.write_u32(a_q, 0).unwrap();
    c.xer = (c.xer & !XER_CA) | if prio <= 31 { XER_CA } else { 0 };
    c.gpr[0] = 0;
    c.gpr[4] = 1;
    c.gpr[5] = mask;
    Some(c.lr & !3)
}

pub(super) fn set_prio_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let a_state = c.gpr[3].wrapping_add(0x2c8);
    m.ram(sp, 24)?;
    m.ram(a_state, 2)?;
    push::<16, 30>(c, m).unwrap();
    let state = super::state(m, c.gpr[3]).unwrap();
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[0] = state;
    branch(c, (state as i32).cmp(&1), state == 1, 0x801b_4cdc, 40)
}

pub(super) fn promote_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let a_susp = c.gpr[3].wrapping_add(0x2cc);
    m.ram(sp, 24)?;
    m.ram(a_susp, 4)?;
    push::<16, 31>(c, m).unwrap();
    let susp = super::suspension(m, c.gpr[3]).unwrap() as i32;
    c.gpr[31] = c.gpr[4];
    c.gpr[0] = susp as u32;
    branch(c, susp.cmp(&0), susp > 0, 0x801b_4e8c, 32)
}

pub(super) fn promote_compare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prio = threads::run_priority(m, c.gpr[3])? as i32;
    let target = c.gpr[31] as i32;
    c.gpr[0] = prio as u32;
    branch(c, prio.cmp(&target), prio <= target, 0x801b_4e8c, 12)
}

pub(super) fn promote_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    call(c, 0x801b_4ca0, 0x801b_4e84)
}

pub(super) fn resched_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[13].wrapping_sub(0x4f7c))? as i32;
    c.gpr[0] = flag as u32;
    branch(c, flag.cmp(&0), flag == 0, c.lr & !3, 12)
}

pub(super) fn resched_tail(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x801b_4ea0)
}
