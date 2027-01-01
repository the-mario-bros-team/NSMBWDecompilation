//! Serial Interface transfer completion, interrupt handler and initialization
//! blocks (`0x801b_a800..0x801b_afac`).

use super::*;

pub(super) fn complete_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(SI_CTRL, 4)?;
    push::<32, 29>(c, m)?;
    let sr = m.read_u32(SI_BASE + 0x38).ok()?;
    let csr = (m.read_u32(SI_BASE + 0x34).ok()? | 0x8000_0000) & !1;
    m.write_u32(SI_BASE + 0x34, csr).ok()?;
    let chan = word(m, SI_CTRL).unwrap();
    c.gpr[30] = 0x8034_0000;
    c.gpr[29] = 0xcd00_0000;
    c.gpr[31] = sr;
    c.gpr[0] = chan;
    branch(
        c,
        (chan as i32).cmp(&-1),
        (chan as i32) == -1,
        0x801b_aad4,
        64,
    )
}

pub(super) fn complete_store_time(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_sub(112);
    let chan = word(m, base)?;
    let len = word(m, base.wrapping_add(8))?;
    let buf_addr = base.wrapping_add(12);
    m.ram(buf_addr, 4)?;
    let slot = 0x8038_f850u32.wrapping_add(chan.wrapping_shl(3));
    m.ram(slot, 8)?;
    m.write_u32(slot.wrapping_add(4), c.gpr[4]).unwrap();
    let buf = word(m, buf_addr).unwrap();
    m.write_u32(slot, c.gpr[3]).unwrap();
    let words = len >> 2;
    c.gpr[0] = len;
    c.gpr[5] = buf;
    c.gpr[6] = slot;
    c.gpr[7] = 0;
    c.gpr[8] = words;
    branch(c, (words as i32).cmp(&0), words == 0, 0x801b_a924, 52)
}

pub(super) fn complete_rem_bytes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = word(m, SI_CTRL + 8)?;
    let rem = len & 3;
    c.gpr[0] = len;
    c.gpr[3] = rem;
    branch(c, (rem as i32).cmp(&0), rem == 0, 0x801b_aa40, 20)
}

pub(super) fn complete_load_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r6 = 0xcd00_0000u32.wrapping_add(c.gpr[7].wrapping_shl(2));
    let addr = r6.wrapping_add(0x6480);
    if m.ram(addr, 4).is_none() && !is_si(addr) {
        return None;
    }
    let val = m.read_u32(addr).ok()?;
    c.gpr[6] = r6;
    c.gpr[0] = val;
    c.gpr[4] = 0;
    Some(if c.cr_bit(2) { 0x801b_aa40 } else { c.pc + 24 })
}

pub(super) fn complete_check_len8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[3];
    c.gpr[7] = len.wrapping_sub(8);
    branch(c, len.cmp(&8), len <= 8, 0x801b_aa14, 12)
}

pub(super) fn complete_tail_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[4];
    let len = c.gpr[3];
    let rem = len.wrapping_sub(i);
    c.gpr[6] = rem;
    c.ctr = rem;
    branch(c, i.cmp(&len), i >= len, 0x801b_aa40, 16)
}

pub(super) fn complete_tail_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (d, ca) = add3(!c.gpr[4], 3, 1);
    let val = srw(c.gpr[0], d.wrapping_shl(3));
    put(m, c.gpr[5], val)?;
    set_ca(c, ca);
    c.gpr[3] = val;
    c.gpr[4] = c.gpr[4].wrapping_add(1);
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_aa24 } else { c.pc + 28 })
}

pub(super) fn complete_check_comerr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bit = m.read_u32(SI_BASE + 0x34).ok()? & 0x2000_0000;
    c.gpr[3] = 0xcd00_0000;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_aaa0, 16)
}

pub(super) fn complete_extract_err(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = word(m, SI_CTRL)?;
    let (d, ca) = add3(!chan, 3, 1);
    let err = srw(c.gpr[31], d.wrapping_shl(3)) & 0xf;
    let bit = err & 8;
    set_ca(c, ca);
    c.gpr[3] = 0x8034_0000;
    c.gpr[4] = chan;
    c.gpr[31] = err;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_aa90, 32)
}

pub(super) fn complete_check_type(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[4].wrapping_shl(2);
    let bit = word(m, SI_TYPE.wrapping_add(off))? & 0x80;
    c.gpr[3] = SI_TYPE;
    c.gpr[4] = off;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801b_aa90, 24)
}

pub(super) fn complete_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(SI_CTRL, 4)?;
    m.ram(sp.wrapping_add(0x14), 12)?;
    m.ram(sp.wrapping_add(0x24), 4)?;
    m.write_u32(SI_CTRL, u32::MAX).unwrap();
    c.gpr[3] = c.gpr[31];
    c.gpr[31] = word(m, sp.wrapping_add(0x1c)).unwrap();
    c.gpr[30] = word(m, sp.wrapping_add(0x18)).unwrap();
    c.gpr[29] = word(m, sp.wrapping_add(0x14)).unwrap();
    finish::<32>(c, m)
}

pub(super) fn handler_read_csr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let csr = m.read_u32(SI_BASE + 0x34).ok()?;
    let top2 = csr & 0xc000_0000;
    let test = top2.wrapping_add(0x4000_0000);
    c.gpr[5] = 0xcd00_0000;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    c.gpr[27] = SI_PACKET;
    c.gpr[21] = csr;
    c.gpr[3] = top2;
    c.gpr[0] = test;
    branch(c, test.cmp(&0), test != 0, 0x801b_acdc, 40)
}

pub(super) fn handler_complete(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = word(m, SI_CTRL)?;
    c.gpr[17] = 0x8034_0000;
    c.gpr[22] = chan;
    call(c, 0x801b_a800, c.pc + 12)
}

fn next_chan_mod4(prev: u32) -> (u32, u32) {
    let inc = prev.wrapping_add(1);
    let r0 = inc.rotate_left(30) & 0xc000_0000;
    let r3 = inc.rotate_left(1) & 1;
    let chan = r0.wrapping_sub(r3).rotate_left(2).wrapping_add(r3);
    (chan, r3)
}

pub(super) fn handler_scan_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctrl = c.gpr[17].wrapping_sub(112);
    let cb_addr = ctrl.wrapping_add(0x10);
    let table = c.gpr[27];
    let (chan, r3) = next_chan_mod4(c.gpr[22]);
    let pkt = table.wrapping_add(chan.wrapping_shl(5));
    m.ram(cb_addr, 4)?;
    m.ram(pkt, 4)?;
    let cb = word(m, cb_addr).unwrap();
    m.write_u32(cb_addr, 0).unwrap();
    let active = word(m, pkt).unwrap();
    c.gpr[4] = ctrl;
    c.gpr[24] = cb;
    c.gpr[23] = c.gpr[3];
    c.gpr[17] = table;
    c.gpr[26] = 0;
    c.gpr[28] = chan;
    c.gpr[3] = r3;
    c.gpr[29] = pkt;
    c.gpr[0] = active;
    branch(
        c,
        (active as i32).cmp(&-1),
        (active as i32) == -1,
        0x801b_abfc,
        76,
    )
}

pub(super) fn handler_scan_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (chan, r3) = next_chan_mod4(c.gpr[28]);
    let pkt = c.gpr[17].wrapping_add(chan.wrapping_shl(5));
    let active = word(m, pkt)?;
    c.gpr[28] = chan;
    c.gpr[3] = r3;
    c.gpr[29] = pkt;
    c.gpr[0] = active;
    branch(
        c,
        (active as i32).cmp(&-1),
        (active as i32) == -1,
        0x801b_abfc,
        44,
    )
}

pub(super) fn handler_compare_time(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[29];
    let hi = word(m, base.wrapping_add(0x18))?;
    let lo = word(m, base.wrapping_add(0x1c))?;
    let r0 = c.gpr[3] ^ 0x8000_0000;
    let hi_s = hi ^ 0x8000_0000;
    let (r3, ca1) = add3(!lo, c.gpr[4], 1);
    let (_, ca2) = add3(!hi_s, r0, u32::from(ca1));
    let (r5, ca3) = add3(!r0, r0, u32::from(ca2));
    let neg = r5.wrapping_neg();
    set_ca(c, ca3);
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    c.gpr[5] = neg;
    branch(c, (neg as i32).cmp(&0), neg != 0, 0x801b_abfc, 36)
}

pub(super) fn handler_start_next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[29];
    m.ram(base, 24)?;
    for i in 0..6u32 {
        c.gpr[3 + i as usize] = word(m, base.wrapping_add(i * 4)).unwrap();
    }
    call(c, 0x801b_afb0, c.pc + 28)
}

pub(super) fn handler_cancel_alarm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let alarms = c.gpr[27].wrapping_add(192);
    let off = (c.gpr[28] as i32).wrapping_mul(48) as u32;
    c.gpr[0] = alarms;
    c.gpr[3] = alarms.wrapping_add(off);
    call(c, 0x801a_b640, c.pc + 16)
}

pub(super) fn handler_clear_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[29], u32::MAX)?;
    c.gpr[0] = u32::MAX;
    Some(0x801b_ac08)
}

pub(super) fn handler_scan_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next = c.gpr[26].wrapping_add(1);
    c.gpr[26] = next;
    branch(c, (next as i32).cmp(&4), (next as i32) < 4, 0x801b_ab68, 12)
}

pub(super) fn handler_callback(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[24];
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[22];
    c.gpr[4] = c.gpr[23];
    c.gpr[5] = c.gpr[31];
    c.ctr = target;
    call(c, target & !3, c.pc + 24)
}

pub(super) fn handler_clear_status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = c.gpr[22];
    let type_addr = SI_TYPE.wrapping_add(chan.wrapping_shl(2));
    let ty = word(m, type_addr)?;
    let (mask_val, ca) = sraw_calc(0x0f00_0000, chan.wrapping_shl(3));
    let sr = m.read_u32(SI_BASE + 0x38).ok()? & mask_val;
    m.write_u32(SI_BASE + 0x38, sr).ok()?;
    set_ca(c, ca);
    c.gpr[5] = 0xcd00_0000;
    c.gpr[3] = SI_TYPE;
    c.gpr[4] = mask_val;
    c.gpr[6] = type_addr;
    c.gpr[0] = ty;
    branch(c, ty.cmp(&0x80), ty != 0x80, 0x801b_acdc, 56)
}

pub(super) fn handler_check_rdst(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = c.gpr[21] & 0x1800_0000;
    let test = bits.wrapping_add(0xe800_0000);
    c.gpr[3] = bits;
    c.gpr[0] = test;
    branch(c, test.cmp(&0), test != 0, 0x801b_aed4, 16)
}

pub(super) fn init_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let flag_addr = c.gpr[13].wrapping_sub(0x4edc);
    m.ram(sp, 24)?;
    m.ram(flag_addr, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top.wrapping_add(4), c.lr).unwrap();
    let flag = word(m, flag_addr).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = flag;
    branch(c, (flag as i32).cmp(&0), flag != 0, 0x801b_afa0, 24)
}

pub(super) fn init_reset_tables(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slots = [
        SI_PACKET + 0x60,
        SI_PACKET + 0x40,
        SI_PACKET + 0x20,
        SI_PACKET,
    ];
    for addr in slots {
        m.ram(addr, 4)?;
    }
    m.ram(SI_CTRL + 4, 4)?;
    for addr in slots {
        m.write_u32(addr, u32::MAX).unwrap();
    }
    m.write_u32(SI_CTRL + 4, 0).unwrap();
    c.gpr[6] = 0x8039_0000;
    c.gpr[5] = SI_PACKET;
    c.gpr[7] = u32::MAX;
    c.gpr[4] = SI_CTRL;
    c.gpr[0] = 0;
    c.gpr[3] = 0;
    call(c, 0x801b_b840, c.pc + 52)
}

pub(super) fn init_wait_tstart(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bit = m.read_u32(SI_BASE + 0x34).ok()? & 1;
    c.gpr[3] = 0xcd00_0000;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801b_af48, 16)
}

pub(super) fn init_install_irq(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u32(SI_BASE + 0x34, 0x8000_0000).ok()?;
    c.gpr[0] = 0x8000_0000;
    c.gpr[4] = 0x801b_ab00;
    c.gpr[3] = 20;
    call(c, SET_IRQ_HANDLER, c.pc + 28)
}

pub(super) fn init_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag_addr = c.gpr[13].wrapping_sub(0x4edc);
    let lr_addr = c.gpr[1].wrapping_add(0x14);
    m.ram(flag_addr, 4)?;
    m.ram(lr_addr, 4)?;
    m.write_u32(flag_addr, 1).unwrap();
    finish::<16>(c, m)
}
