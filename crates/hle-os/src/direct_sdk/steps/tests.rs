//! E1 short blocks and forced steps against Cpu::step with direct mode off.

use super::{operand, select_step};
use crate::direct_sdk::{
    checks::{check, NoIo},
    select,
};
use guest_cpu::{
    blocks::Blocks,
    direct::{instruction, Entry, Session},
    fast, Cpu, Stop, MSR_FP, MSR_FP_FORCE, SPR_GQR0,
};
use guest_mem::Mem;

const STACK: u32 = 0x8004_0400;
const RETURN: u32 = 0x802e_1a64;
const BLR: u32 = 0x4e80_0020;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(STACK - 512, 1024).unwrap();
    m.write_u32(STACK + 56, 0x7fa0_0102).unwrap();
    m.write_u32(STACK + 60, 0xc000_0000).unwrap();
    m.write_u32(STACK + 68, 0x1234_5678).unwrap();
    m
}

fn compare(pc: u32, word: u32, m: &mut Mem, oracle: &mut Mem) {
    assert!(select_step(pc, word).is_some());
    assert!(select_step(pc ^ 0x4000_0000, word).is_none());
    for bit in 0..32 {
        assert!(select_step(pc, word ^ (1 << bit)).is_none());
    }
    m.write_u32(pc, word).unwrap();
    oracle.write_u32(pc, word).unwrap();
    for i in 0..12 {
        let mut c = Cpu::new();
        c.pc = pc;
        c.msr = match i {
            8 | 9 => 0,
            10 => MSR_FP_FORCE,
            _ => MSR_FP,
        };
        c.lr = 0x8001_0013;
        c.cr = if i & 1 == 0 { 0 } else { !0 };
        c.ctr = i;
        c.cycles = 13;
        c.spr[SPR_GQR0] = (i & 7) << 16 | (i << 24);
        c.fpr[31] = [17.0, 42.0];
        let base = match i {
            9 | 11 => 0x7777_0000,
            10 => 0x817f_fffc - 56, // second float lane faults
            _ => STACK,
        };
        c.gpr[1] = base;
        c.gpr[2] = base + 56 + 0x4574;
        c.gpr[28] = base + 56 - 172;
        c.gpr[29] = u32::MAX - i;
        let mut expected = c.clone();
        m.clear_dirty();
        oracle.clear_dirty();
        let result = expected.step(oracle);
        let session =
            Session::start_with_native_steps(&[], false, true, select, select_step).unwrap();
        assert_eq!(c.step(m), result);
        let totals = session.totals();
        assert_eq!(totals.first_miss, None);
        assert_eq!(totals.interpreted, 0);
        assert_eq!(
            totals.compiled + session.native_instructions(),
            u64::from(result.is_ok())
        );
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn transfers_and_checked_sound_steps() {
    let (mut m, mut oracle) = (memory(), memory());
    for (pc, word) in [
        (0x8019_fae8, (18 << 26) | 0x03ff_ffe8),
        (0x801d_85c8, (18 << 26) | 0x1fa8 | 1),
        (0x801d_9c70, operand(16, 4, 0, 8)),
        (0x8022_6808, operand(16, 12, 2, 16)),
        (RETURN, BLR),
        (0x8026_3a44, operand(32, 0, 1, 68)),
        (0x8026_3a48, operand(56, 31, 1, 56)),
        (0x8028_21e0, operand(37, 1, 1, -352)),
        (0x8028_21e4, 0x7c08_02a6),
        (0x8028_21e8, operand(48, 2, 2, -0x4574)),
        (0x8028_25d8, operand(7, 0, 29, 24)),
        (0x8028_25dc, operand(48, 0, 28, 172)),
    ] {
        compare(pc, word, &mut m, &mut oracle);
    }
}

#[test]
fn recorded_sdk_steps() {
    // Union of the single-step SDK misses on the twelve map routes
    // with the reduced 1-1 table, before adding the step selector.
    let Some(path) = std::env::var_os("NSMBW_TEST_SDK_STEPS") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut rows = profile.lines();
    assert_eq!(rows.next(), Some("ppc-direct-v1\tE1"));
    let (mut m, mut oracle) = (memory(), memory());
    let mut seen = std::collections::BTreeSet::new();
    for row in rows {
        let mut fields = row.split_whitespace();
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        let word = u32::from_str_radix(fields.nth(1).unwrap(), 16).unwrap();
        assert!(fields.next().is_none());
        assert!(seen.insert(pc));
        compare(pc, word, &mut m, &mut oracle);
    }
    assert_eq!(seen.len(), 60);
}

#[test]
fn a_checked_step_stops_at_the_hook_and_retries_a_fault() {
    let pc = 0x8028_21e0;
    let mut blocks = Blocks::new(&[pc + 4]);
    let mut m = memory();
    m.write_u32(pc, operand(37, 1, 1, -352)).unwrap();
    let session = Session::start_with_native_steps(&[], false, true, select, select_step).unwrap();
    let mut c = Cpu::new();
    c.pc = pc;
    c.gpr[1] = 0x7777_0000;
    assert!(matches!(
        c.run_block(&mut m, &mut blocks),
        Err(Stop::Fault { .. })
    ));
    assert_eq!(
        (c.pc, c.gpr[1], session.totals().compiled),
        (pc, 0x7777_0000, 0)
    );
    c.gpr[1] = STACK;
    assert_eq!(c.run_block(&mut m, &mut blocks), Ok((1, false)));
    assert_eq!((c.pc, c.gpr[1], c.cycles), (pc + 4, STACK - 352, 2));
    assert_eq!(m.read_u32(STACK - 352).unwrap(), STACK);
    assert_eq!(session.totals().compiled, 1);
    assert_eq!(session.totals().interpreted, 0);
}

#[test]
fn cached_return_needs_opt_in_and_a_live_match() {
    let mut blocks = Blocks::new(&[]);
    let mut m = memory();
    m.write_u32(RETURN, BLR).unwrap();
    let mut c = Cpu::new();
    c.lr = RETURN + 7;
    for enabled in [true, false, true] {
        c.pc = RETURN;
        if enabled {
            let session =
                Session::start_with_native_steps(&[], false, true, select, select_step).unwrap();
            assert_eq!(c.run_block(&mut m, &mut blocks), Ok((1, true)));
            assert_eq!(c.pc, RETURN + 4);
            assert_eq!(session.native_instructions(), 1);
            continue;
        }
        let _session = Session::start_with_native(&[], false, true, select).unwrap();
        assert_eq!(
            c.run_block(&mut m, &mut blocks),
            Err(Stop::Interpreter { pc: RETURN })
        );
    }
    c.pc = RETURN;
    let session = Session::start_with_native_steps(&[], false, true, select, select_step).unwrap();
    c.run_block(&mut m, &mut blocks).unwrap();
    m.write_u32(RETURN, BLR | 1).unwrap();
    c.pc = RETURN;
    assert_eq!(
        c.run_block(&mut m, &mut blocks),
        Err(Stop::Interpreter { pc: RETURN })
    );
    assert_eq!((session.native_instructions(), c.cycles), (1, 3));
}

#[test]
fn generated_steps_take_precedence_even_when_patched() {
    static CODE: &[Entry] = &[Entry {
        pc: RETURN,
        words: &[BLR],
        run: |c, m| instruction::<true>(c, m, BLR, fast::bclr),
    }];
    let mut m = memory();
    let mut c = Cpu::new();
    let session = Session::start_with_native_steps(&[CODE], false, true, select, |_, _| {
        panic!("generated step reached selector")
    })
    .unwrap();
    c.pc = RETURN;
    m.write_u32(RETURN, BLR).unwrap();
    c.step(&mut m).unwrap();
    assert_eq!(session.totals().compiled, 1);
    m.write_u32(RETURN, BLR | 1).unwrap();
    c.pc = RETURN;
    assert_eq!(c.step(&mut m), Err(Stop::Interpreter { pc: RETURN }));
    assert_eq!(session.native_instructions(), 0);
}
