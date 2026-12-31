//! E1 memcpy decisions and 32-byte groups. Like the integer loops,
//! return after each branch, including when a group count wraps.

use super::super::{compare, fingerprint};
use super::{bdnz, Native};
use guest_cpu::{Cpu, MSR_FP, MSR_FP_FORCE};
use guest_mem::Mem;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8000_4364, 2) => (0x8db2_8b0b_585e_41dd, length),
        (0x8000_436c, 2) => (0xa9fc_c19c_04f4_7e1d, direction),
        (0x8000_4378, 3) => (0x7798_b96f_0e0e_3875, threshold::<false, true>),
        (0x8000_4384, 6) => (0xd7a3_65f1_431a_00d3, alignment::<false, true>),
        (0x8000_439c, 2) => (0x880c_7042_6504_1168, aligned::<0x8000_43cc>),
        (0x8000_43a4, 10) => (0xf0fb_a931_be0a_9baf, super::begin_alignment::<8>),
        (0x8000_43b8, 5) => (0x6252_1ea3_745e_0291, super::align_forward),
        (0x8000_43cc, 13) => (0xa63e_3188_c84f_8102, wide::<false, true>),
        (0x8000_43d4, 11) => (0xf92e_8eb1_6489_e31d, wide::<false, false>),
        (0x8000_4400, 2) => (0x358b_a304_8a1f_798d, tail::<31>),
        (0x8000_4408, 6) => (0xc28e_634b_e223_d507, super::begin_forward::<false>),
        (0x8000_4414, 3) => (0xa72d_849c_307d_a2d8, super::update::<4, 8, 1>),
        (0x8000_4424, 3) => (0xd88b_2c5e_c365_36c3, threshold::<false, false>),
        (0x8000_4430, 4) => (0x3f83_c0df_644d_f663, alignment::<false, false>),
        (0x8000_449c, 2) => (0x0323_9181_4437_6a7d, tail::<15>),
        (0x8000_44dc, 5) => (0xddcf_66c3_64e5_26ed, threshold::<true, true>),
        (0x8000_44f0, 4) => (0xd28e_b5ad_6f98_d51e, alignment::<true, true>),
        (0x8000_4500, 2) => (0x880c_3842_6503_b240, aligned::<0x8000_4518>),
        (0x8000_4508, 4) => (0x051a_19f1_08e5_00fb, super::begin_backward::<10>),
        (0x8000_450c, 3) => (0x5750_4903_6abe_41c4, super::update::<4, 12, -1>),
        (0x8000_4518, 13) => (0xc821_e6e8_fd86_d36e, wide::<true, true>),
        (0x8000_4524, 10) => (0x8edc_6c23_c44a_bcb3, wide::<true, false>),
        (0x8000_454c, 2) => (0x358b_a304_8a1f_798d, tail::<31>),
        (0x8000_4554, 4) => (0x43aa_96a1_a011_ae7a, super::begin_backward::<6>),
        (0x8000_4558, 3) => (0x5750_4903_6abe_41c4, super::update::<4, 12, -1>),
        (0x8000_4568, 3) => (0xd88a_d45e_c364_a13b, threshold::<true, false>),
        (0x8000_4574, 4) => (0xcfc0_e54d_09bd_6802, alignment::<true, false>),
        (0x8000_4584, 2) => (0x880c_3842_6503_b240, aligned::<0x8000_459c>),
        (0x8000_45d0, 2) => (0x0323_9181_4437_6a7d, tail::<15>),
        _ => return None,
    };
    (fingerprint(words) == expected).then_some(run)
}

fn length(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = cpu.gpr[5];
    crate::integer_copy::set_cr(&mut cpu.cr, 1, n, 0, cpu.xer >> 31);
    Some(if n == 0 { cpu.lr & !3 } else { 0x8000_436c })
}

fn direction(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let src = cpu.gpr[4];
    let dst = cpu.gpr[3];
    crate::integer_copy::set_cr(&mut cpu.cr, 1, src, dst, cpu.xer >> 31);
    // The equal-pointer return is its own poll.
    Some(if src < dst { 0x8000_44dc } else { 0x8000_4374 })
}

fn threshold<const BACK: bool, const LARGE: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = cpu.gpr[5];
    if BACK && LARGE {
        cpu.gpr[4] = cpu.gpr[4].wrapping_add(n);
        cpu.gpr[12] = cpu.gpr[3].wrapping_add(n);
    }
    let limit = if LARGE { 128 } else { 20 };
    cpu.gpr[6] = limit;
    crate::integer_copy::set_cr(&mut cpu.cr, 5, n, limit, cpu.xer >> 31);
    // Equal to 128 uses the wide path. Equal to 20 uses the byte path.
    let small = if LARGE { n < limit } else { n <= limit };
    let (short, long) = match (BACK, LARGE) {
        (false, true) => (0x8000_4424, 0x8000_4384),
        (true, true) => (0x8000_4568, 0x8000_44f0),
        (false, false) => (0x8000_44c0, 0x8000_4430),
        (true, false) => (0x8000_45ec, 0x8000_4574),
    };
    Some(if small { short } else { long })
}

fn alignment<const BACK: bool, const LARGE: bool>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mask = if LARGE { 7 } else { 3 };
    let src = cpu.gpr[4] & mask;
    let dst = cpu.gpr[if BACK { 12 } else { 3 }] & mask;
    if LARGE && !BACK {
        // Preserve the cache hint's address calculation even on the byte path.
        cpu.gpr[8] = cpu.gpr[3].wrapping_sub(dst);
    }
    cpu.gpr[9] = src;
    cpu.gpr[10] = dst;
    cpu.gpr[11] = src ^ dst;
    compare(cpu, (src ^ dst).cmp(&0));
    Some(if src != dst {
        if BACK {
            0x8000_45ec
        } else {
            0x8000_44c0
        }
    } else {
        cpu.pc + if LARGE && !BACK { 24 } else { 16 }
    })
}

fn aligned<const SKIP: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bits = cpu.gpr[10] & 7;
    cpu.gpr[10] = bits;
    compare(cpu, bits.cmp(&0));
    Some(if bits == 0 { SKIP } else { cpu.pc + 8 })
}

fn tail<const MASK: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = cpu.gpr[5] & MASK;
    cpu.gpr[6] = count;
    compare(cpu, count.cmp(&0));
    Some(if count == 0 { cpu.lr & !3 } else { cpu.pc + 8 })
}

// One transient snapshot, including NaN payloads and signed zero.
// Neither RAM mirror may observe any store until all loads complete.
struct DoubleGroup([u64; 4]);

impl DoubleGroup {
    fn copy<const BACK: bool>(mem: &mut Mem, src: u32, dst: u32) -> Option<Self> {
        let bytes: &[[u8; 8]; 4] = mem.ram(src, 32)?.as_chunks::<8>().0.try_into().ok()?;
        let group = Self(bytes.map(u64::from_be_bytes));
        mem.ram(dst, 32)?;
        for j in 0..4 {
            let i = if BACK { 3 - j } else { j };
            mem.write_u64(dst + 8 * i as u32, group.0[i]).unwrap();
        }
        Some(group)
    }
}

fn wide<const BACK: bool, const FIRST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    if cpu.msr & (MSR_FP | MSR_FP_FORCE) == 0 {
        return None;
    }
    let dest = if BACK { 12 } else { 8 };
    let offset = if BACK { 32 } else { 0 };
    let src = cpu.gpr[4].wrapping_sub(offset);
    let dst = cpu.gpr[dest].wrapping_sub(offset);
    let group = DoubleGroup::copy::<BACK>(mem, src, dst)?;
    if FIRST {
        if BACK {
            cpu.gpr[5] = cpu.gpr[5].wrapping_sub(cpu.gpr[10]);
        }
        cpu.gpr[6] = cpu.gpr[5] >> 5;
        cpu.ctr = cpu.gpr[6];
    }
    for j in 0..4 {
        cpu.fpr[j + 1][0] = f64::from_bits(group.0[if BACK { 3 - j } else { j }]);
    }
    cpu.gpr[4] = if BACK { src } else { src.wrapping_add(32) };
    cpu.gpr[dest] = if BACK { dst } else { dst.wrapping_add(32) };
    Some(if BACK {
        bdnz(cpu, 0x8000_4524, 40)
    } else {
        bdnz(cpu, 0x8000_43d4, 44)
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_mem::CHUNK;
    const SRC: u32 = 0x8001_2000;
    const DST: u32 = 0x9001_4000;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(DST - 32, 96).unwrap();
        m
    }

    fn registers(pc: u32, i: u32) -> Cpu {
        let mut c = Cpu::new();
        c.pc = pc;
        c.cycles = 23;
        c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
        c.cr = 0xdadd_aa55 ^ i;
        c.lr = 0x8000_0037;
        c.xer = (i & 3) << 30;
        c.ctr = [0, 1, 2, u32::MAX][i as usize % 4];
        c.gpr = std::array::from_fn(|r| 0x8000_0100 + 4 * r as u32);
        c.gpr[3] = DST + (i & 7);
        c.gpr[4] = SRC + ((i >> 3) & 7);
        c.gpr[5] = [
            0,
            1,
            15,
            16,
            19,
            20,
            21,
            31,
            32,
            33,
            127,
            128,
            129,
            255,
            256,
            u32::MAX,
        ][i as usize % 16];
        c.gpr[8] = DST;
        c.gpr[9] = i & 7;
        c.gpr[10] = i;
        c.gpr[12] = DST + (i & 7);
        c.fpr = [[13.5, -17.75]; 32];
        c
    }

    #[test]
    fn copy_thresholds_preserve_other_cr_fields_and_wrapping_ends() {
        let mut m = memory();
        let mut c = registers(0x8000_44dc, 1);
        c.gpr[5] = 128;
        c.gpr[4] = u32::MAX - 8;
        let cr = c.cr;
        assert_eq!(threshold::<true, true>(&mut c, &mut m), Some(0x8000_44f0));
        assert_eq!(c.gpr[4], 119);
        assert_eq!(c.cr_field(5), 2);
        assert_eq!(c.cr & !0xf00, cr & !0xf00);
        c.gpr[5] = 20;
        assert_eq!(threshold::<false, false>(&mut c, &mut m), Some(0x8000_44c0));
        c.gpr[5] = 0;
        assert_eq!(length(&mut c, &mut m), Some(0x8000_0034));
    }

    #[test]
    fn wide_loads_all_bits_before_mirrored_stores_and_notifies_each_write() {
        let mut m = memory();
        let mut c = registers(0x8000_43d4, 0);
        c.gpr[8] = (SRC + 8) | 0x4000_0000;
        let bits = [0x7ff0_0000_0000_0001u64, 0x8000_0000_0000_0000, u64::MAX, 7];
        for (j, b) in bits.iter().enumerate() {
            m.write_u64(SRC + j as u32 * 8, *b).unwrap();
        }
        let view = m.view();
        let chunk = view.offset(SRC, 40).unwrap() / CHUNK;
        view.watch(chunk);
        let generation = view.chunk_gen(chunk);
        assert_eq!(wide::<false, false>(&mut c, &mut m), Some(0x8000_43d4));
        assert_eq!(view.chunk_gen(chunk), generation + 4);
        for (j, b) in bits.iter().enumerate() {
            assert_eq!(m.read_u64(SRC + 8 + j as u32 * 8), Ok(*b));
            assert_eq!(c.fpr[j + 1][0].to_bits(), *b);
            assert_eq!(c.fpr[j + 1][1], -17.75);
        }
        assert_eq!(c.ctr, u32::MAX);
    }

    #[test]
    fn wide_declines_devices_incomplete_groups_and_suspended_fp() {
        let mut m = memory();
        let mut c = registers(0x8000_4518, 0);
        for r in [4, 12] {
            let original = c.gpr[r];
            for bad in [0xcc00_0020, END + 8, 4] {
                c.gpr[r] = bad;
                decline(wide::<true, true>, &mut c, &mut m);
            }
            c.gpr[r] = original;
        }
        c.msr = 0;
        decline(wide::<true, true>, &mut c, &mut m);
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
        for i in 0..128 {
            let mut c = registers(pc, i);
            if pc == 0x8000_436c {
                c.gpr[3] = [0, c.gpr[4], u32::MAX][i as usize % 3];
            }
            if i >= 64 {
                let mirror = (c.gpr[4] | 0x4000_0000).wrapping_add_signed((i % 17) as i32 - 8);
                c.gpr[8] = mirror;
                c.gpr[12] = mirror;
            }
            for m in [&mut *mem, &mut *oracle] {
                for (j, b) in m.ram_mut(SRC - 64, 160).unwrap().iter_mut().enumerate() {
                    *b = (j as u8).wrapping_mul(37).wrapping_add(i as u8);
                }
                m.clear_dirty();
            }
            let mut expected = c.clone();
            assert!(step(&mut expected, oracle).is_ok());
            let next = run(&mut c, mem);
            assert_eq!(next, Some(expected.pc), "block {pc:x} case {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            assert!(
                c.gpr == expected.gpr && c.cr == expected.cr && c.ctr == expected.ctr,
                "state {pc:x} case {i}"
            );
            check(&c, &expected, mem, oracle);
        }
        if !matches!(pc, 0x8000_43cc | 0x8000_43d4 | 0x8000_4518 | 0x8000_4524) {
            return;
        }
        let back = pc >= 0x8000_4518;
        for reg in [4, if back { 12 } else { 8 }] {
            let mut c = registers(pc, 0);
            c.gpr[reg] = if back { 24 } else { END - 24 };
            mem.clear_dirty();
            oracle.clear_dirty();
            let mut expected = c.clone();
            let fault = step(&mut expected, oracle);
            assert!(fault.is_err());
            decline(run, &mut c, mem);
            assert!(step(&mut c, mem) == fault);
            check(&c, &expected, mem, oracle);
        }
    }

    #[test]
    fn recorded_copy_transitions_match_steps_and_reject_patches() {
        recorded(0x8000_4364..0x8000_4600, 29, memory, select, differential);
    }
}
