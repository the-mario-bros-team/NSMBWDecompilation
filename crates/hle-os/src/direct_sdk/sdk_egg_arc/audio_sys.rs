//! Checked E1 `EGG::ExpAudioMgrBase`, remote speaker and `EGG::AudioSystem` blocks.
use super::super::gx_transform::{available, double, emit, paired, single};
use super::super::wpad::call;
use super::super::{branch, byte, push, put, word, Cpu, Mem};

pub(super) fn sinit_fx_defaults_0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let r2 = c.gpr[2];
    let mut vals = [0.0f64; 10];
    for (k, slot) in vals.iter_mut().enumerate() {
        *slot = single(word(m, r2.wrapping_sub(0x3a90 - 4 * k as u32))?);
    }
    // vals[0] = f9, vals[1] = f8, ..., vals[9] = f0
    let f = |n: usize| vals[9 - n];
    const BASE: u32 = 0x8042_4af0;
    m.ram(BASE, 0x28)?;
    emit(m, BASE, f(9));
    emit(m, BASE + 0x04, f(8));
    emit(m, BASE + 0x08, f(7));
    emit(m, BASE + 0x0c, f(6));
    emit(m, BASE + 0x10, f(5));
    emit(m, BASE + 0x14, f(4));
    m.write_u32(BASE + 0x18, 5).unwrap();
    emit(m, BASE + 0x1c, f(9));
    m.write_u32(BASE + 0x20, 0).unwrap();
    emit(m, BASE + 0x24, f(3));
    for n in 0..10 {
        let v = f(n);
        c.fpr[n] = [v, v];
    }
    c.gpr[12] = BASE;
    c.gpr[11] = BASE;
    c.gpr[10] = 5;
    c.gpr[9] = BASE + 44;
    c.gpr[8] = BASE + 88;
    c.gpr[7] = BASE + 128;
    c.gpr[6] = BASE + 168;
    c.gpr[5] = BASE + 188;
    c.gpr[4] = BASE + 208;
    c.gpr[3] = BASE + 228;
    c.gpr[0] = 0;
    Some(0x802d_6030)
}

pub(super) fn sinit_fx_defaults_1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (r12, r11, r10, r9, r8, r7, r0) = (
        c.gpr[12], c.gpr[11], c.gpr[10], c.gpr[9], c.gpr[8], c.gpr[7], c.gpr[0],
    );
    m.ram(r11.wrapping_add(0x28), 4)?;
    m.ram(r12.wrapping_add(0x2c), 4)?;
    m.ram(r12.wrapping_add(0x58), 4)?;
    m.ram(r12.wrapping_add(0x80), 4)?;
    m.ram(r9.wrapping_add(4), 40)?;
    m.ram(r8.wrapping_add(4), 36)?;
    m.ram(r7.wrapping_add(4), 36)?;
    let f = |n: usize| c.fpr[n][0];
    emit(m, r11.wrapping_add(0x28), f(4));
    emit(m, r12.wrapping_add(0x2c), f(9));
    emit(m, r9.wrapping_add(0x04), f(8));
    emit(m, r9.wrapping_add(0x08), f(7));
    emit(m, r9.wrapping_add(0x0c), f(6));
    emit(m, r9.wrapping_add(0x10), f(5));
    emit(m, r9.wrapping_add(0x14), f(4));
    m.write_u32(r9.wrapping_add(0x18), r10).unwrap();
    emit(m, r9.wrapping_add(0x1c), f(9));
    m.write_u32(r9.wrapping_add(0x20), r0).unwrap();
    emit(m, r9.wrapping_add(0x24), f(3));
    emit(m, r9.wrapping_add(0x28), f(4));
    for (hdr, base) in [(0x58u32, r8), (0x80u32, r7)] {
        emit(m, r12.wrapping_add(hdr), f(9));
        emit(m, base.wrapping_add(0x04), f(8));
        emit(m, base.wrapping_add(0x08), f(7));
        emit(m, base.wrapping_add(0x0c), f(6));
        emit(m, base.wrapping_add(0x10), f(4));
        m.write_u32(base.wrapping_add(0x14), r10).unwrap();
        emit(m, base.wrapping_add(0x18), f(9));
        m.write_u32(base.wrapping_add(0x1c), r0).unwrap();
        emit(m, base.wrapping_add(0x20), f(3));
        emit(m, base.wrapping_add(0x24), f(4));
    }
    Some(0x802d_60b0)
}

pub(super) fn sinit_fx_defaults_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (r12, r6, r5, r4, r3) = (c.gpr[12], c.gpr[6], c.gpr[5], c.gpr[4], c.gpr[3]);
    for off in [0xa8u32, 0xbc, 0xd0, 0xe4] {
        m.ram(r12.wrapping_add(off), 4)?;
    }
    for base in [r6, r5, r4, r3] {
        m.ram(base.wrapping_add(4), 16)?;
    }
    let f = |n: usize| c.fpr[n][0];
    for (hdr, base) in [(0xa8u32, r6), (0xbcu32, r5)] {
        emit(m, r12.wrapping_add(hdr), f(2));
        emit(m, base.wrapping_add(0x04), f(1));
        emit(m, base.wrapping_add(0x08), f(4));
        emit(m, base.wrapping_add(0x0c), f(3));
        emit(m, base.wrapping_add(0x10), f(4));
    }
    for (hdr, base) in [(0xd0u32, r4), (0xe4u32, r3)] {
        emit(m, r12.wrapping_add(hdr), f(0));
        emit(m, base.wrapping_add(0x04), f(6));
        emit(m, base.wrapping_add(0x08), f(4));
        emit(m, base.wrapping_add(0x0c), f(0));
        emit(m, base.wrapping_add(0x10), f(4));
    }
    Some(c.lr & !3)
}

pub(super) fn heap_create_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let existing = obj.wrapping_add(0x20);
    m.ram(existing, 4)?;
    push::<16, 30>(c, m)?;
    let v = word(m, existing).unwrap();
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = obj;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802d_6168, 40)
}

pub(super) fn heap_create_alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[4];
    let vtbl = word(m, r3.wrapping_add(0x10))?;
    let target = word(m, vtbl.wrapping_add(0xc))?;
    c.gpr[3] = r3;
    c.gpr[4] = c.gpr[31];
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, 0x802d_6150)
}

pub(super) fn heap_create_attach(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[5] = c.gpr[31];
    c.gpr[3] = c.gpr[30].wrapping_add(4);
    call(c, 0x8027_a310, 0x802d_6168)
}

pub(super) fn arg_base_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    m.ram(r3, 0x1c)?;
    m.write_u32(r3, 0).unwrap();
    m.write_u32(r3.wrapping_add(8), 4).unwrap();
    m.write_u32(r3.wrapping_add(12), 3).unwrap();
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    m.write_u32(r3.wrapping_add(0x10), 0).unwrap();
    m.write_u32(r3.wrapping_add(0x14), 0).unwrap();
    m.write_u32(r3.wrapping_add(0x18), 1).unwrap();
    c.gpr[6] = 0;
    c.gpr[5] = 4;
    c.gpr[4] = 3;
    c.gpr[0] = 1;
    Some(c.lr & !3)
}

pub(super) fn arg_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    let sp = c.gpr[1];
    m.ram(r31.wrapping_add(0x1c), 5)?;
    m.ram(sp.wrapping_add(12), 4)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u32(r31.wrapping_add(0x1c), 0x008c_a000).unwrap();
    m.write_u8(r31.wrapping_add(0x20), 1).unwrap();
    c.gpr[3] = r31;
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    let lr = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn exp_ctor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    m.ram(r3, 4)?;
    m.ram(r3.wrapping_add(8), 4)?;
    push::<16, 30>(c, m)?;
    m.write_u32(r3, 0x8035_0738).unwrap();
    m.write_u32(r3.wrapping_add(8), 0x8035_0778).unwrap();
    c.gpr[5] = 0x8035_0738;
    c.gpr[4] = 0x8035_0778;
    c.gpr[30] = r3;
    c.gpr[3] = r3.wrapping_add(12);
    call(c, 0x8027_a250, 0x802d_6248)
}

pub(super) fn init_queue<const A: u32, const B: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    c.gpr[3] = base.wrapping_add(A);
    c.gpr[4] = base.wrapping_add(B);
    c.gpr[5] = 4;
    call(c, 0x801b_2390, c.pc + 16)
}

pub(super) fn exp_ctor_arc_player(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    c.gpr[3] = base.wrapping_add(248);
    c.gpr[4] = base.wrapping_add(1500);
    c.gpr[5] = base.wrapping_add(12);
    call(c, 0x802d_3810, 0x802d_6288)
}

pub(super) fn exp_ctor_vtables(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r30 = c.gpr[30];
    m.ram(r30, 4)?;
    m.ram(r30.wrapping_add(8), 4)?;
    m.ram(r30.wrapping_add(0xf8), 4)?;
    let vtbl = 0x8035_0690u32;
    m.write_u32(r30, vtbl).unwrap();
    m.write_u32(r30.wrapping_add(8), vtbl + 16).unwrap();
    m.write_u32(r30.wrapping_add(0xf8), vtbl + 36).unwrap();
    let r31 = r30.wrapping_add(1500);
    c.gpr[5] = vtbl;
    c.gpr[4] = vtbl + 16;
    c.gpr[0] = vtbl + 36;
    c.gpr[31] = r31;
    c.gpr[3] = r31;
    call(c, 0x8027_76b0, 0x802d_62b8)
}

pub(super) fn exp_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    let r30 = c.gpr[30];
    let sp = c.gpr[1];
    m.ram(r31.wrapping_add(8), 8)?;
    m.ram(r30.wrapping_add(4), 1)?;
    m.ram(sp.wrapping_add(8), 8)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u32(r31.wrapping_add(8), 0x8035_0748).unwrap();
    m.write_u32(r31.wrapping_add(12), 0x8035_075c).unwrap();
    m.write_u8(r30.wrapping_add(4), 0).unwrap();
    c.gpr[4] = 0x8035_075c;
    c.gpr[3] = r30;
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(8)).unwrap();
    let lr = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn exp_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<80, 29>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = 0;
    c.gpr[29] = c.gpr[4];
    call(c, 0x8019_f1f0, 0x802d_6428)
}

pub(super) fn exp_init_alloc_ctor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    c.gpr[5] = 32;
    call(c, 0x802b_8a70, 0x802d_6450)
}

pub(super) fn exp_init_heap_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = word(m, c.gpr[29].wrapping_add(0x1c))?;
    c.gpr[3] = c.gpr[31].wrapping_add(8);
    c.gpr[4] = c.gpr[1].wrapping_add(24);
    call(c, 0x802d_6110, 0x802d_6460)
}

pub(super) fn exp_init_alloc_dtor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    c.gpr[4] = u32::MAX;
    call(c, 0x802b_8ad0, 0x802d_646c)
}

pub(super) fn exp_init_snd_sys(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r29 = c.gpr[29];
    let a = word(m, r29.wrapping_add(8))?;
    let b = word(m, r29.wrapping_add(12))?;
    c.gpr[3] = a;
    c.gpr[4] = b;
    call(c, 0x8027_b290, 0x802d_6490)
}

pub(super) fn exp_init_arc_blocks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = word(m, c.gpr[29].wrapping_add(0x18))?;
    c.gpr[3] = c.gpr[31].wrapping_add(248);
    call(c, 0x802d_3920, 0x802d_6534)
}

pub(super) fn exp_init_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, c.gpr[29].wrapping_add(0x20))?;
    let r31 = c.gpr[31];
    let sp = c.gpr[1];
    m.ram(r31.wrapping_add(0xfe), 1)?;
    m.ram(r31.wrapping_add(4), 1)?;
    m.ram(sp.wrapping_add(0x44), 12)?;
    m.ram(sp.wrapping_add(0x54), 4)?;
    m.write_u8(r31.wrapping_add(0xfe), flag as u8).unwrap();
    m.write_u8(r31.wrapping_add(4), 1).unwrap();
    c.gpr[3] = flag;
    c.gpr[31] = word(m, sp.wrapping_add(0x4c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x48)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x44)).unwrap();
    let lr = word(m, sp.wrapping_add(0x54)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(80);
    Some(lr & !3)
}

pub(super) fn exp_calc_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    let obj = c.gpr[3];
    c.gpr[31] = obj;
    c.gpr[3] = obj.wrapping_add(1488);
    call(c, 0x802d_7070, 0x802d_657c)
}

pub(super) fn rmt_task_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&0), v != 0, 0x802d_66f8, 20)
}

pub(super) fn rmt_task_check_cb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let idx = word(m, c.gpr[13].wrapping_sub(0x46fc))?;
    let off = idx.wrapping_mul(12);
    let slot = 0x8042_4be8u32.wrapping_add(off);
    let cb = word(m, slot.wrapping_add(8))?;
    c.gpr[0] = off;
    c.gpr[5] = slot;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x802d_66ec, 32)
}

pub(super) fn rmt_task_store_res(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(0x5ae8), c.gpr[3])?;
    Some(0x802d_6714)
}

pub(super) fn rmt_task_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let idx = word(m, c.gpr[13].wrapping_sub(0x46fc))?;
    let slot = 0x8042_4be8u32.wrapping_add(idx.wrapping_mul(12));
    let flag = slot.wrapping_add(1);
    m.ram(flag, 1)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u8(flag, 1).unwrap();
    let lr = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[3] = slot;
    c.gpr[4] = 1;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(16);
    Some(lr & !3)
}

pub(super) fn rmt_calc_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x46f4);
    m.ram(flag, 1)?;
    push::<16, 32>(c, m)?;
    let v = byte(m, flag).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802d_69a8, 24)
}

pub(super) fn rmt_calc_queue_empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13];
    let head = word(m, sda.wrapping_sub(0x46fc))?;
    let tail = word(m, sda.wrapping_sub(0x46f8))?;
    c.gpr[3] = head;
    c.gpr[0] = tail;
    branch(c, tail.cmp(&head), tail == head, 0x802d_69e4, 16)
}

pub(super) fn rmt_disconnect_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4700);
    m.ram(flag, 1)?;
    push::<32, 30>(c, m)?;
    let v = byte(m, flag).unwrap();
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802d_6aa8, 40)
}

pub(super) fn rmt_disconnect_probe(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    call(c, 0x801e_0f40, 0x802d_6a90)
}

pub(super) fn rmt_disconnect_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] as i32;
    branch(c, v.cmp(&-1), v == -1, 0x802d_6aa8, 8)
}

pub(super) fn rmt_disconnect_all_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = 0;
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    call(c, 0x802d_6a60, 0x802d_6c50)
}

pub(super) fn rmt_disconnect_all_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    call(c, 0x802d_6a60, 0x802d_6c50)
}

pub(super) fn rmt_disconnect_all_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ch = c.gpr[31].wrapping_add(1);
    c.gpr[31] = ch;
    branch(c, (ch as i32).cmp(&4), (ch as i32) < 4, 0x802d_6c44, 12)
}

pub(super) fn rmt_clear_work(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_4cd8;
    c.gpr[4] = 40;
    Some(0x8022_8dd0)
}

pub(super) fn rmt_setup_globals(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13];
    let a = sda.wrapping_sub(0x46ec);
    let b = sda.wrapping_sub(0x5ae0);
    let d = sda.wrapping_sub(0x46e4);
    m.ram(a, 4)?;
    m.ram(b, 4)?;
    m.ram(d, 4)?;
    m.write_u32(a, c.gpr[3]).unwrap();
    m.write_u32(b, c.gpr[5]).unwrap();
    m.write_u32(d, c.gpr[4]).unwrap();
    Some(c.lr & !3)
}

pub(super) fn sinit_rmt_ctor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_4cd8;
    Some(0x802d_6c80)
}

pub(super) fn sys_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f0 = single(word(m, c.gpr[2].wrapping_sub(0x3a50))?);
    let r3 = c.gpr[3];
    let dst = c.gpr[13].wrapping_sub(0x46e0);
    m.ram(r3, 12)?;
    m.ram(dst, 4)?;
    emit(m, r3, f0);
    m.write_u32(r3.wrapping_add(8), 0).unwrap();
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    m.write_u32(dst, r3).unwrap();
    c.fpr[0] = [f0, f0];
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn sys_calc_save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, false, true)?;
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(0x1c), 20)?;
    m.write_u64(sp.wrapping_add(0x20), c.fpr[31][0].to_bits())
        .unwrap();
    emit(m, sp.wrapping_add(0x28), c.fpr[31][0]);
    emit(m, sp.wrapping_add(0x2c), c.fpr[31][1]);
    m.write_u32(sp.wrapping_add(0x1c), c.gpr[31]).unwrap();
    c.gpr[31] = c.gpr[3];
    call(c, 0x8026_0860, 0x802d_7090)
}

pub(super) fn sys_calc_fade_cmp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let r5 = word(m, base.wrapping_add(0x24))?;
    let r0 = word(m, base.wrapping_add(0x28))?;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    branch(
        c,
        (r0 as i32).cmp(&(r5 as i32)),
        (r0 as i32) < (r5 as i32),
        0x802d_70a8,
        16,
    )
}

pub(super) fn sys_calc_load_vol(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f = single(word(m, c.gpr[3].wrapping_add(0x20))?);
    c.fpr[31] = [f, f];
    Some(0x802d_70f0)
}

pub(super) fn sys_calc_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let sp = c.gpr[1];
    let lr = word(m, sp.wrapping_add(0x34))?;
    m.ram(sp.wrapping_add(0x28), 8)?;
    let ps1 = single(word(m, sp.wrapping_add(0x2c))?);
    let d = double(m, sp.wrapping_add(0x20))?;
    let r31 = word(m, sp.wrapping_add(0x1c))?;
    c.fpr[31] = [d, ps1];
    c.gpr[31] = r31;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(48);
    Some(lr & !3)
}
