//! Checked E1 `__OSReadROM`, `__OSSetWirelessID`, `__OSInitSystemCall` and
//! `OSSetSwitchThreadCallback` blocks (`0x801b_4310..0x801b_4890`).

use super::{branch, call, half, pop, push, store, word, Cpu, Mem};

pub(super) fn read_rom_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801a_c440, 0x801b_4338)
}

pub(super) fn call_imm3<const A: u32, const B: u32, const C: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = A;
    c.gpr[4] = B;
    c.gpr[5] = C;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn read_rom_cmd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cmd = c.gpr[31] << 6;
    let addr = c.gpr[1].wrapping_add(8);
    store(m, addr, cmd)?;
    c.gpr[0] = cmd;
    c.gpr[3] = 0;
    c.gpr[4] = addr;
    c.gpr[5] = 4;
    c.gpr[6] = 1;
    c.gpr[7] = 0;
    call(c, 0x801b_8b20, 0x801b_43a0)
}

pub(super) fn read_rom_sync1(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let z = c.gpr[3].leading_zeros();
    c.gpr[0] = z;
    c.gpr[3] = 0;
    c.gpr[31] = z >> 5;
    call(c, 0x801b_8f50, 0x801b_43b0)
}

pub(super) fn read_rom_dma(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[31] |= bit;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    c.gpr[3] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, 0x801b_8e50, 0x801b_43d4)
}

pub(super) fn read_rom_step<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3].leading_zeros() >> 5;
    c.gpr[0] = bit;
    c.gpr[3] = 0;
    c.gpr[31] |= bit;
    call(c, TARGET, c.pc + 20)
}

pub(super) fn read_rom_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ok = c.gpr[31].leading_zeros() >> 5;
    let next = pop::<32, 29>(c, m)?;
    c.gpr[3] = ok;
    Some(next)
}

pub(super) fn wireless_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, 0x801b_44e0)
}

pub(super) fn wireless_check_lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = 0x8038_e8e0;
    let locked = word(m, base + 0x48)? as i32;
    c.gpr[4] = base;
    c.gpr[0] = locked as u32;
    branch(c, locked.cmp(&0), locked == 0, 0x801b_4500, 20)
}

pub(super) fn wireless_compare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[4];
    let a_irq = base.wrapping_add(0x44);
    let a_lock = base.wrapping_add(0x48);
    let entry = base.wrapping_add(20).wrapping_add(c.gpr[30] << 1);
    let a_id = entry.wrapping_add(0x1c);
    m.ram(a_irq, 4)?;
    m.ram(a_lock, 4)?;
    m.ram(a_id, 2)?;
    m.write_u32(a_irq, c.gpr[3]).unwrap();
    m.write_u32(a_lock, 1).unwrap();
    let cur = u32::from(half(m, a_id).unwrap());
    c.gpr[3] = entry;
    c.gpr[0] = cur;
    branch(c, c.gpr[31].cmp(&cur), c.gpr[31] == cur, 0x801b_4538, 36)
}

pub(super) fn wireless_unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 20;
    call(c, 0x801b_4020, 0x801b_4544)
}

pub(super) fn syscall_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[3] = 0x8000_0c00;
    c.gpr[4] = 0x801b_4790;
    c.gpr[5] = 0x1c;
    c.gpr[31] = 0x8000_0000;
    call(c, 0x8000_4364, 0x801b_47e0)
}

pub(super) fn syscall_cache<const TARGET: u32, const NEXT: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0xc00);
    c.gpr[4] = 256;
    call(c, TARGET, NEXT)
}

pub(super) fn save_r30_disable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 28)
}

pub(super) fn switch_cb_load(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = word(m, c.gpr[13].wrapping_sub(0x6150))?;
    c.gpr[31] = prev;
    let cb = c.gpr[30] as i32;
    branch(c, cb.cmp(&0), cb == 0, 0x801b_484c, 12)
}

pub(super) fn switch_cb_store(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x6150), c.gpr[30])?;
    call(c, 0x801b_1180, 0x801b_485c)
}
