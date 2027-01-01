//! E1 GKI_read_mbox. See src/runtime/input.rs and direct_sdk/messages.rs.
//! Keep the task query, interrupt calls and the empty path's single step
//! separate. Only the head is updated, even when the last message leaves.

use super::{compare, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

pub(super) mod native;

const ENTRY: u32 = 0x801f_75c0;
const OWNER: u32 = 0x801f_75e0;
const DESTINATION: u32 = 0x801f_75f4;
const INVALID: u32 = 0x801f_75fc;
const DISABLE: u32 = 0x801f_7604;
const HEAD: u32 = 0x801f_7608;
const POP: u32 = 0x801f_7630;
const ENABLE: u32 = 0x801f_764c;
const RETURN: u32 = 0x801f_7650;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTRY, 8) => (0x7b96_e9b7_ccef_317c, enter),
        (OWNER, 5) => (0x3c24_67f8_9e99_2414, check_owner),
        (DESTINATION, 2) => (0xe4dd_bbf2_2bed_221f, check_destination),
        (HEAD, 10) => (0x1991_3f11_8e26_975b, check_head),
        (POP, 8) => (0x8f60_a5a7_8331_885d, pop),
        (RETURN, 8) => (0x95dc_9ee2_c47c_2917, leave),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let frame = sp.wrapping_sub(0x20);
    mem.ram(frame, 0x28)?;
    mem.write_u32(frame, sp).unwrap();
    mem.write_u32(frame + 0x24, cpu.lr).unwrap();
    for reg in (29..32).rev() {
        mem.write_u32(sp - 4 * (32 - reg as u32), cpu.gpr[reg])
            .unwrap();
    }
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = frame;
    cpu.gpr[29] = cpu.gpr[3];
    cpu.lr = OWNER;
    cpu.calls += 1;
    Some(0x801f_8720) // GKI_get_taskid
}

fn check_owner(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let owner = cpu.gpr[3] & 0xff;
    cpu.gpr[0] = owner;
    cpu.gpr[30] = 0;
    cpu.gpr[31] = cpu.gpr[3];
    compare(cpu, owner.cmp(&8));
    Some(if owner < 8 { DESTINATION } else { INVALID })
}

fn check_destination(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let destination = cpu.gpr[29];
    compare(cpu, destination.cmp(&4));
    Some(if destination < 4 { DISABLE } else { INVALID })
}

fn check_head(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = 0x803d_52c8;
    let task = base + (cpu.gpr[31] & 0xff) * 16;
    let heads = task - 0x7720;
    let offset = (cpu.gpr[29] & 0xff) * 4;
    let block = word(mem, heads + offset)?;
    cpu.gpr[0] = base;
    cpu.gpr[3] = task;
    cpu.gpr[4] = block;
    cpu.gpr[5] = offset;
    cpu.gpr[6] = heads;
    compare(cpu, (block as i32).cmp(&0));
    Some(if block == 0 { ENABLE } else { POP })
}

// Addresses in the live message. Pool and owner bytes remain untouched.
struct MessageHeader {
    link: u32,
    state: u32,
    payload: u32,
}

fn pop(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let block = cpu.gpr[4];
    let header = MessageHeader {
        link: block,
        state: block.wrapping_add(6),
        payload: block.wrapping_add(8),
    };
    let slot = cpu.gpr[6].wrapping_add(cpu.gpr[5]);
    let next = word(mem, header.link)?;
    mem.ram(header.state, 1)?;
    mem.ram(slot, 4)?;
    // Read next before the head store, which can alias either header field.
    let (first, link, state, payload) = match native::receive(mem, slot, block, next) {
        Some((first, message, payload)) => (first, message.next, message.status, payload),
        None => (next, 0, 1, header.payload),
    };
    mem.write_u32(slot, first).unwrap();
    mem.write_u32(header.link, link).unwrap();
    mem.write_u8(header.state, state).unwrap();
    cpu.gpr[0] = state.into();
    cpu.gpr[3] = link;
    cpu.gpr[30] = payload;
    cpu.lr = RETURN;
    cpu.calls += 1;
    Some(0x801f_8730) // GKI_enable
}

fn leave(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[1];
    let saved = mem.ram(frame.wrapping_add(0x14), 0x14)?.as_chunks::<4>().0;
    let lr = u32::from_be_bytes(saved[4]);
    cpu.gpr[3] = cpu.gpr[30];
    for i in (0..3).rev() {
        cpu.gpr[29 + i] = u32::from_be_bytes(saved[i]);
    }
    cpu.gpr[0] = lr;
    cpu.gpr[1] = frame.wrapping_add(0x20);
    cpu.lr = lr;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, MSR_EE, XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const PCS: [u32; 6] = [ENTRY, OWNER, DESTINATION, HEAD, POP, RETURN];
    const SP: u32 = 0x8000_5000;
    const BLOCK: u32 = 0x9000_2000;
    const SLOT: u32 = 0x803c_dba8 + 2 * 16 + 3 * 4;
    const TAIL: u32 = SLOT + 0x80;

    struct NoIo;

    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write")
        }
    }

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for (addr, len) in [(SP - 32, 80), (SLOT - 8, 152), (BLOCK, 16)] {
            mem.mark_code(addr, len).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| (i as u32 + 1) * 0x0707_0707);
        cpu.gpr[1] = SP;
        cpu.gpr[3..7].copy_from_slice(&[3, BLOCK, 12, SLOT - 12]);
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_CA | XER_SO;
        cpu.lr = 0x8000_1237;
        cpu.msr = MSR_EE;
        cpu.ctr = 7;
        cpu.cycles = 73;
        cpu.calls = 9;
        cpu
    }

    fn check_cpu(actual: &Cpu, expected: &Cpu) {
        let snapshot = |cpu: &Cpu| {
            let mut data = Snap::saver();
            cpu.clone().snap(&mut data);
            data.into_bytes()
        };
        assert!(snapshot(actual) == snapshot(expected));
        assert_eq!(actual.calls, expected.calls);
        assert_eq!(actual.exceptions, expected.exceptions);
        assert_eq!(actual.tb_reads, expected.tb_reads);
    }

    #[test]
    fn reads_in_a_session_match_guest_steps_and_faults() {
        let _session =
            guest_cpu::direct::Session::start_with_native(&[], false, false, select).unwrap();
        recorded_e1_blocks_match_steps_and_reject_patches();
        mirrored_head_overlaps_link_or_state_in_watched_store_order();
        invalid_frames_headers_and_slots_decline_without_accessing_devices();
    }

    #[test]
    fn task_byte_and_full_destination_stop_at_their_own_branches() {
        let mut mem = memory();
        let mut cpu = registers(OWNER);
        cpu.gpr[3] = 0xffff_ff07;
        assert_eq!(check_owner(&mut cpu, &mut mem), Some(DESTINATION));
        assert_eq!((cpu.gpr[0], cpu.gpr[31]), (7, 0xffff_ff07));
        assert_eq!((cpu.gpr[30], cpu.cr), (0, 0x9123_4567));
        cpu.gpr[29] = 0x100;
        assert_eq!(check_destination(&mut cpu, &mut mem), Some(INVALID));
        assert_eq!(cpu.cr, 0x5123_4567);
        cpu.gpr[3] = 8;
        assert_eq!(check_owner(&mut cpu, &mut mem), Some(INVALID));
        assert_eq!(cpu.cr, 0x3123_4567);
        assert_eq!((cpu.calls, cpu.xer), (9, XER_CA | XER_SO));
        assert!(mem.dirty_pages().next().is_none());
        for pc in PCS {
            assert!(select(pc, &[]).is_none() && select(pc, &[0]).is_none());
        }
    }

    #[test]
    fn empty_singleton_and_linked_queues_preserve_tail_and_owner() {
        let mut mem = memory();
        let second = BLOCK + 32;
        for (head, next, tail) in [
            (0, 0, 0xcc00_0000),
            (BLOCK, 0, BLOCK),
            (BLOCK, second, second),
        ] {
            let mut cpu = registers(ENTRY);
            let saved = cpu.gpr;
            assert_eq!(enter(&mut cpu, &mut mem), Some(0x801f_8720));
            assert_eq!((cpu.calls, cpu.lr), (10, OWNER));
            cpu.gpr[3] = 2;
            assert_eq!(check_owner(&mut cpu, &mut mem), Some(DESTINATION));
            assert_eq!(check_destination(&mut cpu, &mut mem), Some(DISABLE));
            mem.write_u32(SLOT, head).unwrap();
            mem.write_u32(TAIL, tail).unwrap();
            mem.write_u32(BLOCK, next).unwrap();
            mem.write_u32(BLOCK + 4, 0x0502_02ab).unwrap();
            mem.clear_dirty();
            let branch = check_head(&mut cpu, &mut mem);
            assert_eq!(cpu.gpr[4..7], [head, 12, SLOT - 12]);
            assert!(mem.dirty_pages().next().is_none());
            let payload = if head == 0 {
                assert_eq!(branch, Some(ENABLE));
                assert_eq!(mem.read_u32(BLOCK + 4), Ok(0x0502_02ab));
                0
            } else {
                assert_eq!(branch, Some(POP));
                assert_eq!(pop(&mut cpu, &mut mem), Some(0x801f_8730));
                assert_eq!((cpu.calls, cpu.lr), (11, RETURN));
                assert_eq!(mem.read_u32(BLOCK), Ok(0));
                assert_eq!(mem.read_u32(BLOCK + 4), Ok(0x0502_01ab));
                BLOCK + 8
            };
            assert_eq!(mem.read_u32(SLOT), Ok(next));
            assert_eq!(mem.read_u32(TAIL), Ok(tail));
            assert_eq!(leave(&mut cpu, &mut mem), Some(0x8000_1234));
            assert_eq!((cpu.gpr[1], cpu.gpr[3], cpu.lr), (SP, payload, 0x8000_1237));
            assert_eq!(cpu.gpr[29..], saved[29..]);
            assert_eq!((cpu.pc, cpu.cycles, cpu.msr), (ENTRY, 73, MSR_EE));
        }
    }

    #[test]
    fn mirrored_head_overlaps_link_or_state_in_watched_store_order() {
        let mut mem = memory();
        let view = mem.view();
        let chunk = view.offset(SLOT, 4).unwrap() / CHUNK;
        view.watch(chunk);
        for (addr, result) in [(SLOT, 0), (SLOT + 2, 0x1122_0000), (SLOT - 6, 0x0122_3344)] {
            let mut cpu = registers(POP);
            cpu.gpr[4] = addr | 0x4000_0000;
            mem.write_u32(addr, 0x1122_3344).unwrap();
            let epoch = mem.code_epoch();
            let generation = view.chunk_gen(chunk);
            mem.clear_dirty();
            assert_eq!(pop(&mut cpu, &mut mem), Some(0x801f_8730));
            assert_eq!(mem.read_u32(SLOT), Ok(result));
            assert_eq!(mem.read_u32(addr), Ok(0));
            assert_eq!(mem.read_u8(addr + 6), Ok(1));
            assert_eq!(cpu.gpr[30], cpu.gpr[4] + 8);
            assert_eq!(mem.dirty_pages().count(), 1);
            assert_eq!(mem.code_epoch(), epoch + 3);
            assert_eq!(view.chunk_gen(chunk), generation + 3);
        }
    }

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let before = cpu.clone();
        let epoch = mem.code_epoch();
        assert_eq!(run(cpu, mem), None);
        check_cpu(cpu, &before);
        assert_eq!(mem.code_epoch(), epoch);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn invalid_frames_headers_and_slots_decline_without_accessing_devices() {
        let mut mem = memory();
        let cases: &[(Native, usize, u32)] = &[
            (enter, 1, 0xcc00_0020),
            (enter, 1, 0x817f_fffc),
            (leave, 1, 0xcc00_0000),
            (leave, 1, 0x93ff_ffdc),
            (pop, 4, 0xcc00_0000),
            (pop, 4, 0x817f_fffa),
            (pop, 4, 0x93ff_fffe),
            (pop, 6, 0xcc00_0000 - 12),
            (pop, 6, 0x817f_fffe - 12),
        ];
        for &(run, reg, value) in cases {
            let mut cpu = registers(ENTRY);
            cpu.gpr[reg] = value;
            decline(run, &mut cpu, &mut mem);
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let mut cpu = registers(pc);
        let value = [
            0,
            1,
            2,
            3,
            4,
            5,
            7,
            8,
            9,
            127,
            255,
            256,
            259,
            263,
            0x8000_0000,
            u32::MAX,
        ][case];
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        cpu.cr ^= seed;
        cpu.xer ^= seed;
        cpu.lr ^= seed;
        cpu.msr ^= seed & MSR_EE;
        cpu.gpr[0] = seed;
        cpu.gpr[1] += case as u32 & 3;
        cpu.gpr[29..].copy_from_slice(&[value, !seed, seed]);
        match pc {
            ENTRY | OWNER => cpu.gpr[3] = value,
            DESTINATION => {}
            HEAD => {
                let slot = 0x803c_dba8 + (seed & 255) * 16 + (value & 255) * 4;
                mem.write_u32(slot, [0, BLOCK, 1, seed][case % 4]).unwrap();
            }
            POP => {
                // Live offsets can wrap. The slot can overlap any header byte.
                let block = match case {
                    0..=2 => BLOCK + case as u32,
                    3 => 0,
                    4 => 0x817f_fff9,
                    5 => 0xe000_3ff9,
                    _ => (SLOT + case as u32 - 12) | 0x4000_0000,
                };
                cpu.gpr[4..7].copy_from_slice(&[block, seed, SLOT.wrapping_sub(seed)]);
                mem.write_u32(block, seed).unwrap();
                mem.write_u8(block + 6, value as u8).unwrap();
            }
            RETURN => {
                for offset in (0x14..=0x24).step_by(4) {
                    mem.write_u32(cpu.gpr[1] + offset, seed ^ offset).unwrap();
                }
            }
            _ => unreachable!(),
        }
        mem.clear_dirty();
        cpu
    }

    fn check_writes(mem: &Mem, oracle: &Mem) {
        assert_eq!(mem.code_epoch(), oracle.code_epoch());
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
        for case in 0..16 {
            let mut cpu = example(pc, case, mem);
            let mut expected = example(pc, case, oracle);
            assert!(step(&mut expected, oracle).is_ok());
            assert!(run(&mut cpu, mem) == Some(expected.pc));
            // Undo only the dispatcher's retirement on the reference CPU.
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }

        // In particular, the last state store can fault after both word stores.
        let faults: &[(usize, u32)] = match pc {
            ENTRY => &[(1, 0x817f_fffc)],
            POP => &[(4, 0x93ff_fffe), (6, 0x817f_fffe - 12), (4, 0x817f_fffa)],
            RETURN => &[(1, 0x93ff_ffdc), (1, 0xffff_ffe8)],
            _ => return,
        };
        for &(reg, addr) in faults {
            mem.clear_dirty();
            oracle.clear_dirty();
            let mut cpu = registers(pc);
            cpu.gpr[reg] = addr;
            let mut expected = cpu.clone();
            let fault = step(&mut expected, oracle);
            assert!(matches!(fault, Err(Stop::Fault { .. })));
            decline(run, &mut cpu, mem);
            assert!(step(&mut cpu, mem) == fault);
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).expect("direct profile unavailable");
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !PCS.contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                for m in [&mut mem, &mut oracle] {
                    m.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                }
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(pc, words.len(), run, &mut mem, &mut oracle);
        }
        assert_eq!(seen, PCS.into());
    }
}
