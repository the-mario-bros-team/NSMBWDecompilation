//! E1 GKI_send_msg. See src/runtime/input.rs and the separate queue head
//! and tail records in src/game/layouts.rs. Native records live in mailbox.
//! Interrupt masking, event delivery and thread work stay with the dispatcher.

use super::{compare, mailbox::native, store, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

const DEPTH: u32 = 0x803a_52c8;
const MASK_END: u32 = 0x803a_531c;
const GUARD: u32 = 0xddba_ddba;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_7400, 17) => (0x1ceb_7885_5991_f648, enter),
        (0x801f_7444, 2) => (0x8b4e_53c1_ce2b_0245, check_destination),
        (0x801f_744c, 5) => (0x134c_4743_cb87_e2ac, check_ready),
        (0x801f_7480, 3) => (0xaad3_9bcc_7e41_f1c0, locate_header),
        (0x801f_7494, 3) => (0x08fe_b1c6_d750_2c5f, check_pool),
        (0x801f_74a0, 5) => (0x3be5_bbe3_deaa_9511, pool_size),
        (0x801f_74b8, 3) => (0xbc98_474b_fa07_06c1, locate_guard),
        (0x801f_74cc, 9) => (0xa752_2b94_8a1b_ee95, check_guard),
        (0x801f_7508, 3) => (0x36d1_7657_46dc_b676, check_state),
        (0x801f_7530, 8) => (0x41df_32ef_a1b8_1ee3, check_head),
        (0x801f_7550, 3) => (0x645e_1023_3994_41e7, link_previous),
        (0x801f_755c, 11) => (0x7529_29e8_e8fa_0a2d, enqueue::<true>),
        (0x801f_7560, 10) => (0x3fe9_88fe_1f2b_25ef, enqueue::<false>),
        (0x801f_7588, 5) => (0xcf78_995f_a1a7_a80e, send_event),
        (0x801f_759c, 8) => (0xf7c3_b1d8_64bf_511a, leave),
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
    for reg in (28..32).rev() {
        mem.write_u32(sp - 4 * (32 - reg as u32), cpu.gpr[reg])
            .unwrap();
    }
    let owner = cpu.gpr[3];
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = frame;
    cpu.gpr[6] = 0x8034_73f8;
    cpu.gpr[7] = DEPTH;
    cpu.gpr[28] = owner;
    cpu.gpr[29] = cpu.gpr[4];
    cpu.gpr[30] = MASK_END;
    cpu.gpr[31] = cpu.gpr[5];
    compare(cpu, owner.cmp(&8));
    Some(if owner < 8 { 0x801f_7444 } else { 0x801f_7460 })
}

fn check_destination(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let destination = cpu.gpr[4];
    compare(cpu, destination.cmp(&4));
    Some(if destination < 4 {
        0x801f_744c
    } else {
        0x801f_7460
    })
}

fn check_ready(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = cpu.gpr[30].wrapping_add(0x3_0000).wrapping_add(cpu.gpr[3]);
    let ready = u32::from(mem.ram(base.wrapping_sub(0x7854), 1)?[0]);
    cpu.gpr[0] = ready;
    cpu.gpr[3] = base;
    compare(cpu, ready.cmp(&0));
    Some(if ready == 0 { 0x801f_7460 } else { 0x801f_7480 })
}

// Field addresses in the eight bytes preceding the payload. Validate only
// the bytes accessed by this block, even for a partially mapped header.
struct MessageHeader {
    next: u32,
    pool: u32,
    owner: u32,
    state: u32,
}

impl MessageHeader {
    fn at(block: u32) -> Self {
        Self {
            next: block,
            pool: block.wrapping_add(4),
            owner: block.wrapping_add(5),
            state: block.wrapping_add(6),
        }
    }
}

fn locate_header(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let block = cpu.gpr[5].wrapping_sub(8);
    cpu.gpr[31] = block;
    cpu.gpr[0] = block & 1;
    compare(cpu, (block & 1).cmp(&0));
    Some(if block & 1 == 0 {
        0x801f_7494
    } else {
        0x801f_748c
    })
}

fn check_pool(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let header = MessageHeader::at(cpu.gpr[31]);
    let pool = u32::from(mem.ram(header.pool, 1)?[0]);
    cpu.gpr[0] = pool;
    compare(cpu, pool.cmp(&9));
    Some(if pool < 9 { 0x801f_74a0 } else { 0x801f_74b4 })
}

fn pool_size(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = (cpu.gpr[0] & 0xff) * 16;
    let base = cpu.gpr[7].wrapping_add(0x3_0000).wrapping_add(offset);
    let size = u16::from_be_bytes(mem.ram(base.wrapping_sub(0x7618), 2)?.try_into().ok()?);
    cpu.gpr[0] = u32::from(size);
    cpu.gpr[3] = base;
    Some(0x801f_74b8)
}

fn locate_guard(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let end = cpu.gpr[5].wrapping_add(cpu.gpr[0]);
    cpu.gpr[4] = end;
    cpu.gpr[0] = end & 1;
    compare(cpu, (end & 1).cmp(&0));
    Some(if end & 1 == 0 {
        0x801f_74cc
    } else {
        0x801f_74c4
    })
}

fn check_guard(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let guard = word(mem, cpu.gpr[4])?;
    let corrupt = u32::from(guard != GUARD);
    cpu.gpr[0] = corrupt;
    cpu.gpr[3] = GUARD.wrapping_sub(guard);
    cpu.gpr[4] = guard;
    compare(cpu, corrupt.cmp(&0));
    Some(if corrupt == 0 {
        0x801f_7508
    } else {
        0x801f_74f0
    })
}

fn check_state(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let header = MessageHeader::at(cpu.gpr[31]);
    let state = u32::from(mem.ram(header.state, 1)?[0]);
    cpu.gpr[0] = state;
    compare(cpu, state.cmp(&1));
    // The single-step call to GKI_disable is still a separate dispatch.
    Some(if state == 1 { 0x801f_752c } else { 0x801f_7514 })
}

// The adjusted table base is itself live in r3 or r4 at the block exit.
struct Mailbox(u32);

impl Mailbox {
    fn indexed(base: u32, owner_offset: u32, destination_offset: u32) -> Self {
        Self(
            base.wrapping_add(0x3_0000)
                .wrapping_add(owner_offset)
                .wrapping_add(destination_offset),
        )
    }

    fn head(&self) -> u32 {
        self.0.wrapping_sub(0x7774)
    }

    fn tail(&self) -> u32 {
        self.0.wrapping_sub(0x76f4)
    }
}

fn check_head(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let owner = (cpu.gpr[28] & 0xff) * 16;
    let destination = (cpu.gpr[29] & 0xff) * 4;
    let slot = Mailbox::indexed(cpu.gpr[30], owner, destination);
    let head = word(mem, slot.head())?;
    cpu.gpr[0] = head;
    cpu.gpr[3] = slot.0;
    cpu.gpr[4] = owner;
    cpu.gpr[5] = destination;
    compare(cpu, (head as i32).cmp(&0));
    Some(if head == 0 { 0x801f_755c } else { 0x801f_7550 })
}

fn link_previous(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let tail = word(mem, Mailbox(cpu.gpr[3]).tail())?;
    store(mem, tail, cpu.gpr[31])?;
    cpu.gpr[3] = tail;
    Some(0x801f_7560)
}

fn enqueue<const EMPTY: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let block = cpu.gpr[31];
    let header = MessageHeader::at(block);
    let slot = Mailbox::indexed(cpu.gpr[30], cpu.gpr[4], cpu.gpr[5]);
    mem.ram(block, 7)?;
    mem.ram(slot.tail(), 4)?;
    // The empty path ignores a stale tail. Its head uses the incoming r3,
    // independent of the recomputed tail. These stores can alias.
    let head = Mailbox(cpu.gpr[3]).head();
    if EMPTY {
        mem.ram(head, 4)?;
    }
    let task = cpu.gpr[28] as u8;
    let message = if !EMPTY || head == slot.head() {
        native::send::<EMPTY>(mem, slot.head(), block, task)
    } else {
        None
    }
    .unwrap_or(native::Message {
        block,
        next: 0,
        status: 2,
        task,
    });
    if EMPTY {
        mem.write_u32(head, message.block).unwrap();
    }
    mem.write_u32(slot.tail(), message.block).unwrap();
    mem.write_u32(header.next, message.next).unwrap();
    mem.write_u8(header.state, message.status).unwrap();
    mem.write_u8(header.owner, message.task).unwrap();
    cpu.gpr[0] = message.status.into();
    cpu.gpr[3] = message.next;
    cpu.gpr[4] = slot.0;
    cpu.lr = 0x801f_7588;
    cpu.calls += 1;
    Some(0x801f_8730) // GKI_enable
}

fn send_event(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mask = 1u32.checked_shl(cpu.gpr[29] & 63).unwrap_or(0);
    cpu.gpr[0] = mask;
    cpu.gpr[3] = cpu.gpr[28];
    cpu.gpr[4] = mask & 0xffff;
    cpu.lr = 0x801f_759c;
    cpu.calls += 1;
    Some(0x801f_8670) // GKI_send_event
}

fn leave(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[1];
    let saved = mem.ram(frame.wrapping_add(0x10), 0x18)?.as_chunks::<4>().0;
    let lr = u32::from_be_bytes(saved[5]);
    for i in (0..4).rev() {
        cpu.gpr[28 + i] = u32::from_be_bytes(saved[i]);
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

    const SP: u32 = 0x8000_5000;
    const BLOCK: u32 = 0x9000_2000;
    const PREVIOUS: u32 = 0x8000_3000;
    const HEAD: u32 = 0x803c_dba8 + 2 * 16 + 3 * 4;
    const TAIL: u32 = HEAD + 0x80;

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
        for (addr, len) in [(SP - 32, 80), (HEAD - 4, 160), (BLOCK, 16), (PREVIOUS, 8)] {
            mem.mark_code(addr, len).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers() -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = 0x801f_7400;
        cpu.gpr = std::array::from_fn(|i| (i as u32 + 1) * 0x0707_0707);
        cpu.gpr[1] = SP;
        cpu.gpr[3..6].copy_from_slice(&[HEAD + 0x7774, 32, 12]);
        cpu.gpr[7] = DEPTH;
        cpu.gpr[28..].copy_from_slice(&[2, 3, MASK_END, BLOCK]);
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_SO | XER_CA;
        cpu.lr = 0x8000_1003;
        cpu.ctr = 7;
        cpu.msr = MSR_EE;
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
    fn sends_in_a_session_match_guest_steps_and_faults() {
        let _session =
            guest_cpu::direct::Session::start_with_native(&[], false, false, select).unwrap();
        recorded_e1_blocks_match_steps_and_reject_patches();
        append_links_previous_then_writes_overlapping_tail_in_order();
        invalid_addresses_decline_before_touching_devices_or_committing_stores();
    }

    #[test]
    fn valid_message_stops_for_mask_changes_and_event_delivery() {
        let mut mem = memory();
        let mut cpu = registers();
        cpu.gpr[3..6].copy_from_slice(&[2, 3, BLOCK + 8]);
        cpu.gpr[28..].fill(42);
        mem.write_u8(0x803c_dac8 + 2, 1).unwrap();
        mem.write_u16(0x803c_dcb0 + 32, 0x20).unwrap();
        mem.write_u32(BLOCK + 4, 0x0200_01ab).unwrap();
        mem.write_u32(BLOCK + 0x28, GUARD).unwrap();
        mem.write_u32(TAIL, 0xcc00_0000).unwrap(); // Stale tail of a drained queue.
        assert_eq!(enter(&mut cpu, &mut mem), Some(0x801f_7444));
        assert_eq!(check_destination(&mut cpu, &mut mem), Some(0x801f_744c));
        assert_eq!(check_ready(&mut cpu, &mut mem), Some(0x801f_7480));
        assert_eq!(locate_header(&mut cpu, &mut mem), Some(0x801f_7494));
        assert_eq!(check_pool(&mut cpu, &mut mem), Some(0x801f_74a0));
        assert_eq!(pool_size(&mut cpu, &mut mem), Some(0x801f_74b8));
        assert_eq!(locate_guard(&mut cpu, &mut mem), Some(0x801f_74cc));
        assert_eq!(check_guard(&mut cpu, &mut mem), Some(0x801f_7508));
        assert_eq!(check_state(&mut cpu, &mut mem), Some(0x801f_752c));
        assert_eq!((cpu.calls, cpu.cr), (9, 0x3123_4567));
        assert_eq!(check_head(&mut cpu, &mut mem), Some(0x801f_755c));
        assert_eq!(enqueue::<true>(&mut cpu, &mut mem), Some(0x801f_8730));
        assert_eq!((cpu.calls, cpu.lr), (10, 0x801f_7588));
        assert_eq!(mem.read_u32(HEAD), Ok(BLOCK));
        assert_eq!(mem.read_u32(TAIL), Ok(BLOCK));
        assert_eq!(mem.read_u32(BLOCK + 4), Ok(0x0202_02ab));
        assert_eq!(send_event(&mut cpu, &mut mem), Some(0x801f_8670));
        assert_eq!((cpu.calls, cpu.lr), (11, 0x801f_759c));
        assert_eq!(cpu.gpr[3..5], [2, 8]);
        assert_eq!(leave(&mut cpu, &mut mem), Some(0x8000_1000));
        assert_eq!(cpu.gpr[28..], [42; 4]);
        assert_eq!((cpu.gpr[1], cpu.lr, cpu.msr), (SP, 0x8000_1003, MSR_EE));
        assert_eq!(
            (cpu.pc, cpu.cycles, cpu.xer),
            (0x801f_7400, 73, XER_SO | XER_CA)
        );
    }

    #[test]
    fn append_links_previous_then_writes_overlapping_tail_in_order() {
        let mut mem = memory();
        let mut cpu = registers();
        let mirrored = (TAIL - 2) | 0x4000_0000;
        cpu.gpr[31] = mirrored;
        mem.write_u32(HEAD, PREVIOUS).unwrap();
        mem.write_u32(TAIL, PREVIOUS).unwrap();
        assert_eq!(check_head(&mut cpu, &mut mem), Some(0x801f_7550));
        assert_eq!(cpu.cr, 0x9123_4567);
        assert_eq!(link_previous(&mut cpu, &mut mem), Some(0x801f_7560));
        assert_eq!(mem.read_u32(PREVIOUS), Ok(mirrored));
        assert_eq!(mem.read_u32(TAIL), Ok(PREVIOUS));
        let view = mem.view();
        let chunk = view.offset(TAIL, 4).unwrap() / CHUNK;
        view.watch(chunk);
        let generation = view.chunk_gen(chunk);
        let epoch = mem.code_epoch();
        mem.clear_dirty();
        assert_eq!(enqueue::<false>(&mut cpu, &mut mem), Some(0x801f_8730));
        assert_eq!(mem.read_u32(HEAD), Ok(PREVIOUS));
        assert_eq!(mem.read_u32(mirrored), Ok(0));
        assert_eq!(mem.read_u32(TAIL), Ok((mirrored & 0xff00) | 2));
        assert_eq!(mem.read_u8(mirrored + 6), Ok(2));
        assert_eq!(mem.dirty_pages().count(), 1);
        assert_eq!(view.chunk_gen(chunk), generation + 4);
        assert_eq!(mem.code_epoch(), epoch + 4);
    }

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let before = cpu.clone();
        let epoch = mem.code_epoch();
        assert_eq!(run(cpu, mem), None);
        check_cpu(cpu, &before);
        assert!(mem.dirty_pages().next().is_none());
        assert_eq!(mem.code_epoch(), epoch);
    }

    #[test]
    fn invalid_addresses_decline_before_touching_devices_or_committing_stores() {
        let mut mem = memory();
        mem.write_u32(TAIL, 0xcc00_0000).unwrap();
        mem.clear_dirty();
        let cases: &[(Native, usize, u32)] = &[
            (enter, 1, 0x817f_fffc),
            (leave, 1, 0x93ff_ffdc),
            (check_ready, 3, 0xcc00_0000 - 0x803c_dac8),
            (check_pool, 31, 0xcc00_0000),
            (pool_size, 7, 0xcc00_0000),
            (check_guard, 4, 0x817f_fffe),
            (check_guard, 4, 0xcc00_0000),
            (check_state, 31, 0x817f_fffa),
            (check_head, 30, 0xcc00_0000),
            (link_previous, 3, 0xcc00_76f4),
            (link_previous, 3, HEAD + 0x7774),
            (enqueue::<true>, 3, 0xcc00_7774),
            (enqueue::<true>, 30, 0xcc00_0000),
            (enqueue::<true>, 31, 0x817f_fffa),
            (enqueue::<false>, 31, 0xcc00_0000),
            (enqueue::<false>, 31, 0x93ff_fffa),
        ];
        for &(run, reg, value) in cases {
            let mut cpu = registers();
            cpu.gpr[reg] = value;
            decline(run, &mut cpu, &mut mem);
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let mut cpu = registers();
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        let value = [0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 31, 32, 63, 64, 65, u32::MAX][case];
        let offset = case as u32 & 3;
        cpu.pc = pc;
        cpu.lr ^= seed;
        cpu.cr ^= seed;
        cpu.xer ^= seed;
        cpu.msr ^= seed & MSR_EE;
        cpu.gpr[0] = seed;
        cpu.gpr[1] += offset;
        cpu.gpr[31] += offset;
        match pc {
            0x801f_7400 => {
                cpu.gpr[3..6].copy_from_slice(&[value, seed, !seed]);
                cpu.gpr[28..].fill(seed);
            }
            0x801f_7444 => cpu.gpr[4] = value,
            0x801f_744c => {
                cpu.gpr[3] = seed;
                cpu.gpr[30] = MASK_END.wrapping_sub(seed);
                mem.write_u8(0x803c_dac8, value as u8).unwrap();
            }
            0x801f_7480 | 0x801f_74b8 => cpu.gpr[5] = value,
            0x801f_7494 => mem.write_u8(cpu.gpr[31] + 4, value as u8).unwrap(),
            0x801f_74a0 => {
                cpu.gpr[7] += offset;
                mem.write_u16(0x803c_dcb0 + offset + (seed & 255) * 16, seed as u16)
                    .unwrap();
            }
            0x801f_74cc => {
                cpu.gpr[4] = BLOCK + offset;
                let guard = [GUARD, GUARD + 1, GUARD ^ 0x8000_0000, seed][case % 4];
                mem.write_u32(cpu.gpr[4], guard).unwrap();
            }
            0x801f_7508 => mem.write_u8(cpu.gpr[31] + 6, value as u8).unwrap(),
            0x801f_7530 => {
                cpu.gpr[28] = seed;
                cpu.gpr[29] = !seed;
                let index = (seed & 255) * 16 + (!seed & 255) * 4;
                mem.write_u32(0x803c_dba8 + index, seed).unwrap();
            }
            0x801f_7550 => {
                let tail = [PREVIOUS, 0, TAIL | 0x4000_0000, BLOCK + 1][case % 4];
                mem.write_u32(TAIL, tail).unwrap();
            }
            0x801f_755c | 0x801f_7560 => {
                // The incoming head address and the live tail offsets can disagree.
                cpu.gpr[3] -= offset;
                cpu.gpr[4] = seed;
                cpu.gpr[5] = 44u32.wrapping_sub(seed);
                cpu.gpr[28] = !seed;
                if case >= 8 {
                    cpu.gpr[31] = (TAIL + case as u32 - 13) | 0x4000_0000;
                }
            }
            0x801f_7588 => {
                cpu.gpr[28] = seed;
                cpu.gpr[29] = value;
            }
            0x801f_759c => {
                for n in (0x10..=0x24).step_by(4) {
                    mem.write_u32(cpu.gpr[1] + n, seed ^ n).unwrap();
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
            // Undo only retirement, which belongs to the dispatcher.
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }

        // Leave late faults, including stores preceding the fault, to fallback.
        let (reg, invalid) = match pc {
            0x801f_7400 => (1, 0x817f_fffc),
            0x801f_755c | 0x801f_7560 => (31, 0x817f_fffa),
            0x801f_759c => (1, 0x93ff_ffdc),
            _ => return,
        };
        let mut cpu = example(pc, 0, mem);
        let mut expected = example(pc, 0, oracle);
        cpu.gpr[reg] = invalid;
        expected.gpr[reg] = invalid;
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })));
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check_cpu(&cpu, &expected);
        check_writes(mem, oracle);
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
            if !(0x801f_7400..0x801f_75c0).contains(&pc) {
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
            assert!(words.len() > 1);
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
        assert_eq!(seen.len(), 15);
    }
}
