//! Exercise both interpreter and recompiled-code guards on a reused REL address.
#![forbid(unsafe_code)]

use guest_cpu::blocks::Blocks;
use guest_cpu::recomp::{FnInfo, Rt};
use guest_cpu::{Cpu, MSR_FP};
use guest_mem::{Mem, NullMmio};

// Put the second instruction on the next code page.
const ENTRY: u32 = 0x8000_1ffc;
const LI: u32 = 0x3860_0001;
const RETURN: u32 = 0x4e80_0020;

fn machine(words: &[u32]) -> (Cpu, Mem) {
    let mut m = Mem::new(Box::new(NullMmio));
    for (i, &w) in words.iter().enumerate() {
        m.write_u32(ENTRY + 4 * i as u32, w).unwrap();
    }
    let mut c = Cpu::new();
    c.pc = ENTRY;
    c.msr |= MSR_FP;
    (c, m)
}

#[test]
fn fctiwz_indefinite_nan_and_saturation_ignore_rounding_mode() {
    let (mut c, mut m) = machine(&[(63 << 26) | (1 << 21) | (2 << 11) | (15 << 1)]);
    for (input, bits) in [
        (f64::NAN, 0x8000_0000u64),
        (f64::from_bits(0xfff0_0000_0000_0001), 0x8000_0000),
        (f64::INFINITY, 0x7fff_ffff),
        (f64::NEG_INFINITY, 0x8000_0000),
        (1.9, 1),
        (-1.9, 0xffff_ffff),
    ] {
        c.pc = ENTRY;
        c.fpscr = 2;
        c.fpr[2] = [input, 123.0];
        c.step(&mut m).unwrap();
        assert_eq!(c.fpr[1][0].to_bits(), 0xfff8_0000_0000_0000 | bits);
    }
}

#[test]
fn paired_merge_preserves_nan_payload_and_negative_zero_with_aliasing() {
    let merge = |xo: u32| (4 << 26) | (1 << 21) | (1 << 16) | (2 << 11) | (xo << 1);
    let (mut c, mut m) = machine(&[merge(560), merge(624)]);
    let payload = 0x7ff8_0000_0000_0042;
    c.fpr[1] = [f64::from_bits(payload), 4.0];
    c.fpr[2] = [3.0, -0.0];
    c.step(&mut m).unwrap();
    assert_eq!(c.fpr[1].map(f64::to_bits), [payload, 1u64 << 63]);
    c.step(&mut m).unwrap();
    assert_eq!(c.fpr[1].map(f64::to_bits), [1u64 << 63; 2]);
}

#[test]
fn decoded_block_rebuilds_after_either_page_changes() {
    let (mut c, mut m) = machine(&[LI, 0x3863_0001, RETURN]);
    let mut blocks = Blocks::new(&[]);
    for (expected, builds) in [(2, 1), (2, 1), (4, 2), (5, 3)] {
        if builds == 2 {
            m.write_u32(ENTRY + 4, 0x3863_0003).unwrap();
        }
        if builds == 3 {
            m.write_u32(ENTRY, LI + 1).unwrap();
        }
        c.pc = ENTRY;
        c.run_block(&mut m, &mut blocks).unwrap();
        assert_eq!((c.gpr[3], blocks.built), (expected, builds));
    }
}

#[test]
fn branch_table_target_is_read_again_after_relocation() {
    let (mut c, mut m) = machine(&[0x4e80_0420]); // bctr
    let mut blocks = Blocks::new(&[]);
    for target in [0x8000_9000, 0x8000_a000, 0x8000_9000] {
        c.ctr = target;
        c.pc = ENTRY;
        c.run_block(&mut m, &mut blocks).unwrap();
        assert_eq!(c.pc, target);
    }
    assert_eq!(blocks.built, 1);
}

#[test]
fn data_and_instruction_cache_ops_preserve_patched_memory() {
    let cache = |xo: u32| (31 << 26) | (4 << 11) | (xo << 1);
    let (mut c, mut m) = machine(&[cache(470), cache(982), RETURN]); // dcbi, icbi
    let target = 0x8000_5000;
    c.gpr[4] = target;
    let mut blocks = Blocks::new(&[]);
    m.write_u32(target, LI).unwrap();
    m.write_u32(target + 4, RETURN).unwrap();
    c.pc = target;
    c.run_block(&mut m, &mut blocks).unwrap();
    m.write_u32(target | 0x4000_0000, LI + 1).unwrap();
    c.pc = ENTRY;
    c.step(&mut m).unwrap();
    c.step(&mut m).unwrap();
    assert_eq!(m.read_u32(target).unwrap(), LI + 1);
    c.pc = target;
    c.run_block(&mut m, &mut blocks).unwrap();
    assert_eq!((c.gpr[3], blocks.built), (2, 2));
}

// Like recomp::GuestFn, this target is only called by Rust. The macro
// selects sysv64 on x86-64 for register allocation, not for C interop.
#[cfg_attr(target_arch = "x86_64", expect(improper_ctypes_definitions))]
mod test_entry {
    use super::*;
    guest_cpu::guest_fn! {
        pub fn stub(_: &mut Cpu, _: &mut Mem, _: &mut Rt) -> guest_cpu::recomp::R { Ok(()) }
    }
}

static FUNCTIONS: [FnInfo; 1] = [FnInfo {
    start: ENTRY,
    words: &[LI, RETURN],
    entries: &[ENTRY, ENTRY + 4],
    f: test_entry::stub,
}];

#[test]
fn cached_recompiled_entries_require_fresh_code_after_unload_and_reload() {
    let (_, mut m) = machine(&[LI, RETURN]);
    let mut rt = Rt::new(&FUNCTIONS, &mut m, &[], &[]).unwrap();
    assert!(rt.lookup(ENTRY).is_some());
    assert!(rt.enter(&m, 0));
    m.write_u32(ENTRY + 4, 0).unwrap();
    // Address lookup may still hit. The prologue must refuse stale code even twice.
    assert!(rt.lookup(ENTRY + 4).is_some());
    assert!(!rt.enter(&m, 0));
    assert!(!rt.enter(&m, 0));
    assert_eq!(rt.changed, 1);
    m.write_u32(ENTRY + 4, RETURN).unwrap();
    assert!(rt.enter(&m, 0));
    m.write_u32(ENTRY, LI + 1).unwrap();
    assert!(!rt.enter(&m, 0));
    assert_eq!(rt.changed, 2);
}

#[test]
fn dispatch_collision_and_hook_boundary_do_not_revive_an_entry() {
    let (_, mut m) = machine(&[LI, RETURN]);
    let mut rt = Rt::new(&FUNCTIONS, &mut m, &[ENTRY + 4], &[ENTRY + 4]).unwrap();
    for _ in 0..2 {
        assert!(rt.lookup(ENTRY).is_some());
        assert!(rt.lookup(ENTRY + 0x8000).is_none());
        assert!(rt.lookup(ENTRY + 4).is_none());
    }
    assert!(Rt::new(&FUNCTIONS, &mut m, &[ENTRY], &[]).is_err());
}
