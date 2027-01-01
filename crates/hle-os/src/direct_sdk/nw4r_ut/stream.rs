//! Checked E1 `nw4r::ut` stream, file-position and DVD file stream blocks (0x8022_9360..0x8022_a9b8).
use super::super::wpad::call;
use super::super::{branch, byte, pop, push, put, store, word, Cpu, Mem};
use guest_cpu::XER_CA;
use std::cmp::Ordering;

pub(super) fn set_vtable<const VTABLE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], VTABLE)?;
    c.gpr[4] = VTABLE;
    Some(c.lr & !3)
}

pub(super) fn clear_rtti_root(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x4a70), 0)?;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn pos_clamp_high(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let pos = word(m, base.wrapping_add(4))?;
    let size = word(m, base)?;
    let next = pos.wrapping_add(c.gpr[4]);
    let ge = size >= next;
    let res = u32::from(!ge);
    c.gpr[5] = 0x8000_0000;
    c.gpr[6] = size;
    c.gpr[7] = next;
    c.gpr[0] = res;
    c.xer = if ge { c.xer | XER_CA } else { c.xer & !XER_CA };
    branch(c, (res as i32).cmp(&0), res == 0, c.pc + 44, 40)
}

pub(super) fn pos_clamp_low(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ge = c.gpr[5] >= 0x8000_0000;
    let res = u32::from(!ge);
    c.gpr[6] = 0;
    c.gpr[0] = c.gpr[7];
    c.gpr[4] = res;
    c.xer = if ge { c.xer | XER_CA } else { c.xer & !XER_CA };
    branch(c, (res as i32).cmp(&0), res == 0, c.pc + 32, 28)
}

pub(super) fn pos_store_load(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = c.gpr[7];
    store(m, c.gpr[3].wrapping_add(4), val)?;
    c.gpr[6] = val;
    c.gpr[3] = val;
    Some(c.lr & !3)
}

pub(super) fn pos_zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3].wrapping_add(4), 0)?;
    c.gpr[0] = 0;
    Some(0x8022_9e48)
}

pub(super) fn pos_seek_zero_ret(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&0), v == 0, c.lr & !3, 8)
}

pub(super) fn pos_store_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = c.gpr[7];
    store(m, c.gpr[3].wrapping_add(4), val)?;
    c.gpr[6] = val;
    Some(c.lr & !3)
}

pub(super) fn dvd_ctor_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    m.ram(obj, 0x25)?;
    m.ram(obj.wrapping_add(0x64), 11)?;
    m.write_u8(obj.wrapping_add(0x6c), 0).unwrap();
    m.write_u32(obj, 0x8034_cc40).unwrap();
    for off in [0x08u32, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20] {
        m.write_u32(obj.wrapping_add(off), 0).unwrap();
    }
    for off in [0x04u32, 0x24, 0x6d, 0x6e] {
        m.write_u8(obj.wrapping_add(off), 0).unwrap();
    }
    m.write_u32(obj.wrapping_add(0x64), obj).unwrap();
    m.write_u32(obj.wrapping_add(0x68), 2).unwrap();
    c.gpr[0] = 2;
    c.gpr[6] = 0x8034_cc40;
    c.gpr[7] = 0;
    c.gpr[22] = c.gpr[4];
    c.gpr[30] = obj;
    c.gpr[31] = c.gpr[5];
    Some(0x8022_a064)
}

pub(super) fn dvd_ctor_copy_info(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[22];
    let dst = c.gpr[30];
    m.ram(src, 0x3c)?;
    m.ram(dst.wrapping_add(0x28), 0x38)?;
    let mut vals = [0u32; 15];
    for (i, slot) in vals.iter_mut().enumerate() {
        *slot = word(m, src.wrapping_add((i as u32) * 4)).unwrap();
    }
    for (i, &val) in vals[..14].iter().enumerate() {
        m.write_u32(dst.wrapping_add(0x28 + (i as u32) * 4), val)
            .unwrap();
    }
    c.gpr[23] = vals[0];
    c.gpr[24] = vals[1];
    c.gpr[25] = vals[2];
    c.gpr[26] = vals[3];
    c.gpr[27] = vals[4];
    c.gpr[28] = vals[5];
    c.gpr[29] = vals[6];
    c.gpr[12] = vals[7];
    c.gpr[11] = vals[8];
    c.gpr[10] = vals[9];
    c.gpr[9] = vals[10];
    c.gpr[8] = vals[11];
    c.gpr[7] = vals[12];
    c.gpr[6] = vals[13];
    c.gpr[0] = vals[14];
    c.gpr[3] = dst.wrapping_add(20);
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    Some(c.pc + 128)
}

pub(super) fn dvd_ctor_seek(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[30];
    let a = obj.wrapping_add(0x60);
    let b = obj.wrapping_add(0x14);
    m.ram(a, 4)?;
    m.ram(b, 4)?;
    m.write_u32(a, c.gpr[0]).unwrap();
    m.write_u32(b, c.gpr[6]).unwrap();
    call(c, 0x8022_9e20, c.pc + 12)
}

pub(super) fn dvd_ctor_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[30];
    let a = obj.wrapping_add(0x6d);
    let b = obj.wrapping_add(4);
    m.ram(a, 2)?;
    m.ram(b, 1)?;
    m.write_u8(a, 0).unwrap();
    m.write_u8(obj.wrapping_add(0x6e), c.gpr[31] as u8).unwrap();
    m.write_u8(b, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    c.gpr[3] = obj;
    call(c, 0x802d_cdac, c.pc + 32)
}

pub(super) fn dvd_close_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let sp = c.gpr[1].wrapping_sub(16);
    let flag = obj.wrapping_add(0x6e);
    m.ram(sp, 24)?;
    m.ram(flag, 1)?;
    push::<16, 31>(c, m)?;
    let v = byte(m, flag).unwrap();
    c.gpr[31] = obj;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8022_a1dc, 32)
}

pub(super) fn dvd_read_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let sp = c.gpr[1].wrapping_sub(16);
    let pos_base = obj.wrapping_add(0x14);
    m.ram(sp, 24)?;
    m.ram(pos_base, 8)?;
    push::<16, 30>(c, m)?;
    let cur = word(m, obj.wrapping_add(0x18)).unwrap();
    let size = word(m, pos_base).unwrap();
    let end = cur.wrapping_add(c.gpr[5]).wrapping_add(31) & !31;
    let lim = size.wrapping_add(31) & !31;
    c.gpr[30] = obj;
    c.gpr[6] = cur;
    c.gpr[8] = size;
    c.gpr[7] = end;
    c.gpr[0] = lim;
    branch(c, end.cmp(&lim), end <= lim, 0x8022_a238, 60)
}

pub(super) fn dvd_read_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let prio = word(m, obj.wrapping_add(0x68))?;
    c.gpr[7] = prio;
    c.gpr[3] = obj.wrapping_add(40);
    call(c, 0x801c_ab20, c.pc + 12)
}

pub(super) fn dvd_read_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let res = c.gpr[3];
    c.gpr[31] = res;
    let v = res as i32;
    branch(c, v.cmp(&0), v <= 0, 0x8022_a25c, 12)
}

pub(super) fn dvd_read_advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[30].wrapping_add(20);
    call(c, 0x8022_9d60, c.pc + 12)
}

pub(super) fn dvd_seek(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(20);
    Some(0x8022_9e20)
}

pub(super) fn ret_one(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn locked_ctor_vtable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[30];
    let flag = obj.wrapping_add(0x6f);
    m.ram(obj, 4)?;
    m.ram(flag, 1)?;
    m.write_u32(obj, 0x8034_cca8).unwrap();
    m.write_u8(flag, 0).unwrap();
    c.gpr[3] = 0x8034_cca8;
    c.gpr[0] = 0;
    call(c, 0x801b_1140, c.pc + 24)
}

pub(super) fn locked_ctor_init_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let init = byte(m, c.gpr[13].wrapping_sub(0x4a48))?;
    c.gpr[0] = init;
    c.gpr[31] = c.gpr[3];
    branch(c, (init as i32).cmp(&0), init != 0, 0x8022_a680, 16)
}

pub(super) fn locked_ctor_mark_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[13].wrapping_sub(0x4a48), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn locked_close_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[31].wrapping_add(0x6f);
    let sp = c.gpr[1];
    m.ram(flag, 1)?;
    m.ram(sp, 24)?;
    m.write_u8(flag, 0).unwrap();
    pop::<16, 31>(c, m)
}

pub(super) fn locked_read_disable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    call(c, 0x801b_1140, c.pc + 16)
}

pub(super) fn locked_read_loop_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = 0x803e_0000;
    Some(0x8022_a7a4)
}

pub(super) fn locked_read_trylock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_sub(0x5f40);
    call(c, 0x801b_3080, c.pc + 8)
}

pub(super) fn locked_read_acquired(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    branch(c, Ordering::Greater, true, 0x8022_a7d0, 12)
}

pub(super) fn locked_read_dispatch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[29];
    call(c, 0x8022_a1f0, c.pc + 16)
}

pub(super) fn locked_read_save_disable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 8)
}

pub(super) fn locked_read_unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x803e_0000;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 0x803d_a0c0;
    call(c, 0x801b_2f40, c.pc + 16)
}

pub(super) fn locked_read_leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 12)
}

pub(super) fn locked_rtti_ptr(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[13].wrapping_sub(0x4a58);
    Some(c.lr & !3)
}
