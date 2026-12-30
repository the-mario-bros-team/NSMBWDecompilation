//! E1 CodeWarrior member dispatch. See `src/runtime/cpp.rs::ptmf_scall_target`
//! for the descriptor layout and `guest_cpu::interp` for the volatile registers,
//! signed compare and non-linking branch. The dispatcher retires each block.

use super::Native;
use guest_cpu::Cpu;
use guest_mem::Mem;
use std::cmp::Ordering;

const ENTRY: u32 = 0x802d_cbfc;
const VIRTUAL: u32 = 0x802d_cc14;
const TAIL: u32 = 0x802d_cc1c;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTRY, 6) => (0xaaca_7b8c_0ea7_11c2, load_descriptor),
        (VIRTUAL, 4) => (0xaeb2_1d39_ef2d_3ee9, virtual_call),
        (TAIL, 2) => (0xffb2_1842_eb59_4248, tail_call),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

struct MemberDescriptor {
    this_delta: i32,
    vtable_index: i32,
    target: u32,
}

impl MemberDescriptor {
    fn read(mem: &Mem, address: u32) -> Option<Self> {
        let [delta, index, target] = mem.ram(address, 12)?.as_chunks::<4>().0 else {
            return None;
        };
        Some(Self {
            this_delta: i32::from_be_bytes(*delta),
            vtable_index: i32::from_be_bytes(*index),
            target: u32::from_be_bytes(*target),
        })
    }
}

fn load_descriptor(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let member = MemberDescriptor::read(mem, cpu.gpr[12])?;
    let (condition, next) = match member.vtable_index.cmp(&0) {
        Ordering::Less => (8, TAIL),
        Ordering::Equal => (2, VIRTUAL),
        Ordering::Greater => (4, VIRTUAL),
    };
    cpu.gpr[0] = member.this_delta as u32;
    cpu.gpr[11] = member.vtable_index as u32;
    cpu.gpr[12] = member.target;
    cpu.gpr[3] = cpu.gpr[3].wrapping_add_signed(member.this_delta);
    cpu.cr = (cpu.cr & 0x0fff_ffff) | ((condition | (cpu.xer >> 31)) << 28);
    Some(next)
}

fn virtual_call(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // Both offsets are in bytes. Validate both loads before replacing r12.
    let word = |addr| Some(u32::from_be_bytes(mem.ram(addr, 4)?.try_into().ok()?));
    let table = word(cpu.gpr[3].wrapping_add(cpu.gpr[12]))?;
    let target = word(table.wrapping_add(cpu.gpr[11]))?;
    cpu.gpr[12] = target;
    tail_call(cpu, mem)
}

fn tail_call(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.ctr = cpu.gpr[12];
    Some(cpu.ctr & !3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::Mmio;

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
        cpu.cycles = 123;
        cpu.gpr = std::array::from_fn(|i| 0x1234_0000 + i as u32);
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_CA;
        cpu.lr = 0x8000_7700;
        cpu.ctr = 0x7654_3210;
        cpu
    }

    fn check(run: Native, cpu: &Cpu, mem: &mut Mem, expected: &Cpu, next: Option<u32>) {
        let snapshot = |cpu: &Cpu| {
            let mut state = Snap::saver();
            cpu.clone().snap(&mut state);
            state.into_bytes()
        };
        let mut actual = cpu.clone();
        mem.clear_dirty();
        assert_eq!(run(&mut actual, mem), next);
        assert_eq!(mem.dirty_pages().next(), None);
        assert_eq!(actual.gpr, expected.gpr);
        assert_eq!(actual.hook_entry_regs(), expected.hook_entry_regs());
        assert_eq!(actual.calls, expected.calls);
        assert_eq!(actual.exceptions, expected.exceptions);
        assert_eq!(actual.tb_reads, expected.tb_reads);
        // Includes private CIA, PC, cycles, timers and the reservation.
        assert!(snapshot(&actual) == snapshot(expected));
    }

    #[test]
    fn rereads_the_descriptor_and_stops_after_the_signed_compare() {
        let mut mem = memory();
        let mut cpu = registers(ENTRY);
        cpu.gpr[3] = 4;
        cpu.gpr[12] = 0xc000_0101;
        for (slot, so, cr0, next) in [
            (i32::MIN, XER_SO, 9, TAIL),
            (-1, 0, 8, TAIL),
            (0, XER_SO, 3, VIRTUAL),
            (12, 0, 4, VIRTUAL),
        ] {
            cpu.xer = XER_CA | so;
            mem.write_u32(0x101, (-8i32) as u32).unwrap();
            mem.write_u32(0x105, slot as u32).unwrap();
            mem.write_u32(0x109, 0xcc00_0003).unwrap();
            let mut expected = cpu.clone();
            expected.gpr[0] = 0xffff_fff8;
            expected.gpr[3] = 0xffff_fffc;
            expected.gpr[11] = slot as u32;
            expected.gpr[12] = 0xcc00_0003;
            expected.cr = cr0 << 28 | 0x0123_4567;
            check(load_descriptor, &cpu, &mut mem, &expected, Some(next));
        }
    }

    #[test]
    fn virtual_lookup_wraps_both_byte_offsets_and_observes_aliases() {
        let mut mem = memory();
        let mut cpu = registers(VIRTUAL);
        cpu.gpr[3] = 0xffff_fff0;
        cpu.gpr[12] = 0x111;
        cpu.gpr[11] = 4;
        mem.write_u32(0x8000_0001, 0x9000_1237).unwrap();
        // The second table points back to its own pointer via a RAM mirror.
        for (table, target) in [(0xffff_fffd, 0x9000_1237), (0x8000_00fd, 0x8000_00fd)] {
            mem.write_u32(0xc000_0101, table).unwrap();
            let mut expected = cpu.clone();
            expected.gpr[12] = target;
            expected.ctr = target;
            check(virtual_call, &cpu, &mut mem, &expected, Some(target & !3));
        }
    }

    #[test]
    fn direct_tail_only_aligns_the_branch_destination() {
        let mut mem = memory();
        let mut cpu = registers(TAIL);
        for (target, next) in [(3, 0), (0xcc00_0001, 0xcc00_0000), (u32::MAX, 0xffff_fffc)] {
            cpu.gpr[12] = target;
            let mut expected = cpu.clone();
            expected.ctr = target;
            check(tail_call, &cpu, &mut mem, &expected, Some(next));
        }
    }

    #[test]
    fn any_incomplete_or_device_load_declines_before_commit() {
        let mut mem = memory();
        let mut cpu = registers(ENTRY);
        for address in [0x817f_fff8, 0x9400_0000, 0xcc00_0000, u32::MAX] {
            cpu.gpr[12] = address;
            check(load_descriptor, &cpu, &mut mem, &cpu, None);
        }
        let mut cpu = registers(VIRTUAL);
        cpu.gpr[11] = 4;
        cpu.gpr[12] = 0;
        for address in [0x93ff_fffe, 0x8180_0000, 0xc800_0100, u32::MAX] {
            cpu.gpr[3] = address;
            check(virtual_call, &cpu, &mut mem, &cpu, None);
            cpu.gpr[3] = 0x100;
            mem.write_u32(0x100, address - 4).unwrap();
            check(virtual_call, &cpu, &mut mem, &cpu, None);
        }
    }

    fn compare_with_steps(pc: u32, words: &[u32], run: Native) {
        let mut mem = memory();
        for (i, &word) in words.iter().enumerate() {
            mem.write_u32(pc + 4 * i as u32, word).unwrap();
        }
        for slot in [i32::MIN, -1, 0, 12, i32::MAX] {
            let mut cpu = registers(pc);
            let target = 0x8123_4567u32.wrapping_add(slot as u32);
            cpu.gpr[3] = 0xffff_fff0;
            cpu.gpr[11] = slot as u32;
            cpu.gpr[12] = match pc {
                ENTRY => {
                    mem.write_u32(0x9000_0101, 32).unwrap();
                    mem.write_u32(0x9000_0105, slot as u32).unwrap();
                    mem.write_u32(0x9000_0109, target).unwrap();
                    0xd000_0101
                }
                VIRTUAL => {
                    mem.write_u32(0x100, 0xd000_0040u32.wrapping_sub(slot as u32))
                        .unwrap();
                    mem.write_u32(0x9000_0040, target).unwrap();
                    0x110
                }
                TAIL => target,
                _ => unreachable!(),
            };
            for so in [0, XER_SO] {
                cpu.xer = XER_CA | so;
                let mut expected = cpu.clone();
                // Both implementations are read-only. Check the entire RAM dirty
                // set before sharing this same memory with the native block.
                mem.clear_dirty();
                for _ in words {
                    expected.step(&mut mem).unwrap();
                }
                assert_eq!(mem.dirty_pages().next(), None);
                let next = expected.pc;
                // Undo only the retirement fields owned by the parent (initial CIA 0).
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles = cpu.cycles;
                check(run, &cpu, &mut mem, &expected, Some(next));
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
            if !matches!(pc, ENTRY | VIRTUAL | TAIL) {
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
                words[i] ^= 1;
                assert!(select(pc, &words).is_none());
                words[i] ^= 1;
            }
        }
        assert_eq!(seen, [ENTRY, VIRTUAL, TAIL].into());
    }
}
