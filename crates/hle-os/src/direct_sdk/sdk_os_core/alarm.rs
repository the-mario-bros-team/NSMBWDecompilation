//! App type, alarm setup/cancel/decrementer glue, and arena accessors.

use super::*;
use guest_cpu::{SPR_GQR0, XER_CA};

pub(super) fn app_type_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(0x5048))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_b274, 12)
}

pub(super) fn app_type_load(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, 0x8000_3184)?;
    Some(c.lr & !3)
}

pub(super) fn init_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[3] = 8;
    call(c, 0x801a_b040, c.pc + 20)
}

pub(super) fn init_check_handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    const HANDLER: u32 = 0x801a_b990;
    c.gpr[4] = HANDLER;
    branch(
        c,
        c.gpr[3].cmp(&HANDLER),
        c.gpr[3] == HANDLER,
        0x801a_b2c8,
        16,
    )
}

pub(super) fn init_install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let queue = c.gpr[13].wrapping_sub(0x5000);
    m.ram(queue, 8)?;
    m.write_u32(queue + 4, 0).unwrap();
    m.write_u32(queue, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = 8;
    call(c, 0x801a_b020, c.pc + 24)
}

pub(super) fn init_register_reset(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8033_2760;
    call(c, 0x801b_32d0, c.pc + 12)
}

pub(super) fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let alarm = c.gpr[3];
    m.ram(alarm, 8)?;
    m.write_u32(alarm, 0).unwrap();
    m.write_u32(alarm + 4, 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn periodic_elapsed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let period = c.gpr[30].wrapping_add(0x18);
    let hi_period = word(m, period)?;
    let lo_period = word(m, period.wrapping_add(4))?;
    let lo = c.gpr[4].wrapping_sub(c.gpr[27]);
    let ca1 = u64::from(c.gpr[4] >= c.gpr[27]);
    let wide_hi = u64::from(!c.gpr[28]) + u64::from(c.gpr[3]) + ca1;
    let hi = wide_hi as u32;
    let ca2 = wide_hi > 0xffff_ffff;
    c.gpr[26] = hi_period;
    c.gpr[25] = lo_period;
    c.gpr[4] = lo;
    c.gpr[3] = hi;
    c.gpr[5] = hi_period;
    c.gpr[6] = lo_period;
    c.xer = (c.xer & !XER_CA) | if ca2 { XER_CA } else { 0 };
    call(c, 0x802d_cec4, c.pc + 28)
}

pub(super) fn set_head_time(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x5000), c.gpr[30])?;
    call(c, 0x801b_5fb0, c.pc + 8)
}

pub(super) fn set_single_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tail = c.gpr[3].wrapping_add(4);
    let head = c.gpr[13].wrapping_sub(0x5000);
    m.ram(tail, 4)?;
    m.ram(head, 4)?;
    m.write_u32(tail, c.gpr[30]).unwrap();
    m.write_u32(head, c.gpr[30]).unwrap();
    call(c, 0x801b_5fb0, c.pc + 12)
}

pub(super) fn call_reg<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, TARGET, c.pc + 8)
}

pub(super) fn call_imm<const VAL: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VAL;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn call_stack_ctx<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, TARGET, c.pc + 8)
}

pub(super) fn periodic_save_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = c.gpr[3];
    c.gpr[28] = c.gpr[5];
    c.gpr[27] = c.gpr[6];
    c.gpr[29] = c.gpr[7];
    c.gpr[31] = c.gpr[8];
    c.gpr[30] = c.gpr[9];
    call(c, 0x801b_1140, c.pc + 28)
}

pub(super) fn periodic_store_period(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[26].wrapping_add(0x18);
    m.ram(slot, 8)?;
    m.write_u32(slot + 4, c.gpr[31]).unwrap();
    m.write_u32(slot, c.gpr[29]).unwrap();
    c.gpr[31] = c.gpr[3];
    c.gpr[4] = c.gpr[27];
    c.gpr[3] = c.gpr[28];
    call(c, 0x801b_6020, c.pc + 24)
}

pub(super) fn periodic_insert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[26].wrapping_add(0x20);
    m.ram(slot, 8)?;
    m.write_u32(slot, c.gpr[3]).unwrap();
    m.write_u32(slot + 4, c.gpr[4]).unwrap();
    c.gpr[3] = c.gpr[26];
    c.gpr[7] = c.gpr[30];
    c.gpr[6] = 0;
    c.gpr[5] = 0;
    call(c, 0x801a_b2f0, c.pc + 28)
}

pub(super) fn cancel_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn cancel_check_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let handler = word(m, c.gpr[30])?;
    c.gpr[0] = handler;
    c.gpr[31] = c.gpr[3];
    branch(c, (handler as i32).cmp(&0), handler != 0, 0x801a_b678, 16)
}

pub(super) fn cancel_check_next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[30].wrapping_add(0x14))?;
    c.gpr[29] = next;
    branch(c, (next as i32).cmp(&0), next != 0, 0x801a_b694, 12)
}

pub(super) fn cancel_update_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = word(m, c.gpr[30].wrapping_add(0x10))?;
    let queue = c.gpr[13].wrapping_sub(0x5000);
    store(m, queue.wrapping_add(4), prev)?;
    c.gpr[0] = prev;
    c.gpr[3] = queue;
    Some(0x801a_b69c)
}

pub(super) fn cancel_check_prev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = word(m, c.gpr[30].wrapping_add(0x10))?;
    c.gpr[3] = prev;
    branch(c, (prev as i32).cmp(&0), prev == 0, 0x801a_b6b0, 12)
}

pub(super) fn cancel_unlink_prev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(0x14), c.gpr[29])?;
    Some(0x801a_b72c)
}

pub(super) fn cancel_clear_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30], 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn dec_callback_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<0x2e0, 28>(c, m)?;
    c.gpr[29] = c.gpr[4];
    call(c, 0x801b_5fb0, c.pc + 36)
}

pub(super) fn dec_reinsert(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[7] = c.gpr[30];
    c.gpr[6] = 0;
    c.gpr[5] = 0;
    call(c, 0x801a_b2f0, c.pc + 20)
}

pub(super) fn dec_invoke_handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[30];
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[29];
    c.ctr = target;
    call(c, target & !3, c.pc + 20)
}

pub(super) fn dec_exception_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctx = c.gpr[4];
    let gpr_hi = ctx.wrapping_add(0x18);
    let gqrs = ctx.wrapping_add(0x1a8);
    let sp = c.gpr[1].wrapping_sub(8);
    m.ram(ctx, 12)?;
    m.ram(gpr_hi, 26 * 4)?;
    m.ram(gqrs, 7 * 4)?;
    m.ram(sp, 4)?;
    m.write_u32(ctx, c.gpr[0]).unwrap();
    m.write_u32(ctx + 4, c.gpr[1]).unwrap();
    m.write_u32(ctx + 8, c.gpr[2]).unwrap();
    for r in 6..32 {
        m.write_u32(gpr_hi + ((r - 6) * 4) as u32, c.gpr[r])
            .unwrap();
    }
    for i in 0..7 {
        m.write_u32(gqrs + (i * 4) as u32, c.spr[SPR_GQR0 + 1 + i])
            .unwrap();
    }
    m.write_u32(sp, c.gpr[1]).unwrap();
    c.gpr[0] = c.spr[SPR_GQR0 + 7];
    c.gpr[1] = sp;
    Some(0x801a_b760)
}

pub(super) fn set_tag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(0x28), c.gpr[4])?;
    Some(c.lr & !3)
}

pub(super) fn sda_get<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    Some(c.lr & !3)
}

pub(super) fn sda_set<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(OFFSET), c.gpr[3])?;
    Some(c.lr & !3)
}
