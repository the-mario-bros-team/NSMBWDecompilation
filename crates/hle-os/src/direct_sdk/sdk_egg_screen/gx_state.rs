//! Checked E1 EGG::StateGX TEV, PE, cached pixel and EFB clear blocks.
use super::super::gx_transform::{available, single};
use super::super::wpad::call;
use super::super::{branch, byte, pop, push, store, word, Cpu, Mem};

const GX_CACHE: u32 = 0x8042_48c0;

pub(super) fn tev_direct<const INIT: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if INIT {
        c.gpr[31] = 0;
    }
    c.gpr[3] = c.gpr[31];
    call(c, 0x801c_8130, c.pc + if INIT { 12 } else { 8 })
}

pub(super) fn tev_order(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 255;
    c.gpr[5] = 255;
    c.gpr[6] = 255;
    call(c, 0x801c_8790, c.pc + 20)
}

pub(super) fn tev_color_in(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 15;
    c.gpr[5] = 15;
    c.gpr[6] = 15;
    c.gpr[7] = 15;
    call(c, 0x801c_82f0, c.pc + 24)
}

pub(super) fn tev_op<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 1;
    c.gpr[8] = 0;
    call(c, TARGET, c.pc + 28)
}

pub(super) fn tev_alpha_in(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 7;
    c.gpr[5] = 7;
    c.gpr[6] = 7;
    c.gpr[7] = 7;
    call(c, 0x801c_8330, c.pc + 24)
}

pub(super) fn tev_swap_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x801c_8600, c.pc + 16)
}

pub(super) fn tev_kcolor_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = word(m, c.gpr[2].wrapping_sub(0x3ac0))?;
    let slot = c.gpr[1].wrapping_add(12);
    store(m, slot, val)?;
    c.gpr[31] = val;
    c.gpr[30] = 0;
    c.gpr[3] = 0;
    c.gpr[4] = slot;
    call(c, 0x801c_8500, c.pc + 24)
}

pub(super) fn tev_color_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(8);
    store(m, slot, c.gpr[31])?;
    c.gpr[30] = 0;
    c.gpr[3] = 0;
    c.gpr[4] = slot;
    call(c, 0x801c_8430, c.pc + 20)
}

pub(super) fn tev_color_slot<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(OFF);
    store(m, slot, c.gpr[31])?;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = slot;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn reset_pe_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    c.gpr[3] = 1;
    c.gpr[4] = 4;
    c.gpr[5] = 5;
    c.gpr[6] = 5;
    call(c, 0x801c_8dc0, c.pc + 32)
}

pub(super) fn reset_pe_fog(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let r2 = c.gpr[2];
    let slot = c.gpr[1].wrapping_add(8);
    m.ram(r2.wrapping_sub(0x3ac0), 16)?;
    m.ram(slot, 4)?;
    let f2 = single(word(m, r2.wrapping_sub(0x3ab8)).unwrap());
    let r0 = word(m, r2.wrapping_sub(0x3ac0)).unwrap();
    m.write_u32(slot, r0).unwrap();
    let f1 = single(word(m, r2.wrapping_sub(0x3abc)).unwrap());
    let f3 = single(word(m, r2.wrapping_sub(0x3ab4)).unwrap());
    c.fpr[1] = [f1, f1];
    c.fpr[2] = [f2, f2];
    c.fpr[3] = [f3, f3];
    c.fpr[4][0] = f2;
    c.gpr[0] = r0;
    c.gpr[3] = 0;
    c.gpr[4] = slot;
    call(c, 0x801c_8920, c.pc + 36)
}

pub(super) fn pixel_fmt_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_fmt = c.gpr[13].wrapping_sub(0x473c);
    m.ram(a_fmt, 4)?;
    push::<32, 29>(c, m)?;
    let r0 = word(m, a_fmt).unwrap();
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    c.gpr[0] = r0;
    branch(
        c,
        (c.gpr[3] as i32).cmp(&(r0 as i32)),
        c.gpr[3] != r0,
        0x802d_2ec8,
        44,
    )
}

pub(super) fn pixel_fmt_check_z(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, c.gpr[13].wrapping_sub(0x4738))?;
    c.gpr[0] = r0;
    branch(
        c,
        (c.gpr[4] as i32).cmp(&(r0 as i32)),
        c.gpr[4] == r0,
        0x802d_2ef4,
        12,
    )
}

pub(super) fn pixel_fmt_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    call(c, 0x801c_8ee0, c.pc + 12)
}

pub(super) fn pixel_fmt_color(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, GX_CACHE + 0xc)?;
    c.gpr[31] = GX_CACHE;
    c.gpr[3] = v;
    call(c, 0x801c_8e10, c.pc + 16)
}

pub(super) fn pixel_fmt_alpha(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[31].wrapping_add(0xd))?;
    c.gpr[3] = v;
    call(c, 0x801c_8e40, c.pc + 8)
}

pub(super) fn pixel_fmt_commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_fmt = c.gpr[13].wrapping_sub(0x473c);
    m.ram(a_fmt, 8)?;
    m.ram(c.gpr[1], 40)?;
    m.write_u32(a_fmt, c.gpr[29]).unwrap();
    m.write_u32(a_fmt.wrapping_add(4), c.gpr[30]).unwrap();
    pop::<32, 29>(c, m)
}

pub(super) fn cached_flag_enter<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    m.ram(GX_CACHE + OFF, 1)?;
    push::<32, 29>(c, m)?;
    let prev = byte(m, GX_CACHE + OFF).unwrap();
    let arg = c.gpr[3];
    c.gpr[31] = GX_CACHE;
    c.gpr[30] = prev;
    c.gpr[29] = arg;
    c.gpr[3] = arg & 0xff;
    call(c, TARGET, c.pc + 48)
}

pub(super) fn cached_flag_leave<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31].wrapping_add(OFF);
    m.ram(dst, 1)?;
    m.ram(c.gpr[1], 40)?;
    let ret = c.gpr[30];
    m.write_u8(dst, c.gpr[29] as u8).unwrap();
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = ret;
    Some(next)
}

pub(super) fn cached_dst_alpha_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    let arg = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = arg;
    c.gpr[3] = arg & 0xff;
    call(c, 0x801c_8fc0, c.pc + 36)
}

pub(super) fn cached_dst_alpha_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(GX_CACHE + 0xf, 2)?;
    m.ram(c.gpr[1], 24)?;
    m.write_u8(GX_CACHE + 0xf, c.gpr[30] as u8).unwrap();
    m.write_u8(GX_CACHE + 0x10, c.gpr[31] as u8).unwrap();
    c.gpr[3] = GX_CACHE;
    pop::<16, 30>(c, m)
}

pub(super) fn reset_efb_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, 0x802c_0240, c.pc + 24)
}

pub(super) fn reset_efb_commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r6 = c.gpr[13].wrapping_sub(0x4734);
    let r31 = c.gpr[31];
    m.ram(r6, 4)?;
    m.ram(r31.wrapping_add(0xa), 4)?;
    m.ram(r31.wrapping_add(0x18), 5)?;
    m.ram(c.gpr[1], 24)?;

    let b0 = byte(m, r6).unwrap();
    m.write_u8(r31.wrapping_add(0x19), b0 as u8).unwrap();
    let flags = byte(m, r31.wrapping_add(0x18)).unwrap() | 0x10;
    let b1 = byte(m, r6.wrapping_add(1)).unwrap();
    m.write_u8(r31.wrapping_add(0x1a), b1 as u8).unwrap();
    let b2 = byte(m, r6.wrapping_add(2)).unwrap();
    m.write_u8(r31.wrapping_add(0x1b), b2 as u8).unwrap();
    let b3 = byte(m, r6.wrapping_add(3)).unwrap();
    m.write_u8(r31.wrapping_add(0x1c), b3 as u8).unwrap();
    m.write_u8(r31.wrapping_add(0xa), 0).unwrap();
    m.write_u8(r31.wrapping_add(0xb), 0).unwrap();
    m.write_u8(r31.wrapping_add(0xc), 1).unwrap();
    m.write_u8(r31.wrapping_add(0xd), 1).unwrap();
    m.write_u8(r31.wrapping_add(0x18), flags as u8).unwrap();

    c.gpr[6] = r6;
    c.gpr[5] = b3;
    c.gpr[4] = 0;
    c.gpr[3] = 1;
    pop::<16, 31>(c, m)
}
