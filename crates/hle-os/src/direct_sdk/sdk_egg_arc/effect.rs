//! Checked E1 `EGG::Effect` and `EGG::ExEffectParam` construction and reset blocks.
use super::super::gx_transform::{available, emit, single};
use super::super::wpad::call;
use super::super::{branch, pop, push, store, word, Cpu, Mem};

pub(super) fn effect_ctor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    m.ram(r3, 4)?;
    m.ram(r3.wrapping_add(0x28), 4)?;
    push::<16, 30>(c, m)?;
    m.write_u32(r3, 0x8035_07b8).unwrap();
    m.write_u32(r3.wrapping_add(0x28), 0).unwrap();
    c.gpr[4] = 0x8035_07b8;
    c.gpr[31] = 0;
    c.gpr[30] = r3;
    c.gpr[3] = r3.wrapping_add(116);
    call(c, 0x8029_6750, 0x802d_7ad4)
}

pub(super) fn effect_ctor_clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r30 = c.gpr[30];
    let r31 = c.gpr[31];
    m.ram(r30.wrapping_add(4), 1)?;
    m.ram(r30.wrapping_add(0x24), 4)?;
    let vtbl = word(m, r30)?;
    m.ram(vtbl.wrapping_add(0x98), 4)?;
    m.write_u8(r30.wrapping_add(4), r31 as u8).unwrap();
    m.write_u32(r30.wrapping_add(0x24), r31).unwrap();
    let target = word(m, vtbl.wrapping_add(0x98)).unwrap();
    c.gpr[3] = r30;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, 0x802d_7af8)
}

pub(super) fn effect_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[30];
    let next = pop::<16, 30>(c, m)?;
    c.gpr[3] = v;
    Some(next)
}

pub(super) fn effect_clear_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let r3 = c.gpr[3];
    let a1 = c.gpr[2].wrapping_sub(0x3a40);
    let a0 = c.gpr[2].wrapping_sub(0x3a3c);
    m.ram(sp, 24)?;
    m.ram(a1, 4)?;
    m.ram(a0, 4)?;
    m.ram(r3.wrapping_add(0x28), 28)?;
    m.write_u32(sp, top).unwrap();
    let f1 = single(word(m, a1).unwrap());
    m.write_u32(top.wrapping_add(4), c.lr).unwrap();
    let f0 = single(word(m, a0).unwrap());
    m.write_u32(top.wrapping_sub(4), c.gpr[31]).unwrap();
    m.write_u32(r3.wrapping_add(0x28), 0).unwrap();
    for off in [0x2cu32, 0x30, 0x34] {
        emit(m, r3.wrapping_add(off), f1);
    }
    for off in [0x38u32, 0x3c, 0x40] {
        emit(m, r3.wrapping_add(off), f0);
    }
    c.gpr[1] = sp;
    c.gpr[0] = 0;
    c.gpr[31] = r3;
    c.gpr[3] = r3.wrapping_add(68);
    c.fpr[1] = [f1, f1];
    c.fpr[0] = [f0, f0];
    call(c, 0x801c_04d0, 0x802d_8884)
}

pub(super) fn effect_clear_mtx(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(116);
    c.gpr[4] = c.gpr[13].wrapping_sub(18104);
    call(c, 0x8029_6760, 0x802d_8890)
}

pub(super) fn sinit_default_vec(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[13].wrapping_sub(18104);
    Some(0x8029_6750)
}

pub(super) fn ex_param_ctor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    m.ram(r3, 8)?;
    push::<16, 31>(c, m)?;
    let r7 = r3.wrapping_add(8);
    let r4 = r3.wrapping_add(12);
    m.write_u32(r3, 0x8035_0a08).unwrap();
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    c.gpr[6] = 0x8035_0a08;
    c.gpr[7] = r7;
    c.gpr[4] = r4;
    c.gpr[5] = 0;
    c.gpr[31] = r3;
    branch(c, r7.cmp(&r4), r7 >= r4, 0x802d_bbc8, 56)
}

pub(super) fn ex_param_ctor_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[4].wrapping_add(3).wrapping_sub(c.gpr[7]) >> 2;
    c.gpr[0] = count;
    c.ctr = count;
    Some(if !c.cr_bit(0) {
        0x802d_bbc8
    } else {
        0x802d_bbbc
    })
}

pub(super) fn ex_param_ctor_zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[7];
    store(m, dst, c.gpr[5])?;
    c.gpr[7] = dst.wrapping_add(4);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x802d_bbbc } else { 0x802d_bbc8 })
}

pub(super) fn ex_param_ctor_sub(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    store(m, r3.wrapping_add(0x44), u32::MAX)?;
    c.gpr[0] = u32::MAX;
    c.gpr[4] = 0x802a_d910;
    c.gpr[5] = 0x8000_75d0;
    c.gpr[6] = 4;
    c.gpr[7] = 4;
    c.gpr[3] = r3.wrapping_add(72);
    call(c, 0x802d_c9a0, 0x802d_bbf0)
}

pub(super) fn ex_param_reset_0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f0 = single(word(m, c.gpr[2].wrapping_sub(0x3a08))?);
    let r3 = c.gpr[3];
    m.ram(r3.wrapping_add(4), 10)?;
    m.ram(r3.wrapping_add(0x10), 9)?;
    m.ram(r3.wrapping_add(0x1c), 53)?;
    for off in [
        0x10u32, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
    ] {
        emit(m, r3.wrapping_add(off), f0);
    }
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    m.write_u32(r3.wrapping_add(8), 0).unwrap();
    m.write_u16(r3.wrapping_add(0xc), 0).unwrap();
    m.write_u16(r3.wrapping_add(0x14), 0).unwrap();
    m.write_u16(r3.wrapping_add(0x16), 0).unwrap();
    m.write_u8(r3.wrapping_add(0x18), 0).unwrap();
    for off in 0x44u32..=0x50 {
        m.write_u8(r3.wrapping_add(off), 0).unwrap();
    }
    c.fpr[0] = [f0, f0];
    c.gpr[0] = 0;
    Some(0x802d_c570)
}

pub(super) fn ex_param_reset_1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let r3 = c.gpr[3];
    m.ram(r3.wrapping_add(0x51), 0x23)?;
    m.ram(r3.wrapping_add(0x80), 0x18)?;
    let b = c.gpr[0] as u8;
    let f0 = c.fpr[0][0];
    for off in 0x51u32..=0x57 {
        m.write_u8(r3.wrapping_add(off), b).unwrap();
    }
    for off in (0x58u32..=0x70).step_by(4) {
        emit(m, r3.wrapping_add(off), f0);
    }
    for off in (0x80u32..=0x94).step_by(4) {
        emit(m, r3.wrapping_add(off), f0);
    }
    Some(c.lr & !3)
}
