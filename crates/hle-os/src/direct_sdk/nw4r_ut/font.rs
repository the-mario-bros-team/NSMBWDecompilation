//! Checked E1 `nw4r::ut` font, static init, DirectPrint and Console blocks (0x8022_b220..0x8023_3e10).
use super::super::transport::finish;
use super::super::wpad::call;
use super::super::{branch, byte, pop, push, put, word, Cpu, Mem};

pub(super) fn nand_lock_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = 0x803e_0000;
    c.gpr[31] = 0x803d_a0dc;
    c.gpr[3] = 0x803d_a0dc;
    call(c, 0x801b_2e60, c.pc + 40)
}

pub(super) fn nand_lock_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let init = byte(m, c.gpr[30].wrapping_sub(0x5f28))?;
    c.gpr[0] = init;
    branch(c, (init as i32).cmp(&0), init != 0, 0x8022_b270, 12)
}

pub(super) fn nand_lock_mark_unlock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[30].wrapping_sub(0x5f28), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_2f40, c.pc + 16)
}

pub(super) fn nand_mutex_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, 0x803d_a0d8, 0)?;
    c.gpr[4] = 0x803e_0000;
    c.gpr[0] = 0;
    c.gpr[3] = 0x803d_a0dc;
    Some(0x801b_2e20)
}

pub(super) fn rom_font_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const SRC: u32 = 0x8034_cda0;
    let obj = c.gpr[3];
    m.ram(obj, 0x1a)?;
    m.ram(SRC, 12)?;
    m.write_u32(obj, 0x8034_ce08).unwrap();
    let w0 = word(m, SRC).unwrap();
    let w1 = word(m, SRC + 4).unwrap();
    m.write_u32(obj.wrapping_add(8), w1).unwrap();
    m.write_u32(obj.wrapping_add(4), w0).unwrap();
    let w2 = word(m, SRC + 8).unwrap();
    m.write_u32(obj.wrapping_add(12), w2).unwrap();
    m.write_u32(obj, 0x8034_cdac).unwrap();
    m.write_u32(obj.wrapping_add(16), 0).unwrap();
    m.write_u16(obj.wrapping_add(24), 63).unwrap();
    m.write_u8(obj.wrapping_add(20), 0).unwrap();
    m.write_u8(obj.wrapping_add(21), 0).unwrap();
    m.write_u8(obj.wrapping_add(22), 0).unwrap();
    c.gpr[0] = 63;
    c.gpr[4] = 0;
    c.gpr[5] = 0x8034_cdac;
    c.gpr[6] = w2;
    c.gpr[7] = SRC;
    Some(c.lr & !3)
}

pub(super) fn rom_font_load_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    let sp = c.gpr[1].wrapping_sub(32);
    let field = obj.wrapping_add(0x10);
    m.ram(sp, 40)?;
    m.ram(field, 4)?;
    push::<32, 29>(c, m)?;
    let loaded = word(m, field).unwrap();
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = obj;
    c.gpr[0] = loaded;
    branch(c, (loaded as i32).cmp(&0), loaded == 0, 0x8022_b5d4, 44)
}

pub(super) fn rom_font_load_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let nonzero = u32::from(c.gpr[31] != 0);
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = nonzero;
    Some(next)
}

pub(super) fn rom_font_buf_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[3] & 0xffff;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8022_b6a4, 8)
}

pub(super) fn rom_font_buf_default(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x0002_0120;
    Some(0x8022_b6c0)
}

pub(super) fn res_font_base_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const SRC: u32 = 0x8034_ce68;
    let obj = c.gpr[3];
    m.ram(obj, 0x1c)?;
    m.ram(SRC, 12)?;
    m.write_u32(obj, 0x8034_ce08).unwrap();
    let w0 = word(m, SRC).unwrap();
    let w1 = word(m, SRC + 4).unwrap();
    m.write_u32(obj.wrapping_add(8), w1).unwrap();
    m.write_u32(obj.wrapping_add(4), w0).unwrap();
    let w2 = word(m, SRC + 8).unwrap();
    m.write_u32(obj.wrapping_add(12), w2).unwrap();
    m.write_u32(obj, 0x8034_ce74).unwrap();
    m.write_u32(obj.wrapping_add(16), 0).unwrap();
    m.write_u32(obj.wrapping_add(20), 0).unwrap();
    m.write_u16(obj.wrapping_add(24), 0).unwrap();
    m.write_u16(obj.wrapping_add(26), 0xffff).unwrap();
    c.gpr[0] = 0xffff;
    c.gpr[4] = 0;
    c.gpr[5] = 0x8034_ce74;
    c.gpr[6] = w2;
    c.gpr[7] = SRC;
    Some(c.lr & !3)
}

pub(super) fn res_font_ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[31];
    let sp = c.gpr[1];
    m.ram(obj, 4)?;
    m.ram(sp, 24)?;
    m.write_u32(obj, 0x8034_ced0).unwrap();
    c.gpr[4] = 0x8034_ced0;
    c.gpr[3] = obj;
    pop::<16, 31>(c, m)
}

pub(super) fn sinit_check_first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(16);
    let flag = c.gpr[13].wrapping_sub(0x4a20);
    m.ram(sp, 24)?;
    m.ram(flag, 1)?;
    push::<16, 32>(c, m)?;
    let v = byte(m, flag).unwrap() as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8023_3150, 24)
}

pub(super) fn register_dtor<const SDA_OFF: u32, const DTOR: u32, const NODE: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[13].wrapping_sub(SDA_OFF);
    c.gpr[4] = DTOR;
    c.gpr[5] = NODE;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn sinit_check_second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[13].wrapping_sub(0x4a20);
    m.ram(base, 2)?;
    m.write_u8(base, 1).unwrap();
    let v = byte(m, base.wrapping_add(1)).unwrap() as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8023_3184, 20)
}

pub(super) fn sinit_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4a1f);
    let lr_slot = c.gpr[1].wrapping_add(0x14);
    m.ram(flag, 1)?;
    m.ram(lr_slot, 4)?;
    m.write_u8(flag, 1).unwrap();
    finish::<16>(c, m)
}

pub(super) fn direct_print_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let flag = c.gpr[13].wrapping_sub(0x4a18);
    m.ram(sp, 32)?;
    m.ram(flag, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x1c), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(0x18), c.gpr[30]).unwrap();
    m.write_u32(sp.wrapping_add(0x14), c.gpr[29]).unwrap();
    let v = word(m, flag).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x8023_3240, 28)
}

pub(super) fn direct_print_init_body(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const BASE: u32 = 0x803d_a120;
    const COLOR: u32 = 0x803d_a130;
    m.ram(BASE, 0x22)?;
    m.write_u16(BASE + 8, 640).unwrap();
    m.write_u32(BASE, 0).unwrap();
    m.write_u16(BASE + 10, 480).unwrap();
    m.write_u16(BASE + 12, 640).unwrap();
    m.write_u32(BASE + 4, 614_400).unwrap();
    for i in 0..4u32 {
        m.write_u8(COLOR + i, 255).unwrap();
    }
    m.write_u16(COLOR + 4, 0xeb00).unwrap();
    m.write_u16(COLOR + 6, 127).unwrap();
    m.write_u16(COLOR + 8, 63).unwrap();
    m.write_u16(COLOR + 10, 31).unwrap();
    m.write_u16(COLOR + 12, 127).unwrap();
    m.write_u16(COLOR + 14, 63).unwrap();
    m.write_u16(COLOR + 16, 31).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = 31;
    c.gpr[4] = 63;
    c.gpr[5] = 127;
    c.gpr[6] = 0xeb00;
    c.gpr[7] = COLOR;
    c.gpr[8] = 0x803e_0000;
    c.gpr[9] = 255;
    c.gpr[10] = 614_400;
    c.gpr[11] = 480;
    c.gpr[12] = BASE;
    c.gpr[29] = 0;
    c.gpr[30] = 0x803e_0000;
    c.gpr[31] = 640;
    Some(c.pc + 128)
}

pub(super) fn direct_print_pop<const STORE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let flag = c.gpr[13].wrapping_sub(0x4a18);
    if STORE {
        m.ram(flag, 4)?;
    }
    m.ram(sp.wrapping_add(0x14), 12)?;
    if STORE {
        m.write_u32(flag, c.gpr[0]).unwrap();
    }
    c.gpr[31] = word(m, sp.wrapping_add(0x1c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x18)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x14)).unwrap();
    c.gpr[1] = sp.wrapping_add(32);
    Some(c.lr & !3)
}

pub(super) fn direct_print_change_xfb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const BASE: u32 = 0x803d_a120;
    m.ram(BASE, 14)?;
    let width = c.gpr[4];
    let height = c.gpr[5];
    let aligned = width.wrapping_add(15) & 0xfff0;
    let size = aligned.wrapping_mul(height & 0xffff) << 1;
    m.write_u32(BASE, c.gpr[3]).unwrap();
    m.write_u16(BASE + 8, width as u16).unwrap();
    m.write_u16(BASE + 10, height as u16).unwrap();
    m.write_u16(BASE + 12, aligned as u16).unwrap();
    m.write_u32(BASE + 4, size).unwrap();
    c.gpr[8] = 0x803e_0000;
    c.gpr[7] = BASE;
    c.gpr[6] = aligned;
    c.gpr[0] = size;
    Some(c.lr & !3)
}

pub(super) fn console_init_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let init = byte(m, c.gpr[13].wrapping_sub(0x4a0c))?;
    c.gpr[0] = init;
    c.gpr[31] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[28] = c.gpr[6];
    c.gpr[29] = c.gpr[7];
    c.gpr[30] = c.gpr[8];
    branch(c, (init as i32).cmp(&0), init != 0, 0x8023_3d5c, 36)
}

pub(super) fn console_init_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4a0c);
    let obj = c.gpr[31];
    m.ram(flag, 1)?;
    m.ram(obj, 0x28)?;
    let buf = obj.wrapping_add(44);
    m.write_u8(flag, 1).unwrap();
    m.write_u32(obj, buf).unwrap();
    m.write_u16(obj.wrapping_add(0x04), c.gpr[26] as u16)
        .unwrap();
    m.write_u16(obj.wrapping_add(0x06), c.gpr[27] as u16)
        .unwrap();
    m.write_u16(obj.wrapping_add(0x08), c.gpr[29] as u16)
        .unwrap();
    m.write_u16(obj.wrapping_add(0x0a), c.gpr[30] as u16)
        .unwrap();
    m.write_u8(obj.wrapping_add(0x22), 0).unwrap();
    m.write_u16(obj.wrapping_add(0x0c), 0).unwrap();
    m.write_u16(obj.wrapping_add(0x0e), 0).unwrap();
    m.write_u16(obj.wrapping_add(0x10), 0).unwrap();
    m.write_u32(obj.wrapping_add(0x14), 0).unwrap();
    m.write_u32(obj.wrapping_add(0x18), 0).unwrap();
    m.write_u16(obj.wrapping_add(0x1c), 30).unwrap();
    m.write_u16(obj.wrapping_add(0x1e), 50).unwrap();
    m.write_u16(obj.wrapping_add(0x20), c.gpr[28] as u16)
        .unwrap();
    m.write_u32(obj.wrapping_add(0x24), 0).unwrap();
    c.gpr[0] = 50;
    c.gpr[3] = 30;
    c.gpr[4] = 0;
    c.gpr[5] = buf;
    call(c, 0x801b_4b30, c.pc + 88)
}

pub(super) fn console_mark_locked(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    Some(0x8023_3ddc)
}

pub(super) fn console_reset_cursor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31].wrapping_add(0x0c);
    m.ram(base, 16)?;
    m.write_u16(base, 0).unwrap();
    m.write_u16(base.wrapping_add(2), 0).unwrap();
    m.write_u16(base.wrapping_add(4), 0).unwrap();
    m.write_u32(base.wrapping_add(8), 0).unwrap();
    m.write_u32(base.wrapping_add(12), 0).unwrap();
    c.gpr[0] = 0;
    call(c, 0x801b_1180, c.pc + 28)
}
