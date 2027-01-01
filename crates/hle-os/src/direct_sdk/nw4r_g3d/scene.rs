//! Checked E1 `nw4r::g3d` Camera, ScnObj, ScnGroup and ScnRoot blocks.

use super::super::gx_transform::{available, double, emit, single};
use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, compare, push, store, word, Cpu, Mem};
use super::fsubs;
use guest_cpu::XER_CA;

pub(super) fn cam_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], c.gpr[4])?;
    Some(c.lr & !3)
}

pub(super) fn cam_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x8024_d5d0, 0x8025_37f8)
}

pub(super) fn cam_init_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let rm = c.gpr[3];
    let r4 = u32::from(half(m, rm.wrapping_add(4))?);
    let r5 = u32::from(half(m, rm.wrapping_add(6))?);
    let r7 = u32::from(half(m, rm.wrapping_add(8))?);
    let r8 = u32::from(half(m, rm.wrapping_add(0xe))?);
    let r9 = u32::from(half(m, rm.wrapping_add(0x10))?);
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[3] = c.gpr[31];
    c.gpr[7] = r7;
    c.gpr[6] = r4;
    c.gpr[8] = r8;
    c.gpr[9] = r9;
    call(c, 0x8025_3830, 0x8025_381c)
}

pub(super) fn cam_init_data_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let src = c.gpr[3];
    m.ram(sp, 20)?;
    m.ram(src, 4)?;
    m.write_u32(sp, top).unwrap();
    let ptr = word(m, src).unwrap();
    m.write_u32(sp.wrapping_add(8), 0x4330_0000).unwrap();
    m.write_u32(sp.wrapping_add(16), 0x4330_0000).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = 0x4330_0000;
    c.gpr[3] = ptr;
    branch(c, (ptr as i32).cmp(&0), ptr == 0, 0x8025_3944, 28)
}

pub(super) fn cam_init_data_0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = c.gpr[3];
    let r2 = c.gpr[2];
    let sp = c.gpr[1];
    m.ram(dst.wrapping_add(0x70), 0x4c)?;
    m.ram(r2.wrapping_sub(0x4990), 0x28)?;
    m.ram(sp.wrapping_add(8), 8)?;

    m.write_u32(dst.wrapping_add(0x70), 33).unwrap();
    let f7 = single(word(m, r2.wrapping_sub(0x4990)).unwrap());
    emit(m, dst.wrapping_add(0x74), f7);
    let f0a = single(word(m, r2.wrapping_sub(0x498c)).unwrap());
    emit(m, dst.wrapping_add(0x78), f7);
    let f6 = single(word(m, r2.wrapping_sub(0x4988)).unwrap());
    emit(m, dst.wrapping_add(0x7c), f0a);
    let f5 = single(word(m, r2.wrapping_sub(0x4984)).unwrap());
    emit(m, dst.wrapping_add(0x80), f7);
    let f4 = single(word(m, r2.wrapping_sub(0x4980)).unwrap());
    emit(m, dst.wrapping_add(0x84), f6);
    let f1a = single(word(m, r2.wrapping_sub(0x497c)).unwrap());
    emit(m, dst.wrapping_add(0x88), f7);
    let f2 = single(word(m, r2.wrapping_sub(0x4978)).unwrap());
    emit(m, dst.wrapping_add(0x8c), f7);
    let f3 = double(m, r2.wrapping_sub(0x4970)).unwrap();
    emit(m, dst.wrapping_add(0x90), f7);
    let f0b = single(word(m, r2.wrapping_sub(0x4974)).unwrap());
    for off in [0x94u32, 0x98, 0x9c, 0xa0, 0xa4] {
        emit(m, dst.wrapping_add(off), f7);
    }
    m.write_u32(dst.wrapping_add(0xa8), 0).unwrap();
    emit(m, dst.wrapping_add(0xac), f5);
    emit(m, dst.wrapping_add(0xb0), f4);
    emit(m, dst.wrapping_add(0xb4), f1a);
    m.write_u32(sp.wrapping_add(0xc), c.gpr[9]).unwrap();
    let f1_d = double(m, sp.wrapping_add(8)).unwrap();
    emit(m, dst.wrapping_add(0xb8), f2);

    c.gpr[0] = 0;
    c.fpr[7] = [f7; 2];
    c.fpr[6] = [f6; 2];
    c.fpr[5] = [f5; 2];
    c.fpr[4] = [f4; 2];
    c.fpr[2] = [f2; 2];
    c.fpr[3][0] = f3;
    c.fpr[0] = [f0b; 2];
    c.fpr[1] = [f1_d, f1a];
    Some(0x8025_38cc)
}

pub(super) fn cam_init_data_1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = c.gpr[3];
    let sp = c.gpr[1];
    m.ram(dst.wrapping_add(0xbc), 0x50)?;
    m.ram(sp.wrapping_add(8), 16)?;

    let f3 = c.fpr[3][0];
    let f7 = c.fpr[7][0];
    let f6 = c.fpr[6][0];
    let f0_in = c.fpr[0][0];
    let f2 = fsubs(c.fpr[1][0], f3);
    emit(m, dst.wrapping_add(0xbc), f7);
    m.write_u32(sp.wrapping_add(0x14), c.gpr[8]).unwrap();
    let d1 = double(m, sp.wrapping_add(0x10)).unwrap();
    emit(m, dst.wrapping_add(0xc0), f2);
    let f1a = fsubs(d1, f3);
    emit(m, dst.wrapping_add(0xc4), f7);
    emit(m, dst.wrapping_add(0xc8), f1a);
    for off in [0xccu32, 0xd0, 0xd4, 0xd8] {
        emit(m, dst.wrapping_add(off), f0_in);
    }
    m.write_u32(sp.wrapping_add(0xc), c.gpr[6]).unwrap();
    let d0a = double(m, sp.wrapping_add(8)).unwrap();
    emit(m, dst.wrapping_add(0xdc), f7);
    let f1b = fsubs(d0a, f3);
    m.write_u32(sp.wrapping_add(0x14), c.gpr[7]).unwrap();
    let d0b = double(m, sp.wrapping_add(0x10)).unwrap();
    emit(m, dst.wrapping_add(0xe0), f7);
    let f0b = fsubs(d0b, f3);
    emit(m, dst.wrapping_add(0xe4), f1b);
    emit(m, dst.wrapping_add(0xe8), f0b);
    emit(m, dst.wrapping_add(0xec), f7);
    emit(m, dst.wrapping_add(0xf0), f6);
    let r0 = c.gpr[0];
    m.write_u32(dst.wrapping_add(0xf4), r0).unwrap();
    m.write_u32(dst.wrapping_add(0xf8), r0).unwrap();
    m.write_u32(dst.wrapping_add(0xfc), c.gpr[4]).unwrap();
    m.write_u32(dst.wrapping_add(0x100), c.gpr[5]).unwrap();
    m.write_u32(dst.wrapping_add(0x104), r0).unwrap();
    m.write_u32(dst.wrapping_add(0x108), r0).unwrap();

    c.fpr[2] = [f2; 2];
    c.fpr[1] = [f1b; 2];
    c.fpr[0] = [f0b; 2];
    c.gpr[1] = sp.wrapping_add(32);
    Some(c.lr & !3)
}

pub(super) fn cam_deref_or_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[3])?;
    c.gpr[3] = ptr;
    compare(c, (ptr as i32).cmp(&0));
    Some(if ptr == 0 { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn cam_set_ortho(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = c.gpr[3];
    let flags_addr = dst.wrapping_add(0x70);
    m.ram(flags_addr, 4)?;
    m.ram(dst.wrapping_add(0xa8), 4)?;
    m.ram(dst.wrapping_add(0xb4), 24)?;
    m.write_u32(dst.wrapping_add(0xa8), 1).unwrap();
    emit(m, dst.wrapping_add(0xbc), c.fpr[1][0]);
    emit(m, dst.wrapping_add(0xc0), c.fpr[2][0]);
    emit(m, dst.wrapping_add(0xc4), c.fpr[3][0]);
    emit(m, dst.wrapping_add(0xc8), c.fpr[4][0]);
    emit(m, dst.wrapping_add(0xb4), c.fpr[5][0]);
    emit(m, dst.wrapping_add(0xb8), c.fpr[6][0]);
    let flags = (word(m, flags_addr).unwrap() & 0xffff_ff0f) | 0x40;
    m.write_u32(flags_addr, flags).unwrap();
    c.gpr[0] = flags;
    Some(c.lr & !3)
}

pub(super) fn cam_set_scissor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let dst = c.gpr[3];
    m.ram(dst.wrapping_add(0xcc), 16)?;
    emit(m, dst.wrapping_add(0xcc), c.fpr[1][0]);
    emit(m, dst.wrapping_add(0xd0), c.fpr[2][0]);
    emit(m, dst.wrapping_add(0xd4), c.fpr[3][0]);
    emit(m, dst.wrapping_add(0xd8), c.fpr[4][0]);
    Some(c.lr & !3)
}

pub(super) fn cam_get_matrix(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let output = c.gpr[4];
    c.gpr[30] = output;
    branch(c, (output as i32).cmp(&0), output == 0, 0x8025_40f8, 32)
}

pub(super) fn cam_matrix_ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ready = word(m, c.gpr[31].wrapping_add(0x70))? & 8;
    c.gpr[0] = ready;
    // A stale matrix needs the update callback before the copy.
    branch(c, ready.cmp(&0), ready != 0, 0x8025_40ec, 12)
}

pub(super) fn cam_copy_matrix(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[30];
    call(c, 0x801c_0500, c.pc + 12)
}

pub(super) fn scn_obj_ctor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    m.ram(obj, 12)?;
    m.ram(obj.wrapping_add(0xcc), 16)?;
    push::<64, 31>(c, m)?;
    let vtbl = 0x8034_e7f4u32;
    m.write_u32(obj.wrapping_add(4), 0).unwrap();
    m.write_u32(obj.wrapping_add(8), c.gpr[4]).unwrap();
    m.write_u32(obj, vtbl).unwrap();
    m.write_u8(obj.wrapping_add(0xd0), 128).unwrap();
    m.write_u8(obj.wrapping_add(0xd1), 128).unwrap();
    m.write_u8(obj.wrapping_add(0xd2), 0).unwrap();
    m.write_u8(obj.wrapping_add(0xd3), 0).unwrap();
    m.write_u32(obj.wrapping_add(0xd4), 0).unwrap();
    m.write_u8(obj.wrapping_add(0xd8), 0).unwrap();
    m.write_u8(obj.wrapping_add(0xd9), 0).unwrap();
    m.write_u16(obj.wrapping_add(0xda), 0).unwrap();
    m.write_u32(obj.wrapping_add(0xcc), 0x8000_0000).unwrap();
    c.gpr[31] = obj;
    c.gpr[6] = vtbl;
    c.gpr[7] = 0;
    c.gpr[5] = 128;
    c.gpr[0] = 0x8000_0000;
    c.gpr[3] = obj.wrapping_add(12);
    call(c, 0x801c_04d0, 0x8025_7160)
}

pub(super) fn scn_obj_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let obj = c.gpr[31];
    let sp = c.gpr[1];
    let f0 = single(word(m, c.gpr[2].wrapping_sub(0x4908))?);
    m.ram(obj.wrapping_add(0x9c), 48)?;
    m.ram(sp.wrapping_add(0x3c), 4)?;
    m.ram(sp.wrapping_add(0x44), 4)?;
    m.ram(sp.wrapping_add(8), 48)?;

    for off in (0x9c..0xccu32).step_by(4) {
        emit(m, obj.wrapping_add(off), f0);
    }
    let saved_r31 = word(m, sp.wrapping_add(0x3c)).unwrap();
    let lr = word(m, sp.wrapping_add(0x44)).unwrap();
    for off in [
        0x2cu32, 0x30, 0x34, 0x20, 0x24, 0x28, 0x14, 0x18, 0x1c, 0x08, 0x0c, 0x10,
    ] {
        emit(m, sp.wrapping_add(off), f0);
    }
    c.fpr[0] = [f0; 2];
    c.gpr[3] = obj;
    c.gpr[31] = saved_r31;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(64);
    Some(lr & !3)
}

pub(super) fn scn_group_foreach_enter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[6] as i32;
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    branch(c, v.cmp(&0), v == 0, 0x8025_7dc0, 20)
}

pub(super) fn scn_group_foreach_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[28];
    c.gpr[12] = target;
    c.gpr[4] = c.gpr[29];
    c.ctr = target;
    call(c, target & !3, 0x8025_7dd0)
}

pub(super) fn cmp_u32_field<
    const BASE: usize,
    const IDX: usize,
    const OFF: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let limit = word(m, c.gpr[BASE].wrapping_add(OFF))?;
    let idx = c.gpr[IDX];
    c.gpr[0] = limit;
    branch(c, idx.cmp(&limit), idx < limit, TARGET, 12)
}

pub(super) fn ret_zero_jump(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x8025_7e40)
}

pub(super) fn scn_group_proc_enter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    c.gpr[29] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = c.gpr[6];
    branch(c, v.cmp(&5), v == 5, 0x8025_8050, 24)
}

pub(super) fn scn_group_ctor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[6];
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[3];
    call(c, 0x8025_7100, 0x8025_8738)
}

pub(super) fn scn_group_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[29];
    let sp = c.gpr[1];
    m.ram(obj, 4)?;
    m.ram(obj.wrapping_add(0xcc), 4)?;
    m.ram(obj.wrapping_add(0xdc), 12)?;
    m.ram(sp.wrapping_add(0x14), 12)?;
    m.ram(sp.wrapping_add(0x24), 4)?;
    let flags = word(m, obj.wrapping_add(0xcc)).unwrap() | 0x6000_0000;
    m.write_u32(obj, 0x8034_e780).unwrap();
    m.write_u32(obj.wrapping_add(0xdc), c.gpr[30]).unwrap();
    m.write_u32(obj.wrapping_add(0xe0), c.gpr[31]).unwrap();
    m.write_u32(obj.wrapping_add(0xe4), 0).unwrap();
    m.write_u32(obj.wrapping_add(0xcc), flags).unwrap();
    c.gpr[3] = obj;
    c.gpr[4] = 0;
    c.gpr[31] = word(m, sp.wrapping_add(0x1c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x18)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x14)).unwrap();
    let lr = word(m, sp.wrapping_add(0x24)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(32);
    Some(lr & !3)
}

pub(super) fn scn_root_construct_sizes(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (r3, r4, r5, r6, r7, r8) = (c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6], c.gpr[7], c.gpr[8]);
    let r10 = (r5 << 2).wrapping_add(10407);
    let r31 = r10 & !3;
    let r9 = r31.wrapping_add(r6 << 3).wrapping_add(3);
    let r30 = r9 & !3;
    let r28 = r6 << 2;
    let r5a = r30.wrapping_add(r7.wrapping_mul(68)).wrapping_add(3);
    let r29 = r5a & !3;
    let r5b = r29.wrapping_add(r7 << 2).wrapping_add(3);
    let r22 = r5b & !3;
    let r5c = r22.wrapping_add(r8.wrapping_mul(12));
    let r0 = r5c.wrapping_add(3) & !3;

    c.gpr[24] = r5;
    c.gpr[23] = r3;
    c.gpr[25] = r6;
    c.gpr[26] = r7;
    c.gpr[27] = r8;
    c.gpr[10] = r10;
    c.gpr[31] = r31;
    c.gpr[9] = r9;
    c.gpr[30] = r30;
    c.gpr[28] = r28;
    c.gpr[29] = r29;
    c.gpr[22] = r22;
    c.gpr[6] = 0;
    c.gpr[5] = r5c;
    c.gpr[0] = r0;
    branch(c, (r4 as i32).cmp(&0), r4 == 0, 0x8025_8a68, 112)
}

pub(super) fn scn_root_store_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[4], c.gpr[0])?;
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8025_8afc, 12)
}

pub(super) fn scn_root_alloc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[23];
    c.gpr[4] = c.gpr[0];
    call(c, 0x801d_5540, 0x8025_8a7c)
}

pub(super) fn scn_root_check_buf(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let (r5, carry) = r3.overflowing_add(10380);
    c.xer = if carry {
        c.xer | XER_CA
    } else {
        c.xer & !XER_CA
    };
    c.gpr[5] = r5;
    c.gpr[7] = r3.wrapping_add(c.gpr[31]);
    branch(c, (r5 as i32).cmp(&0), r5 == 0, 0x8025_8ac0, 12)
}

pub(super) fn scn_root_init_gather(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[5];
    m.ram(dst, 24)?;
    let r3 = c.gpr[3];
    let r7_in = c.gpr[7];
    let r4 = r7_in.wrapping_add(c.gpr[28]);
    let vtbl = 0x8034_e828u32;
    m.write_u32(dst, vtbl).unwrap();
    m.write_u32(dst.wrapping_add(4), r7_in).unwrap();
    m.write_u32(dst.wrapping_add(8), r4).unwrap();
    m.write_u32(dst.wrapping_add(0xc), c.gpr[25]).unwrap();
    m.write_u32(dst.wrapping_add(0x10), 0).unwrap();
    m.write_u32(dst.wrapping_add(0x14), 0).unwrap();
    c.gpr[4] = r4;
    c.gpr[6] = r3;
    c.gpr[10] = r3.wrapping_add(c.gpr[30]);
    c.gpr[0] = r3.wrapping_add(c.gpr[29]);
    c.gpr[7] = r3.wrapping_add(c.gpr[22]);
    branch(c, (r3 as i32).cmp(&0), r3 == 0, 0x8025_8afc, 64)
}

pub(super) fn scn_root_call_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(8), 8)?;
    m.write_u32(sp.wrapping_add(8), c.gpr[0]).unwrap();
    m.write_u32(sp.wrapping_add(0xc), c.gpr[7]).unwrap();
    c.gpr[4] = c.gpr[23];
    c.gpr[8] = c.gpr[26];
    c.gpr[9] = c.gpr[27];
    c.gpr[7] = c.gpr[24];
    c.gpr[6] = c.gpr[3].wrapping_add(10404);
    call(c, 0x8025_93e0, 0x8025_8af8)
}

pub(super) fn scn_root_leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = c.gpr[3];
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    call(c, 0x802d_cdac, 0x8025_8b08)
}

pub(super) fn scn_root_flag_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    let r4 = c.gpr[4];
    c.gpr[31] = c.gpr[3];
    branch(c, r4.cmp(&9), r4 >= 9, 0x8025_8b5c, 28)
}

pub(super) fn scn_root_flag_test(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = word(m, c.gpr[3].wrapping_add(0xcc))?;
    let shift = c.gpr[4].wrapping_sub(1);
    let n = shift & 0x3f;
    let mask = if n > 31 { 0 } else { 1u32 << n };
    let masked = mask & flags;
    c.gpr[8] = 1;
    c.gpr[7] = mask;
    c.gpr[0] = masked;
    branch(c, (masked as i32).cmp(&0), masked == 0, 0x8025_8b5c, 24)
}

pub(super) fn scn_root_flag_false(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    branch(c, 0i32.cmp(&0), false, 0x8025_8bb4, 12)
}
