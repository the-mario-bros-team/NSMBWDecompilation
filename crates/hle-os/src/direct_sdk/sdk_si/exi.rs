//! EXI channel deselect, initialization, lock/unlock and ID probing blocks
//! (`0x801b_96f0..0x801b_a328`).

use super::*;

pub(super) fn channel_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let chan = c.gpr[3];
    push::<32, 28>(c, m)?;
    let off = chan.wrapping_shl(6);
    c.gpr[28] = chan;
    c.gpr[0] = off;
    c.gpr[3] = EXI_CTRL;
    c.gpr[31] = EXI_CTRL.wrapping_add(off);
    call(c, DISABLE_IRQ, c.pc + 52)
}

pub(super) fn check_state_bit<
    const SAVE: usize,
    const BASE: usize,
    const BIT: u32,
    const EQ: bool,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bit = word(m, c.gpr[BASE].wrapping_add(0xc))? & BIT;
    c.gpr[SAVE] = c.gpr[3];
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), (bit == 0) == EQ, TARGET, 16)
}

pub(super) fn deselect_mmio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state_addr = c.gpr[31].wrapping_add(0xc);
    let r3 = 0xcd00_0000u32.wrapping_add((c.gpr[28] as i32).wrapping_mul(20) as u32);
    let mmio_addr = r3.wrapping_add(0x6800);
    m.ram(state_addr, 4)?;
    if m.ram(mmio_addr, 4).is_none() && !is_exi(mmio_addr) {
        return None;
    }
    let st = word(m, state_addr).unwrap() & !4;
    m.write_u32(state_addr, st).unwrap();
    let csr = m.read_u32(mmio_addr).ok()?;
    m.write_u32(mmio_addr, csr & 0x405).ok()?;
    let bit = word(m, state_addr).unwrap() & 8;
    c.gpr[3] = r3;
    c.gpr[30] = csr;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_9798, 48)
}

pub(super) fn deselect_check_ext(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[30] & 0x80;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_97c8, 8)
}

pub(super) fn init_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    let v = m.read_u32(EXI_BASE + 0xc).ok()? & 1;
    c.gpr[3] = 0xcd00_0000;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v == 1, 0x801b_9bc0, 48)
}

pub(super) fn init_poll_chan<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(OFF);
    if m.ram(addr, 4).is_none() && !is_exi(addr) {
        return None;
    }
    let v = m.read_u32(addr).ok()? & 1;
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v == 1, 0x801b_9bc0, 16)
}

pub(super) fn init_mask_irqs(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x007f_8000;
    call(c, 0x801b_1510, c.pc + 12)
}

pub(super) fn init_reset_and_irq9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u32(EXI_BASE, 0).ok()?;
    m.write_u32(EXI_BASE + 0x14, 0).ok()?;
    m.write_u32(EXI_BASE + 0x28, 0).ok()?;
    m.write_u32(EXI_BASE, 0x2000).ok()?;
    c.gpr[28] = 0;
    c.gpr[0] = 0x2000;
    c.gpr[3] = 9;
    c.gpr[29] = 0x801c_0000;
    c.gpr[4] = 0x801b_97f0;
    call(c, SET_IRQ_HANDLER, c.pc + 44)
}

pub(super) fn init_set_irq_hi<const IRQ: u32, const REG: usize, const OFF: i32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = IRQ;
    c.gpr[REG] = 0x801c_0000;
    c.gpr[4] = 0x801c_0000u32.wrapping_add(OFF as u32);
    call(c, SET_IRQ_HANDLER, c.pc + 16)
}

pub(super) fn init_set_irq<const IRQ: u32, const REG: usize, const OFF: i32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = IRQ;
    c.gpr[4] = c.gpr[REG].wrapping_add(OFF as u32);
    call(c, SET_IRQ_HANDLER, c.pc + 12)
}

pub(super) fn init_get_id_sda(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 2;
    c.gpr[5] = c.gpr[13].wrapping_sub(20216);
    call(c, 0x801b_9f80, c.pc + 16)
}

pub(super) fn check_sda_zero<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(OFF))? as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v == 0, TARGET, 12)
}

pub(super) fn init_get_id_stack<const CHAN: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = CHAN;
    c.gpr[4] = 0;
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    call(c, 0x801b_9f80, c.pc + 16)
}

pub(super) fn lock_disable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let chan = c.gpr[3];
    let off = chan.wrapping_shl(6);
    c.gpr[27] = chan;
    c.gpr[31] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[0] = off;
    c.gpr[3] = EXI_CTRL;
    c.gpr[30] = EXI_CTRL.wrapping_add(off);
    call(c, DISABLE_IRQ, c.pc + 32)
}

pub(super) fn lock_acquire(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let state_addr = base.wrapping_add(0xc);
    let dev_addr = base.wrapping_add(0x18);
    let st = word(m, state_addr)? | 0x10;
    m.ram(dev_addr, 4)?;
    m.write_u32(state_addr, st).unwrap();
    m.write_u32(dev_addr, c.gpr[31]).unwrap();
    c.gpr[0] = st;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = base;
    call(c, 0x801b_8a30, c.pc + 28)
}

pub(super) fn unlock_clear<const CHAN: usize, const BASE: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = c.gpr[BASE];
    let state_addr = base.wrapping_add(0xc);
    let st = word(m, state_addr)? & !0x10;
    m.write_u32(state_addr, st).unwrap();
    c.gpr[0] = st;
    c.gpr[3] = c.gpr[CHAN];
    c.gpr[4] = base;
    call(c, 0x801b_8a30, c.pc + 24)
}

pub(super) fn unlock_check_items<const BASE: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let items = word(m, c.gpr[BASE].wrapping_add(0x24))? as i32;
    c.gpr[3] = items as u32;
    branch(c, items.cmp(&0), items <= 0, TARGET, 12)
}

pub(super) fn get_id_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let chan = c.gpr[3];
    let off = chan.wrapping_shl(6);
    c.gpr[25] = chan;
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[0] = off;
    c.gpr[6] = EXI_CTRL;
    c.gpr[29] = EXI_CTRL.wrapping_add(off);
    branch(c, (chan as i32).cmp(&0), chan != 0, 0x801b_9fd8, 36)
}

pub(super) fn get_id_check_dev2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let dev = c.gpr[4];
    branch(c, dev.cmp(&2), dev != 2, 0x801b_9fd8, 8)
}

pub(super) fn get_id_locked(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let chan = c.gpr[25];
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = chan;
    c.gpr[4] = c.gpr[26];
    c.gpr[0] = 0;
    branch(
        c,
        (chan as i32).cmp(&2),
        (chan as i32) >= 2,
        0x801b_a0ec,
        24,
    )
}

pub(super) fn get_id_check_cache(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    c.gpr[5] = 0;
    branch(c, v.cmp(&0), v == 0, 0x801b_a100, 12)
}

pub(super) fn get_id_err_branch<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let lz = c.gpr[3].leading_zeros();
    let err = lz >> 5;
    c.gpr[0] = lz;
    c.gpr[30] = err;
    branch(c, (err as i32).cmp(&0), err != 0, TARGET, 12)
}

pub(super) fn get_id_select(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = 0;
    call(c, 0x801b_95c0, c.pc + 16)
}

pub(super) fn get_id_send_cmd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd_addr = c.gpr[1].wrapping_add(8);
    store(m, cmd_addr, 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = cmd_addr;
    c.gpr[5] = 2;
    c.gpr[6] = 1;
    c.gpr[7] = 0;
    call(c, 0x801b_8b20, c.pc + 32)
}

pub(super) fn get_id_acc_call<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[30] |= bit;
    c.gpr[3] = c.gpr[25];
    call(c, TARGET, c.pc + 20)
}

pub(super) fn get_id_recv(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[30] |= bit;
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = c.gpr[27];
    c.gpr[5] = 4;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, 0x801b_8b20, c.pc + 36)
}

pub(super) fn get_id_acc_disable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[30] |= bit;
    call(c, DISABLE_IRQ, c.pc + 16)
}

pub(super) fn get_id_return(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let lz = c.gpr[30].leading_zeros();
    c.gpr[0] = lz;
    c.gpr[3] = lz >> 5;
    c.gpr[11] = c.gpr[1].wrapping_add(64);
    call(c, 0x802d_cdb0, c.pc + 16)
}
