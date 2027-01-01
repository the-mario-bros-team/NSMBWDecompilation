//! EXI interrupt helper, `EXIImm` and `EXIDma` blocks (`0x801b_8a30..0x801b_8f48`).

use super::*;

const ECB: u32 = 0x8038_f710;
const EXI_BASE: u32 = 0xcd00_0000;

pub(super) fn intr_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = c.gpr[4];
    let ch = c.gpr[3] as i32;
    push::<16, 31>(c, m)?;
    c.gpr[31] = cb;
    c.gpr[5] = ECB;
    branch(c, ch.cmp(&0), ch == 0, 0x801b_8a68, 36)
}

pub(super) fn check_r4_word(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[4])?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x801b_8a80, 12)
}

pub(super) fn check_ecb2_word(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[5].wrapping_add(0x80))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801b_8a8c, 12)
}

pub(super) fn mask_exi_irq(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x0041_0000;
    call(c, 0x801b_1510, c.pc + 8)
}

pub(super) fn xfer_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ch = c.gpr[3];
    let off = ch << 6;
    c.gpr[26] = ch;
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    c.gpr[25] = c.gpr[7];
    c.gpr[0] = off;
    c.gpr[3] = ECB;
    c.gpr[31] = ECB.wrapping_add(off);
    call(c, 0x801b_1140, c.pc + 40)
}

pub(super) fn store_cb_check_zero(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = c.gpr[25];
    store(m, c.gpr[31].wrapping_add(4), cb)?;
    branch(c, (cb as i32).cmp(&0), cb == 0, c.pc + 0x3c, 12)
}

pub(super) fn imm_mark_busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[31].wrapping_add(0xc);
    let state = word(m, addr)? | 2;
    store(m, addr, state)?;
    c.gpr[0] = state;
    let mode = c.gpr[29] as i32;
    branch(c, mode.cmp(&0), mode == 0, 0x801b_8d38, 20)
}

pub(super) fn imm_pack_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    c.gpr[4] = 0;
    let len = c.gpr[28] as i32;
    compare_field(c, 1, len.cmp(&0));
    Some(if len <= 0 { 0x801b_8d28 } else { c.pc + 16 })
}

pub(super) fn imm_check_len8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[28] as i32;
    c.gpr[6] = c.gpr[28].wrapping_sub(8);
    branch(c, len.cmp(&8), len <= 8, 0x801b_8cf4, 12)
}

pub(super) fn imm_pack_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[4];
    let len = c.gpr[28];
    let rem = len.wrapping_sub(i);
    c.gpr[6] = c.gpr[27].wrapping_add(i);
    c.gpr[3] = rem;
    c.ctr = rem;
    branch(
        c,
        (i as i32).cmp(&(len as i32)),
        (i as i32) >= (len as i32),
        0x801b_8d28,
        20,
    )
}

pub(super) fn imm_pack_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let b = byte(m, c.gpr[6])?;
    let i = c.gpr[4];
    let sh = subfic(c, i, 3) << 3;
    let shifted = slw(b, sh);
    c.gpr[5] = b;
    c.gpr[3] = shifted;
    c.gpr[0] |= shifted;
    c.gpr[6] = c.gpr[6].wrapping_add(1);
    c.gpr[4] = i.wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_8d08 } else { c.pc + 32 })
}

pub(super) fn imm_start<const WRITE_DATA: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch_off = (c.gpr[26] as i32).wrapping_mul(20) as u32;
    let base = EXI_BASE.wrapping_add(ch_off);
    let data_reg = base.wrapping_add(0x6810);
    let cr_reg = base.wrapping_add(0x680c);
    let buf_slot = c.gpr[31].wrapping_add(0x14);
    let len_slot = c.gpr[31].wrapping_add(0x10);
    if !is_exi_mmio(cr_reg) || (WRITE_DATA && !is_exi_mmio(data_reg)) {
        return None;
    }
    m.ram(buf_slot, 4)?;
    m.ram(len_slot, 4)?;

    if WRITE_DATA {
        m.write_u32(data_reg, c.gpr[0]).ok()?;
    }
    m.write_u32(buf_slot, c.gpr[27]).unwrap();
    let mode = c.gpr[29];
    let r3_tmp = mode.wrapping_sub(1);
    let r0_tmp = subfic(c, mode, 1);
    let mask = srawi31(c, r3_tmp | r0_tmp);
    m.write_u32(len_slot, c.gpr[28] & mask).unwrap();

    let cr_val = ((mode << 2) | 1) | (c.gpr[28].wrapping_sub(1) << 4);
    m.write_u32(cr_reg, cr_val).ok()?;
    c.gpr[0] = ch_off;
    c.gpr[4] = cr_val;
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + if WRITE_DATA { 88 } else { 72 })
}

pub(super) fn dma_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state_addr = c.gpr[31].wrapping_add(0xc);
    let ch_off = (c.gpr[26] as i32).wrapping_mul(20) as u32;
    let base = EXI_BASE.wrapping_add(ch_off);
    let mar_reg = base.wrapping_add(0x6804);
    let len_reg = base.wrapping_add(0x6808);
    let cr_reg = base.wrapping_add(0x680c);
    let state = word(m, state_addr)? | 1;
    if !is_exi_mmio(mar_reg) || !is_exi_mmio(len_reg) || !is_exi_mmio(cr_reg) {
        return None;
    }

    m.write_u32(state_addr, state).unwrap();
    let mar = c.gpr[27] & !0x1f;
    let cr_val = (c.gpr[29] << 2) | 3;
    m.write_u32(mar_reg, mar).ok()?;
    m.write_u32(len_reg, c.gpr[28]).ok()?;
    m.write_u32(cr_reg, cr_val).ok()?;
    c.gpr[4] = mar;
    c.gpr[0] = cr_val;
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 56)
}
