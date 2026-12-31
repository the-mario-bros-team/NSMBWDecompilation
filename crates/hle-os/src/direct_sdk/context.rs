//! E1 OSLoadContext. Frame offsets follow threads::CooperativeContextLoad
//! and src/audio/ax.rs::os_load_context. Each entry reads its own live
//! registers, including when the decoder splits the restore before RFI.

use super::{compare, Native};
use guest_cpu::{Cpu, MSR_EE, MSR_FP_FORCE, SPR_GQR0, SPR_SRR0, SPR_SRR1};
use guest_mem::Mem;

const ENTRY: u32 = 0x801a_ce30;
const CHECK_END: u32 = 0x801a_ce44;
const REWIND: u32 = 0x801a_ce54;
const LOAD_STATE: u32 = 0x801a_ce58;
const EXCEPTION: u32 = 0x801a_ce70;
const COOPERATIVE: u32 = 0x801a_ce80;
const RESTORE: u32 = 0x801a_ce84;
const RETURN: u32 = 0x801a_cf00;
const RFI: u32 = 0x801a_cf04;

const RAS_BEGIN: u32 = 0x801b_1140;
const RAS_END: u32 = 0x801b_114c;
const STATE: u32 = 0x1a2;
const EXCEPTION_BIT: u32 = 2;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTRY, 5) => (0x9277_a7b9_5831_8594, check_begin),
        (CHECK_END, 4) => (0x553e_5ce4_3524_5433, check_end),
        (LOAD_STATE, 6) => (0x1c17_6bff_a0e6_0a16, load_state),
        (EXCEPTION, 4) => (0xc24d_9b4f_63a7_d493, load_exception),
        (COOPERATIVE, 32) => (0x50a8_92f6_d15d_987f, restore::<true>),
        (RESTORE, 32) => (0xb175_41b8_32ce_768a, restore::<false>),
        (RETURN, 2) => (0x121c_e14a_2804_3790, return_from_interrupt),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn words<const N: usize>(mem: &Mem, address: u32) -> Option<[u32; N]> {
    let bytes: &[[u8; 4]; N] = mem
        .ram(address, 4 * N)?
        .as_chunks::<4>()
        .0
        .try_into()
        .ok()?;
    Some(bytes.map(u32::from_be_bytes))
}

fn check_begin(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let [saved_pc] = words(mem, cpu.gpr[3].wrapping_add(0x198))?;
    cpu.gpr[4] = RAS_BEGIN & 0xffff_0000;
    cpu.gpr[5] = RAS_BEGIN;
    cpu.gpr[6] = saved_pc;
    compare(cpu, saved_pc.cmp(&RAS_BEGIN));
    Some(if saved_pc > RAS_BEGIN {
        CHECK_END
    } else {
        LOAD_STATE
    })
}

fn check_end(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let saved_pc = cpu.gpr[6];
    cpu.gpr[4] = RAS_END & 0xffff_0000;
    cpu.gpr[0] = RAS_END;
    compare(cpu, saved_pc.cmp(&RAS_END));
    // The rewind store belongs to the fall-through block.
    Some(if saved_pc < RAS_END {
        REWIND
    } else {
        LOAD_STATE
    })
}

fn load_state(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let context = cpu.gpr[3];
    let low = words::<3>(mem, context)?;
    let state = u16::from_be_bytes(mem.ram(context.wrapping_add(STATE), 2)?.try_into().ok()?);
    let exception = u32::from(state) & EXCEPTION_BIT;
    cpu.gpr[..3].copy_from_slice(&low);
    cpu.gpr[4] = u32::from(state);
    cpu.gpr[5] = exception;
    compare(cpu, exception.cmp(&0));
    Some(if exception == 0 {
        COOPERATIVE
    } else {
        EXCEPTION
    })
}

fn load_exception(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let context = cpu.gpr[3];
    let start = context.wrapping_add(0x14);
    let state = cpu.gpr[4] & !EXCEPTION_BIT;
    // Check through the state halfword before the tracked store. The
    // following multiple load reads r5..r31 from the same RAM span.
    mem.ram(start, 0x1a4 - 0x14)?;
    mem.write_u16(context.wrapping_add(STATE), state as u16)
        .unwrap();
    cpu.gpr[4] = state;
    cpu.gpr[5..].copy_from_slice(&words::<27>(mem, start).unwrap());
    Some(RESTORE)
}

struct SavedControl {
    gqr1_to_7: [u32; 7],
    cr: u32,
    lr: u32,
    ctr: u32,
    xer: u32,
    srr0: u32,
    srr1: u32,
}

impl SavedControl {
    fn install(self, cpu: &mut Cpu) {
        cpu.spr[SPR_GQR0 + 1..SPR_GQR0 + 8].copy_from_slice(&self.gqr1_to_7);
        cpu.cr = self.cr;
        cpu.lr = self.lr;
        cpu.ctr = self.ctr;
        cpu.xer = self.xer;
        // guest_cpu::interp::op31 hides the shadow FP override on mfmsr.
        // The guest clears EE and RI before installing the return state.
        cpu.msr &= !(MSR_FP_FORCE | MSR_EE | 2);
        cpu.spr[SPR_SRR0] = self.srr0;
        cpu.spr[SPR_SRR1] = self.srr1;
    }
}

fn restore<const LOAD_NONVOLATILE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // Both paths stop after 32 instructions. The cooperative path starts
    // one instruction earlier and leaves the r3 load for the next block.
    let first = if LOAD_NONVOLATILE { 0x10 } else { 0x0c };
    let start = cpu.gpr[3].wrapping_add(first as u32);
    let frame = mem.ram(start, 0x1c4 - first)?.as_chunks::<4>().0;
    let word = |offset: usize| u32::from_be_bytes(frame[(offset - first) / 4]);
    if LOAD_NONVOLATILE {
        for i in 13..32 {
            cpu.gpr[i] = word(4 * i);
        }
    }
    let control = SavedControl {
        gqr1_to_7: std::array::from_fn(|i| word(0x1a8 + 4 * i)),
        cr: word(0x80),
        lr: word(0x84),
        ctr: word(0x88),
        xer: word(0x8c),
        srr0: word(0x198),
        srr1: word(0x19c),
    };
    control.install(cpu);
    cpu.gpr[4] = word(0x10);
    if LOAD_NONVOLATILE {
        Some(RETURN)
    } else {
        cpu.gpr[3] = word(0x0c);
        Some(RFI)
    }
}

fn return_from_interrupt(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let [r3] = words(mem, cpu.gpr[3].wrapping_add(0x0c))?;
    cpu.gpr[3] = r3;
    // Same MSR merge and aligned target as guest_cpu::interp::op19.
    const RFI_MASK: u32 = 0x87c0_ff73;
    cpu.msr = (cpu.msr & !RFI_MASK) | (cpu.spr[SPR_SRR1] & RFI_MASK);
    Some(cpu.spr[SPR_SRR0] & !3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::Stop;
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const FRAME: u32 = 0x8000_1000;
    const PCS: [u32; 7] = [
        ENTRY,
        CHECK_END,
        LOAD_STATE,
        EXCEPTION,
        COOPERATIVE,
        RESTORE,
        RETURN,
    ];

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
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32, context: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.cycles = 73;
        cpu.gpr = std::array::from_fn(|i| seed ^ (i as u32 * 0x0707_0707));
        cpu.gpr[3] = context;
        cpu.cr = seed ^ 0xf123_4567;
        cpu.xer = seed ^ 0xa000_0001;
        cpu.lr = !seed;
        cpu.ctr = seed;
        cpu.msr = !seed;
        cpu.spr[SPR_GQR0..SPR_GQR0 + 8].fill(seed);
        cpu.spr[SPR_SRR0] = seed;
        cpu.spr[SPR_SRR1] = seed.rotate_right(13);
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |cpu: &Cpu| {
            let mut s = Snap::saver();
            cpu.clone().snap(&mut s);
            s.into_bytes()
        };
        assert!(snapshot(cpu) == snapshot(expected));
        assert_eq!(cpu.exceptions, expected.exceptions);
        assert_eq!(cpu.calls, expected.calls);
        assert_eq!(cpu.tb_reads, expected.tb_reads);
    }

    #[test]
    fn rewind_is_a_separate_block_with_open_bounds() {
        let mut mem = memory();
        for (saved, next) in [
            (RAS_BEGIN, LOAD_STATE),
            (RAS_BEGIN + 4, REWIND),
            (RAS_END, LOAD_STATE),
        ] {
            let mut cpu = registers(ENTRY, FRAME, 0);
            mem.write_u32(FRAME + 0x198, saved).unwrap();
            mem.clear_dirty();
            let mut branch = check_begin(&mut cpu, &mut mem);
            assert_eq!(cpu.gpr[5], RAS_BEGIN);
            assert_eq!(cpu.gpr[6], saved);
            if branch == Some(CHECK_END) {
                branch = check_end(&mut cpu, &mut mem);
            }
            assert_eq!(branch, Some(next));
            assert_eq!(
                cpu.cr,
                if next == REWIND {
                    0x9123_4567
                } else {
                    0x3123_4567
                }
            );
            assert!(mem.dirty_pages().next().is_none());
        }
    }

    #[test]
    fn cooperative_and_exception_frames_stop_at_distinct_return_boundaries() {
        let mut mem = memory();
        for i in 0..0x1c4 / 4 {
            mem.write_u32(FRAME + 4 * i, i).unwrap();
        }
        mem.write_u32(FRAME + 0x198, 0x8000_0123).unwrap();
        mem.write_u32(FRAME + 0x19c, 0).unwrap();
        let view = mem.view();
        let chunk = view.offset(FRAME + STATE, 2).unwrap() / CHUNK;
        view.watch(chunk);
        let (page, _) = mem.mark_code(FRAME + STATE, 2).unwrap();
        for exception in [false, true] {
            let mut cpu = registers(LOAD_STATE, FRAME | 0x4000_0000, 0);
            mem.write_u16(FRAME + STATE, if exception { 0xffff } else { 0xfffd })
                .unwrap();
            mem.clear_dirty();
            let code = mem.code_gen(page);
            let watched = view.chunk_gen(chunk);
            let branch = load_state(&mut cpu, &mut mem);
            assert_eq!(cpu.gpr[..3], [0, 1, 2]);
            if exception {
                assert_eq!(branch, Some(EXCEPTION));
                assert_eq!(load_exception(&mut cpu, &mut mem), Some(RESTORE));
                assert_eq!(cpu.gpr[4], 0xfffd);
                assert_eq!(cpu.gpr[5], 5);
                assert_eq!(restore::<false>(&mut cpu, &mut mem), Some(RFI));
                assert_eq!(cpu.gpr[3], 3);
            } else {
                assert_eq!(branch, Some(COOPERATIVE));
                assert_eq!(restore::<true>(&mut cpu, &mut mem), Some(RETURN));
                assert_eq!(cpu.gpr[3], FRAME | 0x4000_0000);
                assert_eq!(cpu.gpr[5], 0);
            }
            assert_eq!(mem.read_u16(FRAME + STATE), Ok(0xfffd));
            assert_eq!(mem.is_dirty(FRAME), exception);
            assert_eq!(mem.code_gen(page), code + u32::from(exception));
            assert_eq!(view.chunk_gen(chunk), watched + u32::from(exception));
            assert_eq!([cpu.gpr[4], cpu.gpr[13], cpu.gpr[31]], [4, 13, 31]);
            assert_eq!([cpu.cr, cpu.lr, cpu.ctr, cpu.xer], [32, 33, 34, 35]);
            assert_eq!([cpu.gqr(0), cpu.gqr(1), cpu.gqr(7)], [0, 106, 112]);
            assert_eq!(cpu.msr, 0xfffe_7ffd);
            if !exception {
                assert_eq!(return_from_interrupt(&mut cpu, &mut mem), Some(0x8000_0120));
                assert_eq!(cpu.gpr[3], 3);
                assert_eq!(cpu.msr, 0x783e_008c);
            }
            assert_eq!((cpu.pc, cpu.cycles), (LOAD_STATE, 73));
        }
    }

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let before = cpu.clone();
        let epoch = mem.code_epoch();
        assert_eq!(run(cpu, mem), None);
        check_cpu(cpu, &before);
        assert_eq!(mem.code_epoch(), epoch);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn declines_devices_and_incomplete_frames_without_side_effects() {
        let mut mem = memory();
        for pc in PCS {
            assert!(select(pc, &[]).is_none() && select(pc, &[0]).is_none());
        }
        for (pc, run, end) in [
            (ENTRY, check_begin as Native, 0x19c),
            (LOAD_STATE, load_state, 0x1a4),
            (EXCEPTION, load_exception, 0x1a4),
            (COOPERATIVE, restore::<true>, 0x1c4),
            (RESTORE, restore::<false>, 0x1c4),
            (RETURN, return_from_interrupt, 0x10),
        ] {
            for base in [
                0xcc00_0000,
                0x8180_0000,
                0x9400_0001 - end,
                0xe000_4001 - end,
            ] {
                decline(run, &mut registers(pc, base, 1), &mut mem);
            }
        }
        // The store would wrap into RAM, but r5 would load from a hole.
        mem.mark_code(0x122, 2).unwrap();
        decline(
            load_exception,
            &mut registers(EXCEPTION, 0xffff_ff80, 1),
            &mut mem,
        );
    }

    fn check_writes(mem: &Mem, oracle: &Mem) {
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(mem: &mut Mem, oracle: &mut Mem, pc: u32, len: usize, run: Native) {
        let targets = [
            0,
            RAS_BEGIN - 1,
            RAS_BEGIN,
            RAS_BEGIN + 4,
            RAS_END - 1,
            RAS_END,
            RAS_END + 1,
            u32::MAX,
        ];
        for case in 0..32 {
            let context = [FRAME, 0xd000_2e5d, 0x1000_0003, 0xe000_3e3c][case / 8];
            let seed = (case as u32).wrapping_mul(0x9e37_79b9);
            for m in [&mut *mem, &mut *oracle] {
                let frame = m.ram_mut(context, 0x1c4).unwrap();
                for (i, field) in frame.chunks_exact_mut(4).enumerate() {
                    let value = seed.rotate_left(i as u32) ^ (i as u32 * 0x0101_0101);
                    field.copy_from_slice(&value.to_be_bytes());
                }
                m.write_u32(context + 0x198, targets[case % 8]).unwrap();
                m.write_u16(context + STATE, seed as u16).unwrap();
                m.clear_dirty();
            }
            let mut cpu = registers(pc, context, seed);
            cpu.gpr[6] = targets[7 - case % 8];
            let mut expected = cpu.clone();
            for _ in 0..len {
                assert!(expected.step(oracle).is_ok());
            }
            assert_eq!(run(&mut cpu, mem), Some(expected.pc));
            // Only the dispatcher retires the block. Undo retirement on
            // the reference, including its private CIA (initially zero).
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }

        // A late fault must leave the original prefix for the compiled
        // path. CHECK_END uses only registers, even with a bad context.
        let end = match pc {
            ENTRY => 0x19c,
            LOAD_STATE | EXCEPTION => 0x1a4,
            COOPERATIVE | RESTORE => 0x1c4,
            RETURN => 0x10,
            _ => return,
        };
        // Only the exception path can commit a store before a load fault.
        let store_then_fault = (pc == EXCEPTION).then_some(0xffff_ff80);
        for context in [0x8180_0001 - end, 0x9400_0000]
            .into_iter()
            .chain(store_then_fault)
        {
            mem.clear_dirty();
            oracle.clear_dirty();
            let mut cpu = registers(pc, context, 42);
            let mut expected = cpu.clone();
            let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
            let fault = step(&mut expected, oracle);
            assert!(matches!(fault, Err(Stop::Fault { .. })));
            decline(run, &mut cpu, mem);
            assert!(step(&mut cpu, mem) == fault);
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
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
            if !PCS.contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                mem.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                oracle.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(&mut mem, &mut oracle, pc, words.len(), run);
        }
        assert_eq!(seen, PCS.into());
    }
}
