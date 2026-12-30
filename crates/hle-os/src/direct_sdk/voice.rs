//! Pool zero in `src/audio/ax.rs::ax_sync_p_bs`. Field types and offsets
//! follow AXVPB and AXPB in src/game/layouts.rs. The E1 blocks supply the
//! live registers, store order and signed comparisons (guest_cpu::interp).

use super::Native;
use guest_cpu::Cpu;
use guest_mem::Mem;
use std::cmp::Ordering;

const CHECK_DEPOP: u32 = 0x801a_2da4;
const ADVANCE: u32 = 0x801a_2dc4;
const DEPOP: u32 = 0x20;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (CHECK_DEPOP, 3) => (0xb667_d380_5271_381d, check_depop),
        (ADVANCE, 9) => (0x274b_5a3e_6a89_56cc, advance),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn compare_zero(cpu: &mut Cpu, value: u32) {
    let condition = match (value as i32).cmp(&0) {
        Ordering::Less => 8,
        Ordering::Greater => 4,
        Ordering::Equal => 2,
    };
    cpu.cr = (cpu.cr & 0x0fff_ffff) | ((condition | (cpu.xer >> 31)) << 28);
}

fn check_depop(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let field = mem.ram(cpu.gpr[25].wrapping_add(DEPOP), 4)?;
    let depop = u32::from_be_bytes(field.try_into().ok()?);
    cpu.gpr[0] = depop;
    compare_zero(cpu, depop);
    Some(if depop == 0 { ADVANCE } else { 0x801a_2db0 })
}

struct VoiceSlot {
    index: i32,
    table: u32,
}

impl VoiceSlot {
    // The first store precedes the table load. Forward its bytes into the
    // tentative pointer, even through an unaligned RAM mirror, so a bad
    // second destination can still decline without committing the first.
    fn after_depop(mem: &Mem, node: u32, table_addr: u32, value: u32) -> Option<Self> {
        let voice = mem.ram(node, DEPOP as usize + 4)?;
        let index = i32::from_be_bytes(voice[0x18..0x1c].try_into().ok()?);
        let table = mem.ram(table_addr, 4)?;
        let mut bytes: [u8; 4] = table.try_into().ok()?;
        let write = voice[DEPOP as usize..].as_ptr().addr();
        let read = table.as_ptr().addr();
        if write.abs_diff(read) < 4 {
            let start = write.max(read);
            let end = write.min(read) + 4;
            bytes[start - read..end - read]
                .copy_from_slice(&value.to_be_bytes()[start - write..end - write]);
        }
        Some(Self {
            index,
            table: u32::from_be_bytes(bytes),
        })
    }
}

fn advance(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let node = cpu.gpr[25];
    let value = cpu.gpr[26];
    let slot = VoiceSlot::after_depop(mem, node, cpu.gpr[13].wrapping_sub(0x5078), value)?;
    let offset = slot.index.wrapping_mul(0x140) as u32;
    let block = slot.table.wrapping_add(offset);
    let state = block.wrapping_add(0x10);
    mem.ram(state, 2)?;

    // All accesses are RAM. Use the scalar stores for tracking and read
    // next only after state, which can overwrite part of the link.
    mem.write_u32(node.wrapping_add(DEPOP), value).unwrap();
    mem.write_u16(state, value as u16).unwrap();
    let next = mem.read_u32(node).unwrap();
    cpu.gpr[0] = offset;
    cpu.gpr[3] = block;
    cpu.gpr[25] = next;
    compare_zero(cpu, next);
    Some(if next == 0 { 0x801a_2de8 } else { CHECK_DEPOP })
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CODE_PAGE_SHIFT};

    const NODE: u32 = 0x8000_1000;
    const TABLE_ADDR: u32 = 0x8000_6000;

    struct NoMmio;
    impl Mmio for NoMmio {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected MMIO read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected MMIO write")
        }
    }

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoMmio));
        mem.track_writes();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.cycles = 57;
        cpu.lr = 0x8000_0104;
        cpu.ctr = 7;
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_CA | XER_SO;
        cpu.gpr.fill(0xabcd_0123);
        cpu.gpr[13] = TABLE_ADDR + 0x5078;
        cpu.gpr[25] = NODE;
        cpu.gpr[26] = 0x1234_abcd;
        cpu
    }

    fn check_cpu(actual: &Cpu, expected: &Cpu) {
        let snapshot = |cpu: &Cpu| {
            let mut state = Snap::saver();
            cpu.clone().snap(&mut state);
            state.into_bytes()
        };
        assert_eq!(actual.gpr, expected.gpr);
        assert_eq!(actual.hook_entry_regs(), expected.hook_entry_regs());
        assert_eq!(actual.calls, expected.calls);
        assert_eq!(actual.exceptions, expected.exceptions);
        // Includes CIA, PC and cycles, which belong to the dispatcher.
        assert!(snapshot(actual) == snapshot(expected));
    }

    #[test]
    fn checks_only_the_live_depop_word_and_preserves_other_flags() {
        let mut mem = memory();
        let mut cpu = registers(CHECK_DEPOP);
        cpu.gpr[25] = 0xffff_ffe0;
        for (value, cr, next) in [
            (0, 0x3123_4567, ADVANCE),
            (1, 0x5123_4567, 0x801a_2db0),
            (0x8000_0000, 0x9123_4567, 0x801a_2db0),
        ] {
            mem.write_u32(0, value).unwrap();
            mem.clear_dirty();
            let mut expected = cpu.clone();
            expected.gpr[0] = value;
            expected.cr = cr;
            assert_eq!(check_depop(&mut cpu, &mut mem), Some(next));
            check_cpu(&cpu, &expected);
            assert_eq!(mem.dirty_pages().next(), None);
        }
    }

    #[test]
    fn advances_one_voice_with_wrapping_offsets_and_tracked_stores() {
        let mut mem = memory();
        mem.mark_code(NODE + DEPOP, 4).unwrap();
        for (index, table, offset, block, link, cr, next) in [
            (
                0x7fff_ffff,
                0x9000_1000,
                0xffff_fec0,
                0x9000_0ec0,
                0,
                0x2123_4567,
                0x801a_2de8,
            ),
            (1, 0xffff_ff00, 0x140, 0x40, NODE, 0x8123_4567, CHECK_DEPOP),
        ] {
            let mut cpu = registers(ADVANCE);
            cpu.xer = XER_CA;
            mem.write_u32(NODE, link).unwrap();
            mem.write_u32(NODE + 0x18, index).unwrap();
            mem.write_u32(TABLE_ADDR, table).unwrap();
            mem.write_u32(block + 0x10, 0x5555_aaaa).unwrap();
            mem.mark_code(block + 0x10, 2).unwrap();
            mem.clear_dirty();
            let epoch = mem.code_epoch();
            let mut expected = cpu.clone();
            expected.gpr[0] = offset;
            expected.gpr[3] = block;
            expected.gpr[25] = link;
            expected.cr = cr;
            assert_eq!(advance(&mut cpu, &mut mem), Some(next));
            check_cpu(&cpu, &expected);
            assert_eq!(mem.read_u32(NODE + DEPOP), Ok(0x1234_abcd));
            assert_eq!(mem.read_u32(block + 0x10), Ok(0xabcd_aaaa));
            assert!(mem.is_dirty(NODE + DEPOP) && mem.is_dirty(block + 0x10));
            assert_eq!(mem.dirty_pages().count(), 2);
            assert_eq!(mem.code_epoch(), epoch + 2);
        }
    }

    #[test]
    fn forwards_partial_stores_through_mirrors_to_the_pointer_and_link() {
        let mut mem = memory();
        let mut cpu = registers(ADVANCE);
        cpu.gpr[13] = 0xc000_1022 + 0x5078;
        cpu.gpr[26] = 0x0123_c000;
        mem.write_u32(NODE, 0x1122_3344).unwrap();
        mem.write_u32(NODE + 0x22, 0xcc00_0ff1).unwrap();
        assert_eq!(advance(&mut cpu, &mut mem), Some(CHECK_DEPOP));
        assert_eq!(cpu.gpr[0], 0);
        assert_eq!(cpu.gpr[3], 0xc000_0ff1);
        assert_eq!(mem.read_u32(NODE + 0x22), Ok(0xc000_0ff1));
        assert_eq!(mem.read_u32(NODE), Ok(0x11c0_0044));
        assert_eq!(cpu.gpr[25], 0x11c0_0044);
        assert_eq!(cpu.cr, 0x5123_4567);
    }

    fn declines(run: Native, cpu: &Cpu, mem: &mut Mem) {
        let mut actual = cpu.clone();
        mem.clear_dirty();
        let epoch = mem.code_epoch();
        assert_eq!(run(&mut actual, mem), None);
        check_cpu(&actual, cpu);
        assert_eq!(mem.dirty_pages().next(), None);
        assert_eq!(mem.code_epoch(), epoch);
    }

    #[test]
    fn bad_or_device_addresses_decline_before_either_store() {
        let mut mem = memory();
        let mut cpu = registers(CHECK_DEPOP);
        for node in [0x817f_ffde, 0x9400_0000, 0xcc00_0000] {
            cpu.gpr[25] = node;
            cpu.pc = CHECK_DEPOP;
            declines(check_depop, &cpu, &mut mem);
            cpu.pc = ADVANCE;
            declines(advance, &cpu, &mut mem);
        }
        cpu.gpr[25] = 0xffff_ffe0; // Depop wraps into RAM, next is unmapped.
        declines(advance, &cpu, &mut mem);
        cpu.gpr[25] = NODE;
        mem.mark_code(NODE + DEPOP, 4).unwrap();
        for addr in [0xcc00_0000, 0x93ff_ffff, 0x8180_0000] {
            cpu.gpr[13] = addr + 0x5078;
            declines(advance, &cpu, &mut mem);
            cpu.gpr[13] = TABLE_ADDR + 0x5078;
            mem.write_u32(TABLE_ADDR, addr - 0x10).unwrap();
            declines(advance, &cpu, &mut mem);
        }
        // A valid table pointer would become an MMIO address after depop.
        cpu.gpr[13] = 0xc000_1022 + 0x5078;
        cpu.gpr[26] = 0x1234_cc00;
        mem.write_u32(NODE + 0x22, 0x8000_0000).unwrap();
        declines(advance, &cpu, &mut mem);
        assert_eq!(mem.read_u32(NODE + 0x22), Ok(0x8000_0000));
    }

    fn compare_with_steps(pc: u32, words: &[u32], run: Native) {
        let mut native = memory();
        let mut reference = memory();
        for (i, &word) in words.iter().enumerate() {
            reference.write_u32(pc + 4 * i as u32, word).unwrap();
            native.write_u32(pc + 4 * i as u32, word).unwrap();
        }
        for (link, index, addr, table, value) in [
            (0, 0, TABLE_ADDR, 0x9000_0300, 0),
            (1, 1, TABLE_ADDR, 0xffff_ff00, 0xabcd_0001),
            (NODE, 0x7fff_ffff, TABLE_ADDR, 0x9000_1000, 0xabcd_0002),
            // Partial overlap in both directions, then complete overlap.
            (0x1122_3344, 0, 0xc000_1022, 0xcc00_0ff1, 0x0123_c000),
            (0xaaaa_bbbb, 0, 0xc000_101e, 0x9000_abcd, 0x0410_2222),
            (0xaaaa_ffff, 0, 0xc000_1020, 0xcc00_0000, 0x8000_1011),
        ] {
            for mem in [&mut native, &mut reference] {
                mem.write_u32(NODE, link).unwrap();
                mem.write_u32(NODE + 0x18, index).unwrap();
                mem.write_u32(NODE + DEPOP, link).unwrap();
                mem.write_u32(addr, table).unwrap();
                mem.clear_dirty();
            }
            let mut cpu = registers(pc);
            cpu.gpr[13] = addr + 0x5078;
            cpu.gpr[26] = value;
            if link & 1 != 0 {
                cpu.xer = XER_CA;
            }
            let mut expected = cpu.clone();
            for _ in words {
                expected.step(&mut reference).unwrap();
            }
            let next = expected.pc;
            // Undo only the reference's retirement (initial CIA is zero).
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles = cpu.cycles;
            assert_eq!(run(&mut cpu, &mut native), Some(next));
            check_cpu(&cpu, &expected);
            assert!(native.dirty_pages().eq(reference.dirty_pages()));
            for page in reference.dirty_pages() {
                let size = 1 << CODE_PAGE_SHIFT;
                assert!(native.ram(page, size) == reference.ram(page, size));
            }
        }
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !matches!(pc, CHECK_DEPOP | ADVANCE) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .map(|word| u32::from_str_radix(word, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            compare_with_steps(pc, &words, run);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[1..]).is_none());
            for i in 0..words.len() {
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
        }
        assert_eq!(seen, [CHECK_DEPOP, ADVANCE].into());
    }
}
