//! Checked E1 `nw4r::g3d` system list, FIFO thread initialization and callback blocks.

use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, push, store, word, Cpu, Mem};

pub(super) fn list_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = word(m, c.gpr[13].wrapping_sub(0x4a10))?;
    let id = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    c.gpr[6] = head;
    c.gpr[3] = id;
    c.gpr[4] = head;
    branch(c, (head as i32).cmp(&0), head == 0, 0x8023_3e48, 20)
}

pub(super) fn clear_r4_jump(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    Some(0x8023_3e78)
}

pub(super) fn list_prepend(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[31];
    let next_addr = node.wrapping_add(0x28);
    let head_addr = c.gpr[13].wrapping_sub(0x4a10);
    m.ram(next_addr, 4)?;
    m.ram(head_addr, 4)?;
    m.write_u32(next_addr, c.gpr[6]).unwrap();
    m.write_u32(head_addr, node).unwrap();
    Some(0x8023_3e98)
}

pub(super) fn list_leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    c.gpr[3] = c.gpr[31];
    call(c, 0x802d_cdbc, 0x8023_3eb0)
}

pub(super) fn fifo_init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[4] = 0;
    c.gpr[5] = 864;
    c.gpr[30] = 0x803e_0000;
    c.gpr[3] = 0x803d_a560;
    call(c, 0x8000_46b4, 0x8023_4658)
}

pub(super) fn fifo_init_thread(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_sub(0x5aa0);
    for off in [0x348u32, 0x340, 0x338, 0x344] {
        m.ram(base.wrapping_add(off), 4)?;
    }
    m.ram(base.wrapping_add(0x358), 2)?;
    m.write_u32(base.wrapping_add(0x348), 0).unwrap();
    m.write_u32(base.wrapping_add(0x340), 0).unwrap();
    m.write_u16(base.wrapping_add(0x358), 33).unwrap();
    m.write_u32(base.wrapping_add(0x338), 0).unwrap();
    m.write_u32(base.wrapping_add(0x344), 0).unwrap();
    c.gpr[31] = base;
    c.gpr[30] = 0;
    c.gpr[0] = 33;
    c.gpr[3] = base;
    c.gpr[4] = 0x8023_4860;
    c.gpr[5] = 0;
    c.gpr[6] = 0x803d_e8c0;
    c.gpr[7] = 16384;
    c.gpr[8] = 0;
    c.gpr[9] = 1;
    call(c, 0x801b_5130, 0x8023_46a4)
}

pub(super) fn fifo_init_queue(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(792);
    c.gpr[4] = c.gpr[13].wrapping_sub(0x4a08);
    c.gpr[5] = 1;
    call(c, 0x801b_2390, 0x8023_46b4)
}

pub(super) fn fifo_init_irq_first(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8023_0000;
    c.gpr[3] = 2;
    c.gpr[4] = 0x8023_4720;
    call(c, 0x801a_d610, 0x8023_46cc)
}

pub(super) fn fifo_init_irq<const IRQ: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31].wrapping_add(18208);
    c.gpr[3] = IRQ;
    call(c, 0x801a_d610, c.pc + 12)
}

pub(super) fn fifo_init_irq_last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x6178), c.gpr[30])?;
    c.gpr[3] = 16;
    c.gpr[4] = 0;
    call(c, 0x801a_d610, 0x8023_4700)
}

pub(super) fn thread_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 31>(c, m)?;
    call(c, 0x801a_9b20, 0x8023_4874)
}

pub(super) fn thread_mask_fp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mask = (-2305i32) as u32;
    c.gpr[0] = mask;
    c.gpr[3] &= mask;
    call(c, 0x801a_9b30, 0x8023_4880)
}

pub(super) fn thread_recv(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let base = 0x803d_a560;
    c.gpr[31] = base;
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    c.gpr[5] = 1;
    c.gpr[3] = base + 792;
    call(c, 0x801b_24c0, 0x8023_4898)
}

pub(super) fn set_callback_a(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = 0x803d_a560;
    m.ram(base + 0x340, 8)?;
    let orig = c.gpr[3];
    let old = word(m, base + 0x340).unwrap();
    m.write_u32(base + 0x344, c.gpr[4]).unwrap();
    m.write_u32(base + 0x340, orig).unwrap();
    c.gpr[5] = base;
    c.gpr[0] = orig;
    c.gpr[3] = old;
    Some(c.lr & !3)
}

pub(super) fn set_callback_b(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = 0x803d_a560;
    m.ram(base + 0x348, 8)?;
    m.write_u32(base + 0x348, c.gpr[3]).unwrap();
    m.write_u32(base + 0x34c, c.gpr[4]).unwrap();
    c.gpr[5] = base;
    Some(c.lr & !3)
}
