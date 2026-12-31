//! E1 memcpy paths that never execute lfd/stfd. Model the last iteration
//! of each loop, then commit one disjoint RAM copy after all checks pass.

use super::{MEMCPY, MEMCPY_END};
use guest_cpu::{Cpu, MSR_EE, MSR_FP, MSR_FP_FORCE, XER_SO};
use guest_mem::Mem;

const ENTRY: u32 = MEMCPY.0;

// Offsets from ENTRY. Omit the two floating paths, which the entry
// predicate excludes. Check the live words, including every branch.
#[rustfmt::skip]
pub(super) const INTEGER_CODE: &[(usize, &[u32])] = &[
    (0x0, &[
        0x28850000, 0x4d860020, 0x7c841840, 0x4184016c, 0x4d860020, 0x38c00080, 0x7e853040,
        0x419400a4, 0x5489077e, 0x546a077e, 0x7d0a1850, 0x7c00222c, 0x7d4b4a79, 0x40820128,
    ]),
    (0xc0, &[
        0x38c00014, 0x7e853040, 0x40950094, 0x548907be, 0x546a07be, 0x7d4b4a79, 0x40820084,
        0x38c00004, 0x7d293050, 0x39030000, 0x7ca92850, 0x7d2903a6, 0x89240000, 0x38840001,
        0x99280000, 0x39080001, 0x4200fff0, 0x54a6e13e, 0x7cc903a6, 0x81240000, 0x81440004,
        0x81640008, 0x8184000c, 0x38840010, 0x91280000, 0x91480004, 0x91680008, 0x9188000c,
        0x39080010, 0x4200ffd8, 0x70a6000f, 0x4d820020, 0x3884ffff, 0x7cc903a6, 0x3908ffff,
        0x8d240001, 0x9d280001, 0x4200fff8, 0x4e800020, 0x38e4ffff, 0x3903ffff, 0x7ca903a6,
        0x8d270001, 0x9d280001, 0x4200fff8, 0x4e800020, 0x7c842a14, 0x7d832a14, 0x38c00080,
        0x7e853040, 0x4194007c, 0x5489077e, 0x558a077e, 0x7d4b4a79, 0x408200f0,
    ]),
    (0x204, &[
        0x38c00014, 0x7e853040, 0x4095007c, 0x548907be, 0x558a07be, 0x7d4b4a79, 0x4082006c,
        0x714a0007, 0x41a20014, 0x7d4903a6, 0x8d24ffff, 0x9d2cffff, 0x4200fff8, 0x7caa2850,
        0x54a6e13e, 0x7cc903a6, 0x8124fffc, 0x8144fff8, 0x8164fff4, 0x8104fff0, 0x3884fff0,
        0x912cfffc, 0x914cfff8, 0x916cfff4, 0x950cfff0, 0x4200ffdc, 0x70a6000f, 0x4d820020,
        0x7cc903a6, 0x8d24ffff, 0x9d2cffff, 0x4200fff8, 0x4e800020, 0x7ca903a6, 0x8d24ffff,
        0x9d2cffff, 0x4200fff8, 0x4e800020,
    ]),
];

pub(super) fn set_cr(cr: &mut u32, field: u32, a: u32, b: u32, so: u32) {
    let shift = 28 - 4 * field;
    let cmp = if a < b {
        8
    } else if a > b {
        4
    } else {
        2
    };
    *cr = (*cr & !(15 << shift)) | ((cmp | so) << shift);
}

pub(super) fn try_copy(cpu: &mut Cpu, mem: &mut Mem, end: u64) -> bool {
    let [dst, src, n] = [cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]];
    let ret = cpu.lr & !3;
    if cpu.pc != ENTRY
        || cpu.msr & (MSR_EE | MSR_FP | MSR_FP_FORCE) != 0
        || (dst != src && n >= 128 && (dst ^ src) & 7 == 0)
        || ret == 0
    {
        return false;
    }
    let Some(code) = mem.ram(ENTRY, (MEMCPY_END - ENTRY) as usize) else {
        return false;
    };
    if mem
        .ram(ret, 4)
        .is_none_or(|r| code.as_ptr_range().contains(&r.as_ptr()))
        || !INTEGER_CODE.iter().all(|&(offset, words)| {
            code[offset..]
                .as_chunks::<4>()
                .0
                .iter()
                .zip(words)
                .all(|(bytes, word)| *bytes == word.to_be_bytes())
        })
    {
        return false;
    }

    let so = u32::from(cpu.xer & XER_SO != 0);
    let mut cr = cpu.cr;
    let mut g = cpu.gpr;
    set_cr(&mut cr, 1, n, 0, so);
    if n != 0 {
        set_cr(&mut cr, 1, src, dst, so);
    }
    let (cycles, last) = if n == 0 {
        (2, 0x4368)
    } else if dst == src {
        (5, 0x4374)
    } else {
        let len = n as usize;
        if !mem.is_untracked_ram_range(dst, len) {
            return false;
        }
        let Some(data) = mem.ram(src, len) else {
            return false;
        };
        let dest = mem.ram(dst, len).unwrap().as_ptr_range();
        if dest.start < code.as_ptr_range().end && code.as_ptr_range().start < dest.end {
            return false;
        }
        let back = src < dst;
        let large = n >= 128;
        let mask = if large { 7 } else { 3 };
        let offset = if back { n } else { 0 };
        let mut cycles: u64 = if back { 9 } else { 8 };
        g[6] = if large { 128 } else { 20 };
        set_cr(&mut cr, 5, n, g[6], so);
        if !large {
            cycles += 3;
        }
        if n > 20 {
            g[10] = dst.wrapping_add(offset) & mask;
            g[11] = g[10] ^ (src.wrapping_add(offset) & mask);
            set_cr(&mut cr, 0, g[11], 0, so);
            cycles += if large && !back { 6 } else { 4 };
        }
        if n <= 20 || g[11] != 0 {
            if back {
                g[12] = dst;
                g[9] = data[0].into();
                (cycles + 2 + 3 * u64::from(n), 0x45fc)
            } else {
                g[7] = src + n - 1;
                g[8] = dst + n - 1;
                g[9] = data[len - 1].into();
                (cycles + 4 + 3 * u64::from(n), 0x44d8)
            }
        } else {
            // 21..127 bytes, equal alignment mod 4. The forward prologue
            // copies four bytes even when aligned. Backward may copy zero.
            let lead = if back { g[10] } else { 4 - g[10] };
            g[5] = n - lead;
            let blocks = g[5] / 16;
            let tail = g[5] % 16;
            g[6] = tail;
            set_cr(&mut cr, 0, tail, 0, so);
            let word = |i: u32| {
                let i = i as usize;
                u32::from_be_bytes(data[i..i + 4].try_into().unwrap())
            };
            if back {
                cycles += u64::from(7 + u32::from(lead != 0) + 3 * lead + 10 * blocks);
                g[4] = src;
                g[12] = dst;
                g[8] = word(tail);
                g[11] = word(tail + 4);
                g[10] = word(tail + 8);
                g[9] = if tail == 0 { word(12) } else { data[0].into() };
                if tail == 0 {
                    (cycles, 0x45d4)
                } else {
                    (cycles + 2 + 3 * u64::from(tail), 0x45e8)
                }
            } else {
                cycles += u64::from(9 + 5 * lead + 11 * blocks);
                let start = n - tail - 16;
                g[10] = word(start + 4);
                g[11] = word(start + 8);
                g[12] = word(start + 12);
                g[4] = src + n - u32::from(tail != 0);
                g[8] = dst + n - u32::from(tail != 0);
                if tail == 0 {
                    g[9] = word(start);
                    (cycles, 0x44a0)
                } else {
                    g[9] = data[len - 1].into();
                    (cycles + 4 + 3 * u64::from(tail), 0x44bc)
                }
            }
        }
    };
    // Leave every possible branch poll, including the terminal bclr, to
    // the interpreter when the slice would expire. No live writes yet.
    if cpu.cycles.saturating_add(cycles) >= end {
        return false;
    }
    if n != 0 && dst != src {
        if !mem.copy_ram_nonoverlapping(dst, src, n as usize) {
            return false;
        }
        cpu.ctr = 0;
    }
    cpu.gpr = g;
    cpu.cr = cr;
    cpu.cycles += cycles;
    cpu.finish_native_leaf(0x8000_0000 | last);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::{NullMmio, CHUNK};

    const LOW: u32 = 0x8001_4000;
    const HIGH: u32 = 0x9001_4000;

    fn fixture() -> (Cpu, Mem) {
        let mut mem = Mem::new(Box::new(NullMmio));
        for &(offset, words) in INTEGER_CODE {
            for (i, &word) in words.iter().enumerate() {
                mem.write_u32(ENTRY + (offset + 4 * i) as u32, word)
                    .unwrap();
            }
        }
        let mut cpu = Cpu::new();
        cpu.pc = ENTRY;
        cpu.lr = 0x8000_2003;
        cpu.cycles = 77;
        cpu.msr = 0x1030;
        cpu.cr = 0xabc0_129d;
        cpu.ctr = 17;
        cpu.gpr.fill(0xfeed_beef);
        cpu.fpr[1] = [1.25, -2.75];
        cpu.fpr[4] = [-13.0, 8.0];
        (cpu, mem)
    }

    #[test]
    fn integer_copy_matches_ppc_registers_ram_and_cycles() {
        let (base, mut mem) = fixture();
        for (src, dst) in [(LOW, HIGH), (HIGH, LOW), (HIGH, HIGH)] {
            for i in 0..8 {
                for j in 0..8 {
                    if src == dst && i != j {
                        continue;
                    }
                    for n in [
                        0, 1, 4, 19, 20, 21, 22, 31, 32, 33, 35, 36, 63, 64, 125, 126, 127, 128,
                        129, 255,
                    ] {
                        let mut native = base.clone();
                        native.gpr[3..6].copy_from_slice(&[dst + j, src + i, n]);
                        if n & 1 != 0 {
                            native.xer = XER_SO;
                        }
                        let mut guest = native.clone();
                        let data = mem.ram_mut(src, 272).unwrap();
                        for (k, b) in data.iter_mut().enumerate() {
                            *b = (k as u8).wrapping_mul(71);
                        }
                        let old = mem.ram(dst, 272).unwrap().to_vec();
                        if src != dst && n >= 128 && i == j {
                            assert!(!try_copy(&mut native, &mut mem, 4096));
                            assert!(crate::same_cpu_state(&mut guest, &mut native));
                            assert_eq!(mem.ram(dst, 272).unwrap(), old);
                            continue;
                        }
                        while guest.pc != guest.lr & !3 {
                            guest.step(&mut mem).unwrap();
                            assert!(guest.cycles < 4096);
                        }
                        let expected = mem.ram(dst, 272).unwrap().to_vec();
                        mem.ram_mut(dst, 272).unwrap().copy_from_slice(&old);
                        assert!(try_copy(&mut native, &mut mem, guest.cycles + 1));
                        assert_eq!(mem.ram(dst, 272).unwrap(), expected);
                        assert!(crate::same_cpu_state(&mut guest, &mut native),
                            "src={src:x}+{i} dst={dst:x}+{j} len={n} cycles={}/{} CR={:x}/{:x} GPR={:x?}/{:x?}",
                            guest.cycles,native.cycles,guest.cr,native.cr,&guest.gpr[3..13],&native.gpr[3..13]);
                    }
                }
            }
        }
    }

    #[test]
    fn integer_copy_declines_without_mutating_state() {
        let (base, mut mem) = fixture();
        mem.fill_ram(LOW, 64, 0x73);
        for case in 0..13 {
            let mut cpu = base.clone();
            cpu.gpr[3..6].copy_from_slice(&[HIGH, LOW, 8]);
            let mut end = 4096;
            match case {
                0 => end = cpu.cycles + 38, // backward byte loop ends at the poll
                1 => cpu.gpr[4] = HIGH + 1,
                2 => cpu.gpr[4] = HIGH | 0x4000_0000,
                3 => cpu.gpr[4] = 0xcc00_0000,
                4 => cpu.gpr[3] = 0xcc00_0000,
                5 => cpu.gpr[3] = ENTRY,
                6 => cpu.msr |= MSR_EE,
                7 => cpu.msr |= MSR_FP,
                8 => cpu.msr |= MSR_FP_FORCE,
                9 => cpu.lr = ENTRY + 4,
                10 => {
                    mem.mark_code(HIGH, 8).unwrap();
                }
                11 => {
                    cpu.gpr[3] = HIGH + 0x10000;
                    let view = mem.view();
                    view.watch(view.offset(cpu.gpr[3], 8).unwrap() / CHUNK);
                }
                12 => {
                    cpu.gpr[3] = HIGH + 0x20000;
                    mem.write_u32(ENTRY, 0x6000_0000).unwrap();
                }
                _ => unreachable!(),
            }
            let mut before = cpu.clone();
            let epoch = mem.code_epoch();
            assert!(!try_copy(&mut cpu, &mut mem, end), "case {case}");
            assert!(crate::same_cpu_state(&mut before, &mut cpu));
            assert_eq!(mem.code_epoch(), epoch);
            assert_eq!(mem.ram(HIGH, 64).unwrap(), &[0; 64]);
        }
    }
}
