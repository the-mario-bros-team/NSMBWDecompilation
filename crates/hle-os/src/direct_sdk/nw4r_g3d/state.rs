//! Checked E1 `nw4r::g3d::G3DState` render mode, invalidation and initialization blocks.

use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, push, put, store, word, Cpu, Mem};

const RENDER_MODE: u32 = 0x803e_43e8;
const G3D_STATE: u32 = 0x803d_ef40;

pub(super) fn set_render_mode_0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[3];
    m.ram(src, 0x12)?;
    m.ram(src.wrapping_add(0x14), 0x25)?;
    m.ram(RENDER_MODE, 0x12)?;
    m.ram(RENDER_MODE + 0x1a, 4)?;
    let r20 = word(m, src).unwrap();
    let r22 = u32::from(half(m, src.wrapping_add(0x04)).unwrap());
    let r24 = u32::from(half(m, src.wrapping_add(0x06)).unwrap());
    let r25 = u32::from(half(m, src.wrapping_add(0x08)).unwrap());
    let r26 = u32::from(half(m, src.wrapping_add(0x0a)).unwrap());
    let r27 = u32::from(half(m, src.wrapping_add(0x0c)).unwrap());
    let r28 = u32::from(half(m, src.wrapping_add(0x0e)).unwrap());
    let r29 = u32::from(half(m, src.wrapping_add(0x10)).unwrap());
    let r30 = word(m, src.wrapping_add(0x14)).unwrap();
    let r31 = u32::from(m.ram(src.wrapping_add(0x18), 1).unwrap()[0]);
    let r12 = u32::from(m.ram(src.wrapping_add(0x19), 1).unwrap()[0]);
    let r11 = word(m, src.wrapping_add(0x1a)).unwrap();
    let r10 = word(m, src.wrapping_add(0x1e)).unwrap();
    let r9 = word(m, src.wrapping_add(0x22)).unwrap();
    let r8 = word(m, src.wrapping_add(0x26)).unwrap();
    let r7 = word(m, src.wrapping_add(0x2a)).unwrap();
    let r6 = word(m, src.wrapping_add(0x2e)).unwrap();
    let r5 = word(m, src.wrapping_add(0x32)).unwrap();
    let r4 = u32::from(half(m, src.wrapping_add(0x36)).unwrap());
    let r0 = u32::from(m.ram(src.wrapping_add(0x38), 1).unwrap()[0]);

    m.write_u32(RENDER_MODE + 0x1a, r11).unwrap();
    m.write_u32(RENDER_MODE, r20).unwrap();
    m.write_u16(RENDER_MODE + 0x04, r22 as u16).unwrap();
    m.write_u16(RENDER_MODE + 0x06, r24 as u16).unwrap();
    m.write_u16(RENDER_MODE + 0x08, r25 as u16).unwrap();
    m.write_u16(RENDER_MODE + 0x0a, r26 as u16).unwrap();
    m.write_u16(RENDER_MODE + 0x0c, r27 as u16).unwrap();
    m.write_u16(RENDER_MODE + 0x0e, r28 as u16).unwrap();
    m.write_u16(RENDER_MODE + 0x10, r29 as u16).unwrap();

    c.gpr[21] = 0x803e_0000;
    c.gpr[23] = RENDER_MODE;
    c.gpr[20] = r20;
    c.gpr[22] = r22;
    c.gpr[24] = r24;
    c.gpr[25] = r25;
    c.gpr[26] = r26;
    c.gpr[27] = r27;
    c.gpr[28] = r28;
    c.gpr[29] = r29;
    c.gpr[30] = r30;
    c.gpr[31] = r31;
    c.gpr[12] = r12;
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    c.gpr[10] = r10;
    c.gpr[9] = r9;
    c.gpr[8] = r8;
    c.gpr[7] = r7;
    c.gpr[6] = r6;
    c.gpr[5] = r5;
    c.gpr[4] = r4;
    c.gpr[0] = r0;
    Some(0x8024_d584)
}

pub(super) fn set_render_mode_1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[23];
    m.ram(dst.wrapping_add(0x14), 6)?;
    m.ram(dst.wrapping_add(0x1e), 0x1b)?;
    m.write_u32(dst.wrapping_add(0x14), c.gpr[30]).unwrap();
    m.write_u8(dst.wrapping_add(0x18), c.gpr[31] as u8).unwrap();
    m.write_u8(dst.wrapping_add(0x19), c.gpr[12] as u8).unwrap();
    m.write_u32(dst.wrapping_add(0x1e), c.gpr[10]).unwrap();
    m.write_u32(dst.wrapping_add(0x22), c.gpr[9]).unwrap();
    m.write_u32(dst.wrapping_add(0x26), c.gpr[8]).unwrap();
    m.write_u32(dst.wrapping_add(0x2a), c.gpr[7]).unwrap();
    m.write_u32(dst.wrapping_add(0x2e), c.gpr[6]).unwrap();
    m.write_u32(dst.wrapping_add(0x32), c.gpr[5]).unwrap();
    m.write_u16(dst.wrapping_add(0x36), c.gpr[4] as u16)
        .unwrap();
    m.write_u8(dst.wrapping_add(0x38), c.gpr[0] as u8).unwrap();
    call(c, 0x802d_cda4, 0x8024_d5b4)
}

pub(super) fn get_render_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = RENDER_MODE;
    Some(c.lr & !3)
}

fn bit_branch(c: &mut Cpu, mask: u32, target: u32, next: u32) -> Option<u32> {
    let v = c.gpr[3] & mask;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, target, next)
}

pub(super) fn invalidate_enter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = G3D_STATE;
    bit_branch(c, 1, 0x8024_d600, 16)
}

pub(super) fn invalidate_bit0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[4];
    let r5 = base.wrapping_add(128);
    m.ram(r5.wrapping_add(0x100), 1)?;
    m.ram(base.wrapping_add(0xc), 4)?;
    m.write_u8(r5.wrapping_add(0x100), 0).unwrap();
    m.write_u32(base.wrapping_add(0xc), 0).unwrap();
    c.gpr[5] = r5;
    bit_branch(c, 2, 0x8024_d614, 24)
}

pub(super) fn invalidate_bit1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r5 = c.gpr[4].wrapping_add(416);
    m.ram(r5.wrapping_add(0x60), 2)?;
    m.write_u16(r5.wrapping_add(0x60), 0).unwrap();
    c.gpr[5] = r5;
    bit_branch(c, 4, 0x8024_d628, 20)
}

pub(super) fn invalidate_bit2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a0 = c.gpr[4].wrapping_add(0xc);
    let a1 = c.gpr[13].wrapping_sub(0x49c4);
    m.ram(a0, 4)?;
    m.ram(a1, 4)?;
    m.write_u32(a0, 0).unwrap();
    m.write_u32(a1, 0).unwrap();
    bit_branch(c, 8, 0x8024_d658, 20)
}

pub(super) fn invalidate_bit3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[4];
    m.ram(base, 12)?;
    m.write_u8(base, 1).unwrap();
    m.write_u8(base.wrapping_add(1), 0).unwrap();
    m.write_u8(base.wrapping_add(2), 1).unwrap();
    m.write_u8(base.wrapping_add(3), 0).unwrap();
    m.write_u32(base.wrapping_add(4), 2).unwrap();
    m.write_u32(base.wrapping_add(8), 0).unwrap();
    c.gpr[5] = base;
    c.gpr[6] = 0;
    c.gpr[7] = 1;
    bit_branch(c, 0x10, 0x8024_d674, 48)
}

pub(super) fn invalidate_bit4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r5 = c.gpr[4].wrapping_add(516);
    m.ram(r5, 12)?;
    m.write_u32(r5.wrapping_add(8), 0).unwrap();
    m.write_u32(r5.wrapping_add(4), 0).unwrap();
    m.write_u32(r5, 0).unwrap();
    c.gpr[5] = r5;
    bit_branch(c, 0x20, 0x8024_d684, 28)
}

pub(super) fn invalidate_bit5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(0x49cc), 0)?;
    bit_branch(c, 0x40, 0x8024_d6b8, 16)
}

pub(super) fn invalidate_bit6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r5 = c.gpr[4].wrapping_add(528);
    let sda = c.gpr[13].wrapping_sub(0x49c8);
    m.ram(r5, 32)?;
    m.ram(sda, 4)?;
    for off in (0..32u32).step_by(4).rev() {
        m.write_u32(r5.wrapping_add(off), 0).unwrap();
    }
    m.write_u32(sda, 0).unwrap();
    c.gpr[5] = r5;
    bit_branch(c, 0x80, 0x8024_d6cc, 52)
}

pub(super) fn invalidate_bit7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x49b8);
    let v = word(m, addr)? & !1;
    m.write_u32(addr, v).unwrap();
    bit_branch(c, 0x100, 0x8024_d6dc, 20)
}

pub(super) fn invalidate_bit8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[4].wrapping_add(0xa40), 0)?;
    bit_branch(c, 0x200, 0x8024_d724, 16)
}

pub(super) fn invalidate_bit9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r5 = c.gpr[4].wrapping_add(4168);
    m.ram(r5.wrapping_add(0x10), 0x1c)?;
    m.write_u32(r5.wrapping_add(0x10), u32::MAX).unwrap();
    for off in [0x14u32, 0x18, 0x1c, 0x20] {
        m.write_u32(r5.wrapping_add(off), 0).unwrap();
    }
    for off in (0x24..=0x2bu32).rev() {
        m.write_u8(r5.wrapping_add(off), 0xff).unwrap();
    }
    c.gpr[5] = r5;
    c.gpr[6] = u32::MAX;
    bit_branch(c, 0x400, 0x8024_d740, 72)
}

pub(super) fn invalidate_bit10_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[4].wrapping_add(560);
    let sda = c.gpr[13].wrapping_sub(0x49d0);
    m.ram(r3, 12)?;
    m.ram(sda, 1)?;
    m.write_u32(r3, 0).unwrap();
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    m.write_u32(r3.wrapping_add(8), 0).unwrap();
    m.write_u8(sda, 1).unwrap();
    c.gpr[3] = r3;
    c.gpr[0] = 1;
    Some(c.lr & !3)
}

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13].wrapping_sub(0x49d0);
    m.ram(sda, 1)?;
    m.ram(G3D_STATE, 12)?;
    push::<32, 28>(c, m)?;
    m.write_u8(sda, 1).unwrap();
    m.write_u8(G3D_STATE, 1).unwrap();
    m.write_u8(G3D_STATE + 1, 0).unwrap();
    m.write_u8(G3D_STATE + 2, 1).unwrap();
    m.write_u8(G3D_STATE + 3, 0).unwrap();
    m.write_u32(G3D_STATE + 4, 2).unwrap();
    m.write_u32(G3D_STATE + 8, 0).unwrap();
    c.gpr[31] = G3D_STATE;
    c.gpr[6] = G3D_STATE;
    c.gpr[30] = 0;
    c.gpr[3] = G3D_STATE + 12;
    c.gpr[4] = 0;
    c.gpr[5] = 108;
    c.gpr[29] = 2;
    c.gpr[28] = 1;
    call(c, 0x8000_46b4, 0x8024_dad0)
}

pub(super) fn init_clear_0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let sda = c.gpr[13];
    let v = c.gpr[30];
    let r10 = base.wrapping_add(528);
    let r7 = base.wrapping_add(576);
    let r11 = base.wrapping_add(516);
    let r9 = base.wrapping_add(560);
    let r12 = base.wrapping_add(416);

    m.ram(base.wrapping_add(0x180), 1)?;
    m.ram(base.wrapping_add(0x200), 2)?;
    m.ram(r11, 12)?;
    m.ram(sda.wrapping_sub(0x49cc), 1)?;
    m.ram(sda.wrapping_sub(0x49c8), 8)?;
    m.ram(r10, 32)?;

    m.write_u8(base.wrapping_add(0x180), v as u8).unwrap();
    m.write_u16(base.wrapping_add(0x200), v as u16).unwrap();
    m.write_u32(r11.wrapping_add(8), v).unwrap();
    m.write_u32(r11.wrapping_add(4), v).unwrap();
    m.write_u32(r11, v).unwrap();
    m.write_u8(sda.wrapping_sub(0x49cc), v as u8).unwrap();
    m.write_u32(sda.wrapping_sub(0x49c8), v).unwrap();
    for off in (0..32u32).step_by(4).rev() {
        m.write_u32(r10.wrapping_add(off), v).unwrap();
    }
    m.write_u32(sda.wrapping_sub(0x49c4), v).unwrap();

    c.gpr[10] = r10;
    c.gpr[7] = r7;
    c.gpr[11] = r11;
    c.gpr[9] = r9;
    c.gpr[12] = r12;
    c.gpr[8] = 0x8024_b010;
    c.gpr[6] = 0x8024_a6e0;
    c.gpr[5] = 0x8024_aac0;
    c.gpr[4] = 0x8024_abd0;
    c.gpr[0] = 251;
    c.gpr[3] = 40;
    Some(0x8024_db50)
}

pub(super) fn init_clear_1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r31 = c.gpr[31];
    let r9 = c.gpr[9];
    let r7 = c.gpr[7];
    let r3 = c.gpr[3];
    let r30 = c.gpr[30];
    let r8 = c.gpr[8];
    let slot = r7.wrapping_add(r3);

    m.ram(r31.wrapping_add(0x230), 4)?;
    m.ram(r9.wrapping_add(4), 8)?;
    m.ram(r31.wrapping_add(0x240), 4)?;
    m.ram(r7.wrapping_add(4), 36)?;
    m.ram(slot, 8)?;

    m.write_u32(r31.wrapping_add(0x230), r30).unwrap();
    m.write_u32(r9.wrapping_add(4), r30).unwrap();
    m.write_u32(r9.wrapping_add(8), r30).unwrap();
    m.write_u32(r31.wrapping_add(0x240), r8).unwrap();
    m.write_u32(r7.wrapping_add(4), r30).unwrap();
    m.write_u32(r7.wrapping_add(8), c.gpr[6]).unwrap();
    m.write_u32(r7.wrapping_add(0xc), c.gpr[28]).unwrap();
    m.write_u32(r7.wrapping_add(0x10), c.gpr[5]).unwrap();
    m.write_u32(r7.wrapping_add(0x14), c.gpr[29]).unwrap();
    m.write_u32(r7.wrapping_add(0x18), c.gpr[6]).unwrap();
    m.write_u32(r7.wrapping_add(0x1c), c.gpr[28]).unwrap();
    m.write_u32(r7.wrapping_add(0x20), c.gpr[4]).unwrap();
    m.write_u32(r7.wrapping_add(0x24), c.gpr[28]).unwrap();
    m.write_u32(slot, r8).unwrap();
    m.write_u32(slot.wrapping_add(4), r30).unwrap();

    c.gpr[4] = slot;
    c.gpr[3] = r3.wrapping_add(8);
    let ctr = c.gpr[0].wrapping_sub(1);
    c.ctr = ctr;
    Some(if ctr != 0 { 0x8024_db88 } else { 0x8024_db9c })
}

pub(super) fn init_func_loop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[7].wrapping_add(c.gpr[3]);
    m.ram(slot, 8)?;
    m.write_u32(slot, c.gpr[8]).unwrap();
    m.write_u32(slot.wrapping_add(4), c.gpr[30]).unwrap();
    c.gpr[4] = slot;
    c.gpr[3] = c.gpr[3].wrapping_add(8);
    let ctr = c.ctr.wrapping_sub(1);
    c.ctr = ctr;
    Some(if ctr != 0 { 0x8024_db88 } else { 0x8024_db9c })
}

pub(super) fn init_fog_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r29 = c.gpr[31].wrapping_add(0xa40);
    m.ram(r29, 8)?;
    m.write_u32(r29, 0).unwrap();
    m.write_u32(r29.wrapping_add(4), u32::MAX).unwrap();
    c.gpr[29] = r29;
    c.gpr[0] = u32::MAX;
    c.gpr[28] = 0;
    c.gpr[30] = 0;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = r29.wrapping_add(8);
    call(c, 0x8025_f2b0, 0x8024_dbc8)
}

pub(super) fn init_fog_step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[29].wrapping_add(c.gpr[30]).wrapping_add(8);
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8025_f2b0, 0x8024_dbc8)
}

pub(super) fn init_fog_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let idx = c.gpr[28].wrapping_add(1);
    c.gpr[28] = idx;
    c.gpr[30] = c.gpr[30].wrapping_add(48);
    branch(c, idx.cmp(&32), idx < 32, 0x8024_dbb8, 16)
}

pub(super) fn init_light_setting(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[31].wrapping_add(4168);
    c.gpr[28] = r28;
    c.gpr[3] = r28;
    c.gpr[4] = r28.wrapping_add(44);
    c.gpr[5] = r28.wrapping_add(8748);
    c.gpr[6] = 128;
    c.gpr[7] = r28.wrapping_add(9260);
    c.gpr[8] = 128;
    call(c, 0x8025_f6d0, 0x8024_dbfc)
}

pub(super) fn init_light_array(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28].wrapping_add(44);
    c.gpr[4] = 0x8024_b0d0;
    c.gpr[5] = 0x8024_b090;
    c.gpr[6] = 68;
    c.gpr[7] = 128;
    call(c, 0x802d_c9a0, 0x8024_dc1c)
}

pub(super) fn init_ind_mtx(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[28];
    m.ram(r28.wrapping_add(0x10), 0x1c)?;
    m.write_u32(r28.wrapping_add(0x10), u32::MAX).unwrap();
    for off in [0x14u32, 0x18, 0x1c, 0x20] {
        m.write_u32(r28.wrapping_add(off), 0).unwrap();
    }
    for off in (0x24..=0x2bu32).rev() {
        m.write_u8(r28.wrapping_add(off), 0xff).unwrap();
    }
    c.gpr[0] = u32::MAX;
    c.gpr[30] = 0;
    c.gpr[3] = c.gpr[31].wrapping_add(14964);
    call(c, 0x8024_b610, 0x8024_dc60)
}

pub(super) fn init_camera_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[31].wrapping_add(21736);
    let sda = c.gpr[13].wrapping_sub(0x49b8);
    let v = c.gpr[30];
    m.ram(sda, 5)?;
    m.ram(r28, 4)?;
    m.write_u8(sda.wrapping_add(4), v as u8).unwrap();
    m.write_u32(sda, v).unwrap();
    let vtbl = 0x8034_e708u32;
    m.write_u32(r28, vtbl).unwrap();
    let limit = r28.wrapping_add(152);
    let ptr = r28.wrapping_add(56);
    c.gpr[28] = r28;
    c.gpr[3] = vtbl;
    c.gpr[0] = limit;
    c.gpr[4] = ptr;
    branch(c, ptr.cmp(&limit), ptr < limit, 0x8024_dc88, 52)
}

pub(super) fn init_camera_loop(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[4].wrapping_add(48);
    let limit = c.gpr[0];
    c.gpr[4] = ptr;
    branch(c, ptr.cmp(&limit), ptr < limit, 0x8024_dc88, 12)
}

pub(super) fn init_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = c.gpr[28];
    let sp = c.gpr[1];
    m.ram(r28.wrapping_add(4), 4)?;
    m.ram(sp.wrapping_add(0x10), 16)?;
    m.ram(sp.wrapping_add(0x24), 4)?;
    for off in [6u32, 5, 4, 7] {
        m.write_u8(r28.wrapping_add(off), 0).unwrap();
    }
    c.gpr[31] = word(m, sp.wrapping_add(0x1c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x18)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x14)).unwrap();
    c.gpr[28] = word(m, sp.wrapping_add(0x10)).unwrap();
    let lr = word(m, sp.wrapping_add(0x24)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(32);
    Some(lr & !3)
}
