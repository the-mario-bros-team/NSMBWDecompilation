//! Checked E1 WPAD reports and management. Field widths follow WPADControlBlock
//! in src/game/layouts.rs. Load the current slot again at each guest read.
//! Calls stop at the target and the dispatcher handles every poll.
//! The manager module handles setup and queue transfers between calls.

use super::{compare, word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

mod report;
mod sample;
#[cfg(test)]
mod validation;

pub(super) const TABLE: u32 = 0x8039_e330;
pub(super) const CURSORS_160: u32 = 0x160;
pub(super) const CURSORS_5EC: u32 = 0x5ec;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_ed3c, 13) => (0x0161_8442_0673_7146, channel::<true>),
        (0x801d_ed60, 4) => (0x9a90_a91e_9c80_4baf, channel::<false>),
        (0x801d_ed70, 4) => (0x967b_9159_b724_7513, check_tick),
        (0x801d_ed84, 5) => (0xbb50_f0ec_968b_6b5d, difference::<24, CURSORS_5EC>),
        (0x801d_eda8, 2) => (0x6dc9_f862_d0f7_439c, check_difference),
        (0x801d_edb0, 2) => (0xb271_3591_9182_9bfd, empty),
        (0x801d_edec, 2) => (0x6099_b33f_c2f3_40dc, check_result::<0x801d_f070>),
        (0x801d_f070, 4) => (0xbaa6_71ae_2dbd_9c55, increment_tick),
        (0x801d_f080, 5) => (0xc5cc_e381_791b_780b, store_tick::<true>),
        (0x801d_f084, 4) => (0x02c1_3371_b8b0_cf04, store_tick::<false>),
        (0x801d_f0a0, 5) => (0xdc85_ca30_9079_1481, difference::<25, CURSORS_160>),
        (0x801d_f0c4, 2) => (0x6dc9_f862_d0f7_439c, check_difference),
        (0x801d_f0cc, 2) => (0xb271_3591_9182_9bfd, empty),
        (0x801d_f108, 2) => (0x6099_5b3f_c2f2_ab54, check_result::<0x801d_f374>),
        (0x801d_f374, 4) => (0x4516_db27_3ad4_5bf9, check_flag),
        (0x801d_f384, 2) => (0xecdd_c9cd_d1b1_ed41, call_disable_interrupts),
        (0x801d_f38c, 5) => (0x44f6_7bc1_94fe_235d, difference::<24, CURSORS_160>),
        (0x801d_f3b0, 2) => (0x87c6_5d62_dfaf_2b39, check_positive),
        (0x801d_f3c4, 3) => (0x3b0d_67c3_05e2_db77, check_second_tick),
        (0x801d_f44c, 4) => (0x3049_d50e_3571_d4b2, check_8d0),
        (0x801d_f468, 4) => (0x274c_285a_541c_a9a2, reset_second_tick),
        (0x801d_f478, 2) => (0xdd2a_4d88_0b7a_bf6e, call_channel),
        (0x801d_f480, 4) => (0xcfc2_0c41_db7f_55bd, check_991),
        (0x801d_f4ac, 6) => (0x8ed2_fc18_f635_2967, next_channel),
        (0x801d_f4c4, 28) => (0x39d4_c570_8bc0_c0dc, advance_counters),
        _ => return report::select(pc, words).or_else(|| sample::select(pc, words)),
    };
    (super::fingerprint(words) == expected).then_some(run)
}

pub(super) fn call(cpu: &mut Cpu, target: u32, resume: u32) -> Option<u32> {
    cpu.lr = resume;
    cpu.calls += 1;
    Some(target)
}

// Both word tests keep the slot's pointer live alongside the signed value.
struct ControllerState {
    controller: u32,
    value: i32,
}

impl ControllerState {
    fn load(mem: &Mem, slot: u32, offset: u32) -> Option<Self> {
        let controller = word(mem, slot)?;
        let value = word(mem, controller.wrapping_add(offset))? as i32;
        Some(Self { controller, value })
    }

    fn compare_zero(&self, cpu: &mut Cpu, reg: usize) {
        cpu.gpr[reg] = self.controller;
        cpu.gpr[0] = self.value as u32;
        compare(cpu, self.value.cmp(&0));
    }
}

pub(super) fn channel<const FIRST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let slot = if FIRST { TABLE } else { cpu.gpr[23] };
    let state = ControllerState::load(mem, slot, 0x8d8)?;
    if FIRST {
        cpu.gpr[20] = 0;
        cpu.gpr[21] = cpu.gpr[13].wrapping_sub(0x4c04);
        cpu.gpr[22] = cpu.gpr[13].wrapping_sub(0x4c08);
        cpu.gpr[23] = slot;
        cpu.gpr[28..].copy_from_slice(&[0x8000_0000, 0, 16, 1]);
    }
    state.compare_zero(cpu, 24);
    Some(if state.value == 0 {
        0x801d_f480
    } else {
        0x801d_ed70
    })
}

fn check_tick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let tick = mem.ram(cpu.gpr[22], 1)?[0];
    cpu.gpr[0] = u32::from(tick);
    cpu.gpr[26] = 0;
    compare(cpu, tick.cmp(&5));
    Some(if tick == 5 { 0x801d_ed80 } else { 0x801d_f070 })
}

pub(super) fn difference<const REG: usize, const OFFSET: u32>(
    cpu: &mut Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let pair = mem.ram(cpu.gpr[REG].wrapping_add(OFFSET), 2)?;
    let first = u32::from(pair[0]);
    let delta = u32::from(pair[1]).wrapping_sub(first);
    // The full subtraction stays live in r0. Only the low byte is signed.
    let signed = delta as i8 as i32;
    cpu.gpr[0] = delta;
    cpu.gpr[4] = first;
    cpu.gpr[17] = signed as u32;
    compare(cpu, signed.cmp(&0));
    Some(cpu.pc + if signed < 0 { 0x14 } else { 0x20 })
}

fn check_difference(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let delta = cpu.gpr[17] as i32;
    compare(cpu, delta.cmp(&0));
    Some(cpu.pc + if delta == 0 { 8 } else { 16 })
}

fn empty(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = 0;
    Some(cpu.pc + 0x3c)
}

fn check_result<const ZERO: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = cpu.gpr[0] as i32;
    compare(cpu, result.cmp(&0));
    Some(if result == 0 { ZERO } else { cpu.pc + 8 })
}

pub(super) fn increment_tick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let tick = u32::from(mem.ram(cpu.gpr[22], 1)?[0]);
    cpu.gpr[3] = tick;
    cpu.gpr[0] = tick + 1;
    compare(cpu, tick.cmp(&5));
    Some(if tick == 5 { 0x801d_f080 } else { 0x801d_f084 })
}

fn store_tick<const FROM_R3: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let tick = if FROM_R3 { cpu.gpr[3] } else { cpu.gpr[0] };
    let slot = cpu.gpr[23];
    mem.ram(cpu.gpr[22], 1)?;
    mem.ram(slot, 4)?;
    mem.write_u8(cpu.gpr[22], tick as u8).unwrap();
    // The byte store can alias any byte of the following pointer load.
    cpu.gpr[25] = mem.read_u32(slot).unwrap();
    cpu.gpr[0] = tick;
    let flag = cpu.gpr[26] as i32;
    compare(cpu, flag.cmp(&0));
    Some(if flag == 0 { 0x801d_f09c } else { 0x801d_f094 })
}

fn check_flag(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = cpu.gpr[26] as i32;
    cpu.gpr[0] = cpu.gpr[26];
    compare(cpu, flag.cmp(&1));
    Some(if flag == 1 { 0x801d_f3b8 } else { 0x801d_f384 })
}

fn call_disable_interrupts(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[24] = word(mem, cpu.gpr[23])?;
    call(cpu, 0x801b_1140, 0x801d_f38c)
}

fn check_positive(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let delta = cpu.gpr[17] as i32;
    compare(cpu, delta.cmp(&0));
    Some(if delta > 0 { 0x801d_f3b8 } else { 0x801d_f3c4 })
}

fn check_second_tick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let tick = mem.ram(cpu.gpr[21], 1)?[0];
    cpu.gpr[0] = u32::from(tick);
    compare(cpu, tick.cmp(&5));
    Some(if tick == 5 { 0x801d_f3d0 } else { 0x801d_f44c })
}

fn check_8d0(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let state = ControllerState::load(mem, cpu.gpr[23], 0x8d0)?;
    state.compare_zero(cpu, 3);
    Some(if state.value == 0 {
        0x801d_f468
    } else {
        0x801d_f45c
    })
}

fn reset_second_tick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    mem.ram(cpu.gpr[21], 1)?;
    mem.write_u8(cpu.gpr[21], 0).unwrap();
    cpu.gpr[0] = 0;
    cpu.gpr[3] = cpu.gpr[20];
    call(cpu, 0x801d_e9d0, 0x801d_f478)
}

fn call_channel(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[20];
    call(cpu, 0x801d_df00, 0x801d_f480)
}

fn check_991(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let controller = word(mem, cpu.gpr[23])?;
    let state = mem.ram(controller.wrapping_add(0x991), 1)?[0];
    cpu.gpr[4] = controller;
    cpu.gpr[0] = u32::from(state);
    compare(cpu, state.cmp(&0));
    Some(if state == 0 { 0x801d_f4ac } else { 0x801d_f490 })
}

fn next_channel(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let channel = cpu.gpr[20].wrapping_add(1);
    cpu.gpr[20] = channel;
    cpu.gpr[21] = cpu.gpr[21].wrapping_add(1);
    cpu.gpr[22] = cpu.gpr[22].wrapping_add(1);
    cpu.gpr[23] = cpu.gpr[23].wrapping_add(4);
    compare(cpu, (channel as i32).cmp(&4));
    Some(if (channel as i32) < 4 {
        0x801d_ed60
    } else {
        0x801d_f4c4
    })
}

struct Counter {
    next: u32,
    reset_mask: u32,
}

impl Counter {
    fn advance(value: u32, limit: u32) -> Self {
        // The sign mask is all ones only for equality. Overflow of the
        // stored byte or halfword must remain visible in the register.
        let reset_mask = 0u32.wrapping_sub(u32::from(value == limit));
        Self {
            next: (value + 1) & !reset_mask,
            reset_mask,
        }
    }
}

fn advance_counters(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = cpu.gpr[13].wrapping_sub(0x4c0e);
    let fields = mem.ram(base, 6)?;
    let first = Counter::advance(u32::from(u16::from_be_bytes([fields[0], fields[1]])), 10);
    let byte = u32::from(fields[2]);
    let last = u32::from(u16::from_be_bytes([fields[4], fields[5]]));
    let second = Counter::advance(byte, 5);
    let third = Counter::advance(last, 60_000);
    // Keep all three tracked stores separate and leave the padding intact.
    mem.write_u16(base, first.next as u16).unwrap();
    mem.write_u8(base + 2, second.next as u8).unwrap();
    mem.write_u16(base + 4, third.next as u16).unwrap();
    cpu.gpr[0] = third.next;
    cpu.gpr[3] = third.reset_mask;
    cpu.gpr[4] = second.next;
    cpu.gpr[5] = second.reset_mask;
    cpu.gpr[6] = first.next;
    cpu.gpr[7] = first.reset_mask;
    cpu.gpr[8] = byte;
    cpu.gpr[9] = last;
    // The final arithmetic shift discards set bits only for a reset.
    cpu.xer = (cpu.xer & !XER_CA) | (third.reset_mask & XER_CA);
    call(cpu, 0x801f_f91c, 0x801d_f534)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, MSR_EE, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const SLOT: u32 = 0x8000_2100;
    const COUNTERS: u32 = 0x8000_3ffc;
    const CONTROL: u32 = 0x9000_2001;
    const OTHER: u32 = 0xe000_1000;

    struct NoIo;
    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write")
        }
    }

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        mem.mark_code(COUNTERS, 16).unwrap();
        mem.mark_code(SLOT, 4).unwrap();
        mem
    }

    fn registers(pc: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| seed ^ (i as u32 * 0x0707_0707));
        cpu.gpr[13] = COUNTERS + 0x4c0e;
        cpu.gpr[21] = COUNTERS + 10;
        cpu.gpr[22] = COUNTERS + 6;
        cpu.gpr[23] = SLOT;
        cpu.gpr[24] = CONTROL;
        cpu.gpr[25] = OTHER;
        cpu.msr = MSR_EE ^ seed;
        cpu.xer = XER_SO ^ seed;
        cpu.cr = 0x4123_4567 ^ seed;
        cpu.lr = !seed;
        cpu.ctr = seed;
        cpu.cycles = 37;
        cpu.calls = 8;
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |cpu: &Cpu| {
            let mut data = Snap::saver();
            cpu.clone().snap(&mut data);
            data.into_bytes()
        };
        assert!(snapshot(cpu) == snapshot(expected));
        assert!(cpu.calls == expected.calls);
        assert!(cpu.exceptions == expected.exceptions);
        assert!(cpu.tb_reads == expected.tb_reads);
    }

    #[test]
    fn channel_iteration_reloads_live_slots_and_stops_at_calls() {
        let mut mem = memory();
        let mut cpu = registers(0x801d_ed3c, 0);
        mem.write_u32(TABLE, CONTROL).unwrap();
        mem.write_u32(CONTROL + 0x8d8, u32::MAX).unwrap();
        assert_eq!(channel::<true>(&mut cpu, &mut mem), Some(0x801d_ed70));
        assert_eq!(
            cpu.gpr[20..25],
            [0, COUNTERS + 10, COUNTERS + 6, TABLE, CONTROL]
        );
        assert_eq!(cpu.cr_field(0), 9);
        mem.write_u32(TABLE, OTHER).unwrap();
        assert_eq!(
            call_disable_interrupts(&mut cpu, &mut mem),
            Some(0x801b_1140)
        );
        assert_eq!(cpu.gpr[24], OTHER);
        assert_eq!((cpu.lr, cpu.calls, cpu.msr), (0x801d_f38c, 9, MSR_EE));
        for channel_id in 1..=4 {
            let next = if channel_id < 4 {
                0x801d_ed60
            } else {
                0x801d_f4c4
            };
            assert_eq!(next_channel(&mut cpu, &mut mem), Some(next));
            assert_eq!(cpu.gpr[20], channel_id);
            assert_eq!(cpu.gpr[23], TABLE + 4 * channel_id);
        }
        assert_eq!((cpu.pc, cpu.cycles), (0x801d_ed3c, 37));
    }

    #[test]
    fn cursor_difference_sign_extends_only_the_low_byte() {
        let mut cpu = registers(0x801d_ed84, 0);
        let mut mem = memory();
        for (pair, delta, signed, branch) in [
            (0x00ff, 255, -1, 0x801d_ed98),
            (0xff00, -255, 1, 0x801d_eda4),
            (0x8080, 0, 0, 0x801d_eda4),
            (0x0080, 128, -128, 0x801d_ed98),
        ] {
            mem.write_u16(CONTROL + CURSORS_5EC, pair).unwrap();
            assert_eq!(
                difference::<24, CURSORS_5EC>(&mut cpu, &mut mem),
                Some(branch)
            );
            assert_eq!(cpu.gpr[4], u32::from(pair >> 8));
            assert_eq!((cpu.gpr[0] as i32, cpu.gpr[17] as i32), (delta, signed));
        }
    }

    #[test]
    fn mirrored_byte_store_precedes_the_slot_read() {
        let mut mem = memory();
        let mut cpu = registers(0x801d_f080, 0);
        cpu.gpr[3] = 0x1234_abcd;
        cpu.gpr[22] = (SLOT | 0x4000_0000) + 1;
        cpu.gpr[26] = 0;
        mem.write_u32(SLOT, CONTROL).unwrap();
        mem.clear_dirty();
        let epoch = mem.code_epoch();
        assert_eq!(store_tick::<true>(&mut cpu, &mut mem), Some(0x801d_f09c));
        assert_eq!(cpu.gpr[0], 0x1234_abcd);
        assert_eq!(cpu.gpr[25], 0x90cd_2001);
        assert_eq!(mem.dirty_pages().count(), 1);
        assert_eq!(mem.code_epoch(), epoch + 1);
    }

    #[test]
    fn counter_reset_carry_width_padding_and_write_notifications() {
        let mut mem = memory();
        let mut cpu = registers(0x801d_f4c4, 0);
        let view = mem.view();
        let chunk = view.offset(COUNTERS, 6).unwrap() / CHUNK;
        view.watch(chunk);
        for (first, second, third, outputs, carry) in [
            (10, 5, 60_000, [0, 0, 0], XER_CA),
            (11, 6, 60_001, [12, 7, 60_002], 0),
            (u16::MAX, u8::MAX, u16::MAX, [65_536, 256, 65_536], 0),
        ] {
            mem.write_u16(COUNTERS, first).unwrap();
            mem.write_u8(COUNTERS + 2, second).unwrap();
            mem.write_u8(COUNTERS + 3, 0xa5).unwrap();
            mem.write_u16(COUNTERS + 4, third).unwrap();
            mem.clear_dirty();
            let epoch = mem.code_epoch();
            let generation = view.chunk_gen(chunk);
            assert_eq!(advance_counters(&mut cpu, &mut mem), Some(0x801f_f91c));
            assert_eq!([cpu.gpr[6], cpu.gpr[4], cpu.gpr[0]], outputs);
            assert_eq!(cpu.xer, XER_SO | carry);
            assert_eq!(cpu.lr, 0x801d_f534);
            assert_eq!(mem.read_u16(COUNTERS), Ok(outputs[0] as u16));
            assert_eq!(mem.read_u8(COUNTERS + 2), Ok(outputs[1] as u8));
            assert_eq!(mem.read_u8(COUNTERS + 3), Ok(0xa5));
            assert_eq!(mem.read_u16(COUNTERS + 4), Ok(outputs[2] as u16));
            assert_eq!(mem.dirty_pages().count(), 2);
            assert_eq!(mem.code_epoch(), epoch + 3);
            assert_eq!(view.chunk_gen(chunk), generation + 3);
        }
    }

    #[test]
    fn devices_and_partial_ranges_decline_before_mutation() {
        let mut mem = memory();
        mem.write_u32(TABLE, 0xcc00_0000).unwrap();
        mem.write_u32(SLOT, 0x8180_0000 - 0x8d0 - 2).unwrap();
        mem.clear_dirty();
        let epoch = mem.code_epoch();
        let cases: &[(Native, usize, u32)] = &[
            (channel::<true>, 23, SLOT),
            (channel::<false>, 23, SLOT),
            (check_tick, 22, 0xcc00_0000),
            (difference::<24, CURSORS_5EC>, 24, 0x817f_ffff - CURSORS_5EC),
            (difference::<25, CURSORS_160>, 25, 0xcc00_0000),
            (increment_tick, 22, 0x9400_0000),
            (store_tick::<true>, 23, 0x93ff_fffd),
            (store_tick::<false>, 23, 0xcc00_0000),
            (store_tick::<false>, 22, 0xcc00_0000),
            (call_disable_interrupts, 23, 0xcc00_0000),
            (check_second_tick, 21, 0xcc00_0000),
            (check_8d0, 23, SLOT),
            (reset_second_tick, 21, 0xcc00_0000),
            (check_991, 23, SLOT),
            (advance_counters, 13, 0x8180_0000 + 0x4c09),
            (advance_counters, 13, 0xcc00_0000 + 0x4c0e),
        ];
        for &(run, reg, addr) in cases {
            let mut cpu = registers(0x801d_ed3c, 7);
            cpu.gpr[reg] = addr;
            let before = cpu.clone();
            assert!(run(&mut cpu, &mut mem).is_none());
            check_cpu(&cpu, &before);
            assert_eq!(mem.code_epoch(), epoch);
            assert!(mem.dirty_pages().next().is_none());
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        let mut cpu = registers(pc, seed);
        let index = case % 8;
        let values = [0, 1, 2, 3, 4, u32::MAX, 0x7fff_ffff, 0x8000_0000];
        cpu.gpr[0] = values[index];
        cpu.gpr[17] = values[index ^ 1];
        cpu.gpr[20] = values[index ^ 2];
        cpu.gpr[26] = values[index ^ 3];
        if matches!(pc, 0x801d_ed60 | 0x801d_f384) {
            cpu.gpr[24] = seed;
        }
        let tick = [0, 4, 5, 6, 7, 127, 128, 255][index];
        let pair = [0, 0x0102, 0x100f, 0x0080, 0xff00, 0x7fff, 0x00ff, 0x8080][index];
        let first = [0, 9, 10, 11, 0xffff, 1, 0x8000, 2][index];
        let last = [0, 60_000, 59_999, 60_001, 0x8000, 0xffff, 60_000, 1][index];
        mem.write_u32(TABLE, OTHER).unwrap();
        mem.write_u32(SLOT, CONTROL).unwrap();
        mem.write_u32(OTHER + 0x8d8, values[index ^ 4]).unwrap();
        mem.write_u32(CONTROL + 0x8d8, values[index ^ 5]).unwrap();
        mem.write_u32(CONTROL + 0x8d0, values[index ^ 6]).unwrap();
        mem.write_u8(CONTROL + 0x991, tick).unwrap();
        mem.write_u16(CONTROL + CURSORS_5EC, pair).unwrap();
        mem.write_u16(CONTROL + CURSORS_160, !pair).unwrap();
        mem.write_u16(OTHER + CURSORS_160, pair).unwrap();
        mem.write_u16(COUNTERS, first).unwrap();
        mem.write_u8(COUNTERS + 2, tick).unwrap();
        mem.write_u16(COUNTERS + 4, last).unwrap();
        mem.write_u8(cpu.gpr[21], tick ^ 1).unwrap();
        mem.write_u8(cpu.gpr[22], tick).unwrap();
        if case >= 8 {
            match pc {
                0x801d_f080 | 0x801d_f084 => cpu.gpr[22] = (SLOT | 0x4000_0000) + case as u32 % 4,
                0x801d_f4ac => cpu.gpr[21..24].fill(u32::MAX),
                0x801d_ed3c => cpu.gpr[13] = seed,
                _ => cpu.gpr[23] |= 0x4000_0000,
            }
        }
        mem.clear_dirty();
        cpu
    }

    fn compare_steps(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
        for case in 0..16 {
            let mut cpu = example(pc, case, mem);
            let mut expected = example(pc, case, oracle);
            assert!(step(&mut expected, oracle).is_ok());
            assert!(run(&mut cpu, mem) == Some(expected.pc));
            // Undo only the dispatcher's retirement on the reference.
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            assert!(mem.code_epoch() == oracle.code_epoch());
            assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
            for page in oracle.dirty_pages() {
                let size = 1 << CODE_PAGE_SHIFT;
                assert!(mem.ram(page, size) == oracle.ram(page, size));
            }
        }
        // A fault after the byte store belongs to the fallback path. It
        // must see the original state and notify observers exactly once.
        if matches!(pc, 0x801d_f080 | 0x801d_f084) {
            let mut cpu = example(pc, 1, mem);
            let mut expected = example(pc, 1, oracle);
            cpu.gpr[23] = 0x817f_fffd;
            expected.gpr[23] = cpu.gpr[23];
            assert!(run(&mut cpu, mem).is_none());
            check_cpu(&cpu, &expected);
            assert!(mem.dirty_pages().next().is_none());
            let fault = step(&mut expected, oracle);
            assert!(matches!(fault, Err(Stop::Fault { .. })));
            assert!(step(&mut cpu, mem) == fault);
            check_cpu(&cpu, &expected);
            assert!(mem.code_epoch() == oracle.code_epoch());
            assert!(mem.ram(COUNTERS, 16) == oracle.ram(COUNTERS, 16));
        }
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801d_ed3c..0x801d_f534).contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|field| u32::from_str_radix(field, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(words.len() > 1);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                for m in [&mut mem, &mut oracle] {
                    m.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                }
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(pc, words.len(), run, &mut mem, &mut oracle);
        }
        assert_eq!(seen.len(), 25);
    }
}
