//! Checked E1 EGG::ArcPlayer constructor, heap binding and openArchive blocks.
use super::super::transport::finish;
use super::super::wpad::call;
use super::super::{branch, push, store, word, Cpu, Mem};

pub(super) fn ctor_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let this = c.gpr[3];
    m.ram(this, 12)?;
    m.write_u32(this, 0x8035_0538).unwrap();
    m.write_u8(this.wrapping_add(4), 0).unwrap();
    m.write_u8(this.wrapping_add(5), 0).unwrap();
    m.write_u8(this.wrapping_add(6), 1).unwrap();
    m.write_u32(this.wrapping_add(8), 0).unwrap();
    c.gpr[6] = 0x8035_0538;
    c.gpr[27] = this;
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = 0;
    c.gpr[31] = 1;
    c.gpr[3] = this.wrapping_add(12);
    call(c, 0x8026_8ff0, c.pc + 56)
}

pub(super) fn ctor_member<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[27].wrapping_add(OFF);
    call(c, TARGET, c.pc + 8)
}

pub(super) fn ctor_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[27].wrapping_add(0x4c4);
    m.ram(base, 16)?;
    m.write_u32(base, c.gpr[28]).unwrap();
    m.write_u32(base.wrapping_add(4), c.gpr[29]).unwrap();
    m.write_u32(base.wrapping_add(8), c.gpr[30]).unwrap();
    m.write_u32(base.wrapping_add(12), c.gpr[31]).unwrap();
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = c.gpr[27];
    call(c, 0x802d_cdc0, c.pc + 28)
}

pub(super) fn set_heap_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[3].wrapping_add(8))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x802d_3938, 12)
}

pub(super) fn set_heap_store(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(0x4d0), c.gpr[4])?;
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn open_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[0] = 0;
    let v = c.gpr[6] as i32;
    branch(c, v.cmp(&1), v == 1, 0x802d_3964, 24)
}

pub(super) fn open_vcall(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let vtbl = word(m, c.gpr[3])?;
    let target = word(m, vtbl.wrapping_add(0x10))?;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 16)
}

pub(super) fn open_save_res(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[3];
    Some(0x802d_3990)
}

pub(super) fn open_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[0];
    let next = finish::<16>(c, m)?;
    c.gpr[3] = v;
    Some(next)
}
