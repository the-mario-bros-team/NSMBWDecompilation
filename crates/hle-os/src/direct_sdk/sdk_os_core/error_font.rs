//! Error handler registration, boot info check and font encoding (`0x801a_d610..0x801b_00ec`).

use super::*;

const ERROR_TABLE: u32 = 0x8038_e590;

pub(super) fn set_error_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    call(c, 0x801b_1140, c.pc + 40)
}

pub(super) fn set_error_swap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let key = c.gpr[29];
    let off = (key & 0xffff) << 2;
    let slot = ERROR_TABLE.wrapping_add(off);
    let old = word(m, slot)?;
    store(m, slot, c.gpr[28])?;
    c.gpr[4] = ERROR_TABLE;
    c.gpr[0] = off;
    c.gpr[30] = old;
    c.gpr[29] = c.gpr[3];
    branch(c, key.cmp(&16), key != 16, 0x801a_d870, 32)
}

pub(super) fn set_error_enable_fp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] |= 0x2000;
    call(c, 0x801a_9b30, c.pc + 12)
}

pub(super) fn set_error_check_handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let handler = c.gpr[28] as i32;
    branch(c, handler.cmp(&0), handler == 0, 0x801a_d80c, 8)
}

pub(super) fn clear_fp_exc_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = word(m, 0x8000_00dc)?;
    c.gpr[6] = head;
    c.gpr[4] = 0x6005_f8ff;
    c.gpr[5] = 0xffff_f6ff;
    Some(0x801a_d844)
}

pub(super) fn clear_fp_exc_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[6];
    let msr_addr = node.wrapping_add(0x19c);
    let fpscr_addr = node.wrapping_add(0x194);
    let next_addr = node.wrapping_add(0x2fc);
    m.ram(msr_addr, 4)?;
    m.ram(fpscr_addr, 4)?;
    m.ram(next_addr, 4)?;
    let msr = word(m, msr_addr).unwrap() & c.gpr[5];
    m.write_u32(msr_addr, msr).unwrap();
    let fpscr = word(m, fpscr_addr).unwrap() & 0xffff_ff07 & c.gpr[4];
    m.write_u32(fpscr_addr, fpscr).unwrap();
    let next = word(m, next_addr).unwrap();
    c.gpr[0] = fpscr;
    c.gpr[6] = next;
    branch(c, (next as i32).cmp(&0), next != 0, 0x801a_d824, 40)
}

pub(super) fn clear_fp_exc_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let node = c.gpr[6] as i32;
    branch(c, node.cmp(&0), node != 0, 0x801a_d824, 8)
}

pub(super) fn clear_fp_exc_fpscr(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let masked = c.gpr[3] & 0xffff_ff07;
    c.gpr[4] = masked;
    c.gpr[31] &= 0xffff_f6ff;
    c.gpr[0] = 0x6005_f8ff;
    c.gpr[3] = masked & 0x6005_f8ff;
    call(c, 0x801a_9c40, c.pc + 28)
}

pub(super) fn set_error_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ret = c.gpr[30];
    let next = pop::<32, 28>(c, m)?;
    c.gpr[3] = ret;
    Some(next)
}

pub(super) fn boot_info_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let info = word(m, 0x8000_30f0)?;
    c.gpr[5] = 0x8000_0000;
    c.gpr[4] = info;
    branch(
        c,
        info.cmp(&0x8000_0000),
        info < 0x8000_0000,
        0x801a_e0b8,
        16,
    )
}

pub(super) fn zero_word_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[3], 0)?;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn font_encode_cached(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let enc = u32::from(half(m, c.gpr[13].wrapping_sub(0x6158))?);
    c.gpr[3] = enc;
    branch(c, enc.cmp(&0xffff), enc != 0xffff, c.lr & !3, 12)
}

pub(super) fn font_encode_region(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = word(m, 0x8000_00cc)?;
    c.gpr[3] = 0x8000_0000;
    c.gpr[0] = kind;
    branch(c, (kind as i32).cmp(&0), kind != 0, 0x801b_00d0, 16)
}

pub(super) fn font_encode_vi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[13].wrapping_sub(0x6158);
    // Validate the destination RAM halfword before reading the VI register.
    m.ram(slot, 2)?;
    let enc = (u32::from(m.read_u16(0xcc00_206e).ok()?) >> 1) & 1;
    m.write_u16(slot, enc as u16).unwrap();
    c.gpr[3] = 0xcc00_0000;
    c.gpr[0] = enc;
    Some(0x801b_00d8)
}

pub(super) fn font_encode_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const TABLE: u32 = 0x801b_05a0;
    store(m, c.gpr[13].wrapping_sub(0x4fc8), TABLE)?;
    c.gpr[3] = c.gpr[0] & 0xffff;
    c.gpr[4] = TABLE;
    Some(c.lr & !3)
}
