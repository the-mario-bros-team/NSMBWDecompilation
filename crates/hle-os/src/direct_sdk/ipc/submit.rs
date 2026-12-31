//! E1 SDK IPC ring and synchronous wait boundaries, following
//! src/runtime/bt.rs::ios_ipc2. No device register is accessed here.

use super::{begin_frame, call, compare, end_frame, word, Cpu, Mem, Native, FLUSH};

const START: u32 = 0x8022_4910;
const FINISH: u32 = 0x8022_4b2c;
const RESTORE: u32 = 0x8022_4aec;
const QUEUE: u32 = 0x803d_9e80;
const RING: u32 = QUEUE + 16;
const SLOTS: u32 = 16;
const PENDING: u32 = 0x5d18;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (START, 11) => (0x9cf5_b3c5_dd94_fd62, enter),
        (0x8022_4944, 2) => (0xf5e8_ad46_31fe_f94b, zero::<4, 0x8022_494c, 0x8022_4954>),
        (0x8022_494c, 2) => (0xafdc_e5e6_dd91_0296, wait::<true>),
        (0x8022_4954, 3) => (0x180d_b57b_8869_2a2b, flush),
        (0x8022_4964, 8) => (0x3716_1a14_432b_394c, inspect::<true>),
        (0x8022_498c, 9) => (0xe068_83a3_26bb_26bc, capacity),
        (0x8022_49b8, 16) => (0x5e93_d74f_1776_1986, enqueue),
        (0x8022_49f8, 2) => (0x1750_df32_2434_f06b, zero::<31, 0x8022_4a20, 0x8022_4a00>),
        (0x8022_4a20, 3) => (0x71b6_5ec6_894e_cf27, pending),
        (0x8022_4a2c, 6) => (0x3e03_cb61_35ae_09ee, inspect::<false>),
        (0x8022_4a4c, 5) => (0xfca6_ee26_728e_c9d0, empty),
        (0x8022_4a60, 8) => (0x9b65_7427_b3fe_5962, front),
        (0x8022_4a80, 3) => (0xaa41_615e_e5e5_1042, check_request),
        (0x8022_4a98, 3) => (0x25a4_4b05_c066_ce34, write_address),
        (0x8022_4aa4, 14) => (0xc6c9_d611_96cc_ba07, dequeue),
        (0x8022_4adc, 4) => (0x6a28_76f8_04e7_dbe4, acknowledge),
        (0x8022_4aec, 2) => (0x5b2a_0e0e_6ec9_bd48, zero::<29, 0x8022_4af4, 0x8022_4afc>),
        (0x8022_4af4, 2) => (0xc2d9_95cb_880e_8cbb, wait::<false>),
        (0x8022_4afc, 2) => (0x8243_d928_f741_7ae6, restore),
        (0x8022_4b04, 2) => (0x5b2a_120e_6ec9_c414, zero::<29, 0x8022_4b0c, 0x8022_4b10>),
        (0x8022_4b0c, 3) => (0x9bcb_89a3_d6e1_ae4d, result),
        (0x8022_4b10, 2) => (0x49f8_e1c0_80e4_e3ba, zero::<28, FINISH, 0x8022_4b18>),
        (0x8022_4b18, 2) => (0x5b29_fa0e_6ec9_9b4c, zero::<29, 0x8022_4b20, FINISH>),
        (0x8022_4b20, 3) => (0x9a57_f0bd_3367_80ea, free),
        (0x8022_4b2c, 9) => (0x61b9_99af_16db_fd67, finish),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn zero<const REG: usize, const YES: u32, const NO: u32>(
    cpu: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = cpu.gpr[REG] as i32;
    compare(cpu, value.cmp(&0));
    Some(if value == 0 { YES } else { NO })
}

pub(super) fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    begin_frame(cpu, mem)?;
    for i in (28..32).rev() {
        mem.write_u32(cpu.gpr[1] + 16 + 4 * (i - 28) as u32, cpu.gpr[i])
            .unwrap();
    }
    cpu.gpr[28] = cpu.gpr[3];
    cpu.gpr[29] = cpu.gpr[4];
    zero::<3, 0x8022_493c, 0x8022_4944>(cpu, mem)
}

fn wait<const INIT: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[28].wrapping_add(0x2c);
    if INIT {
        call(cpu, 0x801b_4b20, 0x8022_4954)
    } else {
        call(cpu, 0x801b_5c90, 0x8022_4afc)
    }
}

fn flush(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[28];
    cpu.gpr[4] = 32;
    call(cpu, FLUSH, 0x8022_4960)
}

struct QueueCounts {
    enqueued: u32,
    dequeued: u32,
}

impl QueueCounts {
    fn read(mem: &Mem) -> Option<Self> {
        Some(Self {
            enqueued: word(mem, QUEUE + 4)?,
            dequeued: word(mem, QUEUE)?,
        })
    }
}

fn inspect<const PUSH: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let q = QueueCounts::read(mem)?;
    if PUSH {
        cpu.gpr[30] = cpu.gpr[3];
        cpu.gpr[31] = 0;
    }
    cpu.gpr[0] = q.enqueued;
    cpu.gpr[3] = QUEUE;
    cpu.gpr[4] = q.dequeued;
    compare(cpu, q.enqueued.cmp(&q.dequeued));
    Some(match (PUSH, q.enqueued < q.dequeued) {
        (true, true) => 0x8022_4984,
        (true, false) => 0x8022_498c,
        (false, true) => 0x8022_4a44,
        (false, false) => 0x8022_4a4c,
    })
}

fn capacity(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let used = cpu.gpr[0].wrapping_sub(cpu.gpr[4]);
    // Keep the SDK's wrapping capacity probe and both scratch values.
    cpu.gpr[4] = used;
    cpu.gpr[3] = used | !SLOTS;
    cpu.gpr[0] = cpu.gpr[3].wrapping_sub(used.wrapping_sub(SLOTS) >> 1) >> 31;
    zero::<0, 0x8022_49b8, 0x8022_49b0>(cpu, mem)
}

pub(super) fn enqueue(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let request = cpu.gpr[28];
    let descriptor = request.wrapping_add(8);
    let push = word(mem, QUEUE + 12)?;
    if push >= SLOTS {
        return None;
    }
    let entry = RING + 4 * push;
    mem.ram(entry, 4)?;
    mem.ram(descriptor, 4)?;
    let next = (push + 1) & (SLOTS - 1);
    let count = word(mem, QUEUE + 4)?.wrapping_add(1);
    mem.write_u32(entry, request).unwrap();
    mem.write_u32(QUEUE + 12, next).unwrap();
    mem.write_u32(QUEUE + 4, count).unwrap();
    // A request can alias one of the three published words.
    cpu.gpr[0] = count;
    cpu.gpr[3] = request;
    cpu.gpr[4] = word(mem, descriptor).unwrap();
    cpu.gpr[5] = next;
    cpu.gpr[6] = QUEUE;
    call(cpu, 0x8022_6370, 0x8022_49f8)
}

fn pending(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let count = word(mem, cpu.gpr[13].wrapping_sub(PENDING))? as i32;
    cpu.gpr[0] = count as u32;
    compare(cpu, count.cmp(&0));
    Some(if count > 0 { 0x8022_4a2c } else { RESTORE })
}

fn empty(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = u32::from(cpu.gpr[0] == cpu.gpr[4]);
    zero::<0, 0x8022_4a60, RESTORE>(cpu, mem)
}

fn front(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = word(mem, QUEUE + 8)?.wrapping_mul(4);
    let request = word(mem, RING.wrapping_add(offset))?;
    cpu.gpr[0] = offset;
    cpu.gpr[3] = QUEUE.wrapping_add(offset);
    cpu.gpr[4] = request;
    zero::<4, RESTORE, 0x8022_4a80>(cpu, mem)
}

fn check_request(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = word(mem, cpu.gpr[4].wrapping_add(40))?;
    zero::<0, 0x8022_4a98, 0x8022_4a8c>(cpu, mem)
}

fn write_address(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = 0;
    cpu.gpr[4] = cpu.gpr[4].wrapping_sub(0x8000_0000);
    call(cpu, 0x8022_4350, 0x8022_4aa4)
}

pub(super) fn dequeue(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pending = cpu.gpr[13].wrapping_sub(PENDING);
    let pop = word(mem, QUEUE + 8)?;
    let count = word(mem, QUEUE)?.wrapping_add(1);
    let next = pop.wrapping_add(1) & (SLOTS - 1);
    // Do not cache a count across an aliased queue update.
    let a = mem.ram(pending, 4)?.as_ptr().addr();
    let b = mem.ram(QUEUE, 12)?.as_ptr().addr();
    if a < b + 12 && b < a + 4 {
        return None;
    }
    let remaining = word(mem, pending)?.wrapping_sub(1);
    mem.write_u32(QUEUE, count).unwrap();
    mem.write_u32(QUEUE + 8, next).unwrap();
    mem.write_u32(pending, remaining).unwrap();
    cpu.gpr[0] = remaining;
    cpu.gpr[3] = 1;
    cpu.gpr[4] = next;
    cpu.gpr[5] = pop;
    cpu.gpr[6] = QUEUE;
    cpu.gpr[7] = 0x803e_0000;
    call(cpu, 0x8022_4340, 0x8022_4adc)
}

fn acknowledge(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = cpu.gpr[3] & 0x30;
    cpu.gpr[4] = cpu.gpr[0] | 1;
    cpu.gpr[3] = 1;
    call(cpu, 0x8022_4350, RESTORE)
}

fn restore(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[30];
    call(cpu, 0x801b_1180, 0x8022_4b04)
}

fn result(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[31] = word(mem, cpu.gpr[28].wrapping_add(4))?;
    zero::<28, FINISH, 0x8022_4b18>(cpu, mem)
}

fn free(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = word(mem, cpu.gpr[13].wrapping_sub(PENDING - 4))?;
    cpu.gpr[4] = cpu.gpr[28];
    call(cpu, 0x8022_60c0, FINISH)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let start = cpu.gpr[1].wrapping_add(16);
    let frame = mem.ram(start, 24)?;
    let saved: [u32; 4] =
        std::array::from_fn(|i| u32::from_be_bytes(frame[4 * i..4 * i + 4].try_into().unwrap()));
    let value = cpu.gpr[31];
    let target = end_frame(cpu, mem)?;
    cpu.gpr[3] = value;
    cpu.gpr[28..].copy_from_slice(&saved);
    Some(target)
}
