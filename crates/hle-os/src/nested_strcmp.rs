//! Timing for a nested E1 strcmp. Only call_in_place can use this path:
//! it restores CR, XER, CTR and all GPRs after collecting r3 through r10.
//! Calls reaching a slice boundary must expose the intermediate state to
//! interrupts, so leave them entirely to the interpreter.

use super::{RegisteredBody, System, Version, CURRENT_THREAD, STRCMP};

const SIZE: usize = 284;

impl System {
    pub(super) fn try_nested_strcmp(&mut self) -> bool {
        if self.version != Version::E1
            || !self.direct_body_running()
            || !self.direct.nest
            || self.direct.polling
            || !self.link_calls.is_empty()
            || self.display.watching()
            || self.addrs.strcmp != STRCMP.0
            || !matches!(
                self.native_body(STRCMP.0),
                Some(RegisteredBody::Function(_))
            )
            || self.mem.read_u32(CURRENT_THREAD).ok() != Some(self.direct.thread)
        {
            return false;
        }
        let Some(code) = self.mem.ram(STRCMP.0, SIZE) else {
            return false;
        };
        if let Some(expected) = &self.direct.strcmp_code {
            if code != &**expected {
                return false;
            }
        } else {
            // Fingerprint the original E1 text once. Subsequent calls also
            // reject patches and state loads that changed any instruction.
            let tag = code.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
                (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
            });
            if tag != 0x817b_8f97_7700_4293 {
                return false;
            }
            self.direct.strcmp_code = Some(code.into());
        }
        let lhs = self.cpu.gpr[3];
        let rhs = self.cpu.gpr[4];
        let (Some(a), Some(b)) = (self.mem.ram_to_bank_end(lhs), self.mem.ram_to_bank_end(rhs))
        else {
            return false;
        };
        let budget = self.slices.borrow().end.saturating_sub(self.cpu.cycles);
        let mut regs = self.cpu.gpr[3..9].try_into().unwrap();
        let Some((cycles, ret)) = compare(a, b, &mut regs, budget) else {
            return false;
        };
        self.cpu.gpr[3..9].copy_from_slice(&regs);
        self.cpu.cycles += cycles;
        self.steps += cycles;
        self.cpu.finish_native_leaf(STRCMP.0 + 4 * ret);
        true
    }
}

// Return retired instructions and the index of the final blr. Keep the
// tentative register values private until every load and the budget check pass.
fn compare(a: &[u8], b: &[u8], r: &mut [u32; 6], budget: u64) -> Option<(u64, u32)> {
    let mut pos = 0;
    let mut cycles = 10;
    let finish = |pos: usize, cycles: u64, ret: u32, r: &mut [u32; 6]| {
        let x = *a.get(pos)?;
        let y = *b.get(pos)?;
        let cycles = cycles + if x == y { 8 } else { 6 };
        r[0] = u32::from(x).wrapping_sub(u32::from(y));
        r[1] += pos as u32;
        r[2] = u32::from(x);
        (cycles < budget).then_some((cycles, ret + if x == y { 4 } else { 0 }))
    };
    if a.first()? != b.first()? {
        return finish(0, 0, 5, r);
    }
    let align = r[0] & 3;
    r[3] = align;
    if align != r[1] & 3 {
        // Unequal alignments use the byte loop starting at the second byte.
        if a[0] == 0 {
            return finish(0, 4, 56, r);
        }
        pos = 1;
    } else {
        if align != 0 {
            if a[0] == 0 {
                return finish(0, 6, 11, r);
            }
            cycles += 6;
            pos = 1;
            while pos < 4 - align as usize {
                if *a.get(pos)? == 0 || a[pos] != *b.get(pos)? {
                    return finish(pos, cycles, 25, r);
                }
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
            return finish(pos, cycles, 56, r);
        }
        cycles += 6;
        pos += 1;
    }
    while cycles < budget {
        if *a.get(pos)? == 0 || a[pos] != *b.get(pos)? {
            return finish(pos, cycles, 66, r);
        }
        cycles += 6;
        pos += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::compare;

    #[test]
    fn returns_the_unsigned_difference_and_actual_volatile_registers() {
        let mut r = [0, 1, 2, 3, 4, 5];
        assert_eq!(compare(b"\xff", b"\x01", &mut r, 7), Some((6, 5)));
        assert_eq!(r, [254, 1, 255, 3, 4, 5]);
        let mut r = [1, 2, 0, 0, 4, 5];
        assert_eq!(compare(b"ab\0", b"abc", &mut r, 23), Some((22, 66)));
        assert_eq!(r, [0u32.wrapping_sub(99), 4, 0, 1, 4, 5]);
        let mut r = [1, 5, 0, 0, 4, 5];
        assert_eq!(compare(b"a\0", b"a\0", &mut r, 25), Some((24, 29)));
        assert_eq!(r, [0, 6, 0, 1, 4, 5]);
    }

    #[test]
    fn word_scan_keeps_last_words_and_stops_before_the_slice_boundary() {
        let a = b"abcdx\0yz";
        let b = b"abcdx\0AB";
        let mut r = [0, 8, 0, 0, 0, 0];
        assert_eq!(compare(a, b, &mut r, 43), Some((42, 70)));
        assert_eq!(r, [0, 13, 0, 0x8080_8080, 0x7800_797a, 0x7800_4142]);
        for budget in 0..=42 {
            assert_eq!(compare(a, b, &mut [0; 6], budget), None);
        }
    }

    #[test]
    fn incomplete_ram_reads_require_guest_execution() {
        for bytes in [&b""[..], b"x\0", b"abcd", b"abcdefgh"] {
            assert_eq!(compare(bytes, bytes, &mut [0; 6], 500), None);
        }
        assert_eq!(compare(b"abc", b"ab", &mut [0, 1, 0, 0, 0, 0], 500), None);
    }
}
