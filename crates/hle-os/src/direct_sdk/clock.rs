//! Adjusted clock reads and tick conversions on E1. The live time-base
//! read and interrupt transitions stay separate, as in ram_alarm_cancel.
//! Recorded or replayed timer reads stay on the CPU path.

use super::Native;
use guest_cpu::{Cpu, CYCLES_PER_TICK, XER_CA};
use guest_mem::Mem;

const TIMEBASE: u32 = 0x801b_5f80;
const READ: u32 = 0x801b_5fb0;
const SAMPLE: u32 = 0x801b_5fcc;
const ADJUST: u32 = 0x801b_5fd4;
const RETURN: u32 = 0x801b_5ff0;
const CONVERT: u32 = 0x801b_6020;
const ADD: u32 = 0x801b_6040;
const FINISH: u32 = 0x801b_6058;
const OFFSET: u32 = 0x8000_30d8;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (TIMEBASE, 5) => (0x1cf5_bcee_94fd_13c5, timebase::<true>),
        (0x801b_5fa0, 2) => (0x8334_bf0b_48eb_23f7, timebase::<false>),
        (READ, 7) => (0x5694_36d4_938e_143e, enter::<true>),
        (SAMPLE, 2) => (0xf1b7_4cf2_ac9a_df01, sample),
        (ADJUST, 7) => (0x39c4_ec4c_6973_0e16, adjust::<true>),
        (RETURN, 9) => (0x4b89_f2ac_a497_1e07, finish::<true>),
        (CONVERT, 8) => (0xb11b_3603_51de_0fb9, enter::<false>),
        (ADD, 6) => (0x0363_650c_5368_d3bc, adjust::<false>),
        (FINISH, 8) => (0xea28_ab18_e384_db1b, finish::<false>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// A read observes cycles after its instruction retires. The dispatcher
// charges the entire block on return. Leave recorded and replayed reads
// to the CPU so its log, cursor and mismatch behavior remain authoritative.
fn timebase<const PAIR: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if cpu.tb_record.is_some() || cpu.tb_replay.is_some() {
        return None;
    }
    let reads = if PAIR { 3 } else { 1 };
    cpu.cycles.checked_add(if PAIR { 5 } else { 2 })?;
    let count = cpu.tb_reads.checked_add(reads)?;
    let start = cpu.timebase();
    let phase = cpu.cycles % CYCLES_PER_TICK;
    let at = |step: u64| start.wrapping_add((phase + step) / CYCLES_PER_TICK);
    cpu.tb_reads = count;
    if !PAIR {
        cpu.gpr[3] = at(1) as u32;
        return Some(cpu.lr & !3);
    }
    let before = (at(1) >> 32) as u32;
    let after = (at(3) >> 32) as u32;
    cpu.gpr[3] = before;
    cpu.gpr[4] = at(2) as u32;
    cpu.gpr[5] = after;
    super::compare(cpu, (before as i32).cmp(&(after as i32)));
    // Return to the dispatcher even for a retry, preserving the poll.
    Some(if before == after {
        0x801b_5f94
    } else {
        TIMEBASE
    })
}

fn call(cpu: &mut Cpu, link: u32, target: u32) -> Option<u32> {
    cpu.lr = link;
    cpu.calls += 1;
    Some(target)
}

// The sampling frame also saves r29. Conversion preserves its incoming
// ticks across the disable call instead of reading the time base.
fn enter<const SAMPLE_TIME: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let size = if SAMPLE_TIME { 32 } else { 16 };
    let sp = cpu.gpr[1].wrapping_sub(size);
    mem.ram(sp, size as usize + 8)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + size + 4, cpu.lr).unwrap();
    mem.write_u32(sp + size - 4, cpu.gpr[31]).unwrap();
    mem.write_u32(sp + size - 8, cpu.gpr[30]).unwrap();
    if SAMPLE_TIME {
        mem.write_u32(sp + size - 12, cpu.gpr[29]).unwrap();
    } else {
        cpu.gpr[31] = cpu.gpr[3];
        cpu.gpr[30] = cpu.gpr[4];
    }
    cpu.gpr[1] = sp;
    cpu.gpr[0] = cpu.lr;
    call(cpu, if SAMPLE_TIME { SAMPLE } else { ADD }, 0x801b_1140)
}

fn sample(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[31] = cpu.gpr[3];
    call(cpu, ADJUST, 0x801b_5f80)
}

// Reconstruct both halves on each invocation. The offset may have
// changed during the preceding call, even through a mirrored stack.
struct ClockOffset {
    high: u32,
    low: u32,
}

impl ClockOffset {
    fn read(mem: &Mem) -> Option<Self> {
        let bytes = mem.ram(OFFSET, 8)?;
        Some(Self {
            high: u32::from_be_bytes(bytes[..4].try_into().ok()?),
            low: u32::from_be_bytes(bytes[4..].try_into().ok()?),
        })
    }

    fn add(&self, high: u32, low: u32) -> (u32, u32, bool) {
        let base = ((self.high as u64) << 32) | self.low as u64;
        let ticks = ((high as u64) << 32) | low as u64;
        let (result, carry) = ticks.overflowing_add(base);
        ((result >> 32) as u32, result as u32, carry)
    }
}

fn adjust<const SAMPLE_TIME: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = ClockOffset::read(mem)?;
    let (high, low, carry) = if SAMPLE_TIME {
        offset.add(cpu.gpr[3], cpu.gpr[4])
    } else {
        offset.add(cpu.gpr[31], cpu.gpr[30])
    };
    cpu.xer = (cpu.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    cpu.gpr[0] = offset.high;
    if SAMPLE_TIME {
        cpu.gpr[3] = cpu.gpr[31];
        cpu.gpr[5] = offset.low;
        cpu.gpr[6] = 0x8000_0000;
        cpu.gpr[29] = low;
        cpu.gpr[30] = high;
    } else {
        cpu.gpr[4] = offset.low;
        cpu.gpr[5] = 0x8000_0000;
        cpu.gpr[30] = low;
        cpu.gpr[31] = high;
    }
    call(cpu, if SAMPLE_TIME { RETURN } else { FINISH }, 0x801b_1180)
}

fn finish<const SAMPLE_TIME: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_add(if SAMPLE_TIME { 32 } else { 16 });
    let saved = mem.ram(
        sp.wrapping_sub(if SAMPLE_TIME { 12 } else { 8 }),
        if SAMPLE_TIME { 20 } else { 16 },
    )?;
    let at = |index: usize| u32::from_be_bytes(saved[index..index + 4].try_into().unwrap());
    let first = if SAMPLE_TIME { 4 } else { 0 };
    let lr = at(first + 12);
    if SAMPLE_TIME {
        cpu.gpr[3] = cpu.gpr[30];
        cpu.gpr[4] = cpu.gpr[29];
        cpu.gpr[29] = at(0);
    } else {
        cpu.gpr[3] = cpu.gpr[31];
        cpu.gpr[4] = cpu.gpr[30];
    }
    cpu.gpr[30] = at(first);
    cpu.gpr[31] = at(first + 4);
    cpu.gpr[0] = lr;
    cpu.gpr[1] = sp;
    cpu.lr = lr;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};

    const SP: u32 = 0x9000_8041;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for a in [SP - 64, OFFSET - 64, END - 128] {
            mem.mark_code(a, 128).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| 0x8123_4500 + i as u32);
        cpu.gpr[1] = SP;
        cpu.lr = 0x8010_2003;
        cpu.cr = 0x1234_5678;
        cpu.xer = XER_SO | XER_CA;
        cpu.calls = 10;
        cpu.cycles = 17;
        cpu
    }

    #[test]
    fn clock_reloads_offset_and_restores_caller_after_interrupts() {
        let mut mem = memory();
        let mut cpu = registers(READ);
        let saved = cpu.gpr;
        assert_eq!(enter::<true>(&mut cpu, &mut mem), Some(0x801b_1140));
        assert_eq!(cpu.lr, SAMPLE);
        cpu.gpr[3] = 1;
        assert_eq!(sample(&mut cpu, &mut mem), Some(0x801b_5f80));
        assert_eq!(cpu.lr, ADJUST);
        mem.write_u64(OFFSET | 0x4000_0000, 1).unwrap();
        cpu.gpr[3] = 12;
        cpu.gpr[4] = u32::MAX;
        assert_eq!(adjust::<true>(&mut cpu, &mut mem), Some(0x801b_1180));
        assert_eq!((cpu.gpr[3], cpu.xer, cpu.lr), (1, XER_SO, RETURN));
        cpu.gpr[3] = 0;
        assert_eq!(finish::<true>(&mut cpu, &mut mem), Some(0x8010_2000));
        assert_eq!((cpu.gpr[3], cpu.gpr[4]), (13, 0));
        assert_eq!(cpu.gpr[29..], saved[29..]);
        assert_eq!(
            (cpu.gpr[1], cpu.calls, cpu.cycles, cpu.pc),
            (SP, 13, 17, READ)
        );
    }

    #[test]
    fn conversion_preserves_high_carry_and_skips_sampling() {
        let mut mem = memory();
        let mut cpu = registers(CONVERT);
        cpu.gpr[3] = u32::MAX;
        cpu.gpr[4] = u32::MAX;
        cpu.xer = XER_SO;
        mem.write_u64(OFFSET, 3).unwrap();
        assert_eq!(enter::<false>(&mut cpu, &mut mem), Some(0x801b_1140));
        cpu.gpr[3] = 0;
        assert_eq!(cpu.lr, ADD);
        assert_eq!(adjust::<false>(&mut cpu, &mut mem), Some(0x801b_1180));
        assert_eq!((cpu.gpr[3], cpu.xer, cpu.lr), (0, XER_SO | XER_CA, FINISH));
        assert_eq!(finish::<false>(&mut cpu, &mut mem), Some(0x8010_2000));
        assert_eq!((cpu.gpr[3], cpu.gpr[4], cpu.calls), (0, 2, 12));
    }

    #[test]
    fn partial_frame_and_device_addresses_decline_cleanly() {
        let mut mem = memory();
        let mut cpu = registers(READ);
        for sp in [END - 4, 0xcc00_0100] {
            cpu.gpr[1] = sp;
            decline(enter::<true>, &mut cpu, &mut mem);
            decline(enter::<false>, &mut cpu, &mut mem);
            decline(finish::<true>, &mut cpu, &mut mem);
            decline(finish::<false>, &mut cpu, &mut mem);
        }
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        let limits = [
            0u64,
            1,
            u32::MAX as u64,
            1 << 32,
            i64::MAX as u64,
            1 << 63,
            0x9abc_def0_1234_5678,
            u64::MAX,
        ];
        for i in 0..64 {
            let (ticks, offset) = (limits[i / 8], limits[i % 8]);
            let mut cpu = registers(pc);
            cpu.gpr[1] = [SP, SP | 0x4000_0000, OFFSET, OFFSET + 8][i % 4];
            cpu.gpr[3] = (ticks >> 32) as u32;
            cpu.gpr[4] = ticks as u32;
            cpu.gpr[31] = cpu.gpr[3].rotate_left(7);
            cpu.gpr[30] = cpu.gpr[4].rotate_right(9);
            cpu.gpr[29] = i as u32;
            cpu.xer = [0, XER_CA, XER_SO, XER_CA | XER_SO][i % 4];
            for m in [&mut *mem, &mut *oracle] {
                m.write_u64(cpu.gpr[1] + 20, ticks).unwrap();
                m.write_u64(cpu.gpr[1] + 28, !ticks).unwrap();
                m.write_u32(cpu.gpr[1] + 36, offset as u32).unwrap();
                m.write_u64(OFFSET, offset).unwrap();
                m.clear_dirty();
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut cpu, mem), Some(expected.pc));
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&cpu, &expected, mem, oracle);
        }
        let mut cpu = registers(pc);
        cpu.gpr[1] = match pc {
            READ | CONVERT => END - 4,
            RETURN => END - 36,
            FINISH => END - 20,
            _ => return,
        };
        mem.clear_dirty();
        oracle.clear_dirty();
        let mut expected = cpu.clone();
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check(&cpu, &expected, mem, oracle);
    }

    #[test]
    fn recorded_clock_calls_match_steps_and_reject_patches() {
        recorded(READ..0x801b_6078, 7, memory, select, differential);
    }

    #[test]
    fn high_half_rollover_yields_before_retry() {
        let mut cpu = registers(TIMEBASE);
        let mut mem = memory();
        cpu.cycles = (1u64 << 32) * CYCLES_PER_TICK - 2;
        let cycles = cpu.cycles;
        assert_eq!(timebase::<true>(&mut cpu, &mut mem), Some(TIMEBASE));
        assert_eq!(&cpu.gpr[3..=5], &[0, 0, 1]);
        assert_eq!((cpu.tb_reads, cpu.cycles, cpu.pc), (3, cycles, TIMEBASE));
        cpu.cycles += 5;
        assert_eq!(timebase::<true>(&mut cpu, &mut mem), Some(0x801b_5f94));
        assert_eq!(&cpu.gpr[3..=5], &[1, 0, 1]);
        assert_eq!(cpu.tb_reads, 6);
    }

    #[test]
    fn checker_observed_reads_keep_their_original_path() {
        let mut mem = memory();
        let mut cpu = registers(TIMEBASE);
        cpu.tb_record = Some(Box::default());
        decline(timebase::<true>, &mut cpu, &mut mem);
        decline(timebase::<false>, &mut cpu, &mut mem);
        assert!(cpu.tb_record.take().unwrap().reads.is_empty());
        let mut log = guest_cpu::TbLog::default();
        log.reads.push((268, 0x1234_5678));
        cpu.tb_replay = Some(Box::new(log));
        decline(timebase::<true>, &mut cpu, &mut mem);
        decline(timebase::<false>, &mut cpu, &mut mem);
        let log = cpu.tb_replay.take().unwrap();
        assert!(!log.bad && log.next == 0);
        cpu.cycles = u64::MAX - 1;
        decline(timebase::<true>, &mut cpu, &mut mem);
        decline(timebase::<false>, &mut cpu, &mut mem);
    }

    fn timer_cases(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        for tick in [
            0,
            1,
            0x7fff_ffff,
            0xffff_ffff,
            0x1_ffff_ffff,
            0x7fff_ffff_ffff_ffff / CYCLES_PER_TICK,
        ] {
            for phase in 0..CYCLES_PER_TICK {
                let mut cpu = registers(pc);
                cpu.cycles = tick * CYCLES_PER_TICK + phase;
                cpu.tb_reads = 17;
                if phase % 2 == 0 {
                    cpu.xer = 0;
                }
                let mut expected = cpu.clone();
                for _ in 0..len {
                    assert!(expected.step(oracle).is_ok());
                }
                assert_eq!(run(&mut cpu, mem), Some(expected.pc));
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= len as u64;
                check(&cpu, &expected, mem, oracle);
            }
        }
    }

    #[test]
    fn recorded_timebase_reads_match_steps_at_every_tick_phase() {
        recorded(TIMEBASE..READ, 2, memory, select, timer_cases);
    }
}
