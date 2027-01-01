//! ISFS library startup, completion callback dispatch and directory reads.
use super::*;
use std::cmp::Ordering;

pub(super) fn open_lib(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = c.gpr[13].wrapping_sub(0x4ab0);
    m.ram(field, 4)?;
    push::<16, 30>(c, m)?;
    // Sample the initialized flag after the stack frame stores.
    let init = word(m, field).unwrap();
    c.gpr[31] = 0;
    c.gpr[0] = init;
    branch(c, (init as i32).cmp(&0), init != 0, 0x8022_64c4, 36)
}

pub(super) fn save_lo(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4aa4), c.gpr[3])?;
    call(c, 0x8022_4360, c.pc + 8)
}

pub(super) fn align_buf(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[13].wrapping_sub(0x4ab0);
    m.ram(base, 20)?;
    let lo = word(m, base + 12).unwrap();
    let init = word(m, base).unwrap();
    let aligned = lo.wrapping_add(31) & !31;
    m.write_u32(base + 16, c.gpr[3]).unwrap();
    m.write_u32(base + 4, aligned).unwrap();
    c.gpr[3] = aligned;
    c.gpr[0] = init;
    branch(c, (init as i32).cmp(&0), init != 0, 0x8022_6508, 32)
}

pub(super) fn check_bounds<
    const SRC: usize,
    const DST: usize,
    const SIZE: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let hi = word(m, c.gpr[13].wrapping_sub(0x4aa0))?;
    let end = c.gpr[SRC].wrapping_add(SIZE);
    c.gpr[0] = hi;
    c.gpr[DST] = end;
    branch(c, end.cmp(&hi), end <= hi, TARGET, 16)
}

pub(super) fn copy_dev(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5d08);
    call(c, 0x802e_1938, c.pc + 8)
}

pub(super) fn open_dev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x4aac))?;
    c.gpr[4] = 0;
    call(c, 0x8022_4c70, c.pc + 12)
}

pub(super) fn store_nonneg<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[3] as i32;
    store(m, c.gpr[13].wrapping_sub(OFF), c.gpr[3])?;
    branch(c, v.cmp(&0), v >= 0, TARGET, 12)
}

pub(super) fn check_heap_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let init = word(m, c.gpr[13].wrapping_sub(0x4ab0))?;
    let buf = word(m, c.gpr[13].wrapping_sub(0x4aac))?;
    c.gpr[4] = init;
    c.gpr[30] = buf;
    branch(c, (init as i32).cmp(&0), init != 0, 0x8022_6568, 16)
}

pub(super) fn branch_zero<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == ZERO, TARGET, 8)
}

pub(super) fn advance_lo(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30].wrapping_add(5440);
    call(c, 0x8022_4380, c.pc + 8)
}

pub(super) fn create_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4ab0), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 5440;
    call(c, 0x8022_5d80, c.pc + 20)
}

pub(super) fn epilogue<const RET: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = c.gpr[RET];
    let next = pop::<16, 30>(c, m)?;
    c.gpr[3] = status;
    Some(next)
}

pub(super) fn cb_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let code = c.gpr[3] as i32;
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    let bits = match code.cmp(&0) {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    // cmpi writes CR1 while leaving CR0 untouched.
    c.cr = (c.cr & 0xf0ff_ffff) | ((bits | (c.xer >> 31)) << 24);
    Some(if code < 0 { 0x8022_66ec } else { c.pc + 36 })
}

pub(super) fn cb_kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = crate::direct_sdk::IsfsCompletion::observe(m, c.gpr[4])
        .map(|r| r.state)
        .or_else(|| word(m, c.gpr[4].wrapping_add(0x108)))?;
    c.gpr[0] = kind;
    branch(c, kind.cmp(&1), kind == 1, 0x8022_6614, 12)
}

pub(super) fn cb_case<const KIND: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let kind = c.gpr[0];
    branch(c, kind.cmp(&KIND), kind == KIND, TARGET, 8)
}

pub(super) fn cb_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let busy = c.gpr[13].wrapping_sub(0x4aa8);
    let slot = c.gpr[31].wrapping_add(0x100);
    m.ram(busy, 4)?;
    m.ram(slot, 4)?;
    m.write_u32(busy, 0).unwrap();
    // Reload the callback pointer after clearing the busy flag.
    let cb = crate::direct_sdk::IsfsCompletion::observe(m, c.gpr[31])
        .map(|r| r.callback)
        .or_else(|| word(m, slot))
        .unwrap();
    c.gpr[0] = 0;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8022_6710, 20)
}

pub(super) fn cb_invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let arg = crate::direct_sdk::IsfsCompletion::observe(m, c.gpr[31])
        .map(|r| r.argument)
        .or_else(|| word(m, c.gpr[31].wrapping_add(0x104)))?;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = arg;
    c.ctr = c.gpr[12];
    call(c, c.gpr[12] & !3, c.pc + 16)
}

pub(super) fn free_block<const PTR: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x4a9c))?;
    c.gpr[4] = c.gpr[PTR];
    call(c, 0x8022_60c0, c.pc + 12)
}

pub(super) fn readdir_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..6, 26);
    c.gpr[29] = 0;
    let path = c.gpr[3] as i32;
    branch(c, path.cmp(&0), path == 0, 0x8022_699c, 24)
}

pub(super) fn readdir_fd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = word(m, c.gpr[13].wrapping_sub(0x5d10))?;
    c.gpr[0] = fd;
    branch(c, (fd as i32).cmp(&0), (fd as i32) < 0, 0x8022_699c, 12)
}

pub(super) fn readdir_align(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let low = c.gpr[4] & 31;
    c.gpr[0] = low;
    branch(c, (low as i32).cmp(&0), low != 0, 0x8022_699c, 8)
}

pub(super) fn readdir_len(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 64;
    call(c, 0x8022_4390, c.pc + 8)
}

pub(super) fn readdir_len_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[3];
    c.gpr[31] = len;
    branch(c, len.cmp(&64), len != 64, 0x8022_69a4, 12)
}

pub(super) fn readdir_alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x4a9c))?;
    c.gpr[4] = 320;
    c.gpr[5] = 32;
    call(c, 0x8022_60b0, c.pc + 16)
}

pub(super) fn save_nonzero<const DST: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[DST] = v;
    branch(c, (v as i32).cmp(&0), v != 0, TARGET, 12)
}

pub(super) fn readdir_copy_path(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sum = c.gpr[3].wrapping_add(63);
    let dst = sum & !31;
    c.gpr[0] = sum;
    c.gpr[4] = c.gpr[26];
    c.gpr[30] = dst;
    c.gpr[5] = c.gpr[31].wrapping_add(1);
    c.gpr[3] = dst;
    call(c, 0x8000_4364, c.pc + 24)
}

pub(super) fn readdir_vecs(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[29];
    m.ram(p, 16)?;
    let first = c.gpr[30];
    let sum = first.wrapping_add(95);
    let second = sum & !31;
    m.write_u32(p, first).unwrap();
    m.write_u32(p + 4, 64).unwrap();
    m.write_u32(p + 8, second).unwrap();
    m.write_u32(p + 12, 4).unwrap();
    c.gpr[0] = sum;
    c.gpr[3] = 4;
    c.gpr[30] = second;
    let out = c.gpr[27] as i32;
    branch(c, out.cmp(&0), out == 0, 0x8022_6a34, 40)
}

pub(super) fn readdir_ioctlv(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x5d10))?;
    c.gpr[4] = 4;
    c.gpr[5] = 1;
    c.gpr[6] = 1;
    c.gpr[7] = c.gpr[29];
    call(c, 0x8022_59a0, c.pc + 24)
}

pub(super) fn readdir_restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = c.gpr[31];
    call(c, 0x802d_cdbc, c.pc + 12)
}
