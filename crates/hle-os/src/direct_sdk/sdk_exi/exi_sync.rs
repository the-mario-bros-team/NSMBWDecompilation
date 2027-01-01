//! `EXISync`, `EXIProbe` and `EXISelect` blocks (`0x801b_8f50..0x801b_96ec`).

use super::*;

const ECB: u32 = 0x8038_f710;
const EXI_BASE: u32 = 0xcd00_0000;

pub(super) fn sync_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = c.gpr[3];
    push::<32, 28>(c, m)?;
    let ch_off = (ch as i32).wrapping_mul(20) as u32;
    c.gpr[4] = ECB;
    c.gpr[31] = ECB.wrapping_add(ch << 6);
    c.gpr[29] = 0;
    c.gpr[30] = ch_off;
    c.gpr[0] = EXI_BASE;
    c.gpr[3] = EXI_BASE.wrapping_add(ch_off);
    Some(0x801b_919c)
}

pub(super) fn sync_poll_cr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x680c);
    if m.ram(addr, 4).is_none() && !is_exi_mmio(addr) {
        return None;
    }
    let bit = m.read_u32(addr).ok()? & 1;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801b_919c, 12)
}

pub(super) fn sync_check_len(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = word(m, c.gpr[31].wrapping_add(0x10))?;
    c.gpr[5] = len;
    compare_field(c, 1, (len as i32).cmp(&0));
    Some(if len == 0 { 0x801b_9100 } else { c.pc + 12 })
}

pub(super) fn sync_read_data(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buf = word(m, c.gpr[31].wrapping_add(0x14))?;
    let data_addr = EXI_BASE.wrapping_add(c.gpr[30]).wrapping_add(0x6810);
    if m.ram(data_addr, 4).is_none() && !is_exi_mmio(data_addr) {
        return None;
    }
    let data = m.read_u32(data_addr).ok()?;
    c.gpr[4] = buf;
    c.gpr[0] = data;
    c.gpr[3] = 0;
    Some(if !c.cr_bit(5) { 0x801b_9100 } else { c.pc + 24 })
}

pub(super) fn sync_check_len8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[5] as i32;
    c.gpr[7] = c.gpr[5].wrapping_sub(8);
    branch(c, len.cmp(&8), len <= 8, 0x801b_90d4, 12)
}

pub(super) fn sync_unpack_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[3];
    let len = c.gpr[5];
    let count = len.wrapping_sub(i);
    c.gpr[6] = count;
    c.ctr = count;
    branch(
        c,
        (i as i32).cmp(&(len as i32)),
        (i as i32) >= (len as i32),
        0x801b_9100,
        16,
    )
}

pub(super) fn sync_unpack_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[4];
    m.ram(dst, 1)?;
    let i = c.gpr[3];
    let sh = subfic(c, i, 3) << 3;
    let val = srw(c.gpr[0], sh);
    m.write_u8(dst, val as u8).unwrap();
    c.gpr[5] = val;
    c.gpr[4] = dst.wrapping_add(1);
    c.gpr[3] = i.wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_90e4 } else { c.pc + 28 })
}

pub(super) fn sync_clear_busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[31].wrapping_add(0xc);
    let state = word(m, addr)? & !3;
    store(m, addr, state)?;
    c.gpr[0] = state;
    call(c, 0x801a_b1b0, c.pc + 16)
}

pub(super) fn sync_restore_ok(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 1;
    c.gpr[3] = c.gpr[28];
    call(c, 0x801b_1180, c.pc + 12)
}

pub(super) fn probe_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch = c.gpr[3];
    push::<32, 28>(c, m)?;
    let off = ch << 6;
    c.gpr[28] = ch;
    c.gpr[0] = off;
    c.gpr[4] = ECB;
    c.gpr[31] = ECB.wrapping_add(off);
    branch(c, (ch as i32).cmp(&2), ch != 2, 0x801b_92a0, 56)
}

pub(super) fn probe_disable_irq(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = 1;
    call(c, 0x801b_1140, c.pc + 8)
}

pub(super) fn probe_read_cpr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ch_off = (c.gpr[28] as i32).wrapping_mul(20) as u32;
    let base = EXI_BASE.wrapping_add(ch_off);
    let cpr_addr = base.wrapping_add(0x6800);
    let state = word(m, c.gpr[31].wrapping_add(0xc))?;
    if !is_exi_mmio(cpr_addr) {
        return None;
    }
    let cpr = m.read_u32(cpr_addr).ok()?;
    let bit = state & 8;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = base;
    c.gpr[5] = cpr;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801b_9388, 32)
}

pub(super) fn test_r5_bit<const MASK: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let bit = c.gpr[5] & MASK;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, TARGET, 8)
}

pub(super) fn probe_clear_id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let id_slot = c.gpr[31].wrapping_add(0x20);
    let base = 0x8000_0000u32.wrapping_add(c.gpr[28] << 2);
    let low_slot = base.wrapping_add(0x30c0);
    m.ram(id_slot, 4)?;
    m.ram(low_slot, 4)?;
    m.write_u32(id_slot, 0).unwrap();
    m.write_u32(low_slot, 0).unwrap();
    c.gpr[4] = 0;
    c.gpr[0] = 0x8000_0000;
    c.gpr[3] = base;
    c.gpr[29] = 0;
    Some(0x801b_93b4)
}

pub(super) fn restore_irq_r30(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801b_1180, c.pc + 8)
}

pub(super) fn select_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ch = c.gpr[3];
    let off = ch << 6;
    c.gpr[27] = ch;
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[0] = off;
    c.gpr[3] = ECB;
    c.gpr[31] = ECB.wrapping_add(off);
    call(c, 0x801b_1140, c.pc + 32)
}

pub(super) fn select_check_dev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dev = word(m, c.gpr[31].wrapping_add(0x18))?;
    c.gpr[0] = dev;
    let cur = c.gpr[28];
    branch(c, dev.cmp(&cur), dev == cur, 0x801b_9658, 12)
}

pub(super) fn select_apply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state_addr = c.gpr[31].wrapping_add(0xc);
    let ch_off = (c.gpr[27] as i32).wrapping_mul(20) as u32;
    let base = EXI_BASE.wrapping_add(ch_off);
    let cpr_addr = base.wrapping_add(0x6800);
    let state = word(m, state_addr)? | 4;
    if !is_exi_mmio(cpr_addr) {
        return None;
    }

    m.write_u32(state_addr, state).unwrap();
    let old_cpr = m.read_u32(cpr_addr).ok()?;
    let dev_bit = slw(1, c.gpr[28]) << 7;
    let new_cpr = (old_cpr & 0x405) | (c.gpr[29] << 4) | dev_bit;
    m.write_u32(cpr_addr, new_cpr).ok()?;
    let bit = state & 8;
    c.gpr[4] = base;
    c.gpr[3] = new_cpr;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_96c8, 72)
}
