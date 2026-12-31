//! E1 memcpy setup and loops. Return at each branch so the dispatcher
//! can retire the block and poll before the next transfer.

use super::Native;
use guest_cpu::Cpu;
use guest_mem::Mem;

mod transitions;

// FNV-1a of the complete big-endian E1 blocks, including the branch.
// The backward alignment, tail and short-copy loops have identical bodies.
fn block(pc: u32) -> Option<(usize, u64, Native)> {
    Some(match pc {
        0x8000_4454 => (5, 0x6252_1ea3_745e_0291, align_forward),
        0x8000_44b0 => (3, 0xa72d_849c_307d_a2d8, update::<4, 8, 1>),
        0x8000_44cc => (3, 0xe7f8_8c04_6346_1749, update::<7, 8, 1>),
        0x8000_4590 | 0x8000_45dc | 0x8000_45f0 => (3, 0x5750_4903_6abe_41c4, update::<4, 12, -1>),
        _ => return None,
    })
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (len, expected, run): (usize, u64, Native) = match pc {
        0x8000_4440 => (10, 0x07a7_7761_7280_c8e7, begin_alignment::<4>),
        0x8000_4468 => (13, 0xa75c_fea7_ac8b_1c6a, words_forward::<true>),
        0x8000_4470 => (11, 0xde68_433c_2a2d_381d, words_forward::<false>),
        0x8000_44a4 => (6, 0xc28e_634b_e223_d507, begin_forward::<false>),
        0x8000_44c0 => (6, 0xeabb_84d2_fde4_5477, begin_forward::<true>),
        0x8000_458c => (4, 0x051a_19f1_08e5_00fb, begin_backward::<10>),
        0x8000_459c => (13, 0xb80f_edbd_8188_dbd6, words_backward::<true>),
        0x8000_45a8 => (10, 0xfcc3_95c8_2928_3943, words_backward::<false>),
        0x8000_45d8 => (4, 0x43aa_96a1_a011_ae7a, begin_backward::<6>),
        0x8000_45ec => (4, 0x6ef5_ef78_a957_691a, begin_backward::<5>),
        _ => match block(pc) {
            Some(entry) => entry,
            None => return transitions::select(pc, words),
        },
    };
    if words.len() != len {
        return None;
    }
    (super::fingerprint(words) == expected).then_some(run)
}

fn transfer(mem: &mut Mem, src: u32, dst: u32) -> Option<u32> {
    // Load before the store even for mirrors of the same byte. The scalar
    // store invalidates code and records watched and dirty pages as usual.
    let byte = mem.ram(src, 1)?[0];
    mem.ram(dst, 1)?;
    mem.write_u8(dst, byte).ok()?;
    Some(u32::from(byte))
}

fn bdnz(cpu: &mut Cpu, start: u32, bytes: u32) -> u32 {
    cpu.ctr = cpu.ctr.wrapping_sub(1);
    if cpu.ctr == 0 {
        start.wrapping_add(bytes)
    } else {
        start
    }
}

// The first iteration includes the loop setup. Defer its register writes
// until the transfer succeeds so the compiled fallback sees the entry state.
fn begin_alignment<const WIDTH: u32>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let count = WIDTH.wrapping_sub(cpu.gpr[9]);
    cpu.gpr[9] = transfer(mem, cpu.gpr[4], cpu.gpr[3])?;
    cpu.gpr[6] = WIDTH;
    cpu.gpr[5] = cpu.gpr[5].wrapping_sub(count);
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(1);
    cpu.gpr[8] = cpu.gpr[3].wrapping_add(1);
    cpu.ctr = count;
    Some(bdnz(cpu, cpu.pc + 20, 20))
}

fn begin_forward<const SHORT: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // The initial decrement and the update-form increment cancel.
    let dst = cpu.gpr[if SHORT { 3 } else { 8 }];
    cpu.gpr[9] = transfer(mem, cpu.gpr[4], dst)?;
    if SHORT {
        cpu.gpr[7] = cpu.gpr[4];
        cpu.gpr[8] = dst;
    }
    cpu.ctr = cpu.gpr[if SHORT { 5 } else { 6 }];
    Some(bdnz(cpu, cpu.pc + 12, 12))
}

fn begin_backward<const COUNT: usize>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let src = cpu.gpr[4].wrapping_sub(1);
    let dst = cpu.gpr[12].wrapping_sub(1);
    cpu.gpr[9] = transfer(mem, src, dst)?;
    cpu.gpr[4] = src;
    cpu.gpr[12] = dst;
    cpu.ctr = cpu.gpr[COUNT];
    Some(bdnz(cpu, cpu.pc + 4, 12))
}

// Both directions load all four words before the first store. Snapshot
// the group even when the ranges partially overlap through a RAM mirror.
struct WordGroup([u32; 4]);

impl WordGroup {
    fn copy<const BACKWARD: bool>(mem: &mut Mem, src: u32, dst: u32) -> Option<Self> {
        let bytes: &[[u8; 4]; 4] = mem.ram(src, 16)?.as_chunks::<4>().0.try_into().ok()?;
        let group = Self(bytes.map(u32::from_be_bytes));
        mem.ram(dst, 16)?;
        // Keep the four individual code and watch notifications in order.
        for j in 0..4 {
            let i = if BACKWARD { 3 - j } else { j };
            mem.write_u32(dst + 4 * i as u32, group.0[i]).unwrap();
        }
        Some(group)
    }
}

fn words_forward<const FIRST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let src = cpu.gpr[4];
    let dst = cpu.gpr[8];
    let group = WordGroup::copy::<false>(mem, src, dst)?;
    if FIRST {
        cpu.gpr[6] = cpu.gpr[5] >> 4;
        cpu.ctr = cpu.gpr[6];
    }
    cpu.gpr[9..13].copy_from_slice(&group.0);
    cpu.gpr[4] = src.wrapping_add(16);
    cpu.gpr[8] = dst.wrapping_add(16);
    Some(bdnz(cpu, 0x8000_4470, 44))
}

fn words_backward<const FIRST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let src = cpu.gpr[4].wrapping_sub(16);
    let dst = cpu.gpr[12].wrapping_sub(16);
    let WordGroup([a, b, c, d]) = WordGroup::copy::<true>(mem, src, dst)?;
    if FIRST {
        cpu.gpr[5] = cpu.gpr[5].wrapping_sub(cpu.gpr[10]);
        cpu.gpr[6] = cpu.gpr[5] >> 4;
        cpu.ctr = cpu.gpr[6];
    }
    cpu.gpr[8..12].copy_from_slice(&[a, d, c, b]);
    cpu.gpr[4] = src;
    cpu.gpr[12] = dst;
    Some(bdnz(cpu, 0x8000_45a8, 40))
}

// The alignment loop advances both pointers after accessing the byte.
fn align_forward(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let src = cpu.gpr[4];
    let dst = cpu.gpr[8];
    cpu.gpr[9] = transfer(mem, src, dst)?;
    cpu.gpr[4] = src.wrapping_add(1);
    cpu.gpr[8] = dst.wrapping_add(1);
    Some(bdnz(cpu, cpu.pc, 20))
}

// The update forms access the byte at the advanced pointers.
fn update<const SRC: usize, const DST: usize, const STEP: i32>(
    cpu: &mut Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let src = cpu.gpr[SRC].wrapping_add_signed(STEP);
    let dst = cpu.gpr[DST].wrapping_add_signed(STEP);
    cpu.gpr[9] = transfer(mem, src, dst)?;
    cpu.gpr[SRC] = src;
    cpu.gpr[DST] = dst;
    Some(bdnz(cpu, cpu.pc, 12))
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::{
        snap::{Snap, Snapshot},
        Mmio, CHUNK,
    };

    const SRC: u32 = 0x8001_0020;
    const DST: u32 = 0x9002_0020;
    // Entry, source and destination registers, byte offset, fallthrough.
    const CASES: &[(u32, usize, usize, i32, u32)] = &[
        (0x8000_4454, 4, 8, 0, 0x8000_4468),
        (0x8000_44b0, 4, 8, 1, 0x8000_44bc),
        (0x8000_44cc, 7, 8, 1, 0x8000_44d8),
        (0x8000_4590, 4, 12, -1, 0x8000_459c),
        (0x8000_45dc, 4, 12, -1, 0x8000_45e8),
        (0x8000_45f0, 4, 12, -1, 0x8000_45fc),
    ];

    struct NoDevices;
    impl Mmio for NoDevices {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected MMIO read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected MMIO write")
        }
    }

    fn fixture(pc: u32, ctr: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.cycles = 73;
        cpu.ctr = ctr;
        cpu.cr = 0x1357_9bdf;
        cpu.xer = 0xe000_0000;
        cpu.lr = 0x8000_1234;
        cpu.gpr.fill(0xdead_beef);
        cpu.gpr[4] = SRC;
        cpu.gpr[7] = SRC;
        cpu.gpr[8] = DST;
        cpu.gpr[12] = DST;
        cpu
    }

    fn state(cpu: &mut Cpu) -> Vec<u8> {
        let mut snap = Snap::saver();
        cpu.snap(&mut snap);
        snap.into_bytes()
    }

    // Initial iterations include the count setup. The two word loops can
    // also be entered directly with a live CTR left by their previous pass.
    const GROUPS: &[(u32, usize)] = &[
        (0x8000_4440, 10),
        (0x8000_4468, 13),
        (0x8000_4470, 11),
        (0x8000_44a4, 6),
        (0x8000_44c0, 6),
        (0x8000_458c, 4),
        (0x8000_459c, 13),
        (0x8000_45a8, 10),
        (0x8000_45d8, 4),
        (0x8000_45ec, 4),
    ];

    fn code(pc: u32, len: usize) -> &'static [u32] {
        let offset = (pc - crate::MEMCPY.0) as usize;
        crate::integer_copy::INTEGER_CODE
            .iter()
            .find_map(|&(base, words)| {
                let index = offset.checked_sub(base)? / 4;
                words.get(index..index + len)
            })
            .unwrap()
    }

    #[test]
    fn setup_and_word_copies_match_steps_including_aliased_buffers() {
        let mut mem = Mem::new(Box::new(NoDevices));
        let mut oracle = Mem::new(Box::new(NoDevices));
        let mirror = SRC | 0x4000_0000;
        let data: [u8; 96] = std::array::from_fn(|i| (i * 71 + 83) as u8);
        for &(pc, len) in GROUPS {
            let words = code(pc, len);
            let run = select(pc, words).expect("missing copy block");
            assert!(select(pc, &words[..len - 1]).is_none());
            for (i, &word) in words.iter().enumerate() {
                let mut changed = words.to_vec();
                changed[i] ^= 1;
                assert!(select(pc, &changed).is_none());
                oracle.write_u32(pc + 4 * i as u32, word).unwrap();
            }
            for count in [0, 1, 2, 3, 4, 16, 32, u32::MAX] {
                for dst in [DST, mirror, mirror - 3, mirror + 1, SRC + 8] {
                    for m in [&mut mem, &mut oracle] {
                        m.ram_mut(SRC - 32, data.len())
                            .unwrap()
                            .copy_from_slice(&data);
                        m.ram_mut(DST - 32, data.len()).unwrap().fill(0x55);
                    }
                    let mut cpu = fixture(pc, count);
                    cpu.gpr[3] = dst;
                    cpu.gpr[5] = count;
                    cpu.gpr[6] = count;
                    cpu.gpr[8] = dst;
                    cpu.gpr[9] = count;
                    cpu.gpr[10] = count & 3;
                    cpu.gpr[12] = dst;
                    let mut reference = cpu.clone();
                    for _ in words {
                        reference.step(&mut oracle).unwrap();
                    }
                    assert_eq!(run(&mut cpu, &mut mem), Some(reference.pc), "{pc:#x}");
                    // The dispatcher owns retirement. Compare the full pre-retirement state.
                    reference.finish_native_leaf(0);
                    reference.pc = pc;
                    reference.cycles -= len as u64;
                    assert!(
                        state(&mut cpu) == state(&mut reference),
                        "{pc:#x} count {count}"
                    );
                    for addr in [SRC - 32, DST - 32] {
                        assert_eq!(mem.ram(addr, data.len()), oracle.ram(addr, data.len()));
                    }
                }
            }
        }
    }

    #[test]
    fn setup_and_word_copies_decline_before_changing_registers_or_memory() {
        let mut mem = Mem::new(Box::new(NoDevices));
        mem.track_writes();
        mem.clear_dirty();
        for &(pc, len) in GROUPS {
            let run = select(pc, code(pc, len)).unwrap();
            for (src, dst) in [(SRC, 0xcc00_0004), (0xcc00_0004, DST)] {
                let mut cpu = fixture(pc, 5);
                cpu.gpr[4] = src;
                for i in [3, 8, 12] {
                    cpu.gpr[i] = dst;
                }
                let before = state(&mut cpu);
                assert_eq!(run(&mut cpu, &mut mem), None);
                assert_eq!(state(&mut cpu), before);
                assert!(mem.dirty_pages().next().is_none());
            }
        }
    }

    #[test]
    fn word_groups_notify_each_store_and_reject_partial_ram_ranges() {
        let mut mem = Mem::new(Box::new(NoDevices));
        mem.mark_code(DST, 16).unwrap();
        mem.track_writes();
        let view = mem.view();
        let chunk = view.offset(DST, 16).unwrap() / CHUNK;
        view.watch(chunk);

        for (pc, len, dst_reg, bias) in [(0x8000_4470, 11, 8, 0), (0x8000_45a8, 10, 12, 16)] {
            let run = select(pc, code(pc, len)).unwrap();
            let mut cpu = fixture(pc, 2);
            cpu.gpr[4] = SRC + bias;
            cpu.gpr[dst_reg] = DST + bias;
            mem.clear_dirty();
            let before = (mem.code_epoch(), view.chunk_gen(chunk));
            assert_eq!(run(&mut cpu, &mut mem), Some(pc));
            assert!(mem.is_dirty(DST));
            assert_eq!(mem.code_epoch(), before.0 + 4);
            assert_eq!(view.chunk_gen(chunk), before.1 + 4);

            // Only the first three words fit in MEM1. No partial stores.
            for reg in [4, dst_reg] {
                let mut cpu = fixture(pc, 2);
                cpu.gpr[reg] = 0x817f_fff4 + bias;
                mem.clear_dirty();
                let before = state(&mut cpu);
                assert_eq!(run(&mut cpu, &mut mem), None);
                assert_eq!(state(&mut cpu), before);
                assert!(mem.dirty_pages().next().is_none());
            }
        }
    }

    #[test]
    fn copies_one_byte_and_returns_at_the_branch_without_retiring() {
        let mut mem = Mem::new(Box::new(NoDevices));
        let data = [0xff, 0x80, 0x00];
        mem.ram_mut(SRC - 1, 3).unwrap().copy_from_slice(&data);
        for &(pc, src, dst, offset, exit) in CASES {
            let (_, _, run) = block(pc).unwrap();
            for ctr in [0, 1, 2, u32::MAX] {
                mem.ram_mut(DST - 1, 3).unwrap().fill(0x55);
                let mut cpu = fixture(pc, ctr);
                let mut expected = cpu.clone();
                let index = (offset + 1) as usize;
                let step = if offset < 0 { -1 } else { 1 };
                expected.gpr[src] = SRC.wrapping_add_signed(step);
                expected.gpr[dst] = DST.wrapping_add_signed(step);
                expected.gpr[9] = u32::from(data[index]);
                expected.ctr = ctr.wrapping_sub(1);
                let mut bytes = [0x55; 3];
                bytes[index] = data[index];
                assert_eq!(
                    run(&mut cpu, &mut mem),
                    Some(if ctr == 1 { exit } else { pc })
                );
                assert_eq!(state(&mut cpu), state(&mut expected));
                assert_eq!(mem.ram(DST - 1, 3).unwrap(), bytes);
                assert_eq!(mem.ram(SRC - 1, 3).unwrap(), data);
            }
        }
    }

    #[test]
    fn wrapping_mirrors_still_invalidate_code_and_track_the_store() {
        let mut mem = Mem::new(Box::new(NoDevices));
        let mut cpu = fixture(0x8000_44cc, 2);
        cpu.gpr[7] = u32::MAX;
        cpu.gpr[8] = 0xbfff_ffff;
        mem.write_u8(0, 0xe7).unwrap();
        mem.mark_code(0, 1).unwrap();
        mem.track_writes();
        mem.clear_dirty();
        let view = mem.view();
        let chunk = view.offset(0, 1).unwrap() / CHUNK;
        view.watch(chunk);
        let before = (mem.code_epoch(), view.chunk_gen(chunk));
        assert_eq!(update::<7, 8, 1>(&mut cpu, &mut mem), Some(0x8000_44cc));
        assert_eq!(&cpu.gpr[7..10], &[0, 0xc000_0000, 0xe7]);
        assert_eq!(mem.read_u8(0x8000_0000), Ok(0xe7));
        assert!(mem.is_dirty(0));
        assert_eq!(mem.code_epoch(), before.0 + 1);
        assert_eq!(view.chunk_gen(chunk), before.1 + 1);
    }

    #[test]
    fn rejects_bad_effective_addresses_without_side_effects() {
        let mut mem = Mem::new(Box::new(NoDevices));
        mem.track_writes();
        mem.clear_dirty();
        for &(pc, src, dst, offset, _) in CASES {
            let (_, _, run) = block(pc).unwrap();
            for reg in [src, dst] {
                for bad in [0xcc00_0000u32, 0x8180_0000, u32::MAX] {
                    let mut cpu = fixture(pc, 1);
                    cpu.gpr[reg] = bad.wrapping_sub_signed(offset);
                    let before = state(&mut cpu);
                    assert_eq!(run(&mut cpu, &mut mem), None);
                    assert_eq!(state(&mut cpu), before);
                }
            }
        }
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn profile_loops_match_single_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut rows = profile.lines();
        assert!(rows.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = Mem::new(Box::new(NoDevices));
        let mut checked = 0;
        for row in rows {
            let mut fields = row.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if block(pc).is_none() {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            checked += 1;
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[1..]).is_none());
            for i in 0..words.len() {
                mem.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                words[i] ^= 1;
                assert!(select(pc, &words).is_none());
                words[i] ^= 1;
            }

            // Keep both buffers and their mirrors in one small RAM window.
            let initial: [u8; 16] = std::array::from_fn(|i| (i as u8).wrapping_mul(71));
            let mirror = SRC | 0x4000_0000;
            for (ctr, dst) in [(0, SRC + 8), (1, SRC + 8), (2, mirror), (3, mirror + 1)] {
                let mut cpu = fixture(pc, ctr);
                cpu.gpr[7] = SRC + 2;
                cpu.gpr[8] = dst;
                cpu.gpr[12] = dst;
                let mut guest = cpu.clone();
                mem.ram_mut(SRC - 1, 16).unwrap().copy_from_slice(&initial);
                for _ in &words {
                    assert!(guest.step(&mut mem).is_ok());
                }
                let expected = mem.ram(SRC - 1, 16).unwrap().to_vec();
                mem.ram_mut(SRC - 1, 16).unwrap().copy_from_slice(&initial);
                assert_eq!(run(&mut cpu, &mut mem), Some(guest.pc));
                assert_eq!(cpu.gpr, guest.gpr);
                assert_eq!(cpu.hook_entry_regs(), guest.hook_entry_regs());
                assert_eq!(mem.ram(SRC - 1, 16).unwrap(), expected);
            }
        }
        assert!(
            checked > 0,
            "no matching E1 memcpy loops in the test profile"
        );
    }
}
