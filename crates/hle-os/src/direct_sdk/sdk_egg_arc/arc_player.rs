//! Checked E1 `EGG::ArcPlayer` archive open, group load and update blocks.
use super::super::wpad::call;
use super::super::{branch, byte, push, store, word, Cpu, Mem};

pub(super) fn open_check_heap(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[5] as i32;
    c.gpr[31] = c.gpr[3];
    c.gpr[27] = c.gpr[5];
    branch(c, v.cmp(&0), v != 0, 0x802d_39d8, 16)
}

pub(super) fn open_default_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let heap = word(m, base.wrapping_add(0x4c8))?;
    let arc = word(m, base.wrapping_add(8))?;
    c.gpr[27] = heap;
    c.gpr[0] = arc;
    branch(c, (arc as i32).cmp(&0), arc == 0, 0x802d_39ec, 16)
}

pub(super) fn open_init_arc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let arc = base.wrapping_add(12);
    store(m, base.wrapping_add(8), arc)?;
    c.gpr[0] = arc;
    c.gpr[3] = arc;
    call(c, 0x8026_90d0, 0x802d_39fc)
}

pub(super) fn open_alloc_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let size = word(m, base.wrapping_add(0x130))?;
    m.ram(base.wrapping_add(4), 1)?;
    m.write_u8(base.wrapping_add(4), 1).unwrap();
    c.gpr[29] = size;
    c.gpr[0] = 1;
    c.gpr[30] = 0x4152_0000;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = size;
    c.gpr[5] = 0;
    c.gpr[6] = 0x4152_4348;
    call(c, 0x8027_a3a0, 0x802d_3a28)
}

pub(super) fn open_load_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let buf = c.gpr[3];
    store(m, base.wrapping_add(0x4d4), buf)?;
    c.gpr[4] = buf;
    c.gpr[5] = c.gpr[29];
    c.gpr[3] = base.wrapping_add(12);
    call(c, 0x8026_93f0, 0x802d_3a3c)
}

pub(super) fn open_alloc_strings(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let size = word(m, c.gpr[31].wrapping_add(0x128))?;
    c.gpr[29] = size;
    c.gpr[3] = c.gpr[27];
    c.gpr[6] = c.gpr[30].wrapping_add(17228);
    c.gpr[5] = 0;
    c.gpr[4] = size;
    call(c, 0x8027_a3a0, 0x802d_3a78)
}

pub(super) fn open_load_strings(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[5] = c.gpr[29];
    c.gpr[3] = c.gpr[31].wrapping_add(12);
    call(c, 0x8026_9480, 0x802d_3a88)
}

pub(super) fn open_mem_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let player = word(m, base.wrapping_add(0x4c4))?;
    let arc = word(m, base.wrapping_add(8))?;
    c.gpr[3] = player;
    c.gpr[4] = arc;
    call(c, 0x8027_7cf0, 0x802d_3a94)
}

pub(super) fn open_alloc_player(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let size = c.gpr[3];
    c.gpr[29] = size;
    c.gpr[30] = 0x4150_0000;
    c.gpr[3] = c.gpr[27];
    c.gpr[5] = 0;
    c.gpr[4] = size;
    c.gpr[6] = 0x4150_4c4d;
    call(c, 0x8027_a3a0, 0x802d_3ab0)
}

pub(super) fn open_stream_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let player = word(m, base.wrapping_add(0x4c4))?;
    let arc = word(m, base.wrapping_add(8))?;
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = player;
    c.gpr[4] = arc;
    call(c, 0x8027_7e40, 0x802d_3ac0)
}

pub(super) fn open_alloc_stream(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = word(m, c.gpr[31].wrapping_add(0x4d0))?;
    let tag = c.gpr[30].wrapping_add(19539);
    let size = count.wrapping_mul(c.gpr[3]);
    c.gpr[0] = count;
    c.gpr[6] = tag;
    c.gpr[5] = 0;
    c.gpr[30] = size;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = size;
    call(c, 0x8027_a3a0, 0x802d_3adc)
}

pub(super) fn open_setup_player(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let player = word(m, base.wrapping_add(0x4c4))?;
    let arc = word(m, base.wrapping_add(8))?;
    c.gpr[7] = c.gpr[3];
    c.gpr[3] = player;
    c.gpr[4] = arc;
    c.gpr[5] = c.gpr[28];
    c.gpr[6] = c.gpr[29];
    c.gpr[8] = c.gpr[30];
    call(c, 0x8027_7ab0, 0x802d_3af8)
}

pub(super) fn open_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    m.ram(base.wrapping_add(0x4cc), 4)?;
    let player = word(m, base.wrapping_add(0x4c4))?;
    m.ram(base.wrapping_add(4), 1)?;
    m.write_u32(base.wrapping_add(0x4cc), 1).unwrap();
    m.write_u8(base.wrapping_add(4), 0).unwrap();
    c.gpr[3] = player;
    c.gpr[0] = 0;
    Some(0x802d_3b2c)
}

pub(super) fn load_group_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let state_addr = obj.wrapping_add(0x4cc);
    m.ram(state_addr, 4)?;
    push::<32, 28>(c, m)?;
    let state = word(m, state_addr).unwrap();
    let delta = state.wrapping_sub(2);
    c.gpr[31] = c.gpr[6];
    c.gpr[30] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = obj;
    c.gpr[7] = state;
    c.gpr[0] = delta;
    branch(c, delta.cmp(&1), delta > 1, 0x802d_3ed4, 60)
}

pub(super) fn load_group_default_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let heap = word(m, base.wrapping_add(0x4c8))?;
    let busy = byte(m, base.wrapping_add(4))?;
    c.gpr[30] = heap;
    c.gpr[0] = busy;
    branch(c, (busy as i32).cmp(&0), busy == 0, 0x802d_3ef4, 16)
}

pub(super) fn load_group_is_setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(0x4c4))?;
    call(c, 0x8027_7a90, 0x802d_3efc)
}

pub(super) fn load_group_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[28];
    m.ram(base.wrapping_add(5), 1)?;
    let player = word(m, base.wrapping_add(0x4c4))?;
    m.write_u8(base.wrapping_add(5), 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = player;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = c.gpr[31];
    call(c, 0x8027_9b70, 0x802d_3f28)
}

pub(super) fn load_group_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let flag = c.gpr[28].wrapping_add(5);
    m.ram(flag, 1)?;
    m.ram(sp.wrapping_add(0x10), 16)?;
    m.ram(sp.wrapping_add(0x24), 4)?;
    let v = c.gpr[3];
    let flag_bit = (v.wrapping_neg() | v) >> 31;
    m.write_u8(flag, 0).unwrap();
    let lr = word(m, sp.wrapping_add(0x24)).unwrap();
    c.gpr[31] = word(m, sp.wrapping_add(0x1c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x18)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x14)).unwrap();
    c.gpr[28] = word(m, sp.wrapping_add(0x10)).unwrap();
    c.gpr[4] = 0;
    c.gpr[3] = flag_bit;
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(32);
    Some(lr & !3)
}

pub(super) fn calc_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let busy = byte(m, c.gpr[3].wrapping_add(4))?;
    c.gpr[0] = busy;
    branch(c, (busy as i32).cmp(&0), busy != 0, c.lr & !3, 12)
}

pub(super) fn calc_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(0x4c4))?;
    Some(0x8027_83c0)
}
