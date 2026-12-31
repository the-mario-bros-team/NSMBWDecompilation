//! Sound playback state queries, handle helpers and countdown blocks.
use super::super::wpad::call;
use super::super::{branch, byte, push, put, store, word, Cpu, Mem};
use super::{compare_field, word_after};
use guest_cpu::XER_CA;

pub(super) fn timer_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x91c);
    m.ram(addr, 4)?;
    push::<16, 31>(c, m)?;
    let obj = c.gpr[3];
    let v = word(m, addr).unwrap();
    c.gpr[31] = obj;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), (v as i32) < 0, 0x8019_574c, 32)
}

pub(super) fn pause_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x8f4);
    m.ram(addr, 1)?;
    push::<16, 30>(c, m)?;
    let obj = c.gpr[3];
    let v = byte(m, addr).unwrap();
    c.gpr[30] = obj;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_5a00, 36)
}

pub(super) fn pause_handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[3].wrapping_add(0x910))?;
    c.gpr[3] = v;
    c.gpr[31] = 0;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_59e0, 16)
}

pub(super) fn pause_vcall(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let vtbl = word(m, c.gpr[3])?;
    let target = word(m, vtbl.wrapping_add(0x14))?;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, 0x8019_59d4)
}

pub(super) fn push_cr1_eq<
    const SIZE: u32,
    const FIRST: usize,
    const SAVE_REG: usize,
    const OFF: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(OFF);
    m.ram(addr, 4)?;
    push::<SIZE, FIRST>(c, m)?;
    let obj = c.gpr[3];
    let v = word(m, addr).unwrap();
    c.gpr[SAVE_REG] = obj;
    c.gpr[4] = v;
    compare_field::<1>(c, (v as i32).cmp(&0));
    let len = (32 - FIRST as u32 + 7) * 4;
    Some(if v == 0 { TARGET } else { c.pc + len })
}

pub(super) fn handle_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 31>(c, m)?;
    let obj = c.gpr[3];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = obj.wrapping_add(2320);
    call(c, 0x8027_fc50, 0x8019_6430)
}

pub(super) fn handle_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = word(m, c.gpr[1].wrapping_add(8))?;
    let v = byte(m, ptr.wrapping_add(0x219))?;
    c.gpr[3] = ptr;
    c.gpr[31] = v;
    Some(0x8019_644c)
}

pub(super) fn handle_store_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31].wrapping_add(0x96c);
    let sp = c.gpr[1];
    m.ram(dst, 1)?;
    m.ram(sp.wrapping_add(12), 4)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u8(dst, c.gpr[3] as u8).unwrap();
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    let saved = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(saved & !3)
}

pub(super) fn countdown_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x950);
    let old = word(m, addr)?;
    let (v, carry) = old.overflowing_add(u32::MAX);
    store(m, addr, v)?;
    c.gpr[0] = v;
    c.xer = (c.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    branch(c, (v as i32).cmp(&0), v != 0, c.lr & !3, 16)
}

pub(super) fn read_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[3].wrapping_add(0x93c))?;
    Some(c.lr & !3)
}

pub(super) fn scene_id_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    m.ram(sp, 40)?;
    let t = top.to_be_bytes();
    let lr = c.lr.to_be_bytes();
    let r31 = c.gpr[31].to_be_bytes();
    let writes = [
        (sp, &t[..]),
        (top.wrapping_add(4), &lr[..]),
        (top.wrapping_sub(4), &r31[..]),
    ];
    let ptr = word_after(m, c.gpr[13].wrapping_sub(0x51d0), &writes)?;
    m.ram(ptr.wrapping_add(0x10), 4)?;
    push::<32, 31>(c, m)?;
    let v = word(m, ptr.wrapping_add(0x10)).unwrap();
    c.gpr[5] = c.gpr[3];
    c.gpr[4] = ptr;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&23), (v as i32) != 23, 0x8019_69e0, 36)
}

pub(super) fn clear_flag_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[3].wrapping_add(0x941), 0)?;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn mode_flag_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[3].wrapping_add(0x942))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, c.lr & !3, 12)
}

pub(super) fn thunk_base(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_sub(248);
    Some(0x802d_65b0)
}
