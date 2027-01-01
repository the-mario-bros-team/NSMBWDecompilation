//! Checked E1 `nw4r::g3d` TMem layout, 32-byte copy/zero and indirect matrix blocks.

use super::super::gx_transform::{available, double, emit, paired, single};
use super::super::wpad::call;
use super::super::{branch, compare, push, store, word, Cpu, Mem};

pub(super) fn set_layout_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag_addr = c.gpr[13].wrapping_sub(0x49d8);
    m.ram(flag_addr, 4)?;
    push::<32, 28>(c, m)?;
    let cb = word(m, flag_addr).unwrap();
    c.gpr[28] = c.gpr[3];
    c.gpr[0] = cb;
    branch(c, (cb as i32).cmp(&0), cb != 0, 0x8024_a224, 44)
}

pub(super) fn store_sda_call<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(OFF), c.gpr[3])?;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn set_layout_check_cb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[13].wrapping_sub(0x49d8))?;
    c.gpr[0] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x8024_a2a8, 12)
}

pub(super) fn set_layout_apply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let layout = c.gpr[28];
    store(m, c.gpr[13].wrapping_sub(0x49e0), layout)?;
    c.gpr[3] = layout;
    call(c, 0x8024_a3d0, 0x8024_a23c)
}

pub(super) fn set_layout_check_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[28];
    branch(c, v.cmp(&1), v <= 1, 0x8024_a250, 8)
}

pub(super) fn set_layout_restore_tlut(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x49d4))?;
    call(c, 0x801c_7730, 0x8024_a258)
}

pub(super) fn tex_cb_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801c_7220, 0x8024_a2f4)
}

pub(super) fn tex_cb_mip(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[29];
    call(c, 0x801c_7250, 0x8024_a300)
}

pub(super) fn tex_cb_fmt_ci(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[31].wrapping_sub(8);
    c.gpr[0] = v;
    branch(c, v.cmp(&2), v <= 2, 0x8024_a338, 12)
}

pub(super) fn tex_cb_select_region(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[3] & 0xff;
    let off = c.gpr[30] << 4;
    c.gpr[0] = off;
    c.gpr[3] = 0x803d_eb00u32.wrapping_add(off);
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x8024_a378, 24)
}

pub(super) fn init_regions_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[3].wrapping_sub(1).wrapping_mul(320);
    let r30 = 0x802f_8710u32.wrapping_add(off);
    let r31 = 0x802f_8ad0u32.wrapping_add(off);
    let w5 = word(m, r30)?;
    let w6 = word(m, r31)?;
    let base = 0x803d_eb00u32;
    c.gpr[0] = off;
    c.gpr[23] = 0;
    c.gpr[29] = base;
    c.gpr[28] = base + 128;
    c.gpr[27] = base + 256;
    c.gpr[26] = base + 384;
    c.gpr[25] = base + 512;
    c.gpr[24] = base + 640;
    c.gpr[30] = r30;
    c.gpr[31] = r31;
    c.gpr[3] = base;
    c.gpr[4] = 0;
    c.gpr[5] = w5;
    c.gpr[6] = w6;
    c.gpr[7] = 0;
    c.gpr[8] = 3;
    call(c, 0x801c_75f0, 0x8024_a454)
}

pub(super) fn init_region_single<const DST: usize, const OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let w5 = word(m, c.gpr[30].wrapping_add(OFF))?;
    let w6 = word(m, c.gpr[31].wrapping_add(OFF))?;
    c.gpr[3] = c.gpr[DST];
    c.gpr[4] = 0;
    c.gpr[5] = w5;
    c.gpr[6] = w6;
    c.gpr[7] = 0;
    c.gpr[8] = 3;
    call(c, 0x801c_75f0, c.pc + 28)
}

pub(super) fn init_region_pair<const DST: usize, const OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let r30 = c.gpr[30];
    let r31 = c.gpr[31];
    let w5 = word(m, r30.wrapping_add(OFF))?;
    let w6 = word(m, r31.wrapping_add(OFF))?;
    let w7 = word(m, r30.wrapping_add(OFF + 0x20))?;
    let w8 = word(m, r31.wrapping_add(OFF + 0x20))?;
    c.gpr[3] = c.gpr[DST];
    c.gpr[4] = 0;
    c.gpr[5] = w5;
    c.gpr[6] = w6;
    c.gpr[7] = w7;
    c.gpr[8] = w8;
    call(c, 0x801c_75f0, c.pc + 28)
}

pub(super) fn init_regions_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let idx = c.gpr[23].wrapping_add(1);
    c.gpr[23] = idx;
    c.gpr[30] = c.gpr[30].wrapping_add(4);
    c.gpr[31] = c.gpr[31].wrapping_add(4);
    for r in 24..=29 {
        c.gpr[r] = c.gpr[r].wrapping_add(16);
    }
    branch(c, (idx as i32).cmp(&8), (idx as i32) < 8, 0x8024_a438, 44)
}

pub(super) fn fast_copy32_enter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[5] >> 5;
    c.gpr[5] = n;
    compare(c, (n as i32).cmp(&0));
    Some(if n == 0 { c.lr & !3 } else { 0x8024_a538 })
}

pub(super) fn fast_copy32_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[5] >> 2;
    c.gpr[0] = n;
    c.ctr = n;
    branch(c, (n as i32).cmp(&0), n == 0, 0x8024_a5d8, 12)
}

pub(super) fn fast_copy32_loop<const SET_CTR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let src = c.gpr[4];
    let dst = c.gpr[3];
    m.ram(src, 32)?;
    m.ram(dst, 32)?;
    let mut last = 0.0;
    for off in (0..32u32).step_by(8) {
        last = double(m, src.wrapping_add(off)).unwrap();
        m.write_u64(dst.wrapping_add(off), last.to_bits()).unwrap();
    }
    c.fpr[0][0] = last;
    c.gpr[4] = src.wrapping_add(32);
    c.gpr[3] = dst.wrapping_add(32);
    let ctr = if SET_CTR { c.gpr[5] } else { c.ctr }.wrapping_sub(1);
    c.ctr = ctr;
    Some(if ctr != 0 { 0x8024_a5dc } else { 0x8024_a608 })
}

pub(super) fn fast_zero32_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f0 = single(word(m, c.gpr[2].wrapping_sub(0x4a08))?);
    let n = c.gpr[4] >> 5;
    c.gpr[4] = n;
    c.fpr[0] = [f0; 2];
    compare(c, (n as i32).cmp(&0));
    Some(if n == 0 { c.lr & !3 } else { 0x8024_a61c })
}

pub(super) fn fast_zero32_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[4] >> 3;
    c.gpr[0] = n;
    c.ctr = n;
    branch(c, (n as i32).cmp(&0), n == 0, 0x8024_a6b8, 12)
}

pub(super) fn fast_zero32_loop<const SET_CTR: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let dst = c.gpr[3];
    m.ram(dst, 32)?;
    let [p0, p1] = c.fpr[0];
    for off in (0..32u32).step_by(8) {
        emit(m, dst.wrapping_add(off), p0);
        emit(m, dst.wrapping_add(off + 4), p1);
    }
    c.gpr[3] = dst.wrapping_add(32);
    let ctr = if SET_CTR { c.gpr[4] } else { c.ctr }.wrapping_sub(1);
    c.ctr = ctr;
    Some(if ctr != 0 { 0x8024_a6c0 } else { 0x8024_a6d8 })
}

pub(super) fn zero_word_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], 0)?;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn ind_mtx_ctor_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    m.ram(obj, 4)?;
    m.write_u16(obj, 0).unwrap();
    m.write_u16(obj.wrapping_add(2), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[26] = obj;
    c.gpr[3] = obj.wrapping_add(4);
    call(c, 0x801c_04d0, 0x8024_b63c)
}

pub(super) fn ind_mtx_ctor_loop_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let base = c.gpr[26];
    let r31 = base.wrapping_add(52);
    c.gpr[31] = r31;
    c.gpr[30] = base.wrapping_add(1588);
    c.gpr[29] = base.wrapping_add(3636);
    c.gpr[28] = base.wrapping_add(5172);
    c.gpr[27] = 0;
    c.gpr[3] = r31;
    call(c, 0x801c_04d0, 0x8024_b658)
}

pub(super) fn ind_mtx_ctor_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let idx = c.gpr[27].wrapping_add(1);
    c.gpr[27] = idx;
    c.gpr[30] = c.gpr[30].wrapping_add(64);
    c.gpr[29] = c.gpr[29].wrapping_add(48);
    c.gpr[28] = c.gpr[28].wrapping_add(48);
    c.gpr[31] = c.gpr[31].wrapping_add(48);
    branch(c, idx.cmp(&32), idx < 32, 0x8024_b650, 28)
}

pub(super) fn ind_mtx_ctor_leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = c.gpr[26];
    call(c, 0x802d_cdbc, 0x8024_b698)
}
