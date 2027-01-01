//! Checked E1 filesystem / NAND work-buffer wrapper blocks (0x8022_75a0..0x8022_7cb4).
use super::super::wpad::call;
use super::super::{branch, push, store, word, Cpu, Mem};

const HEAP_SDA: u32 = 0x4a9c;
const CALLBACK: u32 = 0x8022_65c0;

pub(super) fn sync_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    let path = c.gpr[3];
    c.gpr[30] = 0;
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = path;
    let v = path as i32;
    branch(c, v.cmp(&0), v == 0, 0x8022_75e4, 48)
}

pub(super) fn check_name_len(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[3];
    c.gpr[31] = len;
    branch(c, len.cmp(&0x40), len != 0x40, c.pc + 0x14, 12)
}

pub(super) fn alloc_work(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(HEAP_SDA))?;
    c.gpr[4] = 320;
    c.gpr[5] = 32;
    call(c, 0x8022_60b0, c.pc + 16)
}

pub(super) fn sync_copy_path(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[31].wrapping_add(1);
    call(c, 0x8000_4364, c.pc + 12)
}

pub(super) fn sync_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[29];
    call(c, 0x8022_4c70, c.pc + 12)
}

pub(super) fn sync_check_work(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    let v = c.gpr[30] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8022_7644, 12)
}

pub(super) fn free_work(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(HEAP_SDA))?;
    c.gpr[4] = c.gpr[30];
    call(c, 0x8022_60c0, c.pc + 12)
}

pub(super) fn async_path_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let path = c.gpr[3];
    c.gpr[26] = path;
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    let v = path as i32;
    branch(c, v.cmp(&0), v == 0, 0x8022_76b0, 24)
}

pub(super) fn async_copy_path(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3].wrapping_add(0x100);
    m.ram(base, 12)?;
    m.write_u32(base, c.gpr[28]).unwrap();
    m.write_u32(base.wrapping_add(4), c.gpr[29]).unwrap();
    m.write_u32(base.wrapping_add(8), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = c.gpr[31].wrapping_add(1);
    call(c, 0x8000_4364, c.pc + 28)
}

pub(super) fn async_open_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let work = c.gpr[30];
    c.gpr[3] = work;
    c.gpr[4] = c.gpr[27];
    c.gpr[5] = CALLBACK;
    c.gpr[6] = work;
    call(c, 0x8022_4b50, c.pc + 24)
}

pub(super) fn stat_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let out = c.gpr[4];
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = 0;
    c.gpr[29] = out;
    let v = out as i32;
    branch(c, v.cmp(&0), v == 0, 0x8022_7764, 44)
}

pub(super) fn check_align32(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rem = c.gpr[4] & 0x1f;
    c.gpr[0] = rem;
    branch(c, (rem as i32).cmp(&0), rem == 0, c.pc + 0x10, 8)
}

pub(super) fn stat_ioctl(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 11;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = c.gpr[30];
    c.gpr[8] = 8;
    call(c, 0x8022_5640, c.pc + 28)
}

pub(super) fn stat_copy_out(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = 8;
    call(c, 0x8000_4364, c.pc + 16)
}

pub(super) fn read_async_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let buf = c.gpr[4];
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = buf;
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = c.gpr[6];
    c.gpr[31] = c.gpr[7];
    let v = buf as i32;
    branch(c, v.cmp(&0), v == 0, 0x8022_78f8, 28)
}

pub(super) fn read_async_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let work = c.gpr[3];
    let base = work.wrapping_add(0x100);
    m.ram(base, 12)?;
    m.write_u32(base, c.gpr[30]).unwrap();
    m.write_u32(base.wrapping_add(4), c.gpr[31]).unwrap();
    m.write_u32(base.wrapping_add(8), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = CALLBACK;
    c.gpr[7] = work;
    call(c, 0x8022_4f10, c.pc + 44)
}

pub(super) fn close_async_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(32);
    let sda = c.gpr[13].wrapping_sub(HEAP_SDA);
    m.ram(sp, 40)?;
    m.ram(sda, 4)?;
    let (fd, cb, arg) = (c.gpr[3], c.gpr[4], c.gpr[5]);
    push::<32, 29>(c, m)?;
    let heap = word(m, sda).unwrap();
    c.gpr[31] = arg;
    c.gpr[30] = cb;
    c.gpr[29] = fd;
    c.gpr[3] = heap;
    c.gpr[4] = 320;
    c.gpr[5] = 32;
    call(c, 0x8022_60b0, c.pc + 52)
}

pub(super) fn close_async_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let work = c.gpr[3];
    let base = work.wrapping_add(0x100);
    m.ram(base, 12)?;
    m.write_u32(base, c.gpr[30]).unwrap();
    m.write_u32(base.wrapping_add(4), c.gpr[31]).unwrap();
    m.write_u32(base.wrapping_add(8), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = CALLBACK;
    c.gpr[5] = work;
    call(c, 0x8022_4da0, c.pc + 36)
}

pub(super) fn check_sys_flag(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3] & 0x1000_0000;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x8022_7c98, 8)
}

pub(super) fn clear_sys_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4a8c), 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = 2;
    Some(0x8022_7ca8)
}
