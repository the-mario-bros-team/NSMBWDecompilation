//! E1 signed division (`src/runtime/cpp.rs::div2i`). Keep the normalized
//! shift and trial subtraction separate from accepting a quotient bit.
//! Only the live registers and the two saved signs cross a block boundary.

use super::{compare, store, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x802d_cec4, 3) => (0x39bc_189a_757c_29d6, enter),
        (0x802d_ced0, 5) => (0xf325_6675_ffb1_0db9, divisor_sign::<true>),
        (0x802d_ced8, 3) => (0x8d9b_4f09_d83f_fdf1, divisor_sign::<false>),
        (0x802d_ceec, 5) => (0x7cb1_c3c7_dbbf_8eb7, dividend_zeros),
        (0x802d_cf00, 5) => (0xf360_7d20_2f74_5632, divisor_zeros::<true>),
        (0x802d_cf04, 4) => (0xc18d_1e43_4696_0025, divisor_zeros::<false>),
        (0x802d_cf14, 4) => (0x51b1_0fc7_8660_c4dd, compare_widths),
        (0x802d_cf24, 8) => (0x93a7_bab0_4f44_365b, normalize),
        (0x802d_cf50, 8) => (0x9b73_14af_07c1_ffe7, initial_remainder),
        (0x802d_cf70, 3) => (0xef01_8c12_40b5_8788, high_quotient),
        (0x802d_cf90, 9) => (0x6462_56e8_e513_2d81, trial::<true>),
        (0x802d_cf98, 7) => (0xf86e_380f_d4ac_cba7, trial::<false>),
        (0x802d_cfb4, 4) => (0x1d8b_ab11_5bbb_7409, accept),
        (0x802d_cfc4, 6) => (0x373f_0eb4_c5b4_8042, finish),
        (0x802d_cfdc, 4) => (0x6c1a_882c_499b_163e, negate_result),
        (0x802d_cfec, 4) => (0xe11b_f4b9_f823_667c, leave::<true>),
        (0x802d_cff4, 2) => (0x60dd_d942_28f9_905c, leave::<false>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn pair(cpu: &Cpu, high: usize) -> u64 {
    (u64::from(cpu.gpr[high]) << 32) | u64::from(cpu.gpr[high + 1])
}

fn set_pair(cpu: &mut Cpu, high: usize, value: u64) {
    cpu.gpr[high] = (value >> 32) as u32;
    cpu.gpr[high + 1] = value as u32;
}

fn carry(cpu: &mut Cpu, bit: bool) {
    cpu.xer = (cpu.xer & !XER_CA) | if bit { XER_CA } else { 0 };
}

fn negate(cpu: &mut Cpu) {
    let value = pair(cpu, 3);
    set_pair(cpu, 3, value.wrapping_neg());
    carry(cpu, value == 0);
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[1].wrapping_sub(16);
    store(mem, frame, cpu.gpr[1])?;
    cpu.gpr[1] = frame;
    let sign = cpu.gpr[3] & 0x8000_0000;
    cpu.gpr[9] = sign;
    compare(cpu, (sign as i32).cmp(&0));
    Some(if sign == 0 { 0x802d_ced8 } else { 0x802d_ced0 })
}

fn divisor_sign<const NEGATE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[1].wrapping_add(8), cpu.gpr[9])?;
    if NEGATE {
        negate(cpu);
    }
    let sign = cpu.gpr[5] & 0x8000_0000;
    cpu.gpr[10] = sign;
    compare(cpu, (sign as i32).cmp(&0));
    Some(if sign == 0 { 0x802d_ceec } else { 0x802d_cee4 })
}

fn dividend_zeros(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, cpu.gpr[1].wrapping_add(12), cpu.gpr[10])?;
    let high = cpu.gpr[3];
    cpu.gpr[0] = high.leading_zeros();
    cpu.gpr[9] = cpu.gpr[4].leading_zeros();
    compare(cpu, (high as i32).cmp(&0));
    Some(if high == 0 { 0x802d_cf00 } else { 0x802d_cf04 })
}

fn divisor_zeros<const LOW_DIVIDEND: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if LOW_DIVIDEND {
        cpu.gpr[0] = cpu.gpr[9].wrapping_add(32);
    }
    let high = cpu.gpr[5];
    cpu.gpr[9] = high.leading_zeros();
    cpu.gpr[10] = cpu.gpr[6].leading_zeros();
    compare(cpu, (high as i32).cmp(&0));
    Some(if high == 0 { 0x802d_cf14 } else { 0x802d_cf18 })
}

fn compare_widths(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let zeros = cpu.gpr[0];
    cpu.gpr[9] = cpu.gpr[10].wrapping_add(32);
    let order = (zeros as i32).cmp(&(cpu.gpr[9] as i32));
    compare(cpu, order);
    cpu.gpr[10] = 64u32.wrapping_sub(zeros);
    carry(cpu, zeros <= 64);
    Some(if order.is_gt() {
        0x802d_cfec
    } else {
        0x802d_cf24
    })
}

fn normalize(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let zeros = cpu.gpr[9].wrapping_add(1);
    let padding = 64u32.wrapping_sub(zeros);
    carry(cpu, zeros <= 64);
    let bits = cpu.gpr[10].wrapping_sub(padding);
    cpu.gpr[0] = cpu.gpr[0].wrapping_add(padding);
    cpu.gpr[7] = bits.wrapping_sub(32);
    cpu.gpr[9] = bits;
    cpu.ctr = bits;
    let order = (bits as i32).cmp(&32);
    compare(cpu, order);
    Some(if order.is_lt() {
        0x802d_cf50
    } else {
        0x802d_cf44
    })
}

// Word shifts use six count bits. Counts 32..63 produce zero, even if
// the block starts with a count outside the usual normalization range.
fn left(value: u32, count: u32) -> u32 {
    value.checked_shl(count & 63).unwrap_or(0)
}

fn initial_remainder(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = cpu.gpr[9];
    let right = |word: u32| word.checked_shr(bits & 63).unwrap_or(0);
    cpu.gpr[7] = right(cpu.gpr[3]);
    cpu.gpr[8] = right(cpu.gpr[4]) | left(cpu.gpr[3], 32u32.wrapping_sub(bits));
    let shift = cpu.gpr[0];
    cpu.gpr[9] = shift.wrapping_sub(32);
    carry(cpu, shift >= 32);
    let order = (shift as i32).cmp(&32);
    compare(cpu, order);
    Some(if order.is_lt() {
        0x802d_cf7c
    } else {
        0x802d_cf70
    })
}

fn high_quotient(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = left(cpu.gpr[4], cpu.gpr[9]);
    cpu.gpr[4] = 0;
    Some(0x802d_cf90)
}

// Shift in the previous decision and return the bit entering the remainder.
fn shift_quotient(cpu: &mut Cpu) -> u64 {
    let value = pair(cpu, 3);
    let bit = u64::from(cpu.xer & XER_CA != 0);
    set_pair(cpu, 3, (value << 1) | bit);
    value >> 63
}

fn trial<const FIRST: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if FIRST {
        cpu.gpr[10] = u32::MAX;
        carry(cpu, false);
    }
    let bit = shift_quotient(cpu);
    let remainder = (pair(cpu, 7) << 1) | bit;
    set_pair(cpu, 7, remainder);
    let (difference, borrow) = remainder.overflowing_sub(pair(cpu, 5));
    let high = (difference >> 32) as u32;
    cpu.gpr[9] = high;
    cpu.gpr[0] = difference as u32;
    // The branch tests only the signed high word. CA records no borrow
    // across both words, even when the sign and borrow disagree.
    carry(cpu, !borrow);
    let order = (high as i32).cmp(&0);
    compare(cpu, order);
    Some(if order.is_lt() {
        0x802d_cfc0
    } else {
        0x802d_cfb4
    })
}

fn accept(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[7] = cpu.gpr[9];
    cpu.gpr[8] = cpu.gpr[0];
    let (next, overflow) = cpu.gpr[10].overflowing_add(1);
    cpu.gpr[0] = next;
    carry(cpu, overflow);
    cpu.ctr = cpu.ctr.wrapping_sub(1);
    Some(if cpu.ctr != 0 {
        0x802d_cf98
    } else {
        0x802d_cfc4
    })
}

struct SavedSigns {
    dividend: u32,
    divisor: u32,
}

impl SavedSigns {
    fn load(mem: &Mem, frame: u32) -> Option<Self> {
        let words = mem.ram(frame.wrapping_add(8), 8)?.as_chunks::<4>().0;
        Some(Self {
            dividend: u32::from_be_bytes(words[0]),
            divisor: u32::from_be_bytes(words[1]),
        })
    }
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let signs = SavedSigns::load(mem, cpu.gpr[1])?;
    let bit = shift_quotient(cpu);
    carry(cpu, bit != 0);
    let sign = signs.dividend ^ signs.divisor;
    cpu.gpr[7] = sign;
    cpu.gpr[9] = signs.dividend;
    cpu.gpr[10] = signs.divisor;
    compare(cpu, (sign as i32).cmp(&0));
    Some(if sign == 0 { 0x802d_cfe8 } else { 0x802d_cfdc })
}

fn negate_result(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    negate(cpu);
    let dividend_sign = cpu.gpr[9];
    compare(cpu, (dividend_sign as i32).cmp(&0));
    Some(0x802d_cff4)
}

fn leave<const ZERO: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if ZERO {
        set_pair(cpu, 3, 0);
    }
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(16);
    Some(cpu.lr & !3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{XER_OV, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::Mmio;

    const STACK: u32 = 0x8000_2100;

    struct NoIo;
    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected MMIO read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected MMIO write")
        }
    }

    fn snapshot(cpu: &mut Cpu) -> Vec<u8> {
        let mut snap = Snap::saver();
        cpu.snap(&mut snap);
        snap.into_bytes()
    }

    #[test]
    fn negative_dividend_and_zero_divisor_keep_every_loop_boundary() {
        let mut cpu = Cpu::new();
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        mem.clear_dirty();
        let (page, _) = mem.mark_code(STACK - 16, 16).unwrap();
        cpu.gpr[1] = STACK;
        set_pair(&mut cpu, 3, (-3i64) as u64);
        cpu.lr = 0x8000_1237;
        cpu.xer = XER_OV | XER_SO | XER_CA;
        cpu.cr = 0x0123_4567;
        assert_eq!(enter(&mut cpu, &mut mem), Some(0x802d_ced0));
        assert_eq!(cpu.cr, 0x9123_4567);
        assert_eq!(divisor_sign::<true>(&mut cpu, &mut mem), Some(0x802d_ceec));
        assert_eq!(pair(&cpu, 3), 3);
        assert_eq!(dividend_zeros(&mut cpu, &mut mem), Some(0x802d_cf00));
        assert_eq!(mem.read_u32(STACK - 16), Ok(STACK));
        assert_eq!(mem.read_u64(STACK - 8), Ok(1 << 63));
        assert_eq!(mem.code_gen(page), 3);
        assert!(mem.is_dirty(STACK - 16));
        assert_eq!(divisor_zeros::<true>(&mut cpu, &mut mem), Some(0x802d_cf14));
        assert_eq!(compare_widths(&mut cpu, &mut mem), Some(0x802d_cf24));
        assert_eq!(normalize(&mut cpu, &mut mem), Some(0x802d_cf50));
        assert_eq!((cpu.ctr, cpu.xer), (3, XER_OV | XER_SO));
        assert_eq!(initial_remainder(&mut cpu, &mut mem), Some(0x802d_cf70));
        assert_eq!(high_quotient(&mut cpu, &mut mem), Some(0x802d_cf90));
        assert_eq!(trial::<true>(&mut cpu, &mut mem), Some(0x802d_cfb4));
        for _ in 0..2 {
            assert_eq!(accept(&mut cpu, &mut mem), Some(0x802d_cf98));
            assert_eq!(trial::<false>(&mut cpu, &mut mem), Some(0x802d_cfb4));
        }
        assert_eq!(accept(&mut cpu, &mut mem), Some(0x802d_cfc4));
        assert_eq!(finish(&mut cpu, &mut mem), Some(0x802d_cfdc));
        assert_eq!(pair(&cpu, 3), 7);
        assert_eq!(negate_result(&mut cpu, &mut mem), Some(0x802d_cff4));
        assert_eq!(leave::<false>(&mut cpu, &mut mem), Some(0x8000_1234));
        assert_eq!(pair(&cpu, 3) as i64, -7);
        assert_eq!((cpu.ctr, cpu.gpr[1], cpu.cycles), (0, STACK, 0));
        assert_eq!((cpu.cr, cpu.xer), (0x9123_4567, XER_OV | XER_SO));
    }

    #[test]
    fn minimum_dividend_wraps_and_equal_signs_skip_negation() {
        let mut cpu = Cpu::new();
        let mut mem = Mem::new(Box::new(NoIo));
        cpu.gpr[1] = STACK;
        set_pair(&mut cpu, 3, i64::MIN as u64);
        set_pair(&mut cpu, 5, u64::MAX);
        assert_eq!(enter(&mut cpu, &mut mem), Some(0x802d_ced0));
        assert_eq!(divisor_sign::<true>(&mut cpu, &mut mem), Some(0x802d_cee4));
        assert_eq!(pair(&cpu, 3) as i64, i64::MIN);
        assert_eq!((cpu.gpr[10], cpu.xer), (1 << 31, 0));

        // Resume at the last shift with the magnitude for MIN / -1.
        mem.write_u32(STACK - 4, cpu.gpr[10]).unwrap();
        set_pair(&mut cpu, 3, 1 << 62);
        assert_eq!(finish(&mut cpu, &mut mem), Some(0x802d_cfe8));
        assert_eq!(pair(&cpu, 3) as i64, i64::MIN);
        assert_eq!((cpu.cr, cpu.xer), (0x2000_0000, 0));
    }

    #[test]
    fn trial_sign_and_unsigned_carry_can_disagree() {
        let mut cpu = Cpu::new();
        let mut mem = Mem::new(Box::new(NoIo));
        set_pair(&mut cpu, 7, 1 << 62);
        cpu.xer = XER_CA;
        assert_eq!(trial::<true>(&mut cpu, &mut mem), Some(0x802d_cfc0));
        assert_eq!((cpu.gpr[4], cpu.cr, cpu.xer), (0, 0x8000_0000, XER_CA));
        set_pair(&mut cpu, 5, u64::MAX);
        cpu.gpr[10] = 0;
        assert_eq!(trial::<false>(&mut cpu, &mut mem), Some(0x802d_cfb4));
        assert_eq!((cpu.gpr[4], cpu.cr, cpu.xer), (1, 0x2000_0000, 0));
        assert_eq!(accept(&mut cpu, &mut mem), Some(0x802d_cf98));
        assert_eq!((cpu.ctr, pair(&cpu, 7), cpu.xer), (u32::MAX, 1, 0));
    }

    #[test]
    fn six_bit_shift_counts_are_independent_of_the_signed_branch() {
        let mut cpu = Cpu::new();
        let mut mem = Mem::new(Box::new(NoIo));
        set_pair(&mut cpu, 3, 0x8000_0001_ffff_ffff);
        cpu.gpr[0] = u32::MAX;
        for (bits, expected) in [
            (0, 0x8000_0001_ffff_ffff),
            (31, 0x0000_0001_0000_0003),
            (32, 0x8000_0001),
            (33, 0),
            (63, 0),
            (64, 0x8000_0001_ffff_ffff),
            (65, 0x4000_0000_ffff_ffff),
            (u32::MAX, 0),
        ] {
            cpu.gpr[9] = bits;
            assert_eq!(initial_remainder(&mut cpu, &mut mem), Some(0x802d_cf7c));
            assert_eq!(pair(&cpu, 7), expected);
            assert_eq!((cpu.cr, cpu.xer), (0x8000_0000, XER_CA));
        }
    }

    #[test]
    fn invalid_stack_declines_before_changing_any_state() {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        mem.clear_dirty();
        mem.mark_code(0x817f_fffc, 4).unwrap();
        for (run, offset) in [
            (enter as Native, -16),
            (divisor_sign::<true>, 8),
            (divisor_sign::<false>, 8),
            (dividend_zeros, 12),
            (finish, 8),
        ] {
            for addr in [0x817f_fffeu32, 0x9400_0000, 0xcc00_0000, u32::MAX] {
                let mut cpu = Cpu::new();
                cpu.gpr.fill(0x1234_5678);
                cpu.gpr[1] = addr.wrapping_sub_signed(offset);
                let before = snapshot(&mut cpu);
                assert_eq!(run(&mut cpu, &mut mem), None);
                assert!(snapshot(&mut cpu) == before);
            }
        }
        let mut cpu = Cpu::new();
        cpu.gpr[1] = 0x817f_fff4; // Only the first saved sign is in RAM.
        cpu.xer = XER_CA;
        let before = snapshot(&mut cpu);
        assert_eq!(finish(&mut cpu, &mut mem), None);
        assert!(snapshot(&mut cpu) == before);
        assert!(mem.dirty_pages().next().is_none());
        assert_eq!(mem.code_epoch(), 0);
    }

    fn example(pc: u32, case: u32) -> Cpu {
        let mut cpu = Cpu::new();
        let seed = case.wrapping_mul(0x9e37_79b9);
        cpu.gpr = std::array::from_fn(|i| seed.rotate_left(i as u32));
        cpu.pc = pc;
        cpu.cycles = 73;
        cpu.lr = seed | 3;
        cpu.ctr = case.wrapping_sub(1);
        cpu.cr = !seed;
        cpu.xer = seed.rotate_right(3);
        cpu.gpr[1] = (STACK + (case & 3)) | ((case & 4) << 28);
        // Include every shift count, arbitrary upper bits, signed compares
        // crossing zero, and out-of-range normalization inputs.
        if case < 64 {
            cpu.gpr[9] = case;
            cpu.gpr[0] = [0, 1, 31, 32, 33, 63, 64, 65][case as usize % 8];
        }
        if case < 4 {
            let (a, b) = [(0, 0), (i64::MIN, -1), (-3, 0), (i64::MAX, 1)][case as usize];
            set_pair(&mut cpu, 3, a as u64);
            set_pair(&mut cpu, 5, b as u64);
            cpu.gpr[10] = u32::MAX;
        }
        cpu
    }

    #[test]
    fn recorded_blocks_match_single_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut rows = profile.lines();
        assert!(rows.next() == Some("ppc-direct-v1\tE1"));
        let mut seen = std::collections::BTreeSet::new();
        let mut mem = Mem::new(Box::new(NoIo));
        let mut oracle = Mem::new(Box::new(NoIo));
        for ram in [&mut mem, &mut oracle] {
            ram.mark_code(STACK - 16, 36).unwrap();
            ram.track_writes();
        }
        for row in rows {
            let mut fields = row.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x802d_cec4..0x802d_cffc).contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|word| u32::from_str_radix(word, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(words.len() > 1);
            assert!(select(pc ^ 0x8000_0000, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                oracle.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            for case in 0..128 {
                let mut cpu = example(pc, case);
                let mut reference = cpu.clone();
                for ram in [&mut mem, &mut oracle] {
                    let first = cpu.gpr[9];
                    let second = if case % 3 == 0 { first } else { cpu.gpr[10] };
                    ram.write_u32(cpu.gpr[1] + 8, first).unwrap();
                    ram.write_u32(cpu.gpr[1] + 12, second).unwrap();
                    ram.clear_dirty();
                }
                for _ in &words {
                    assert!(reference.step(&mut oracle).is_ok());
                }
                assert_eq!(
                    run(&mut cpu, &mut mem),
                    Some(reference.pc),
                    "{pc:#x} case {case}"
                );
                assert_eq!(cpu.gpr, reference.gpr, "{pc:#x} case {case}");
                assert_eq!(cpu.hook_entry_regs(), reference.hook_entry_regs());
                assert_eq!(
                    (cpu.calls, cpu.exceptions),
                    (reference.calls, reference.exceptions)
                );
                // Only the dispatcher retires a native block. Undo the
                // oracle's CIA, PC and cycle changes before comparing.
                reference.finish_native_leaf(0);
                reference.pc = pc;
                reference.cycles -= words.len() as u64;
                assert!(snapshot(&mut cpu) == snapshot(&mut reference));
                assert!(mem.ram(STACK - 16, 36) == oracle.ram(STACK - 16, 36));
                assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
                assert_eq!(mem.code_epoch(), oracle.code_epoch());
            }
        }
        assert_eq!(seen.len(), 17);
    }
}
