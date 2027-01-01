//! `PlayRecordCallback`, `OSStartPlayRecord`, BIOS check and play-time RTC
//! blocks (`0x801b_6d60..0x801b_7c04`).

use super::*;

pub(super) fn callback_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(32);
    let flag_addr = c.gpr[13].wrapping_sub(0x4f38);
    let status_addr = c.gpr[13].wrapping_sub(0x4f2c);
    m.ram(sp, 40)?;
    m.ram(flag_addr, 4)?;
    m.ram(status_addr, 4)?;
    push::<32, 29>(c, m)?;
    let flag = word(m, flag_addr).unwrap();
    m.write_u32(status_addr, c.gpr[3]).unwrap();
    c.gpr[31] = 0x8038_f400;
    c.gpr[30] = 0;
    c.gpr[0] = flag;
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x801b_6da0, 52)
}

pub(super) fn sda_cmp_zero<const OFF: u32, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(OFF))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), (v == 0) == ZERO, TARGET, 12)
}

pub(super) fn state_bounds(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = word(m, c.gpr[13].wrapping_sub(0x6140))?;
    c.gpr[0] = state;
    branch(c, state.cmp(&6), state > 6, 0x801b_6fac, 12)
}

pub(super) fn state_dispatch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let idx = c.gpr[0] << 2;
    let target = word(m, 0x8033_fcf4u32.wrapping_add(idx))?;
    c.gpr[0] = idx;
    c.gpr[4] = target;
    c.ctr = target;
    Some(target & !3)
}

pub(super) fn set_state_one(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x6140), 1)?;
    c.gpr[0] = 1;
    Some(0x801b_6fc0)
}

pub(super) fn mark_error(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let err_addr = c.gpr[13].wrapping_sub(0x4f3c);
    let state_addr = c.gpr[13].wrapping_sub(0x6140);
    m.ram(err_addr, 4)?;
    m.ram(state_addr, 4)?;
    m.write_u32(err_addr, 1).unwrap();
    m.write_u32(state_addr, 7).unwrap();
    c.gpr[3] = 1;
    c.gpr[0] = 7;
    Some(0x801b_71f8)
}

pub(super) fn step_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state_addr = c.gpr[13].wrapping_sub(0x6140);
    let busy_addr = c.gpr[13].wrapping_sub(0x4f30);
    let state = word(m, state_addr)?;
    store(m, busy_addr, 0)?;
    c.gpr[0] = state;
    c.gpr[29] = 0;
    branch(c, (state as i32).cmp(&4), state == 4, 0x801b_7070, 20)
}

pub(super) fn open_async(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    c.gpr[3] = 0x8033_fcc8;
    c.gpr[4] = base.wrapping_add(176);
    c.gpr[5] = 3;
    c.gpr[6] = 0x801b_6d60;
    c.gpr[7] = base.wrapping_add(316);
    call(c, 0x801d_96d0, c.pc + 32)
}

pub(super) fn save_status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    Some(0x801b_7120)
}

pub(super) fn store_status_pop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[13].wrapping_sub(0x4f2c);
    m.ram(dst, 4)?;
    m.ram(c.gpr[1], 40)?;
    m.write_u32(dst, c.gpr[30]).unwrap();
    pop::<32, 29>(c, m)
}

pub(super) fn start_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801d_a860, c.pc + 16)
}

pub(super) fn start_reset_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r13 = c.gpr[13];
    let addrs = [
        r13.wrapping_sub(0x4f38),
        r13.wrapping_sub(0x4f40),
        r13.wrapping_sub(0x6140),
        r13.wrapping_sub(0x4f3c),
        r13.wrapping_sub(0x4f30),
        r13.wrapping_sub(0x4f34),
        r13.wrapping_sub(0x4f2c),
    ];
    for addr in addrs {
        m.ram(addr, 4)?;
    }
    for addr in addrs {
        m.write_u32(addr, 0).unwrap();
    }
    c.gpr[0] = 0;
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    call(c, 0x801b_6d60, c.pc + 44)
}

pub(super) fn bios_check_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 31>(c, m)?;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[31] = 0x8033_fd38;
    call(c, 0x801a_9e70, c.pc + 32)
}

pub(super) fn check_country_min(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[1].wrapping_add(9))?;
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v <= 4, 0x801b_7730, 12)
}

pub(super) fn report_arg<const OFF: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = c.gpr[31].wrapping_add(OFF);
    c.cr &= !(1 << 25);
    Some(c.pc + 12)
}

pub(super) fn call_zero_7810(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, 0x801b_7810, c.pc + 8)
}

pub(super) fn shutdown_init_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    m.ram(sp, 24)?;
    m.ram(0x8038_f620, 8)?;
    push::<16, 31>(c, m)?;
    m.write_u32(0x8038_f620, 0x801b_7a20).unwrap();
    m.write_u32(0x8038_f624, 110).unwrap();
    c.gpr[4] = 0x8039_0000;
    c.gpr[3] = 0x8038_f620;
    c.gpr[5] = 0x801b_7a20;
    c.gpr[0] = 110;
    c.gpr[31] = 0;
    call(c, 0x801b_32d0, c.pc + 52)
}

pub(super) fn check_fd_open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = word(m, c.gpr[13].wrapping_sub(0x6138))?;
    c.gpr[0] = fd;
    branch(c, (fd as i32).cmp(&0), (fd as i32) >= 0, 0x801b_77dc, 12)
}

pub(super) fn prepare_open_path(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[13].wrapping_sub(0x6138);
    c.gpr[0] = ptr;
    c.gpr[3] = 0x8033_fdf8;
    branch(c, (ptr as i32).cmp(&0), ptr != 0, 0x801b_77ac, 20)
}

pub(super) fn open_mode_one(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 1;
    call(c, 0x8022_4c70, c.pc + 8)
}

pub(super) fn store_fd_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = c.gpr[3];
    store(m, c.gpr[13].wrapping_sub(0x6138), fd)?;
    branch(c, (fd as i32).cmp(&0), (fd as i32) >= 0, 0x801b_77d8, 12)
}

pub(super) fn set_r31_neg29(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = (-29i32) as u32;
    Some(c.pc + 0x14)
}

pub(super) fn store_five_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f20), 5)?;
    c.gpr[0] = 5;
    let v = c.gpr[31] as i32;
    branch(c, v.cmp(&0), v != 0, 0x801b_77f0, 16)
}

pub(super) fn rtc_sync_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let arg = c.gpr[3];
    push::<16, 30>(c, m)?;
    c.gpr[30] = arg;
    call(c, 0x801d_b8e0, c.pc + 28)
}

pub(super) fn save_r31_call_time(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_5f80, c.pc + 8)
}

pub(super) fn div_bus_clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bus = word(m, 0x8000_00f8)?;
    c.gpr[5] = 0;
    c.gpr[0] = bus;
    c.gpr[6] = bus >> 2;
    call(c, 0x802d_cec4, c.pc + 20)
}

pub(super) fn subfc_zero_branch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let wide = u64::from(!c.gpr[31]) + u64::from(c.gpr[4]) + 1;
    if wide > 0xffff_ffff {
        c.xer |= XER_CA;
    } else {
        c.xer &= !XER_CA;
    }
    c.gpr[31] = wide as u32;
    c.gpr[3] = 0;
    branch(c, Ordering::Equal, true, 0x801b_7878, 16)
}

pub(super) fn call_rtc_write(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[30].wrapping_neg() | c.gpr[30];
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = v >> 31;
    call(c, 0x801b_7ae0, c.pc + 20)
}

pub(super) fn rtc_read_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    call(c, 0x801b_4b30, c.pc + 24)
}

pub(super) fn zero_bge_rel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    branch(c, Ordering::Equal, true, c.pc + 0x10, 12)
}

pub(super) fn open_ro<const PATH: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = PATH;
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, c.pc + 16)
}

pub(super) fn save_r30_bge_rel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[30] = v;
    branch(c, (v as i32).cmp(&0), (v as i32) >= 0, c.pc + 0x24, 12)
}

pub(super) fn rtc_write_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = c.gpr[3];
    let b = c.gpr[4];
    push::<32, 28>(c, m)?;
    c.gpr[29] = b;
    c.gpr[28] = a;
    call(c, 0x801b_4b30, c.pc + 40)
}
