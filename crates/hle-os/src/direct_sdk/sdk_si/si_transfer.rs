//! Serial Interface raw transfer, poll XY configuration, queued transfer and
//! type-callback blocks (`0x801b_afb0..0x801b_b670`).

use super::*;

pub(super) fn raw_save_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[26] = c.gpr[6];
    c.gpr[30] = c.gpr[7];
    c.gpr[31] = c.gpr[8];
    call(c, DISABLE_IRQ, c.pc + 28)
}

pub(super) fn raw_check_busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = word(m, SI_CTRL)?;
    c.gpr[8] = 0x8034_0000;
    c.gpr[0] = chan;
    branch(
        c,
        (chan as i32).cmp(&-1),
        (chan as i32) == -1,
        0x801b_affc,
        16,
    )
}

pub(super) fn raw_prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctrl = c.gpr[8].wrapping_sub(112);
    m.ram(ctrl, 20)?;
    let (mask_val, ca) = sraw_calc(0x0f00_0000, c.gpr[27].wrapping_shl(3));
    let sr = m.read_u32(SI_BASE + 0x38).ok()? & mask_val;
    m.write_u32(SI_BASE + 0x38, sr).ok()?;
    m.write_u32(ctrl, c.gpr[27]).unwrap();
    m.write_u32(ctrl.wrapping_add(0x10), c.gpr[31]).unwrap();
    m.write_u32(ctrl.wrapping_add(8), c.gpr[30]).unwrap();
    m.write_u32(ctrl.wrapping_add(0xc), c.gpr[26]).unwrap();
    let r0 = c.gpr[29].wrapping_add(3);
    let words = r0 >> 2;
    set_ca(c, ca);
    c.gpr[7] = 0xcd00_0000;
    c.gpr[9] = sr;
    c.gpr[6] = ctrl;
    c.gpr[0] = r0;
    c.gpr[4] = words;
    c.gpr[5] = 0;
    branch(c, (words as i32).cmp(&0), words == 0, 0x801b_b0ec, 64)
}

pub(super) fn raw_check_words8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let words = c.gpr[4];
    c.gpr[6] = words.wrapping_sub(8);
    branch(c, words.cmp(&8), words <= 8, 0x801b_b0b4, 12)
}

pub(super) fn raw_copy_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[5];
    let total = c.gpr[4];
    let off = i.wrapping_shl(2);
    let rem = total.wrapping_sub(i);
    c.gpr[6] = 0xcd00_6400u32.wrapping_add(off);
    c.gpr[7] = c.gpr[28].wrapping_add(off);
    c.gpr[0] = rem;
    c.ctr = rem;
    branch(c, i.cmp(&total), i >= total, 0x801b_b0ec, 36)
}

pub(super) fn raw_copy_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[7];
    let dst = c.gpr[6].wrapping_add(0x80);
    let v = word(m, src)?;
    if m.ram(dst, 4).is_none() && !is_si(dst) {
        return None;
    }
    m.write_u32(dst, v).ok()?;
    c.gpr[0] = v;
    c.gpr[7] = src.wrapping_add(4);
    c.gpr[6] = c.gpr[6].wrapping_add(4);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_b0d8 } else { c.pc + 20 })
}

pub(super) fn raw_start_csr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let out_len = c.gpr[29];
    let in_len = c.gpr[30];
    let cb = c.gpr[31];
    let (r5, _) = sraw_calc(
        !(out_len.wrapping_sub(128) | 128u32.wrapping_sub(out_len)),
        31,
    );
    let (in_mask, ca) = sraw_calc(
        !(in_len.wrapping_sub(128) | 128u32.wrapping_sub(in_len)),
        31,
    );
    let csr_in = m.read_u32(SI_BASE + 0x34).ok()?;
    let r7 = cb.wrapping_neg() | cb;
    let r4 = out_len & !r5;
    let in_bits = in_len & !in_mask;
    let mut r6 = csr_in | 0x8000_0000;
    r6 = rlwimi(r6, r7, 31, 1, 1);
    r6 = rlwimi(r6, r4, 16, 9, 15);
    r6 = rlwimi(r6, in_bits, 8, 17, 23);
    r6 = rlwimi(r6, c.gpr[27], 1, 29, 30);
    let r0 = r6 | 1;
    m.write_u32(SI_BASE + 0x34, r0).ok()?;
    set_ca(c, ca);
    c.gpr[9] = 0xcd00_0000;
    c.gpr[8] = csr_in;
    c.gpr[5] = r5;
    c.gpr[7] = r7;
    c.gpr[4] = r4;
    c.gpr[6] = r6;
    c.gpr[0] = r0;
    call(c, RESTORE_IRQ, c.pc + 88)
}

pub(super) fn set_xy_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    m.ram(sp, 24)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top.wrapping_add(4), c.lr).unwrap();
    m.write_u32(sp.wrapping_add(0xc), c.gpr[31]).unwrap();
    let r0 = c.gpr[4].wrapping_shl(8);
    let r31 = c.gpr[3].wrapping_shl(16) | r0;
    c.gpr[1] = sp;
    c.gpr[0] = r0;
    c.gpr[31] = r31;
    call(c, DISABLE_IRQ, c.pc + 32)
}

pub(super) fn set_xy_write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let old = word(m, SI_CTRL + 4)?;
    let r0 = old & mask(24, 5);
    let r31 = r0 | c.gpr[31];
    m.write_u32(SI_CTRL + 4, r31).unwrap();
    m.write_u32(SI_BASE + 0x30, r31).ok()?;
    c.gpr[5] = SI_CTRL;
    c.gpr[4] = 0xcd00_0000;
    c.gpr[0] = r0;
    c.gpr[31] = r31;
    call(c, RESTORE_IRQ, c.pc + 36)
}

pub(super) fn set_xy_return(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let saved_r31 = word(m, sp.wrapping_add(0xc))?;
    m.ram(sp.wrapping_add(0x14), 4)?;
    c.gpr[3] = c.gpr[31];
    c.gpr[31] = saved_r31;
    finish::<16>(c, m)
}

pub(super) fn transfer_save_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let chan = c.gpr[3];
    let off = chan.wrapping_shl(5);
    c.gpr[31] = SI_PACKET;
    c.gpr[11] = off;
    c.gpr[21] = chan;
    c.gpr[0] = SI_PACKET;
    c.gpr[22] = c.gpr[4];
    c.gpr[23] = c.gpr[5];
    c.gpr[24] = c.gpr[6];
    c.gpr[25] = c.gpr[7];
    c.gpr[26] = c.gpr[8];
    c.gpr[27] = c.gpr[9];
    c.gpr[28] = c.gpr[10];
    c.gpr[29] = SI_PACKET.wrapping_add(off);
    call(c, DISABLE_IRQ, c.pc + 56)
}

pub(super) fn transfer_check_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let active = word(m, c.gpr[29])?;
    c.gpr[30] = c.gpr[3];
    c.gpr[0] = active;
    branch(
        c,
        (active as i32).cmp(&-1),
        (active as i32) != -1,
        0x801b_b2bc,
        16,
    )
}

pub(super) fn transfer_check_chan(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = word(m, SI_CTRL)?;
    let target = c.gpr[21] as i32;
    c.gpr[3] = 0x8034_0000;
    c.gpr[0] = chan;
    branch(
        c,
        (chan as i32).cmp(&target),
        (chan as i32) != target,
        0x801b_b2cc,
        16,
    )
}

pub(super) fn transfer_check_delay(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let delay = c.gpr[28] | c.gpr[27];
    c.gpr[0] = delay;
    c.gpr[8] = c.gpr[3];
    branch(c, (delay as i32).cmp(&0), delay != 0, 0x801b_b2e8, 12)
}

pub(super) fn transfer_compare_fire(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[31]
        .wrapping_add(128)
        .wrapping_add(c.gpr[21].wrapping_shl(3));
    let hi = word(m, slot)?;
    let lo = word(m, slot.wrapping_add(4))?;
    let (r28, ca_lo) = add3(c.gpr[28], lo, 0);
    let (r27, _) = add3(c.gpr[27], hi, u32::from(ca_lo));
    let r0 = c.gpr[3] ^ 0x8000_0000;
    let hi_s = r27 ^ 0x8000_0000;
    let (r3, ca1) = add3(!r28, c.gpr[4], 1);
    let (_, ca2) = add3(!hi_s, r0, u32::from(ca1));
    let (r5, ca3) = add3(!r0, r0, u32::from(ca2));
    let neg = r5.wrapping_neg();
    set_ca(c, ca3);
    c.gpr[6] = slot;
    c.gpr[28] = r28;
    c.gpr[27] = r27;
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    c.gpr[5] = neg;
    branch(c, (neg as i32).cmp(&0), neg == 0, 0x801b_b344, 56)
}

pub(super) fn transfer_dispatch(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[21];
    c.gpr[4] = c.gpr[22];
    c.gpr[5] = c.gpr[23];
    c.gpr[6] = c.gpr[24];
    c.gpr[7] = c.gpr[25];
    c.gpr[8] = c.gpr[26];
    call(c, 0x801b_afb0, c.pc + 28)
}

pub(super) fn transfer_queue_packet(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[29];
    m.ram(base, 32)?;
    m.write_u32(base, c.gpr[21]).unwrap();
    m.write_u32(base.wrapping_add(4), c.gpr[22]).unwrap();
    m.write_u32(base.wrapping_add(8), c.gpr[23]).unwrap();
    m.write_u32(base.wrapping_add(0xc), c.gpr[24]).unwrap();
    m.write_u32(base.wrapping_add(0x10), c.gpr[25]).unwrap();
    m.write_u32(base.wrapping_add(0x14), c.gpr[26]).unwrap();
    m.write_u32(base.wrapping_add(0x1c), c.gpr[28]).unwrap();
    m.write_u32(base.wrapping_add(0x18), c.gpr[27]).unwrap();
    c.gpr[3] = c.gpr[30];
    call(c, RESTORE_IRQ, c.pc + 40)
}

pub(super) fn type_cb_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = c.gpr[3];
    let err = c.gpr[4];
    let off = chan.wrapping_shl(2);
    let addr = SI_TYPE.wrapping_add(off);
    let val = (word(m, addr)? & !0x80) | err;
    m.write_u32(addr, val).unwrap();
    c.gpr[31] = SI_TYPE;
    c.gpr[30] = SI_PACKET;
    c.gpr[29] = off;
    c.gpr[26] = chan;
    c.gpr[27] = err;
    c.gpr[0] = val;
    call(c, 0x801b_5fb0, c.pc + 48)
}

pub(super) fn type_cb_record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[30]
        .wrapping_add(160)
        .wrapping_add(c.gpr[26].wrapping_shl(3));
    let type_addr = c.gpr[31].wrapping_add(c.gpr[29]);
    let busy_addr = c.gpr[13].wrapping_sub(0x4ed4);
    m.ram(type_addr, 4)?;
    m.ram(slot, 8)?;
    m.ram(busy_addr, 4)?;
    let r28 = word(m, type_addr).unwrap();
    let err_low = c.gpr[27] & 0xf;
    m.write_u32(slot.wrapping_add(4), c.gpr[4]).unwrap();
    let busy = word(m, busy_addr).unwrap();
    m.write_u32(slot, c.gpr[3]).unwrap();
    let bit = srw(0x8000_0000, c.gpr[26]);
    let cleared = busy & !bit;
    m.write_u32(busy_addr, cleared).unwrap();
    c.gpr[5] = slot;
    c.gpr[28] = r28;
    c.gpr[4] = busy;
    c.gpr[6] = bit;
    c.gpr[0] = cleared;
    c.gpr[27] = busy & bit;
    branch(c, (err_low as i32).cmp(&0), err_low != 0, 0x801b_b45c, 56)
}

pub(super) fn type_cb_notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = 0;
    call(c, 0x801b_44c0, c.pc + 12)
}

pub(super) fn type_cb_loop_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = word(m, c.gpr[31].wrapping_add(c.gpr[29]))?;
    let r3 = c.gpr[26].wrapping_shl(4);
    let r0 = c.gpr[30].wrapping_add(480);
    let r30 = r0.wrapping_add(r3);
    let cb = word(m, r30)?;
    c.gpr[28] = r28;
    c.gpr[3] = r3;
    c.gpr[0] = r0;
    c.gpr[29] = 0;
    c.gpr[30] = r30;
    c.gpr[27] = 0;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x801b_b4a0, 36)
}

pub(super) fn type_cb_loop_load(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = word(m, c.gpr[30])?;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, 0x801b_b4a0, 12)
}

pub(super) fn type_cb_loop_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next = c.gpr[29].wrapping_add(1);
    c.gpr[29] = next;
    c.gpr[30] = c.gpr[30].wrapping_add(4);
    branch(c, (next as i32).cmp(&4), (next as i32) < 4, 0x801b_b480, 16)
}
