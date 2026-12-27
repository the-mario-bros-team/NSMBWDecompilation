//! Deterministic inputs for exhausted searches and unresolved callee differences.
//! These only supply entry registers and initial RAM. Calls and results use
//! the same interpreter, scripted callees and comparisons as ordinary seeds.

use super::{Cpu, Image, Variant, OBJ_BASE, OBJ_SIZE, OBJ_STRIDE};
use crate::image::PTR_LO;

// Preserve the original four groups of six seeds, including --seed replay.
pub(super) const GLOBALS: usize = 24;
pub(super) const LIMIT: usize = GLOBALS + 16;

fn object(i: u32) -> u32 {
    OBJ_BASE + i * OBJ_STRIDE + 0x40
}

pub(super) fn arguments(cpu: &mut Cpu, index: usize) {
    if index >= GLOBALS {
        let lane = (index - GLOBALS) % 4;
        // Empty input, scalar indices, object plus size, and a pair of
        // distinct buffers with a bounded length and optional output.
        cpu.gpr[3..11].fill(0);
        match lane {
            0 => {}
            1 => cpu.gpr[3..7].copy_from_slice(&[1, 2, 3, 1]),
            2 => cpu.gpr[3..7].copy_from_slice(&[object(0), 1, 4, 1]),
            _ => cpu.gpr[3..7].copy_from_slice(&[object(0), object(1), 4, object(3)]),
        }
        return;
    }
    // Include an all-pointer case, a receiver plus small scalar arguments,
    // and common (dst, src, len) and (this, a, b, count) signatures.
    let pointers = [8, 1, 2, 3][index / 6];
    for i in 0..8 {
        cpu.gpr[3 + i] = if i < pointers {
            object(i as u32)
        } else {
            ((index + i) % 5) as u32
        };
    }
}

fn put(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

// Keep each graph inside one argument's arena. Nodes at successive page
// offsets form an acyclic chain even for an unknown link-field offset.
fn arena(i: u32, index: usize) -> Vec<u8> {
    let mut bytes = vec![0; OBJ_STRIDE as usize];
    let root = object(i);
    let page = OBJ_SIZE as usize;
    let count = (index / 6 + 1) as u32;
    match index % 6 {
        0 => {} // empty header and null links
        1 => {
            let table = root - 0x40 + 3 * OBJ_SIZE;
            put(&mut bytes, 0x40, table);
            put(&mut bytes, 0x44, count);
            put(&mut bytes, 0x48, root + OBJ_SIZE);
            put(&mut bytes, page + 0x40, table);
            // Distinct, aligned MEM1 stub targets preserve differences in
            // virtual slot selection. No instructions or hooks are installed.
            for off in (0..page).step_by(4) {
                let target = PTR_LO + i * OBJ_SIZE + off as u32;
                put(&mut bytes, 3 * page + off, target);
            }
        }
        2 => {
            // Linked records, including a terminating null and a small payload.
            for level in 0..count.min(3) {
                let at = level as usize * page + 0x40;
                put(&mut bytes, at, root + (level + 1) * OBJ_SIZE);
                put(&mut bytes, at + 4, count - level);
            }
        }
        3 => {
            // Two independent children and a leaf at the next depth.
            put(&mut bytes, 0x40, root + OBJ_SIZE);
            put(&mut bytes, 0x44, root + 2 * OBJ_SIZE);
            put(&mut bytes, 0x48, count);
            put(&mut bytes, page + 0x40, root + 3 * OBJ_SIZE);
        }
        4 => {
            // String arguments, plus a record with a byte count and string pointer.
            bytes[0x40..0x45].copy_from_slice(b"test\0");
            bytes[0x40] += i as u8;
            put(&mut bytes, 0x48, count);
            put(&mut bytes, 0x4c, root + OBJ_SIZE);
            bytes[page + 0x40..page + 0x45].copy_from_slice(b"name\0");
        }
        _ => {
            // A pointer at any word offset in the first two pages. The last
            // page of nodes is zero, so a repeated load cannot form a cycle.
            for level in 0..2 {
                let next = root + (level + 1) * OBJ_SIZE;
                for off in (0..page).step_by(4) {
                    put(&mut bytes, level as usize * page + off, next);
                }
            }
        }
    }
    bytes
}

pub(super) fn words(image: &Image, index: usize) -> Variant {
    let mut out = Variant::new();
    let mut add = |start: u32, bytes: Vec<u8>| {
        let end = start + bytes.len() as u32;
        if image.free_range(start, end) {
            out.push((start, bytes));
        }
    };
    let layout = if index >= GLOBALS {
        // Vary globals independently of the argument registers. The last
        // layout gives singleton pointers a distinct graph from the receiver.
        let group = (index - GLOBALS) / 4;
        let value: u32 = [0, 1, 0, object(7)][group];
        for &(lo, hi) in &image.zero_fill {
            add(lo, value.to_be_bytes().repeat(((hi - lo) / 4) as usize));
        }
        [0, 2, 1, 5][group]
    } else {
        index
    };
    for i in 0..8 {
        add(OBJ_BASE + i * OBJ_STRIDE, arena(i, layout));
    }
    // Give scripted pointer returns a terminating, zero-filled record too.
    add(0x80F0_0000, vec![0; 0x9000]);
    for &(lo, hi) in &image.unset_small_data {
        let start = lo.next_multiple_of(4);
        let end = hi & !3;
        if start < end {
            let value = if index >= GLOBALS {
                [0, 1, object(7), object(7)][(index - GLOBALS) / 4]
            } else if index % 6 == 5 {
                object(0)
            } else {
                0
            };
            add(
                start,
                value.to_be_bytes().repeat(((end - start) / 4) as usize),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::{BodyKind, Narrows, State, TableBody, Tester, Verdict};
    use guest_cpu::GuestRuntime;
    use std::rc::Rc;

    const PC: u32 = 0x8000_4000;
    const BLR: u32 = 0x4e80_0020;
    type Runtime = dyn GuestRuntime + 'static;

    const GLOBAL: u32 = 0x8036_0000;

    fn global_fixture(call: bool, bss: bool) -> (Tester, TableBody) {
        // Optional out-of-line version: mflr r31; bl pc+16; mtlr r31; blr.
        let mut code = Vec::new();
        if call {
            code.extend([0x7fe8_02a6, 0x4800_000d, 0x7fe8_03a6, BLR]);
        }
        // Accept indices 0 and 1 through CTR so ordinary comparison
        // steering cannot already solve the fixture by flipping a CR test.
        // lis r11,0x8036; lwz r3,0(r11); addi r4,r3,1; mtctr r4; bdzlr; bdzlr;
        // lis r11,0x4100; lwz r3,0(r11); blr
        code.extend([
            0x3d60_8036,
            0x806b_0000,
            0x3883_0001,
            0x7c89_03a6,
            0x4e40_0020,
            0x4e40_0020,
            0x3d60_4100,
            0x806b_0000,
            BLR,
        ]);
        let mut image = Image::program(PC, &code);
        if bss {
            image.zero_fill.push((GLOBAL, GLOBAL + 4));
        }
        let body = TableBody {
            addr: PC,
            body: |rt, _, _| rt.memory().read_u32(GLOBAL).unwrap(),
            kind: BodyKind::Word,
        };
        (Tester::new(Rc::new(image), Narrows::new()), body)
    }

    #[test]
    fn global_indices_replay_and_detect_a_nonzero_result_bug() {
        let (mut tester, mut body) = global_fixture(false, true);
        let good = tester.test(&body, 40, None);
        assert_eq!((good.status, good.seed), ("pass", 104));
        assert!(good.passed > 4);
        body.body = |_, _, _| 0;
        let bad = tester.test(&body, 40, None);
        assert_eq!(bad.status, "FAIL");
        assert!(bad.passed >= 4);
        let replay = tester.test(&body, 40, Some(bad.seed));
        assert_eq!((replay.status, replay.message), ("FAIL", bad.message));
    }

    #[test]
    fn global_callee_must_run_and_an_extra_write_still_fails() {
        let (mut tester, mut body) = global_fixture(true, true);
        assert_eq!(tester.test(&body, 40, Some(79)).status, "suspect");
        let good = tester.test(&body, 40, None);
        assert_eq!(good.status, "pass");
        assert!(good.suspects > 0 && good.passed > 0);
        body.body = |rt, _, _| {
            let result = rt.memory().read_u32(GLOBAL).unwrap();
            rt.memory().write_u32(GLOBAL, 123).unwrap();
            result
        };
        let bad = tester.test(&body, 40, None);
        assert_eq!(bad.status, "FAIL");
        assert!(bad.message.contains("memory"));
    }

    #[test]
    fn global_inputs_detect_an_extra_call() {
        let (mut tester, mut body) = global_fixture(false, true);
        body.body = |rt, r, _| {
            rt.call_registers(PTR_LO, &[r[3]], &[]).unwrap();
            rt.memory().read_u32(GLOBAL).unwrap()
        };
        let bad = tester.test(&body, 40, None);
        assert_eq!(bad.status, "FAIL");
        assert!(bad.message.contains("Rust also calls"));
    }

    #[test]
    fn global_inputs_cannot_clear_a_suspect_with_an_unrelated_match() {
        let (mut tester, mut body) = global_fixture(true, false);
        body.body = |rt, r, _| {
            if r[3] == 0 {
                rt.call_registers(PC + 16, &[0], &[]).unwrap().r3
            } else {
                0
            }
        };
        let report = tester.test(&body, 40, None);
        assert_eq!(report.status, "suspect");
        assert!(report.passed > 0 && report.suspects > 0);
    }

    fn fixture(code: &[u32], body: hle_os::NativeBody) -> (Tester, TableBody) {
        let image = Rc::new(Image::program(PC, code));
        (
            Tester::new(image, Narrows::new()),
            TableBody {
                addr: PC,
                body,
                kind: BodyKind::Word,
            },
        )
    }

    // lwz r4,0x1004(r3); addi r4,r4,1; li r3,0; mtctr r4;
    // addi r3,r3,1; bdnz -4; blr
    const COUNT: &[u32] = &[
        0x8083_1004,
        0x3884_0001,
        0x3860_0000,
        0x7c89_03a6,
        0x3863_0001,
        0x4200_fffc,
        BLR,
    ];

    unsafe fn count(rt: &mut Runtime, r: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        rt.memory()
            .read_u32(r[3].wrapping_add(0x1004))
            .unwrap()
            .wrapping_add(1)
    }

    #[test]
    fn all_invalid_prefix_recovers_and_replays_but_a_wrong_result_fails() {
        let (mut tester, mut body) = fixture(COUNT, count);
        let prefix = tester.test(&body, 6, Some(11));
        assert_eq!((prefix.status, prefix.invalid), ("untested", 12));
        let good = tester.test(&body, 6, None);
        assert_eq!((good.status, good.seed), ("pass", 12));
        assert!(good.passed > 1);
        assert_eq!(tester.test(&body, 6, Some(good.seed)).passed, 1);

        // Matches the empty case. The nonempty list must still expose it.
        body.body = |_, _, _| 1;
        let bad = tester.test(&body, 6, None);
        assert_eq!(bad.status, "FAIL");
        assert!(bad.seed > good.seed && bad.passed > 0);
        let replay = tester.test(&body, 6, Some(bad.seed));
        assert_eq!((replay.status, replay.message), ("FAIL", bad.message));
    }

    #[test]
    fn skips_an_arena_containing_code_and_preserves_snapshot_bytes() {
        let mut image = Image::program(object(0) + OBJ_SIZE, &[BLR]);
        let variant = words(&image, 5);
        assert!(variant.iter().all(|(start, _)| *start != OBJ_BASE));
        assert!(variant
            .iter()
            .any(|(start, _)| *start == OBJ_BASE + OBJ_STRIDE));
        image.snapshot = true;
        assert!(words(&image, 5).is_empty());
    }

    #[test]
    fn fallback_compares_float_bits() {
        // lfs f1,0x1004(r3); blr. A zero word loads positive zero.
        let (mut tester, mut body) = fixture(&[0xc023_1004, BLR], |_, _, _| {
            hle_os::set_native_f1(0.0);
            0
        });
        body.kind = BodyKind::Float;
        let state = State {
            fallback: Some(0),
            ..State::default()
        };
        assert!(matches!(
            tester.once(&body, PC, &state, false).0,
            Verdict::Pass
        ));
        body.body = |_, _, _| {
            hle_os::set_native_f1(-0.0);
            0
        };
        assert!(
            matches!(tester.once(&body, PC, &state, false).0, Verdict::Differ(s, _) if s.contains("f1"))
        );
    }

    #[test]
    fn still_unusable_inputs_stop_at_the_limit() {
        // lis r11,0x4100; lwz r3,0(r11); blr
        let (mut tester, body) = fixture(&[0x3d60_4100, 0x806b_0000, BLR], |_, _, _| 0);
        let report = tester.test(&body, 40, None);
        assert_eq!(report.status, "untested");
        assert_eq!(report.invalid, 80 + LIMIT as u32);
        assert_eq!((report.passed, report.failed), (0, 0));
    }

    #[test]
    fn ordinary_verdicts_and_snapshot_exhaustion_do_not_start_fallback() {
        let (mut tester, mut body) = fixture(&[0x3860_0001, BLR], |_, _, _| 1);
        assert_eq!(tester.test(&body, 2, None).passed, 2);
        body.body = |_, _, _| 0;
        assert_eq!(tester.test(&body, 2, None).status, "FAIL");
        assert!(tester.variants.keys().all(|(_, shape)| shape.is_none()));
        let mut image = Image::program(PC, COUNT);
        image.snapshot = true;
        let mut tester = Tester::new(Rc::new(image), Narrows::new());
        let report = tester.test(&body, 1, None);
        assert_eq!((report.status, report.invalid), ("untested", 2));
        assert!(tester.variants.keys().all(|(_, shape)| shape.is_none()));
    }

    fn check_shape(
        code: &[u32],
        body: hle_os::NativeBody,
        index: usize,
    ) -> (Tester, TableBody, State) {
        let (mut tester, body) = fixture(code, body);
        let mut state = State {
            seed: index as u64,
            ..State::default()
        };
        assert!(matches!(
            tester.once(&body, PC, &state, false).0,
            Verdict::Invalid(_)
        ));
        state.fallback = Some(index);
        assert!(matches!(
            tester.once(&body, PC, &state, false).0,
            Verdict::Pass
        ));
        (tester, body, state)
    }

    #[test]
    fn list_walk_terminates_and_an_extra_store_is_detected() {
        // lwz r5,0x1000(r3); li r3,0; cmpwi r5,0; beqlr;
        // lwz r5,0(r5); addi r3,r3,1; b -16
        let code = [
            0x80a3_1000,
            0x3860_0000,
            0x2c05_0000,
            0x4d82_0020,
            0x80a5_0000,
            0x3863_0001,
            0x4bff_fff0,
        ];
        let (mut tester, mut body, state) = check_shape(
            &code,
            |rt, r, _| {
                let mut p = rt.memory().read_u32(r[3] + 0x1000).unwrap();
                let mut n = 0;
                while p != 0 {
                    assert!(n < 3);
                    n += 1;
                    p = rt.memory().read_u32(p).unwrap();
                }
                n
            },
            14,
        );
        assert_eq!(tester.original.cpu.gpr[3], 2);
        body.body = |rt, r, _| {
            rt.memory().write_u32(r[3] + 12, 123).unwrap();
            2
        };
        assert!(
            matches!(tester.once(&body, PC, &state, false).0, Verdict::Differ(s, _) if s.contains("memory"))
        );
    }

    #[test]
    fn virtual_call_compares_the_slot_and_argument() {
        // mflr r31; lwz r5,0x1000(r3); lwz r12,8(r5); mtctr r12;
        // bctrl; mtlr r31; blr
        let code = [
            0x7fe8_02a6,
            0x80a3_1000,
            0x8185_0008,
            0x7d89_03a6,
            0x4e80_0421,
            0x7fe8_03a6,
            BLR,
        ];
        let (mut tester, mut body, state) = check_shape(
            &code,
            |rt, r, _| {
                let table = rt.memory().read_u32(r[3] + 0x1000).unwrap();
                let target = rt.memory().read_u32(table + 8).unwrap();
                rt.call_registers(target, &[r[3]], &[]).unwrap().r3
            },
            1,
        );
        assert_eq!(tester.original.calls[0].target, PTR_LO + 8);
        body.body = |rt, r, _| rt.call_registers(PTR_LO + 12, &[r[3]], &[]).unwrap().r3;
        assert!(matches!(
            tester.once(&body, PC, &state, false).0,
            Verdict::Differ(_, _)
        ));
        body.body = |rt, r, _| rt.call_registers(PTR_LO + 8, &[r[3] + 4], &[]).unwrap().r3;
        assert!(
            matches!(tester.once(&body, PC, &state, false).0, Verdict::Differ(s, _) if s.contains("r3"))
        );
    }
}
