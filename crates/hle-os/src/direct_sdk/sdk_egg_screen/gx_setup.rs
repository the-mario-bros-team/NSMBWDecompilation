//! Checked E1 EGG::StateGX init, frame init and GX pipeline setup blocks.
use super::super::gx_transform::{available, single};
use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, byte, push, store, word, Cpu, Mem};
use super::{byte_after, word_after};

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let (r3_in, r4_in, r5, r6, r13) = (c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6], c.gpr[13]);
    let r7 = r13.wrapping_sub(0x4734);
    let a_w = r13.wrapping_sub(0x4748);
    let a_h = r13.wrapping_sub(0x4746);
    let a_fmt = r13.wrapping_sub(0x4744);
    let a_mgr = r13.wrapping_sub(0x4838);
    m.ram(sp, 40)?;
    m.ram(r5, 4)?;
    m.ram(r7, 4)?;
    m.ram(a_w, 8)?;
    m.ram(a_mgr, 4)?;

    let w1 = top.to_be_bytes();
    let w2 = c.lr.to_be_bytes();
    let w3 = c.gpr[31].to_be_bytes();
    let w4 = (r3_in as u16).to_be_bytes();
    let pre4 = [
        (sp, &w1[..]),
        (sp.wrapping_add(0x24), &w2[..]),
        (sp.wrapping_add(0x1c), &w3[..]),
        (a_w, &w4[..]),
    ];
    let obj = word_after(m, a_mgr, &pre4)?;
    let w5 = (r4_in as u16).to_be_bytes();
    let pre5 = [pre4[0], pre4[1], pre4[2], pre4[3], (a_h, &w5[..])];
    let b0 = [byte_after(m, r5, &pre5)?];
    let pre6 = [pre5[0], pre5[1], pre5[2], pre5[3], pre5[4], (r7, &b0[..])];
    let b1 = [byte_after(m, r5.wrapping_add(1), &pre6)?];
    let pre7 = [
        pre6[0],
        pre6[1],
        pre6[2],
        pre6[3],
        pre6[4],
        pre6[5],
        (r7.wrapping_add(1), &b1[..]),
    ];
    let b2 = [byte_after(m, r5.wrapping_add(2), &pre7)?];
    let pre8 = [
        pre7[0],
        pre7[1],
        pre7[2],
        pre7[3],
        pre7[4],
        pre7[5],
        pre7[6],
        (r7.wrapping_add(2), &b2[..]),
    ];
    let b3 = [byte_after(m, r5.wrapping_add(3), &pre8)?];
    let w10 = r6.to_be_bytes();
    let writes = [
        pre8[0],
        pre8[1],
        pre8[2],
        pre8[3],
        pre8[4],
        pre8[5],
        pre8[6],
        pre8[7],
        (r7.wrapping_add(3), &b3[..]),
        (a_fmt, &w10[..]),
    ];
    let vtbl = word_after(m, obj, &writes)?;
    let target = word_after(m, vtbl.wrapping_add(0x10), &writes)?;

    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x24), c.lr).unwrap();
    m.write_u32(sp.wrapping_add(0x1c), c.gpr[31]).unwrap();
    m.write_u16(a_w, r3_in as u16).unwrap();
    let r3 = word(m, a_mgr).unwrap();
    m.write_u16(a_h, r4_in as u16).unwrap();
    let mut last = 0u32;
    for off in 0..4u32 {
        last = byte(m, r5.wrapping_add(off)).unwrap();
        m.write_u8(r7.wrapping_add(off), last as u8).unwrap();
    }
    m.write_u32(a_fmt, r6).unwrap();
    debug_assert_eq!(r3, obj);

    c.gpr[0] = last;
    c.gpr[1] = sp;
    c.gpr[3] = r3;
    c.gpr[7] = r7;
    c.gpr[12] = target;
    c.gpr[31] = r5;
    c.ctr = target;
    call(c, target & !3, c.pc + 88)
}

pub(super) fn init_reget_xfb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = word(m, c.gpr[13].wrapping_sub(0x4838))?;
    let r0 = word(m, c.gpr[31])?;
    let vtbl = word(m, r3)?;
    let slot = c.gpr[1].wrapping_add(8);
    let fn_addr = vtbl.wrapping_add(0x10);
    m.ram(slot, 4)?;
    m.ram(fn_addr, 4)?;
    m.write_u32(slot, r0).unwrap();
    let r12 = word(m, fn_addr).unwrap();
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    c.gpr[12] = r12;
    c.ctr = r12;
    call(c, r12 & !3, c.pc + 28)
}

pub(super) fn init_tex_obj(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(8);
    let dst = c.gpr[3].wrapping_add(0x14);
    m.ram(src, 4)?;
    m.ram(dst, 4)?;
    let mut last = 0u32;
    for off in 0..4u32 {
        last = byte(m, src.wrapping_add(off)).unwrap();
        m.write_u8(dst.wrapping_add(off), last as u8).unwrap();
    }
    c.gpr[0] = last;
    c.gpr[31] = 0x8042_0000;
    c.gpr[3] = 0x8042_48a0;
    c.gpr[4] = 0x8042_48e0;
    c.gpr[5] = 4;
    c.gpr[6] = 4;
    c.gpr[7] = 3;
    c.gpr[8] = 0;
    c.gpr[9] = 0;
    c.gpr[10] = 0;
    call(c, 0x801c_6d90, c.pc + 76)
}

pub(super) fn init_tex_lod(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let v = single(word(m, c.gpr[2].wrapping_sub(0x3abc))?);
    c.fpr[1] = [v, v];
    c.fpr[2][0] = v;
    c.fpr[3][0] = v;
    c.gpr[3] = c.gpr[31].wrapping_add(0x48a0);
    c.gpr[4] = 1;
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    c.gpr[8] = 0;
    call(c, 0x801c_6ff0, c.pc + 40)
}

pub(super) fn init_finish_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x5af8), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = 1;
    call(c, 0x8024_a1d0, c.pc + 16)
}

pub(super) fn frame_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r13 = c.gpr[13];
    let a_zero = r13.wrapping_sub(0x472c);
    let a_fmt = r13.wrapping_sub(0x4744);
    m.ram(a_zero, 4)?;
    m.ram(a_fmt, 8)?;
    push::<32, 31>(c, m)?;
    m.write_u32(a_zero, 0).unwrap();
    c.gpr[31] = 0;
    c.gpr[3] = word(m, a_fmt).unwrap();
    c.gpr[4] = word(m, a_fmt.wrapping_add(4)).unwrap();
    call(c, 0x802d_2e90, c.pc + 36)
}

pub(super) fn frame_init_vcall1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r13 = c.gpr[13];
    let a_flag = r13.wrapping_sub(0x472e);
    let a_mgr = r13.wrapping_sub(0x4838);
    let w = (c.gpr[31] as u16).to_be_bytes();
    let writes = [(a_flag, &w[..])];
    let obj = word_after(m, a_mgr, &writes)?;
    let vtbl = word_after(m, obj, &writes)?;
    let target = word_after(m, vtbl.wrapping_add(0x10), &writes)?;
    m.write_u16(a_flag, c.gpr[31] as u16).unwrap();
    c.gpr[3] = obj;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 24)
}

pub(super) fn frame_init_vcall2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = word(m, c.gpr[13].wrapping_sub(0x4838))?;
    let vtbl = word(m, obj)?;
    let target = word(m, vtbl.wrapping_add(0x10))?;
    c.gpr[3] = obj;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 20)
}

pub(super) fn frame_init_copy_color(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3].wrapping_add(0x14);
    let tmp = c.gpr[1].wrapping_add(8);
    let r4 = c.gpr[13].wrapping_sub(0x4734);
    let val = word(m, src)?;
    m.ram(tmp, 4)?;
    m.ram(r4, 4)?;
    m.write_u32(tmp, val).unwrap();
    let b = val.to_be_bytes();
    for (i, &byte_val) in b.iter().enumerate() {
        m.write_u8(r4.wrapping_add(i as u32), byte_val).unwrap();
    }
    c.gpr[4] = r4;
    c.gpr[6] = u32::from(b[0]);
    c.gpr[5] = u32::from(b[1]);
    c.gpr[3] = u32::from(b[2]);
    c.gpr[0] = u32::from(b[3]);
    call(c, 0x801c_47c0, c.pc + 48)
}

pub(super) fn frame_init_flag_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(half(m, c.gpr[13].wrapping_sub(0x4730))?) & 0x10;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x802d_27ec, 12)
}

pub(super) fn reset_state_cache_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_flag = c.gpr[13].wrapping_sub(0x4730);
    m.ram(a_flag, 2)?;
    push::<16, 32>(c, m)?;
    let v = u32::from(half(m, a_flag).unwrap()) & 1;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802d_2834, 24)
}

pub(super) fn reset_vtx_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[3] = 0;
    c.gpr[4] = 9;
    c.gpr[5] = 1;
    c.gpr[6] = 4;
    c.gpr[7] = 0;
    call(c, 0x801c_40b0, c.pc + 36)
}

pub(super) fn reset_color_amb0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = word(m, c.gpr[2].wrapping_sub(0x3ac0))?;
    let slot = c.gpr[1].wrapping_add(20);
    store(m, slot, val)?;
    c.gpr[31] = val;
    c.gpr[4] = slot;
    c.gpr[3] = 4;
    call(c, 0x801c_6900, c.pc + 20)
}

pub(super) fn store_r31_call<const OFF: u32, const R3: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(OFF);
    store(m, slot, c.gpr[31])?;
    c.gpr[4] = slot;
    c.gpr[3] = R3;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn reset_ind_mtx<const INIT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INIT {
        c.gpr[30] = 0;
        c.gpr[31] = 0x8030_0000;
    }
    c.gpr[3] = c.gpr[30].wrapping_add(1);
    c.gpr[4] = c.gpr[31].wrapping_sub(11640);
    c.gpr[5] = 1;
    call(c, 0x801c_7e00, c.pc + if INIT { 24 } else { 16 })
}

pub(super) fn reset_ind_scale<const INIT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INIT {
        c.gpr[30] = 0;
    }
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x801c_7f40, c.pc + if INIT { 20 } else { 16 })
}

pub(super) fn reset_tex_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = 0x8042_0000;
    c.gpr[3] = 0x8042_48a0;
    c.gpr[4] = 0;
    call(c, 0x801c_74c0, c.pc + 32)
}

pub(super) fn reset_tex_slot<const SLOT: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0x48a0);
    c.gpr[4] = SLOT;
    call(c, 0x801c_74c0, c.pc + 12)
}

pub(super) fn reset_tex_mtx<const INIT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INIT {
        c.gpr[29] = 0;
        c.gpr[30] = 30;
        c.gpr[31] = 0x8030_0000;
    }
    c.gpr[4] = c.gpr[30];
    c.gpr[3] = c.gpr[31].wrapping_sub(11688);
    c.gpr[5] = 0;
    call(c, 0x801c_9a80, c.pc + if INIT { 28 } else { 16 })
}

pub(super) fn reset_tex_mtx_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next = c.gpr[29].wrapping_add(1);
    c.gpr[29] = next;
    c.gpr[30] = c.gpr[30].wrapping_add(3);
    branch(c, next.cmp(&10), next < 10, 0x802d_2b8c, 16)
}

pub(super) fn reset_tex_gen<const INIT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INIT {
        c.gpr[29] = 0;
    }
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 1;
    c.gpr[5] = 4;
    c.gpr[6] = 60;
    c.gpr[7] = 0;
    c.gpr[8] = 125;
    call(c, 0x801c_47d0, c.pc + if INIT { 32 } else { 28 })
}

pub(super) fn reset_tex_coord_scale(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    call(c, 0x801c_7750, c.pc + 20)
}

pub(super) fn reset_tex_coord_bias(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x801c_77d0, c.pc + 16)
}
