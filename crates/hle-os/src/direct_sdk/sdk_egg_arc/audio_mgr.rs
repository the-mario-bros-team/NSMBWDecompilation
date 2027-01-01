//! Checked E1 `EGG::SimpleAudioMgr` and `EGG::AudioFxMgr` construction and setup blocks.
use super::super::gx_transform::{available, emit, single};
use super::super::wpad::call;
use super::super::{branch, pop, push, store, word, Cpu, Mem};

pub(super) fn simple_ctor_3d(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sub = c.gpr[30].wrapping_add(1736);
    c.gpr[31] = sub;
    c.gpr[3] = sub;
    call(c, 0x8027_50f0, 0x802d_4708)
}

pub(super) fn simple_ctor_listeners(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(44);
    c.gpr[4] = 0x8027_5040;
    c.gpr[5] = 0x802d_46a0;
    c.gpr[6] = 108;
    c.gpr[7] = 4;
    call(c, 0x802d_c9a0, 0x802d_4728)
}

pub(super) fn simple_ctor_fx(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    m.ram(r31.wrapping_add(0x1e0), 4)?;
    m.ram(r31.wrapping_add(0x1dc), 4)?;
    m.write_u32(r31.wrapping_add(0x1e0), 1).unwrap();
    m.write_u32(r31.wrapping_add(0x1dc), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[30].wrapping_add(2220);
    call(c, 0x802d_4f00, 0x802d_4740)
}

pub(super) fn simple_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r30 = c.gpr[30];
    let sp = c.gpr[1];
    m.ram(r30, 4)?;
    m.ram(r30.wrapping_add(8), 4)?;
    m.ram(r30.wrapping_add(0xf8), 4)?;
    m.ram(sp.wrapping_add(8), 8)?;
    m.ram(sp.wrapping_add(20), 4)?;
    let vtbl = 0x8035_0598u32;
    m.write_u32(r30, vtbl).unwrap();
    m.write_u32(r30.wrapping_add(8), vtbl + 16).unwrap();
    m.write_u32(r30.wrapping_add(0xf8), vtbl + 36).unwrap();
    c.gpr[5] = vtbl;
    c.gpr[4] = vtbl + 16;
    c.gpr[3] = r30;
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(8)).unwrap();
    let lr = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn arg_ctor_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let r2 = c.gpr[2];
    let r31 = c.gpr[31];
    let sp = c.gpr[1];
    let f0 = single(word(m, r2.wrapping_sub(0x3a98))?);
    let f2 = single(word(m, r2.wrapping_sub(0x3aa0))?);
    let f1 = single(word(m, r2.wrapping_sub(0x3a9c))?);
    m.ram(r31.wrapping_add(0x24), 0x48)?;
    m.ram(sp.wrapping_add(12), 4)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u32(r31.wrapping_add(0x24), 32).unwrap();
    emit(m, r31.wrapping_add(0x58), f2);
    emit(m, r31.wrapping_add(0x5c), f1);
    for off in [
        0x28u32, 0x38, 0x48, 0x2c, 0x3c, 0x4c, 0x30, 0x40, 0x50, 0x34, 0x44, 0x54,
    ] {
        emit(m, r31.wrapping_add(off), f0);
    }
    for off in [0x60u32, 0x64, 0x68] {
        m.write_u32(r31.wrapping_add(off), 0x0002_5800).unwrap();
    }
    c.fpr[0] = [f0, f0];
    c.fpr[1] = [f1, f1];
    c.fpr[2] = [f2, f2];
    c.gpr[3] = r31;
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    let lr = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn init_call_base(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    call(c, 0x802d_6400, 0x802d_48e0)
}

pub(super) fn init_arg_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[28];
    c.gpr[30] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x802d_48fc, 12)
}

pub(super) fn init_3d_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let r27 = c.gpr[27];
    let r30 = c.gpr[28].wrapping_add(36);
    m.ram(r30, 4)?;
    m.ram(r30.wrapping_add(4), 4)?;
    m.ram(r30.wrapping_add(0x34), 8)?;
    m.ram(r27.wrapping_add(0x6e4), 12)?;
    let w0 = word(m, r30).unwrap();
    m.write_u32(r27.wrapping_add(0x6e4), w0).unwrap();
    let f0a = single(word(m, r30.wrapping_add(0x34)).unwrap());
    emit(m, r27.wrapping_add(0x6e8), f0a);
    let f0b = single(word(m, r30.wrapping_add(0x38)).unwrap());
    emit(m, r27.wrapping_add(0x6ec), f0b);
    let f1 = single(word(m, r30.wrapping_add(4)).unwrap());
    let r29 = r27.wrapping_add(1780);
    c.gpr[30] = r30;
    c.gpr[0] = w0;
    c.gpr[29] = r29;
    c.gpr[31] = 0;
    c.gpr[3] = r29;
    c.fpr[0] = [f0b, f0b];
    c.fpr[1] = [f1, f1];
    call(c, 0x8027_50c0, 0x802d_4928)
}

pub(super) fn lfs_r30_call<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let f = single(word(m, c.gpr[30].wrapping_add(OFF))?);
    c.fpr[1] = [f, f];
    c.gpr[3] = c.gpr[29];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn init_3d_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let idx = c.gpr[31].wrapping_add(1);
    c.gpr[31] = idx;
    c.gpr[29] = c.gpr[29].wrapping_add(108);
    c.gpr[30] = c.gpr[30].wrapping_add(4);
    branch(c, (idx as i32).cmp(&4), (idx as i32) < 4, 0x802d_491c, 20)
}

pub(super) fn init_publish_3d(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r27 = c.gpr[27];
    let sda = c.gpr[13];
    m.ram(r27.wrapping_add(0x5bc), 4)?;
    m.ram(sda.wrapping_sub(0x4710), 8)?;
    m.ram(r27.wrapping_add(0x28), 4)?;
    let player = word(m, r27.wrapping_add(0x5bc)).unwrap();
    m.write_u32(sda.wrapping_sub(0x4710), player).unwrap();
    m.write_u32(sda.wrapping_sub(0x470c), r27.wrapping_add(1736))
        .unwrap();
    let heap = word(m, r27.wrapping_add(0x28)).unwrap();
    c.gpr[3] = player;
    c.gpr[0] = heap;
    branch(c, (heap as i32).cmp(&0), heap == 0, 0x802d_4994, 28)
}

pub(super) fn init_fx_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[28].wrapping_add(96);
    let r27 = c.gpr[27];
    c.gpr[28] = r28;
    c.gpr[5] = r28;
    c.gpr[3] = r27.wrapping_add(2220);
    c.gpr[4] = r27.wrapping_add(12);
    call(c, 0x802d_4fd0, 0x802d_498c)
}

pub(super) fn open_arc_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let player_addr = obj.wrapping_add(0x5bc);
    m.ram(player_addr, 4)?;
    push::<32, 28>(c, m)?;
    let player = word(m, player_addr).unwrap();
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    c.gpr[28] = obj;
    c.gpr[3] = player;
    call(c, 0x8027_7a90, 0x802d_49e4)
}

pub(super) fn open_arc_forward(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = c.gpr[29];
    c.gpr[3] = c.gpr[28].wrapping_add(248);
    call(c, 0x802d_3940, 0x802d_4a08)
}

pub(super) fn open_arc_result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[29] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x802d_4a60, 12)
}

pub(super) fn open_arc_3d_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28];
    let arc = word(m, base.wrapping_add(0x100))?;
    store(m, base.wrapping_add(0x8a4), arc)?;
    c.gpr[31] = arc;
    branch(c, (arc as i32).cmp(&0), arc == 0, 0x802d_4a60, 16)
}

pub(super) fn open_arc_3d_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[28].wrapping_add(1736);
    call(c, 0x8027_5150, 0x802d_4a30)
}

pub(super) fn open_arc_3d_alloc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let size = c.gpr[3];
    c.gpr[30] = size;
    c.gpr[6] = 0x5333_444d;
    c.gpr[3] = c.gpr[28].wrapping_add(12);
    c.gpr[4] = size;
    c.gpr[5] = 0;
    call(c, 0x8027_a3a0, 0x802d_4a4c)
}

pub(super) fn open_arc_3d_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[3];
    c.gpr[4] = c.gpr[31];
    c.gpr[6] = c.gpr[30];
    c.gpr[3] = c.gpr[28].wrapping_add(1736);
    call(c, 0x8027_51b0, 0x802d_4a60)
}

pub(super) fn open_arc_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[29];
    let next = pop::<32, 28>(c, m)?;
    c.gpr[3] = v;
    Some(next)
}

pub(super) fn fx_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    m.ram(r3, 8)?;
    m.ram(r3.wrapping_add(12), 4)?;
    m.write_u32(r3.wrapping_add(12), 0).unwrap();
    m.write_u32(r3, 0).unwrap();
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn fx_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let size = c.gpr[6] as i32;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    branch(c, size.cmp(&0), size == 0, 0x802d_4ca8, 36)
}

pub(super) fn fx_init_heap(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[5];
    c.gpr[4] = c.gpr[6];
    c.gpr[5] = 0;
    call(c, 0x802b_9360, 0x802d_4ca4)
}

pub(super) fn fx_init_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r30 = c.gpr[30];
    let sp = c.gpr[1];
    m.ram(r30.wrapping_add(8), 8)?;
    m.ram(sp.wrapping_add(8), 8)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u32(r30.wrapping_add(12), c.gpr[3]).unwrap();
    m.write_u32(r30.wrapping_add(8), c.gpr[31]).unwrap();
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(8)).unwrap();
    let lr = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn fx_mgr_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[4] = 0x802d_4be0;
    c.gpr[5] = 0x802d_4c00;
    c.gpr[6] = 16;
    c.gpr[7] = 3;
    call(c, 0x802d_c9a0, 0x802d_4f30)
}

pub(super) fn fx_mgr_report_prep(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[13].wrapping_sub(23280);
    c.gpr[4] = 0x0132_8e23;
    c.cr &= !(1 << 25);
    Some(0x802d_4f40)
}

pub(super) fn fx_mgr_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[5];
    m.ram(list, 4)?;
    push::<32, 28>(c, m)?;
    let size = word(m, list).unwrap();
    c.gpr[31] = list;
    c.gpr[30] = c.gpr[3];
    c.gpr[29] = 0;
    c.gpr[28] = c.gpr[4];
    c.gpr[4] = size;
    branch(c, (size as i32).cmp(&0), size == 0, 0x802d_5040, 56)
}

pub(super) fn fx_mgr_alloc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[6] = c.gpr[29].wrapping_add(0x4658_2041);
    c.gpr[3] = c.gpr[28];
    c.gpr[5] = 0;
    call(c, 0x8027_a3a0, 0x802d_501c)
}

pub(super) fn fx_mgr_alloc_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3];
    c.gpr[5] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802d_5030, 12)
}

pub(super) fn fx_mgr_init_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[6] = word(m, c.gpr[31])?;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[29];
    call(c, 0x802d_4c70, 0x802d_5040)
}

pub(super) fn fx_mgr_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let idx = c.gpr[29].wrapping_add(1);
    c.gpr[29] = idx;
    c.gpr[30] = c.gpr[30].wrapping_add(16);
    c.gpr[31] = c.gpr[31].wrapping_add(4);
    branch(c, (idx as i32).cmp(&3), (idx as i32) < 3, 0x802d_4ffc, 20)
}
