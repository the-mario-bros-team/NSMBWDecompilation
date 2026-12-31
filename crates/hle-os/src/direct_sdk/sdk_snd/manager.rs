//! SndAudioMgr construction, initialization and per-frame calc blocks.
use super::super::gx_transform::{available, emit, single};
use super::super::wpad::call;
use super::super::{branch, push, put, store, word, Cpu, Mem};

pub(super) fn ctor_vtables(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    m.ram(base, 4)?;
    m.ram(base.wrapping_add(8), 4)?;
    m.ram(base.wrapping_add(0xf8), 4)?;
    let vtbl = 0x8032_def0;
    m.write_u32(base, vtbl).unwrap();
    m.write_u32(base.wrapping_add(8), vtbl + 16).unwrap();
    m.write_u32(base.wrapping_add(0xf8), vtbl + 36).unwrap();
    let sub = base.wrapping_add(2268);
    c.gpr[5] = vtbl;
    c.gpr[4] = vtbl + 16;
    c.gpr[0] = vtbl + 36;
    c.gpr[31] = sub;
    c.gpr[3] = sub;
    call(c, 0x802b_a2d0, 0x8019_49f4)
}

pub(super) fn ctor_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f = single(word(m, c.gpr[2].wrapping_sub(0x52e8))?);
    let r30 = c.gpr[30];
    let r31 = c.gpr[31];
    const ZERO_WORDS: [u32; 12] = [
        0x8ec, 0x8f8, 0x8fc, 0x900, 0x904, 0x908, 0x90c, 0x910, 0x920, 0x928, 0x944, 0x948,
    ];
    const ZERO_BYTES: [u32; 10] = [
        0x8f0, 0x8f1, 0x8f2, 0x8f4, 0x92c, 0x92d, 0x93c, 0x940, 0x941, 0x942,
    ];
    m.ram(r31, 4)?;
    for off in ZERO_WORDS {
        m.ram(r30.wrapping_add(off), 4)?;
    }
    m.ram(r30.wrapping_add(0x91c), 4)?;
    m.ram(r30.wrapping_add(0x924), 4)?;
    m.ram(r30.wrapping_add(0x93e), 2)?;
    for off in ZERO_BYTES {
        m.ram(r30.wrapping_add(off), 1)?;
    }
    // Store to r31 first so any overlap with r30 matches guest instruction order.
    m.write_u32(r31, 0x8032_dfc4).unwrap();
    for off in ZERO_WORDS {
        m.write_u32(r30.wrapping_add(off), 0).unwrap();
    }
    m.write_u32(r30.wrapping_add(0x91c), u32::MAX).unwrap();
    emit(m, r30.wrapping_add(0x924), f);
    m.write_u16(r30.wrapping_add(0x93e), 0xffff).unwrap();
    for off in ZERO_BYTES {
        m.write_u8(r30.wrapping_add(off), 0).unwrap();
    }
    c.fpr[0] = [f, f];
    c.gpr[0] = u32::MAX;
    c.gpr[3] = r30;
    c.gpr[4] = 0;
    Some(0x8019_4a74)
}

pub(super) fn ctor_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r30 = c.gpr[30];
    let sp = c.gpr[1];
    let r4 = c.gpr[4];
    const WORDS: [u32; 4] = [0x938, 0x950, 0x954, 0x958];
    const BYTES: [u32; 3] = [0x95c, 0x964, 0x96c];
    for off in WORDS {
        m.ram(r30.wrapping_add(off), 4)?;
    }
    for off in BYTES {
        m.ram(r30.wrapping_add(off), 1)?;
    }
    m.ram(sp.wrapping_add(8), 8)?;
    m.ram(sp.wrapping_add(20), 4)?;
    for off in WORDS {
        m.write_u32(r30.wrapping_add(off), r4).unwrap();
    }
    for off in BYTES {
        m.write_u8(r30.wrapping_add(off), r4 as u8).unwrap();
    }
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(8)).unwrap();
    let saved = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(saved & !3)
}

pub(super) fn setup_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let obj = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    c.gpr[4] = 4;
    c.gpr[30] = obj;
    c.gpr[3] = obj.wrapping_add(248);
    call(c, 0x802d_3920, 0x8019_4bb8)
}

pub(super) fn setup_base(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[31];
    call(c, 0x802d_48c0, 0x8019_4bc4)
}

pub(super) fn setup_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3].wrapping_sub(1);
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v > 1, 0x8019_4be4, 12)
}

pub(super) fn setup_heap(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0x8019_6ea0;
    c.gpr[5] = 18;
    call(c, 0x802d_6cc0, 0x8019_4c04)
}

pub(super) fn setup_store(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30].wrapping_add(0x94c), c.gpr[3])?;
    call(c, 0x8026_0860, 0x8019_4c20)
}

pub(super) fn setup_volume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f = single(word(m, c.gpr[2].wrapping_sub(0x52e8))?);
    c.fpr[1] = [f, f];
    c.gpr[4] = 0;
    call(c, 0x8026_10c0, 0x8019_4c2c)
}

pub(super) fn calc_cr1_branch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0;
    Some(if c.cr_bit(6) {
        0x8019_4cb0
    } else {
        0x8019_4ca0
    })
}

pub(super) fn calc_flag_true(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    Some(0x8019_4cc4)
}

pub(super) fn calc_store_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(0x93c), c.gpr[3])?;
    Some(0x8019_4cf0)
}

pub(super) fn calc_clear_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_add(0x93c), 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[30];
    call(c, 0x8019_6af0, 0x8019_4cf8)
}

pub(super) fn calc_update_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0;
    call(c, 0x8019_6b90, 0x8019_4d0c)
}
