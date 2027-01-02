//! Checked native E1 `strcmp` (`0x802e_1ab4`).
//! Preserves exact volatile registers (`r0`, `r3..=r8`, `cr0`, `ctr`, `xer`),
//! cycle count, and final `blr` PC for both nested (`call_in_place`) and
//! top-level direct-mode calls. Calls reaching a slice boundary or hitting
//! patched guest code decline before mutating CPU state.

use super::{RegisteredBody, System, Version, OS_EXIT_THREAD, STRCMP};
use guest_cpu::{Cpu, XER_CA};
use std::cmp::Ordering;

const SIZE: usize = 284;

impl System {
    /// Checks and caches the original E1 `strcmp` text fingerprint so direct
    /// mode can run `strcmp` natively while still honoring patched guest code.
    pub(super) fn is_original_e1_strcmp(&mut self) -> bool {
        if self.version != Version::E1 || self.addrs.strcmp != STRCMP.0 {
            return false;
        }
        let Some(code) = self.mem.ram(STRCMP.0, SIZE) else {
            return false;
        };
        if let Some(expected) = &self.direct.strcmp_code {
            return code == &**expected;
        }
        // Fingerprint the original E1 text once. Subsequent calls also
        // reject patches and state loads that changed any instruction.
        let tag = code.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
        if tag != 0x817b_8f97_7700_4293 {
            return false;
        }
        self.direct.strcmp_code = Some(code.into());
        true
    }

    /// Exact native E1 `strcmp` for direct mode (both top-level `before()` and
    /// nested `call_in_place()`). Declines on slice boundary, patched text,
    /// non-RAM pointers, or interpreter observers.
    pub(super) fn try_direct_strcmp(&mut self, count_direct_call: bool) -> bool {
        if self.version != Version::E1
            || self.native_accounted
            || self.native_lockstep
            || !self.direct.nest
            || self.direct.polling
            || !self.link_calls.is_empty()
            || self.display.watching()
            || self.addrs.strcmp != STRCMP.0
            || self.cpu.lr == OS_EXIT_THREAD.0
            || self.cpu.lr & !3 == 0
            || !matches!(
                self.native_body(STRCMP.0),
                Some(RegisteredBody::Function(_))
            )
            || self.interpreter_observes_body(STRCMP.0 + 4, STRCMP.0 + SIZE as u32 - 4)
        {
            return false;
        }
        if !self.is_original_e1_strcmp() {
            return false;
        }
        let return_to = self.cpu.lr & !3;
        let (Some(code), Some(ret_word)) = (self.mem.ram(STRCMP.0, SIZE), self.mem.ram(return_to, 4))
        else {
            return false;
        };
        if code.as_ptr_range().contains(&ret_word.as_ptr()) {
            return false;
        }
        let lhs = self.cpu.gpr[3];
        let rhs = self.cpu.gpr[4];
        let (Some(a), Some(b)) = (self.mem.ram_to_bank_end(lhs), self.mem.ram_to_bank_end(rhs))
        else {
            return false;
        };
        let Some((cycles, ret)) = compare_cpu(a, b, &mut self.cpu, u64::MAX) else {
            return false;
        };
        self.cpu.cycles += cycles;
        self.steps += cycles;
        self.cpu.finish_native_leaf(STRCMP.0 + 4 * ret);
        if count_direct_call {
            self.direct.calls += 1;
        }
        true
    }
}

// Compute the exact retired instruction count, final blr index, and volatile
// CPU state (`r0`, `r3..=r8`, `cr0`, `ctr`, `xer`) for E1 `strcmp`. Keep
// tentative state private until every load and the slice budget check pass.
fn compare_cpu(a: &[u8], b: &[u8], cpu: &mut Cpu, budget: u64) -> Option<(u64, u32)> {
    let mut r0 = cpu.gpr[0];
    let mut r: [u32; 6] = cpu.gpr[3..9].try_into().unwrap();
    let mut ctr = cpu.ctr;
    let mut xer = cpu.xer;
    let (cycles, ret, cr_cmp) = compare_state(a, b, &mut r0, &mut r, &mut ctr, &mut xer, budget)?;
    cpu.gpr[0] = r0;
    cpu.gpr[3..9].copy_from_slice(&r);
    cpu.ctr = ctr;
    cpu.xer = xer;
    let cr0 = match cr_cmp {
        Ordering::Less => 8,
        Ordering::Equal => 2,
        Ordering::Greater => 4,
    } | (xer >> 31);
    cpu.cr = (cpu.cr & 0x0fff_ffff) | (cr0 << 28);
    Some((cycles, ret))
}

fn compare_state(
    a: &[u8],
    b: &[u8],
    r0: &mut u32,
    r: &mut [u32; 6],
    ctr: &mut u32,
    xer: &mut u32,
    budget: u64,
) -> Option<(u64, u32, Ordering)> {
    let mut pos = 0;
    let mut cycles = 10;
    let finish = |pos: usize,
                  cycles: u64,
                  ret: u32,
                  r0: &mut u32,
                  r: &mut [u32; 6],
                  keep_r0: bool| {
        let x = *a.get(pos)?;
        let y = *b.get(pos)?;
        let diff = u32::from(x).wrapping_sub(u32::from(y));
        let cycles = cycles + if x == y { 8 } else { 6 };
        if !keep_r0 {
            *r0 = diff;
        }
        r[0] = diff;
        r[1] = r[1].wrapping_add(pos as u32);
        r[2] = u32::from(x);
        let ord = if x == y {
            Ordering::Equal
        } else {
            (diff as i32).cmp(&0)
        };
        (cycles < budget).then_some((cycles, ret + if x == y { 4 } else { 0 }, ord))
    };
    if a.first()? != b.first()? {
        return finish(0, 0, 5, r0, r, false);
    }
    let rhs_align = r[1] & 3;
    let align = r[0] & 3;
    *r0 = rhs_align;
    r[3] = align;
    if align != rhs_align {
        // Unequal alignments use the byte loop starting at the second byte.
        if a[0] == 0 {
            return finish(0, 4, 56, r0, r, true);
        }
        pos = 1;
    } else {
        if align != 0 {
            if a[0] == 0 {
                return finish(0, 6, 11, r0, r, true);
            }
            let rem = 3 - align;
            *xer |= XER_CA;
            *ctr = rem;
            *r0 = rem;
            cycles += 6;
            pos = 1;
            while pos < 4 - align as usize {
                if *a.get(pos)? == 0 || a[pos] != *b.get(pos)? {
                    return finish(pos, cycles, 25, r0, r, false);
                }
                *ctr -= 1;
                cycles += 7;
                pos += 1;
            }
            cycles += 2;
        }
        // Word loop. The first word uses an extra mask. Later words may
        // conservatively return to byte comparisons on high-bit data.
        r[3] = 0x8080_8080;
        let mut first = true;
        while cycles < budget {
            let x = u32::from_be_bytes(a.get(pos..pos + 4)?.try_into().ok()?);
            let y = u32::from_be_bytes(b.get(pos..pos + 4)?.try_into().ok()?);
            r[4] = x;
            r[5] = y;
            let mask = x.wrapping_sub(0x0101_0101) & r[3];
            cycles += if first { 9 } else { 6 };
            let stop = if first { mask & !x } else { mask };
            if stop != 0 {
                break;
            }
            cycles += if first { 3 } else { 2 };
            if x != y {
                break;
            }
            first = false;
            pos += 4;
        }
        if *a.get(pos)? == 0 || a[pos] != *b.get(pos)? {
            return finish(pos, cycles, 56, r0, r, false);
        }
        cycles += 6;
        pos += 1;
    }
    while cycles < budget {
        if *a.get(pos)? == 0 || a[pos] != *b.get(pos)? {
            return finish(pos, cycles, 66, r0, r, false);
        }
        cycles += 6;
        pos += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::{Mem, NullMmio};

    #[rustfmt::skip]
    const E1_STRCMP_WORDS: [u32; 71] = [
        0x88a30000, 0x88040000, 0x7c002851, 0x4182000c, 0x7c030378, 0x4e800020, 0x548007be,
        0x546607be, 0x7c003040, 0x408200c0, 0x2c060000, 0x41820058, 0x2c050000, 0x4082000c,
        0x38600000, 0x4e800020, 0x20060003, 0x7c0903a6, 0x2c000000, 0x41820030, 0x8ca30001,
        0x8c040001, 0x7c002851, 0x4182000c, 0x7c030378, 0x4e800020, 0x2c050000, 0x4082000c,
        0x38600000, 0x4e800020, 0x4200ffd8, 0x38630001, 0x38840001, 0x80e30000, 0x3ca08081,
        0x38c58080, 0x81040000, 0x3ca7feff, 0x38a5feff, 0x7ca53878, 0x7ca03039, 0x40820028,
        0x4800001c, 0x84e30004, 0x85040004, 0x3ca7feff, 0x3805feff, 0x7c003039, 0x4082000c,
        0x7c074040, 0x4182ffe4, 0x88a30000, 0x88040000, 0x7c002851, 0x4182000c, 0x7c030378,
        0x4e800020, 0x2c050000, 0x4082000c, 0x38600000, 0x4e800020, 0x8ca30001, 0x8c040001,
        0x7c002851, 0x4182000c, 0x7c030378, 0x4e800020, 0x2c050000, 0x4082ffe4, 0x38600000,
        0x4e800020,
    ];

    fn compare_compat(a: &[u8], b: &[u8], r: &mut [u32; 6], budget: u64) -> Option<(u64, u32)> {
        let mut r0 = 0;
        let mut ctr = 0;
        let mut xer = 0;
        compare_state(a, b, &mut r0, r, &mut ctr, &mut xer, budget).map(|(c, ret, _)| (c, ret))
    }

    #[test]
    fn returns_the_unsigned_difference_and_actual_volatile_registers() {
        let mut r = [0, 1, 2, 3, 4, 5];
        assert_eq!(compare_compat(b"\xff", b"\x01", &mut r, 7), Some((6, 5)));
        assert_eq!(r, [254, 1, 255, 3, 4, 5]);
        let mut r = [1, 2, 0, 0, 4, 5];
        assert_eq!(compare_compat(b"ab\0", b"abc", &mut r, 23), Some((22, 66)));
        assert_eq!(r, [0u32.wrapping_sub(99), 4, 0, 1, 4, 5]);
        let mut r = [1, 5, 0, 0, 4, 5];
        assert_eq!(compare_compat(b"a\0", b"a\0", &mut r, 25), Some((24, 29)));
        assert_eq!(r, [0, 6, 0, 1, 4, 5]);
    }

    #[test]
    fn word_scan_keeps_last_words_and_stops_before_the_slice_boundary() {
        let a = b"abcdx\0yz";
        let b = b"abcdx\0AB";
        let mut r = [0, 8, 0, 0, 0, 0];
        assert_eq!(compare_compat(a, b, &mut r, 43), Some((42, 70)));
        assert_eq!(r, [0, 13, 0, 0x8080_8080, 0x7800_797a, 0x7800_4142]);
        for budget in 0..=42 {
            assert_eq!(compare_compat(a, b, &mut [0; 6], budget), None);
        }
    }

    #[test]
    fn incomplete_ram_reads_require_guest_execution() {
        for bytes in [&b""[..], b"x\0", b"abcd", b"abcdefgh"] {
            assert_eq!(compare_compat(bytes, bytes, &mut [0; 6], 500), None);
        }
        assert_eq!(
            compare_compat(b"abc", b"ab", &mut [0, 1, 0, 0, 0, 0], 500),
            None
        );
    }

    #[test]
    fn exact_cpu_parity_against_e1_strcmp_machine_code() {
        let mut mem = Mem::new(Box::new(NullMmio));
        for (i, &w) in E1_STRCMP_WORDS.iter().enumerate() {
            mem.write_u32(STRCMP.0 + 4 * i as u32, w).unwrap();
        }
        let cases: &[(u32, &[u8], u32, &[u8])] = &[
            (0x8001_0000, b"\xff\0", 0x8001_0100, b"\x01\0"),
            (0x8001_0000, b"\0abcd", 0x8001_0100, b"\0abcd"),
            (0x8001_0001, b"\0abcd", 0x8001_0101, b"\0abcd"),
            (0x8001_0002, b"\0abcd", 0x8001_0101, b"\0abcd"),
            (0x8001_0001, b"a\0cd", 0x8001_0101, b"a\0cd"),
            (0x8001_0001, b"ab\0d", 0x8001_0101, b"ac\0d"),
            (0x8001_0003, b"abcdef\0\0", 0x8001_0103, b"abcdef\0\0"),
            (0x8001_0001, b"abcdefghij\0\0", 0x8001_0101, b"abcdefgXij\0\0"),
            (0x8001_0001, b"ab\0", 0x8001_0102, b"abc\0"),
            (0x8001_0000, b"abcd1234xyz\0", 0x8001_0100, b"abcd1234xyz\0"),
            (0x8001_0000, b"abcd1234xYz\0", 0x8001_0100, b"abcd1234xyz\0"),
            (0x8001_0000, b"abcd\x80\x81\x82\x83z\0", 0x8001_0100, b"abcd\x80\x81\x82\x83Z\0"),
            (0x8001_0000, b"\x80\x81\x82\x83abcd\0\0", 0x8001_0100, b"\x80\x81\x82\x83abcd\0\0"),
        ];
        const RET: u32 = 0x8000_2000;
        for &(lhs, a, rhs, b) in cases {
            mem.ram_mut(lhs, a.len()).unwrap().copy_from_slice(a);
            mem.ram_mut(rhs, b.len()).unwrap().copy_from_slice(b);
            let mut ppc = Cpu::new();
            ppc.pc = STRCMP.0;
            ppc.lr = RET;
            ppc.gpr[0] = 0x1111_2222;
            ppc.gpr[3] = lhs;
            ppc.gpr[4] = rhs;
            ppc.gpr[5] = 0x5555_5555;
            ppc.gpr[6] = 0x6666_6666;
            ppc.gpr[7] = 0x7777_7777;
            ppc.gpr[8] = 0x8888_8888;
            ppc.ctr = 0x9999_9999;
            ppc.cr = 0x0abc_def0;
            ppc.xer = 0;

            let mut fast = ppc.clone();
            let mut last_pc = ppc.pc;
            while ppc.pc != RET {
                last_pc = ppc.pc;
                ppc.step(&mut mem).unwrap();
            }

            let (cycles, ret) = compare_cpu(
                mem.ram_to_bank_end(lhs).unwrap(),
                mem.ram_to_bank_end(rhs).unwrap(),
                &mut fast,
                500,
            )
            .expect("fast compare should succeed");
            fast.cycles += cycles;
            fast.finish_native_leaf(STRCMP.0 + 4 * ret);

            assert_eq!(fast.gpr, ppc.gpr, "gpr mismatch for {a:?} vs {b:?}");
            assert_eq!(fast.cr, ppc.cr, "cr mismatch for {a:?} vs {b:?}");
            assert_eq!(fast.ctr, ppc.ctr, "ctr mismatch for {a:?} vs {b:?}");
            assert_eq!(fast.xer, ppc.xer, "xer mismatch for {a:?} vs {b:?}");
            assert_eq!(fast.cycles, ppc.cycles, "cycles mismatch for {a:?} vs {b:?}");
            assert_eq!(STRCMP.0 + 4 * ret, last_pc, "blr pc mismatch for {a:?} vs {b:?}");
            assert_eq!(fast.pc, ppc.pc, "pc mismatch for {a:?} vs {b:?}");
        }
    }
}
