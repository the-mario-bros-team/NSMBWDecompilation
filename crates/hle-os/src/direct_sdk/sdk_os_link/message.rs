//! Checked E1 `OSInitMessageQueue`, `OSSendMessage`, `OSReceiveMessage` and
//! memory-size query blocks (`0x801b_2390..0x801b_25e0`).

use super::*;

mod ring;
#[cfg(test)]
mod ring_tests;

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, 0x801b_4b20, c.pc + 40)
}

pub(super) fn init_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = c.gpr[29];
    m.ram(q.wrapping_add(0x10), 16)?;
    m.ram(c.gpr[1], 40)?;
    m.write_u32(q.wrapping_add(0x10), c.gpr[30]).unwrap();
    m.write_u32(q.wrapping_add(0x14), c.gpr[31]).unwrap();
    m.write_u32(q.wrapping_add(0x18), 0).unwrap();
    m.write_u32(q.wrapping_add(0x1c), 0).unwrap();
    ring::reset(m, q);
    pop::<32, 29>(c, m)
}

pub(super) fn send_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = c.gpr[5];
    c.gpr[29] = c.gpr[4];
    c.gpr[28] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 44)
}

pub(super) fn save_irq_mask_flag<const IRQ: usize, const FLAG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[IRQ] = c.gpr[3];
    c.gpr[FLAG] &= 1;
    Some(TARGET)
}

pub(super) fn send_full_ret0(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x801b_2498)
}

pub(super) fn send_check_space(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = c.gpr[28];
    let r4 = word(m, q.wrapping_add(0x1c))?;
    let r6 = word(m, q.wrapping_add(0x14))?;
    c.gpr[4] = r4;
    c.gpr[6] = r6;
    branch(
        c,
        (r6 as i32).cmp(&(r4 as i32)),
        (r6 as i32) <= (r4 as i32),
        0x801b_2428,
        16,
    )
}

pub(super) fn send_enqueue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = c.gpr[28];
    let (arr, used) = if let Some(push) = ring::send(m, q, c.gpr[4], c.gpr[6], c.gpr[29]) {
        m.write_u32(push.slot, c.gpr[29]).unwrap();
        (push.buffer, push.used)
    } else {
        // A slot can alias the count, even through a different RAM mirror.
        let first = word(m, q.wrapping_add(0x18))?;
        let arr = word(m, q.wrapping_add(0x10))?;
        let sum = first.wrapping_add(c.gpr[4]);
        let cap = c.gpr[6];
        let rem = sum.wrapping_sub(divw(sum, cap).wrapping_mul(cap));
        let slot = arr.wrapping_add(rem << 2);
        m.ram(q.wrapping_add(0x1c), 4)?;
        store(m, slot, c.gpr[29])?;
        (arr, word(m, q.wrapping_add(0x1c)).unwrap())
    };
    let next_used = used.wrapping_add(1);
    m.write_u32(q.wrapping_add(0x1c), next_used).unwrap();
    c.gpr[3] = q.wrapping_add(8);
    c.gpr[5] = arr;
    c.gpr[4] = used;
    c.gpr[0] = next_used;
    call(c, 0x801b_5d80, c.pc + 52)
}

pub(super) fn recv_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = c.gpr[5];
    c.gpr[28] = c.gpr[4];
    call(c, 0x801b_1140, c.pc + 44)
}

pub(super) fn recv_dequeue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let q = c.gpr[31];
    let (first1, r6, r4) = if let Some(pop) = ring::receive(m, q, c.gpr[28]) {
        m.write_u32(c.gpr[28], pop.value).unwrap();
        (pop.first, pop.capacity, pop.used)
    } else {
        // The destination can replace any descriptor field before it is read.
        let first0 = word(m, q.wrapping_add(0x18))?;
        let arr = word(m, q.wrapping_add(0x10))?;
        let msg = word(m, arr.wrapping_add(first0 << 2))?;
        m.ram(q.wrapping_add(0x14), 4)?;
        m.ram(q.wrapping_add(0x18), 4)?;
        m.ram(q.wrapping_add(0x1c), 4)?;
        store(m, c.gpr[28], msg)?;
        (
            word(m, q.wrapping_add(0x18)).unwrap(),
            word(m, q.wrapping_add(0x14)).unwrap(),
            word(m, q.wrapping_add(0x1c)).unwrap(),
        )
    };
    let r7 = first1.wrapping_add(1);
    let r5 = divw(r7, r6);
    m.write_u32(q.wrapping_add(0x1c), r4.wrapping_sub(1))
        .unwrap();
    let next_first = r7.wrapping_sub(r5.wrapping_mul(r6));
    m.write_u32(q.wrapping_add(0x18), next_first).unwrap();
    c.gpr[3] = q;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = r7;
    c.gpr[0] = next_first;
    call(c, 0x801b_5d80, c.pc + 68)
}

pub(super) fn load_low_word<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, 0x8000_0000 + OFF)?;
    Some(c.lr & !3)
}
