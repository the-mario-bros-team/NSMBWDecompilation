//! Checked E1 IOS revision, power/reset callbacks, `__OSInitSTM` and
//! `__OSSetVIForceDimming` blocks (`0x801b_6600..0x801b_6bd0`).

use super::{branch, call, pop, push, store, word, Cpu, Mem};

pub(super) fn init_ios_ver(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a1 = c.gpr[13].wrapping_sub(0x6148);
    let a2 = c.gpr[13].wrapping_sub(0x4f70);
    m.ram(0x8000_3130, 8)?;
    m.ram(a1, 4)?;
    m.ram(a2, 4)?;
    let v1 = word(m, 0x8000_3130).unwrap();
    m.write_u32(a1, v1).unwrap();
    let v2 = word(m, 0x8000_3134).unwrap();
    m.write_u32(a2, v2).unwrap();
    c.gpr[3] = 0x8000_0000;
    c.gpr[0] = v2;
    Some(c.lr & !3)
}

pub(super) fn stm_cb_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn stm_cb_load<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = word(m, c.gpr[13].wrapping_sub(OFF))?;
    c.gpr[29] = prev;
    c.gpr[30] = c.gpr[3];
    let cb = c.gpr[31] as i32;
    branch(c, cb.cmp(&0), cb == 0, c.pc + 24, 16)
}

pub(super) fn stm_cb_store<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(OFF), c.gpr[31])?;
    Some(c.pc + 20)
}

pub(super) fn stm_cb_check_hooked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let hooked = word(m, c.gpr[13].wrapping_sub(0x4f58))? as i32;
    c.gpr[0] = hooked as u32;
    branch(c, hooked.cmp(&0), hooked != 0, c.pc + 0x68, 12)
}

pub(super) fn init_stm_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let a_init = c.gpr[13].wrapping_sub(0x4f64);
    let a_rst = c.gpr[13].wrapping_sub(0x4f50);
    let a_pwr = c.gpr[13].wrapping_sub(0x4f4c);
    let a_flg = c.gpr[13].wrapping_sub(0x4f68);
    m.ram(sp, 24)?;
    m.ram(a_init, 4)?;
    m.ram(a_rst, 4)?;
    m.ram(a_pwr, 4)?;
    m.ram(a_flg, 4)?;
    push::<16, 30>(c, m).unwrap();
    let inited = word(m, a_init).unwrap() as i32;
    m.write_u32(a_rst, 0x801b_6be0).unwrap();
    m.write_u32(a_pwr, 0x801b_6bd0).unwrap();
    m.write_u32(a_flg, 0).unwrap();
    c.gpr[0] = inited as u32;
    c.gpr[3] = 0x801b_6bd0;
    c.gpr[4] = 0x801b_6be0;
    c.gpr[31] = 0;
    branch(c, inited.cmp(&0), inited == 0, 0x801b_6868, 64)
}

pub(super) fn init_stm_open_imm(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f54), c.gpr[31])?;
    c.gpr[3] = 0x8033_fc00;
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, 0x801b_687c)
}

pub(super) fn init_stm_store_fd<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(OFF), c.gpr[3])?;
    let fd = c.gpr[3] as i32;
    branch(c, fd.cmp(&0), fd >= 0, TARGET, 12)
}

pub(super) fn init_stm_open_event(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8033_fc14;
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, 0x801b_68a4)
}

pub(super) fn init_stm_ioctl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = word(m, c.gpr[13].wrapping_sub(0x4f5c))?;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = fd;
    c.gpr[4] = 0x1000;
    c.gpr[5] = 0x8038_f340;
    c.gpr[6] = 32;
    c.gpr[7] = 0x8038_f360;
    c.gpr[8] = 32;
    c.gpr[9] = 0x801b_6bf0;
    c.gpr[10] = 0;
    call(c, 0x8022_5500, 0x801b_68f4)
}

pub(super) fn init_stm_mark_hooked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f58), 1)?;
    c.gpr[0] = 1;
    Some(0x801b_690c)
}

pub(super) fn init_stm_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a = c.gpr[13].wrapping_sub(0x4f64);
    m.ram(a, 4)?;
    m.ram(c.gpr[1], 24)?;
    m.write_u32(a, 1).unwrap();
    let next = pop::<16, 30>(c, m).unwrap();
    c.gpr[3] = 1;
    Some(next)
}

pub(super) fn vi_dim_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(32);
    let a_init = c.gpr[13].wrapping_sub(0x4f64);
    m.ram(sp, 40)?;
    m.ram(a_init, 4)?;
    push::<32, 29>(c, m).unwrap();
    let inited = word(m, a_init).unwrap() as i32;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    c.gpr[0] = inited as u32;
    branch(c, inited.cmp(&0), inited != 0, 0x801b_6a78, 48)
}

pub(super) fn vi_dim_check_busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let busy = word(m, c.gpr[13].wrapping_sub(0x4f54))? as i32;
    c.gpr[0] = busy as u32;
    branch(c, busy.cmp(&0), busy == 0, 0x801b_6a94, 12)
}

pub(super) fn vi_dim_set_busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f54), 1)?;
    c.gpr[0] = 1;
    call(c, 0x801b_1180, 0x801b_6aa0)
}

pub(super) fn vi_dim_ioctl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buf = 0x8038_f3c0u32;
    let a_fd = c.gpr[13].wrapping_sub(0x4f60);
    m.ram(buf, 32)?;
    m.ram(a_fd, 4)?;
    let arg = (c.gpr[29] << 7) | c.gpr[31] | (c.gpr[30] << 3);
    m.write_u32(buf, arg).unwrap();
    let fd = word(m, a_fd).unwrap();
    m.write_u32(buf + 0x4, 0).unwrap();
    m.write_u32(buf + 0x8, 0).unwrap();
    m.write_u32(buf + 0xc, 0).unwrap();
    m.write_u32(buf + 0x10, 0).unwrap();
    m.write_u32(buf + 0x14, u32::MAX).unwrap();
    m.write_u32(buf + 0x18, 0xffff_0000).unwrap();
    m.write_u32(buf + 0x1c, 0).unwrap();
    c.gpr[0] = 0xffff_0000;
    c.gpr[3] = fd;
    c.gpr[4] = 0x5001;
    c.gpr[5] = buf;
    c.gpr[6] = 32;
    c.gpr[7] = 0x8038_f3e0;
    c.gpr[8] = 32;
    c.gpr[9] = 0x801b_6bc0;
    c.gpr[10] = 0;
    c.gpr[11] = u32::MAX;
    c.gpr[12] = 0;
    call(c, 0x8022_5500, 0x801b_6b0c)
}

pub(super) fn vi_dim_done(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4f54), 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = 0;
    Some(c.lr & !3)
}
