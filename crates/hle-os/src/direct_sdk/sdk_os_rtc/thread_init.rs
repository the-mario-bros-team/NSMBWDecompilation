//! Checked E1 `__OSThreadInit` blocks (`0x801b_4890..0x801b_4b14`).

use super::{branch, call, compare_field, pop, store, word, Cpu, Mem};
use guest_cpu::XER_CA;
use std::cmp::Ordering;

pub(super) fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let thread = 0x8038_e938u32;
    m.ram(sp, 40)?;
    m.ram(thread + 0x2c8, 0x34)?;
    m.ram(0x8000_00d8, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    m.write_u32(top - 4, c.gpr[31]).unwrap();
    m.write_u32(top - 8, c.gpr[30]).unwrap();
    m.write_u32(top - 12, c.gpr[29]).unwrap();
    m.write_u16(thread + 0x2c8, 2).unwrap();
    m.write_u16(thread + 0x2ca, 1).unwrap();
    m.write_u32(thread + 0x2d4, 16).unwrap();
    m.write_u32(thread + 0x2d0, 16).unwrap();
    m.write_u32(thread + 0x2cc, 0).unwrap();
    m.write_u32(thread + 0x2d8, u32::MAX).unwrap();
    for off in [0x2f0, 0x2ec, 0x2e8, 0x2f8, 0x2f4] {
        m.write_u32(thread + off, 0).unwrap();
    }
    m.write_u32(0x8000_00d8, thread).unwrap();
    c.gpr[0] = u32::MAX;
    c.gpr[1] = sp;
    c.gpr[3] = thread;
    c.gpr[4] = 0;
    c.gpr[5] = 16;
    c.gpr[6] = 1;
    c.gpr[29] = 0x8000_0000;
    c.gpr[30] = thread;
    c.gpr[31] = thread;
    call(c, 0x801a_cf80, 0x801b_4904)
}

pub(super) fn set_context(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801a_cd40, 0x801b_490c)
}

pub(super) fn invoke_switch_cb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let thread = c.gpr[30];
    let a_hi = thread.wrapping_add(0x304);
    let a_lo = thread.wrapping_add(0x308);
    let a_stk = 0x8042_fc3cu32;
    let a_cb = c.gpr[13].wrapping_sub(0x6150);
    let a_cur = c.gpr[29].wrapping_add(0xe4);
    m.ram(a_hi, 4)?;
    m.ram(a_lo, 4)?;
    m.ram(a_stk, 4)?;
    m.ram(a_cb, 4)?;
    m.ram(a_cur, 4)?;
    m.write_u32(a_hi, 0x8043_fc40).unwrap();
    m.write_u32(a_lo, a_stk).unwrap();
    m.write_u32(a_stk, 0xdead_babe).unwrap();
    let cb = word(m, a_cb).unwrap();
    let cur = word(m, a_cur).unwrap();
    c.gpr[0] = 0xdead_babe;
    c.gpr[3] = cur;
    c.gpr[4] = thread;
    c.gpr[5] = a_stk;
    c.gpr[12] = cb;
    c.ctr = cb;
    call(c, cb & !3, 0x801b_4944)
}

pub(super) fn store_current(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[29].wrapping_add(0xe4), c.gpr[30])?;
    call(c, 0x801a_cf10, 0x801b_494c)
}

pub(super) fn clear_stack_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cur = word(m, c.gpr[29].wrapping_add(0xe4))?;
    let base = word(m, cur.wrapping_add(0x308))?;
    let ptr = base.wrapping_add(4);
    c.gpr[4] = base;
    c.gpr[8] = ptr;
    let ord = ptr.cmp(&c.gpr[3]);
    compare_field(c, 1, ord);
    Some(if ord != Ordering::Less {
        0x801b_4a1c
    } else {
        0x801b_4960
    })
}

pub(super) fn clear_stack_words(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let diff = c.gpr[3].wrapping_sub(c.gpr[8]);
    let limit = c.gpr[3].wrapping_sub(32);
    let rounded = diff.wrapping_add(3);
    let shifted = ((rounded as i32) >> 2) as u32;
    let ca1 = u64::from((rounded as i32) < 0 && (rounded & 3) != 0);
    let wide = u64::from(shifted) + ca1;
    let words = wide as u32;
    c.xer = (c.xer & !XER_CA) | if wide > 0xffff_ffff { XER_CA } else { 0 };
    c.gpr[5] = diff;
    c.gpr[6] = limit;
    c.gpr[4] = rounded;
    c.gpr[0] = words;
    let signed = words as i32;
    branch(c, signed.cmp(&8), signed <= 8, 0x801b_49f4, 28)
}

pub(super) fn clear_stack_cr1(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = 0;
    Some(if c.cr_bit(5) {
        0x801b_49a8
    } else {
        0x801b_4984
    })
}

pub(super) fn clear_stack_sign_diff(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sign = c.gpr[5] & 0x8000_0000;
    c.gpr[0] = sign;
    c.gpr[5] = 1;
    branch(c, (sign as i32).cmp(&0), sign != 0, 0x801b_499c, 12)
}

pub(super) fn clear_stack_sign_round(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sign = c.gpr[4] & 0x8000_0000;
    c.gpr[0] = sign;
    branch(c, (sign as i32).cmp(&0), sign == 0, 0x801b_499c, 8)
}

pub(super) fn clear_stack_flag(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[5] as i32;
    branch(c, v.cmp(&0), v == 0, 0x801b_49a8, 8)
}

pub(super) fn clear_stack_set_flag(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = 1;
    branch(c, Ordering::Greater, false, 0x801b_49f4, 12)
}

pub(super) fn clear_bulk_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[6].wrapping_add(31).wrapping_sub(c.gpr[8]) >> 5;
    c.gpr[0] = count;
    c.gpr[4] = 0;
    c.ctr = count;
    let ord = c.gpr[8].cmp(&c.gpr[6]);
    branch(c, ord, ord != Ordering::Less, 0x801b_49f4, 28)
}

pub(super) fn clear_bulk_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[8];
    m.ram(base, 32)?;
    let val = c.gpr[4];
    for off in (0..32u32).step_by(4) {
        m.write_u32(base + off, val).unwrap();
    }
    c.gpr[8] = base.wrapping_add(32);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_49cc } else { 0x801b_49f4 })
}

pub(super) fn clear_tail_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[3].wrapping_add(3).wrapping_sub(c.gpr[8]) >> 2;
    c.gpr[0] = count;
    c.gpr[4] = 0;
    c.ctr = count;
    let ord = c.gpr[8].cmp(&c.gpr[3]);
    branch(c, ord, ord != Ordering::Less, 0x801b_4a1c, 28)
}

pub(super) fn clear_tail_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[8], c.gpr[4])?;
    c.gpr[8] = c.gpr[8].wrapping_add(4);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_4a10 } else { 0x801b_4a1c })
}

pub(super) fn init_queues_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_mask = c.gpr[13].wrapping_sub(0x4f78);
    let a_resched = c.gpr[13].wrapping_sub(0x4f7c);
    let base = c.gpr[31].wrapping_add(0x318);
    m.ram(a_mask, 4)?;
    m.ram(a_resched, 4)?;
    m.ram(base, 0x68)?;
    m.write_u32(a_mask, 0).unwrap();
    m.write_u32(a_resched, 0).unwrap();
    for off in (0..0x68u32).step_by(8) {
        m.write_u32(base + off + 4, 0).unwrap();
        m.write_u32(base + off, 0).unwrap();
    }
    c.gpr[0] = 2;
    c.gpr[3] = 0;
    c.gpr[4] = base;
    c.ctr = 2;
    Some(0x801b_4a9c)
}

pub(super) fn init_queues_body(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[4];
    m.ram(base, 0x80)?;
    let val = c.gpr[3];
    for off in (0..0x80u32).step_by(8) {
        m.write_u32(base + off + 4, val).unwrap();
        m.write_u32(base + off, val).unwrap();
    }
    Some(0x801b_4ab4)
}

pub(super) fn init_queues_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[4];
    let start = base.wrapping_add(0x68);
    m.ram(start, 0x18)?;
    let val = c.gpr[3];
    for off in (0..0x18u32).step_by(8) {
        m.write_u32(start + off + 4, val).unwrap();
        m.write_u32(start + off, val).unwrap();
    }
    c.gpr[4] = base.wrapping_add(128);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_4a34 } else { 0x801b_4abc })
}

pub(super) fn init_queues_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_add(128);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_4a34 } else { 0x801b_4abc })
}

pub(super) fn init_active_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(0x8000_00dc, 8)?;
    m.write_u32(0x8000_00e0, 0).unwrap();
    m.write_u32(0x8000_00dc, 0).unwrap();
    m.write_u32(0x8000_00dc, c.gpr[30]).unwrap();
    c.gpr[3] = 0x8000_0000;
    c.gpr[4] = 0;
    Some(0x801b_4ad8)
}

pub(super) fn init_active_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let thread = c.gpr[30];
    let a_link = thread.wrapping_add(0x2fc);
    m.ram(a_link, 8)?;
    m.ram(0x8000_00e0, 4)?;
    m.write_u32(a_link + 4, c.gpr[4]).unwrap();
    m.write_u32(a_link, 0).unwrap();
    m.write_u32(0x8000_00e0, thread).unwrap();
    c.gpr[29] = 0;
    c.gpr[4] = 0x8000_0000;
    c.gpr[3] = c.gpr[31].wrapping_add(0x418);
    call(c, 0x801a_cf80, 0x801b_4af4)
}

pub(super) fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_sched = c.gpr[13].wrapping_sub(0x4f80);
    m.ram(a_sched, 4)?;
    m.ram(c.gpr[1], 40)?;
    m.write_u32(a_sched, c.gpr[29]).unwrap();
    pop::<32, 29>(c, m)
}
