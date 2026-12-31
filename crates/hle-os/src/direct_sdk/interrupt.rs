//! E1 __OSDispatchInterrupt. Only the register tests and RAM lookups.
//! Device reads, calls (including scheduler and handler entry) and special
//! register accesses stay with the compiled path. Never scan past a poll.

use super::{compare, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

// Mask words and priority table from src/runtime/os.rs::os_dispatch_interrupt.
const MASK0: u32 = 0x8000_00c4;
const MASK1: u32 = 0x8000_00c8;
const PRIORITIES: u32 = 0x8033_3a68;
const HANDLERS_SDA: u32 = 0x4fa8;
const NO_HANDLER: u32 = 0x801b_1894;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801b_1640, 2) => (0xf5b3_d1d5_c2fc_726b, enabled),
        (0x801b_1650, 3) => (0x2465_ea6e_51ae_1060, begin_sources),
        (0x801b_16a0, 2) => (0x28fa_0a79_875d_7133, source::<31, 0x40, 0, 0x2c>),
        (0x801b_16b8, 3) => (0xf7ce_584b_70a3_a272, source::<4, 0x20, 0x0400_0000, 4>),
        (0x801b_16bc, 2) => (0x0525_bd1a_ed5c_7f22, source::<4, 0x20, 0, 4>),
        (0x801b_16c8, 2) => (0xd0ac_c9df_a2b0_fa96, source::<4, 0x80, 0, 4>),
        (0x801b_16d0, 3) => (0x9e9b_ad03_84dc_3ad4, source::<31, 0x20, 0x0100_0000, 0x14>),
        (0x801b_16d4, 2) => (0xc1b4_c586_8946_d0b9, source::<31, 0x20, 0, 0x14>),
        (0x801b_16f0, 2) => (0x59f7_f492_272c_d9cb, source::<31, 0x10, 0, 0x78>),
        (0x801b_1770, 2) => (0x0a23_1f66_8104_0d3f, source::<31, 0x2000, 0, 4>),
        (0x801b_177c, 2) => (0x739d_12ec_388b_6ba1, source::<31, 0x1000, 0, 4>),
        (0x801b_1788, 2) => (0xdb39_18d7_e79f_5300, source::<31, 0x400, 0, 4>),
        (0x801b_1790, 3) => (0x8f8a_aa0d_7781_37a6, source::<31, 0x200, 0x1000, 4>),
        (0x801b_1794, 2) => (0x6415_0d48_875a_af26, source::<31, 0x200, 0, 4>),
        (0x801b_17a0, 2) => (0x53ca_3592_ccf6_93a4, source::<31, 0x100, 0, 4>),
        (0x801b_17a8, 3) => (0xd8c8_be8c_71eb_3184, source::<31, 0x8, 0x80, 4>),
        (0x801b_17ac, 2) => (0x6ce5_6306_bc8e_7c54, source::<31, 0x8, 0, 4>),
        (0x801b_17b4, 3) => (0x59a2_1d76_0880_775e, source::<31, 0x4, 0x800, 4>),
        (0x801b_17b8, 2) => (0xd74b_cbd0_03c9_80d6, source::<31, 0x4, 0, 4>),
        (0x801b_17c4, 2) => (0xf454_464b_d737_3bb0, source::<31, 0x2, 0, 4>),
        (0x801b_17d0, 2) => (0xeb84_008d_a203_89b2, source::<31, 0x800, 0, 4>),
        (0x801b_17dc, 2) => (0x5966_c76b_542e_ec62, source::<31, 0x1, 0, 4>),
        (0x801b_17e8, 2) => (0x41ce_0b85_d301_8365, source::<31, 0x4000, 0, 4>),
        (0x801b_17f0, 7) => (0x19a9_3a72_4f73_6be6, apply_masks::<true>),
        (0x801b_17f4, 6) => (0x3efa_bd0d_c8a4_01a6, apply_masks::<false>),
        (0x801b_180c, 6) => (0x6307_c500_003c_4eae, priority::<true>),
        (0x801b_1818, 3) => (0xdb68_a28d_39c6_4531, priority::<false>),
        (0x801b_1824, 3) => (0x8447_e448_aa6c_379d, interrupt_number),
        (0x801b_1830, 2) => (0x599d_546a_3944_6cd4, advance),
        (0x801b_1838, 5) => (0xc149_2fa2_430d_3d61, lookup_handler),
        (0x801b_184c, 2) => (0x3fc0_fe8f_a322_65d5, check_number),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn enabled(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = cpu.gpr[31] & cpu.gpr[0];
    cpu.gpr[0] = bits;
    compare(cpu, (bits as i32).cmp(&0));
    Some(if bits == 0 { 0x801b_1648 } else { 0x801b_1650 })
}

fn begin_sources(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let first = cpu.gpr[31] & 0x80;
    cpu.gpr[0] = 0;
    compare(cpu, first.cmp(&0));
    Some(if first == 0 { 0x801b_16a0 } else { 0x801b_165c })
}

// Three-instruction entries first accumulate a previously tested source.
// SKIP is the branch distance in bytes past the fall-through PC.
fn source<const REG: usize, const MASK: u32, const SET: u32, const SKIP: u32>(
    cpu: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let next = cpu.pc + if SET == 0 { 8 } else { 12 };
    let bits = cpu.gpr[REG] & MASK;
    cpu.gpr[0] |= SET;
    cpu.gpr[3] = bits;
    compare(cpu, bits.cmp(&0));
    Some(if bits == 0 { next + SKIP } else { next })
}

fn apply_masks<const LAST_SOURCE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mask0 = word(mem, MASK0)?;
    let mask1 = word(mem, MASK1)?;
    if LAST_SOURCE {
        cpu.gpr[0] |= 0x10;
    }
    let pending = cpu.gpr[0] & !(mask0 | mask1);
    cpu.gpr[3] = pending;
    cpu.gpr[4] = mask0;
    compare(cpu, (pending as i32).cmp(&0));
    Some(if pending == 0 {
        NO_HANDLER
    } else {
        0x801b_180c
    })
}

fn priority<const FIRST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let cursor = if FIRST { PRIORITIES } else { cpu.gpr[4] };
    let matched = cpu.gpr[3] & word(mem, cursor)?;
    cpu.gpr[4] = cursor;
    cpu.gpr[0] = matched;
    compare(cpu, (matched as i32).cmp(&0));
    Some(if matched == 0 {
        0x801b_1830
    } else {
        0x801b_1824
    })
}

fn advance(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(4);
    Some(0x801b_1818)
}

fn interrupt_number(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let number = cpu.gpr[0].leading_zeros();
    cpu.gpr[0] = number;
    cpu.gpr[29] = number; // 0..=32, unchanged by signed halfword extension.
    Some(0x801b_1838)
}

fn lookup_handler(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // Inputs can change at every boundary. Never assume r29 is in 0..=32.
    let offset = cpu.gpr[29] << 2;
    let table = word(mem, cpu.gpr[13].wrapping_sub(HANDLERS_SDA))?;
    let handler = word(mem, table.wrapping_add(offset))?;
    cpu.gpr[0] = offset;
    cpu.gpr[3] = table;
    cpu.gpr[31] = handler;
    compare(cpu, (handler as i32).cmp(&0));
    Some(if handler == 0 {
        NO_HANDLER
    } else {
        0x801b_184c
    })
}

fn check_number(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let order = (cpu.gpr[29] as i32).cmp(&4);
    compare(cpu, order);
    Some(if order.is_gt() {
        0x801b_1854
    } else {
        0x801b_186c
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK};

    const SLOT: u32 = 0x8000_2000;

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

    fn registers(pc: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| seed ^ (i as u32 * 0x0707_0707));
        cpu.gpr[13] = SLOT + HANDLERS_SDA;
        cpu.cr = seed ^ 0xf123_4567;
        cpu.xer = seed ^ (XER_SO | XER_CA);
        cpu.lr = seed.rotate_left(17);
        cpu.ctr = !seed;
        cpu.msr = seed;
        cpu.cycles = 97;
        cpu.calls = 13;
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |c: &Cpu| {
            let mut s = Snap::saver();
            c.clone().snap(&mut s);
            s.into_bytes()
        };
        assert!(snapshot(cpu) == snapshot(expected));
        assert_eq!(cpu.calls, expected.calls);
        assert_eq!(cpu.tb_reads, expected.tb_reads);
        assert_eq!(cpu.exceptions, expected.exceptions);
    }

    #[test]
    fn source_tests_preserve_the_unrelated_flags_and_previous_bits() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_1640, 0);
        cpu.gpr[0] = u32::MAX;
        cpu.gpr[31] = 0x8000_0080;
        assert_eq!(enabled(&mut cpu, &mut mem), Some(0x801b_1650));
        assert_eq!((cpu.gpr[0], cpu.cr), (0x8000_0080, 0x9123_4567));
        assert_eq!(begin_sources(&mut cpu, &mut mem), Some(0x801b_165c));
        assert_eq!((cpu.gpr[0], cpu.cr), (0, 0x5123_4567));

        cpu.pc = 0x801b_16b8;
        cpu.gpr[0] = 1;
        for (bits, target, cr) in [
            (0, 0x801b_16c8, 0x3123_4567),
            (0x20, 0x801b_16c4, 0x5123_4567),
        ] {
            cpu.gpr[4] = bits | 0x80;
            assert_eq!(
                source::<4, 0x20, 0x0400_0000, 4>(&mut cpu, &mut mem),
                Some(target)
            );
            assert_eq!((cpu.gpr[0], cpu.gpr[3], cpu.cr), (0x0400_0001, bits, cr));
        }
        assert_eq!(cpu.xer, XER_CA | XER_SO);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn priority_scan_reloads_live_ram_one_entry_at_a_time() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_17f0, 0);
        cpu.gpr[0] = 0x8000_0001;
        mem.write_u32(MASK0, 1).unwrap();
        mem.write_u32(MASK1, 0x8000_0010).unwrap();
        assert_eq!(apply_masks::<true>(&mut cpu, &mut mem), Some(NO_HANDLER));
        assert_eq!((cpu.gpr[0], cpu.gpr[3], cpu.gpr[4]), (0x8000_0011, 0, 1));
        mem.write_u32(MASK1, 0).unwrap();
        assert_eq!(apply_masks::<false>(&mut cpu, &mut mem), Some(0x801b_180c));
        assert_eq!(cpu.gpr[3], 0x8000_0010);
        mem.write_u32(PRIORITIES, 1).unwrap();
        mem.write_u32(PRIORITIES + 4, 0x10).unwrap();
        assert_eq!(priority::<true>(&mut cpu, &mut mem), Some(0x801b_1830));
        assert_eq!((cpu.gpr[4], cpu.gpr[0]), (PRIORITIES, 0));
        assert_eq!(advance(&mut cpu, &mut mem), Some(0x801b_1818));
        assert_eq!((cpu.gpr[4], cpu.gpr[0]), (PRIORITIES + 4, 0));
        let view = mem.view();
        let chunk = view.offset(PRIORITIES, 8).unwrap() / CHUNK;
        view.watch(chunk);
        mem.mark_code(PRIORITIES, 8).unwrap();
        mem.write_u32((PRIORITIES + 4) | 0x4000_0000, u32::MAX)
            .unwrap();
        let epoch = mem.code_epoch();
        let watched = view.chunk_gen(chunk);
        mem.clear_dirty();
        assert_eq!(priority::<false>(&mut cpu, &mut mem), Some(0x801b_1824));
        assert_eq!((cpu.gpr[0], cpu.cr), (0x8000_0010, 0x9123_4567));
        assert_eq!(interrupt_number(&mut cpu, &mut mem), Some(0x801b_1838));
        assert_eq!((cpu.gpr[0], cpu.gpr[29]), (0, 0));
        assert_eq!(mem.code_epoch(), epoch);
        assert_eq!(view.chunk_gen(chunk), watched);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn handler_lookup_wraps_and_rechecks_the_live_number() {
        let mut mem = memory();
        let mut cpu = registers(0x801b_1838, 0);
        cpu.gpr[29] = 0x4000_0001;
        mem.write_u32(SLOT, 0xffff_fffc).unwrap();
        mem.write_u32(0, 0).unwrap();
        assert_eq!(lookup_handler(&mut cpu, &mut mem), Some(NO_HANDLER));
        assert_eq!((cpu.gpr[0], cpu.gpr[3], cpu.gpr[31]), (4, 0xffff_fffc, 0));
        mem.write_u32(0x8000_0000, 0x8000_1000).unwrap();
        mem.clear_dirty();
        assert_eq!(lookup_handler(&mut cpu, &mut mem), Some(0x801b_184c));
        assert_eq!((cpu.gpr[31], cpu.cr), (0x8000_1000, 0x9123_4567));
        for (number, next, flags) in [
            (u32::MAX, 0x801b_186c, 9),
            (4, 0x801b_186c, 3),
            (5, 0x801b_1854, 5),
        ] {
            cpu.gpr[29] = number;
            assert_eq!(check_number(&mut cpu, &mut mem), Some(next));
            assert_eq!(cpu.cr_field(0), flags);
        }
        assert!(mem.dirty_pages().next().is_none());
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
    fn device_or_incomplete_word_declines_before_register_changes() {
        let mut mem = memory();
        for bad in [
            0xcc00_0000,
            0x0c00_0000,
            0x817f_fffd,
            0x93ff_fffe,
            0xe000_3fff,
        ] {
            let mut cpu = registers(0x801b_1818, 7);
            cpu.gpr[4] = bad;
            mem.write_u32(SLOT, bad - 4).unwrap();
            mem.clear_dirty();
            decline(priority::<false>, &mut cpu, &mut mem);
            cpu.pc = 0x801b_1838;
            cpu.gpr[29] = 1;
            decline(lookup_handler, &mut cpu, &mut mem);
            cpu.gpr[13] = bad + HANDLERS_SDA;
            decline(lookup_handler, &mut cpu, &mut mem);
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        let mut cpu = registers(pc, seed);
        let bits = match case {
            0 => 0,
            1 => u32::MAX,
            2..=33 => 1 << (case - 2),
            _ => seed,
        };
        cpu.gpr[0] = if pc == 0x801b_1640 { !seed } else { bits };
        if matches!(pc, 0x801b_180c | 0x801b_1818) {
            cpu.gpr[3] = bits;
            cpu.gpr[0] = seed.rotate_right(9);
        }
        cpu.gpr[4] = bits.rotate_right(5);
        cpu.gpr[29] = [0, 4, 5, 32, u32::MAX, 0x8000_0000, 0x4000_0001, seed][case % 8];
        cpu.gpr[31] = if case < 34 {
            bits
        } else {
            seed.rotate_left(13)
        };
        let target = [0xc000_2000, 0x9000_2fff, 0x1000_0123, 0xe000_3ffc][case % 4];
        match pc {
            0x801b_17f0 | 0x801b_17f4 => {
                mem.write_u32(MASK0, seed.rotate_left(7)).unwrap();
                mem.write_u32(MASK1, seed.rotate_right(11)).unwrap();
            }
            0x801b_180c => mem.write_u32(PRIORITIES, !seed).unwrap(),
            0x801b_1818 => {
                cpu.gpr[4] = target;
                mem.write_u32(target, !seed).unwrap();
            }
            0x801b_1838 => {
                // Include aliases of the pointer itself and wrapped offsets.
                let table = target.wrapping_sub(cpu.gpr[29] << 2);
                mem.write_u32(SLOT, table).unwrap();
                if target != 0xc000_2000 {
                    mem.write_u32(target, if case % 3 == 0 { 0 } else { seed })
                        .unwrap();
                }
            }
            _ => {}
        }
        mem.clear_dirty();
        cpu
    }

    fn compare_steps(pc: u32, len: usize, run: Native, mem: &mut Mem) {
        let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
        for case in 0..48 {
            let mut cpu = example(pc, case, mem);
            let mut reference = cpu.clone();
            assert!(step(&mut reference, mem).is_ok());
            assert!(run(&mut cpu, mem) == Some(reference.pc));
            // Undo retirement on the reference, including the private CIA.
            reference.finish_native_leaf(0);
            reference.pc = pc;
            reference.cycles -= len as u64;
            check_cpu(&cpu, &reference);
            assert!(mem.dirty_pages().next().is_none());
        }

        // A fault on either lookup must leave the original instruction
        // prefix to the fallback, including any completed register writes.
        let mut cpu = registers(pc, 19);
        match pc {
            0x801b_1818 => cpu.gpr[4] = 0x817f_fffe,
            0x801b_1838 => {
                cpu.gpr[29] = 1;
                mem.write_u32(SLOT, 0x93ff_fffc).unwrap();
            }
            _ => return,
        }
        mem.clear_dirty();
        let mut reference = cpu.clone();
        let fault = step(&mut reference, mem);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check_cpu(&cpu, &reference);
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
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801b_1610..0x801b_1910).contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                mem.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(pc, words.len(), run, &mut mem);
        }
        assert_eq!(seen.len(), 31);
    }
}
