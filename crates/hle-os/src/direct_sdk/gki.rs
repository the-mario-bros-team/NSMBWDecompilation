//! E1 GKI critical sections. See src/runtime/input.rs::{gki_disable, gki_enable}
//! and integer_sync::{PUSH, POP}. Both interrupt routines run separately.

use super::Native;
use guest_cpu::direct::with_native_state;
use guest_cpu::Cpu;
use guest_mem::Mem;

const ENABLE: u32 = 0x801f_8730;
const DISABLE: u32 = 0x801f_8760;
const SAVE_MASK: u32 = 0x801f_8770;
const DEPTH: u32 = 0x803a_52c8;
const MASKS: u32 = DEPTH + 4;

// REVOLUTION tGKI_OS. The sixteen bytes after int_state are padding.
#[repr(C)]
#[derive(Default)]
struct Interrupts {
    index: u8,
    masks: [u32; 16],
}

unsafe extern "C" {
    fn ogws_gki_disable(os: &mut Interrupts, mask: u32);
    fn ogws_gki_enable(os: &mut Interrupts) -> u32;
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENABLE, 9) => (0xf11d_5706_7e30_ae15, pop),
        (DISABLE, 4) => (0xe307_33f1_c116_8dda, enter),
        (SAVE_MASK, 13) => (0x9c10_a8ef_f6c4_59d6, push),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let frame = sp.wrapping_sub(0x10);
    mem.ram(frame, 0x18)?;
    mem.write_u32(frame, sp).unwrap();
    mem.write_u32(frame + 0x14, cpu.lr).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = frame;
    cpu.lr = SAVE_MASK;
    cpu.calls += 1;
    Some(0x801b_1140)
}

// Check the depth byte and every address reachable with a byte index,
// including a pop from zero which reads slot 255.
fn depth(mem: &Mem) -> Option<u8> {
    Some(mem.ram(DEPTH, 4 + 256 * 4)?[0])
}

// GKI_init and GKI_disable share this stack. A checkpoint can replace
// any slot. Synchronize the index on entry and each mask when popped.
pub(super) fn save_mask(mem: &mut Mem, mask: u32) -> Option<(u32, u32)> {
    let old = depth(mem)?;
    let offset = 4 * u32::from(old);
    let (saved, index) = with_native_state(|os: &mut Interrupts| {
        if usize::from(old) >= os.masks.len() {
            return None;
        }
        os.index = old;
        // SAFETY: exclusive tGKI_OS with a checked insert position.
        unsafe { ogws_gki_disable(os, mask) };
        Some((os.masks[usize::from(old)], os.index))
    })
    .flatten()
    .unwrap_or((mask, old.wrapping_add(1)));
    mem.write_u32(MASKS + offset, saved).unwrap();
    mem.write_u8(DEPTH, index).unwrap();
    Some((u32::from(old), DEPTH + offset))
}

fn push(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let saved_lr = cpu.gpr[1].wrapping_add(0x14);
    mem.ram(saved_lr, 4)?;
    let (old, base) = save_mask(mem, cpu.gpr[3])?;
    // The saved link can alias either store, including through a mirror.
    let lr = mem.read_u32(saved_lr).unwrap();
    cpu.gpr[0] = lr;
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(0x10);
    cpu.gpr[3] = old;
    cpu.gpr[4] = base;
    cpu.gpr[5] = DEPTH & 0xffff_0000;
    cpu.lr = lr;
    Some(lr & !3)
}

pub(super) fn restore_mask(mem: &mut Mem) -> Option<(u32, u32, u8)> {
    let old = depth(mem)?;
    let index = old.wrapping_sub(1);
    let offset = 4 * u32::from(index);
    let observed = mem.read_u32(MASKS + offset).unwrap();
    let (mask, depth) = with_native_state(|os: &mut Interrupts| {
        let top = os.masks.get_mut(usize::from(index))?;
        if *top != observed {
            *top = observed;
        }
        os.index = old;
        // SAFETY: index = old - 1 is in bounds, including the zero-depth
        // check above (wrapped index 255 cannot select a native slot).
        let mask = unsafe { ogws_gki_enable(os) };
        Some((mask, os.index))
    })
    .flatten()
    .unwrap_or((observed, index));
    mem.write_u8(DEPTH, depth).unwrap();
    Some((offset, mask, old))
}

fn pop(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let (offset, mask, old) = restore_mask(mem)?;
    cpu.gpr[0] = offset;
    cpu.gpr[3] = mask;
    cpu.gpr[4] = u32::from(old);
    cpu.gpr[5] = DEPTH & 0xffff_0000;
    // Tail call to OSRestoreInterrupts leaves the caller's link intact.
    Some(0x801b_1180)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, MSR_EE};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const SP: u32 = 0x8001_0000;
    const PCS: [u32; 3] = [ENABLE, DISABLE, SAVE_MASK];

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
        mem.mark_code(SP - 16, 24).unwrap();
        mem.mark_code(DEPTH, 4 + 256 * 4).unwrap();
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32, sp: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| seed ^ (i as u32 * 0x0707_0707));
        cpu.gpr[1] = sp;
        cpu.lr = !seed;
        cpu.ctr = seed;
        cpu.msr = seed;
        cpu.cr = seed.rotate_left(7);
        cpu.xer = seed.rotate_right(13);
        cpu.calls = 9;
        cpu.cycles = 73;
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |cpu: &Cpu| {
            let mut data = Snap::saver();
            cpu.clone().snap(&mut data);
            data.into_bytes()
        };
        assert!(snapshot(cpu) == snapshot(expected));
        assert_eq!(cpu.calls, expected.calls);
        assert_eq!(cpu.exceptions, expected.exceptions);
        assert_eq!(cpu.tb_reads, expected.tb_reads);
    }

    #[test]
    fn session_stack_survives_nested_masks_and_guest_replacements() {
        let mut mem = memory();
        let mut cpu = registers(ENABLE, SP, 5);
        let state = || with_native_state(|os: &mut Interrupts| (os.index, os.masks));
        let session =
            guest_cpu::direct::Session::start_with_native(&[], false, true, select).unwrap();
        for i in 0..16 {
            assert_eq!(save_mask(&mut mem, !i), Some((i, DEPTH + 4 * i)));
        }
        assert_eq!(state(), Some((16, std::array::from_fn(|i| !(i as u32)))));
        mem.write_u32((MASKS + 60) | 0x4000_0000, 17).unwrap();
        assert_eq!(pop(&mut cpu, &mut mem), Some(0x801b_1180));
        assert_eq!(cpu.gpr[3], 17);
        assert_eq!(state().unwrap().0, 15);
        mem.write_u8(DEPTH, 2).unwrap();
        for i in [1u32, 0] {
            assert_eq!(pop(&mut cpu, &mut mem), Some(0x801b_1180));
            assert_eq!(cpu.gpr[3], !i);
        }
        assert_eq!(state().unwrap().0, 0);
        drop(session);
        assert!(state().is_none());
        let _session =
            guest_cpu::direct::Session::start_with_native(&[], false, true, select).unwrap();
        assert_eq!(state(), Some((0, [0; 16])));
    }

    #[test]
    fn checked_stack_matches_steps_at_every_depth_in_a_session() {
        // Permit single steps on the reference CPU. The candidate is
        // invoked directly and must still return the same PC and stores.
        let _session =
            guest_cpu::direct::Session::start_with_native(&[], false, false, select).unwrap();
        recorded_e1_blocks_match_steps_and_reject_patches();
        invalid_frames_and_devices_decline_before_stores();
        mirrored_saved_link_sees_both_tracked_stores();
    }

    #[test]
    fn call_and_tail_call_keep_interrupt_boundaries_and_wrap_depth() {
        let mut mem = memory();
        let mut cpu = registers(DISABLE, SP, 0x1234_5678);
        cpu.msr |= MSR_EE;
        let lr = cpu.lr;
        mem.write_u8(DEPTH, 255).unwrap();
        mem.clear_dirty();
        let epoch = mem.code_epoch();
        assert_eq!(enter(&mut cpu, &mut mem), Some(0x801b_1140));
        assert_eq!((cpu.gpr[0], cpu.gpr[1]), (lr, SP - 16));
        assert_eq!((cpu.lr, cpu.calls), (SAVE_MASK, 10));
        assert_eq!(mem.read_u32(SP - 16), Ok(SP));
        assert_eq!(mem.read_u32(SP + 4), Ok(lr));
        assert_eq!(mem.read_u8(DEPTH), Ok(255));
        assert_eq!(cpu.msr & MSR_EE, MSR_EE);
        assert_eq!(mem.dirty_pages().count(), 2);

        // Supply the result of the separately dispatched interrupt call.
        cpu.pc = SAVE_MASK;
        cpu.msr &= !MSR_EE;
        cpu.gpr[3] = 0xaabb_ccdd;
        assert_eq!(push(&mut cpu, &mut mem), Some(lr & !3));
        assert_eq!((cpu.gpr[1], cpu.gpr[3], cpu.lr), (SP, 255, lr));
        assert_eq!(mem.read_u32(MASKS + 255 * 4), Ok(0xaabb_ccdd));
        assert_eq!(mem.read_u8(DEPTH), Ok(0));

        cpu.pc = ENABLE;
        assert_eq!(pop(&mut cpu, &mut mem), Some(0x801b_1180));
        assert_eq!((cpu.gpr[0], cpu.gpr[3]), (255 * 4, 0xaabb_ccdd));
        assert_eq!(mem.read_u8(DEPTH), Ok(255));
        assert_eq!((cpu.lr, cpu.calls, cpu.msr & MSR_EE), (lr, 10, 0));
        assert_eq!((cpu.pc, cpu.cycles), (ENABLE, 73));
        assert_eq!(mem.code_epoch(), epoch + 5);
    }

    #[test]
    fn mirrored_saved_link_sees_both_tracked_stores() {
        let mut mem = memory();
        let view = mem.view();
        let chunk = view.offset(DEPTH, 1).unwrap() / CHUNK;
        view.watch(chunk);
        for (addr, lr) in [
            (DEPTH, 0x0111_2233),
            (DEPTH + 2, 0x2233_aabb),
            (MASKS, 0xaabb_ccdd),
        ] {
            let mut cpu = registers(SAVE_MASK, (addr | 0x4000_0000) - 0x14, 0);
            cpu.gpr[3] = 0xaabb_ccdd;
            mem.write_u32(DEPTH, 0x0011_2233).unwrap();
            mem.write_u32(MASKS, 0).unwrap();
            mem.clear_dirty();
            let generation = view.chunk_gen(chunk);
            assert_eq!(push(&mut cpu, &mut mem), Some(lr & !3));
            assert_eq!((cpu.gpr[0], cpu.lr), (lr, lr));
            assert_eq!(view.chunk_gen(chunk), generation + 2);
            assert_eq!(mem.dirty_pages().count(), 1);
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
    fn invalid_frames_and_devices_decline_before_stores() {
        let mut mem = memory();
        for pc in PCS {
            assert!(select(pc, &[]).is_none() && select(pc, &[0]).is_none());
        }
        decline(enter, &mut registers(DISABLE, 4, 1), &mut mem);
        for sp in [0x817f_fff9, 0x93ff_fffc, 0xe000_3ffc, 0xcc00_0020] {
            decline(enter, &mut registers(DISABLE, sp, 1), &mut mem);
            decline(
                push,
                &mut registers(SAVE_MASK, sp.wrapping_sub(16), 1),
                &mut mem,
            );
        }
    }

    fn check_writes(mem: &Mem, oracle: &Mem) {
        assert_eq!(mem.code_epoch(), oracle.code_epoch());
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(mem: &mut Mem, oracle: &mut Mem, pc: u32, len: usize, run: Native) {
        let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
        for depth in 0..=u8::MAX {
            let seed = u32::from(depth).wrapping_mul(0x9e37_79b9);
            let mask = match depth % 4 {
                0 => 0,
                1 => 1,
                _ => !seed,
            };
            let slot = MASKS + 4 * u32::from(depth);
            let link = match depth % 8 {
                0 => SP + 4,
                1 => DEPTH | 0x4000_0000,
                2 => (slot | 0x4000_0000) - 2,
                3 => slot & 0x0fff_ffff,
                4 => DEPTH - 3,
                5 => 0xd000_2021,
                6 => 0xe000_3ffc,
                _ if pc == SAVE_MASK => 3, // saved-link address wraps into RAM
                _ => 0x817f_fffc,
            };
            let sp = link.wrapping_sub(if pc == SAVE_MASK { 0x14 } else { 4 });
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(link, seed).unwrap();
                m.write_u32(MASKS + 4 * u32::from(depth.wrapping_sub(1)), mask)
                    .unwrap();
                m.write_u8(DEPTH, depth).unwrap();
                m.clear_dirty();
            }
            let mut cpu = registers(pc, sp, seed);
            if pc == SAVE_MASK {
                cpu.gpr[3] = mask;
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert!(run(&mut cpu, mem) == Some(expected.pc));
            // Undo only the dispatcher's retirement on the reference CPU.
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check_cpu(&cpu, &expected);
            check_writes(mem, oracle);
        }

        // Leave even a fault after the first store for the ordinary path.
        let sp = match pc {
            DISABLE => 0x817f_fff9,
            SAVE_MASK => 0x817f_ffe9,
            _ => return,
        };
        mem.clear_dirty();
        oracle.clear_dirty();
        let mut cpu = registers(pc, sp, 42);
        let mut expected = cpu.clone();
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
        let profile = std::fs::read_to_string(path).unwrap();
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
                .map(|field| u32::from_str_radix(field, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                let addr = pc + 4 * i as u32;
                mem.write_u32(addr, words[i]).unwrap();
                oracle.write_u32(addr, words[i]).unwrap();
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(&mut mem, &mut oracle, pc, words.len(), run);
        }
        assert_eq!(seen, PCS.into());
    }
}
