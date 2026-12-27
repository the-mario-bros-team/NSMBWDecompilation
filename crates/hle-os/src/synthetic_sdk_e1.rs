//! Accounted SMNE01 SDK calls compared at the actual return or carve handoff.
use super::*;
use crate::integer_sync::{CODE, RECEIVE};
use crate::ram_affine::{E1_INV, E1_QUAT};
use crate::ram_message::RamMessage;

const INIT: u32 = 0x801b_4b20;
const INVERSE: u32 = 0x801c_07a0;
const QUAT: u32 = 0x801c_0cf0;
const TAIL: u32 = 0x801d_4140;
const CARVE: u32 = 0x801d_3e30;
const SP: u32 = STATE + 0x100;
const DATA: u32 = STATE + 0x400;
const OUT: u32 = STATE + 0x600;
const HINT: u32 = STATE + 0x800;

fn put(s: &mut System, address: u32, words: &[u32]) {
    for (i, &word) in words.iter().enumerate() {
        s.mem.write_u32(address + i as u32 * 4, word).unwrap();
    }
}

fn setup(fixture: &DiscFixture, name: &str) -> System {
    let mut s = fixture.boot(name);
    s.version = Version::E1;
    s.set_native_accounted(true, 64);
    for &(pc, words) in CODE {
        put(&mut s, pc, words);
    }
    put(
        &mut s,
        INIT,
        &[0x3800_0000, 0x9003_0004, 0x9003_0000, 0x4e80_0020],
    );
    put(&mut s, INVERSE, &E1_INV);
    put(&mut s, QUAT, &E1_QUAT);
    put(&mut s, TAIL, &heap::E1_TAIL);
    s.register_ram_matrix_inverse(INVERSE);
    s.register_ram_quaternion(QUAT);
    s.register_ram_message_adaptive(RECEIVE, RamMessage::Receive);
    s.register_ram_thread_queue_init(INIT);
    s.register_ram_exp_heap_alloc_tail(TAIL);
    s.cpu.gpr[13] = HINT + 0x4f7c;
    s.cpu.gpr[2] = HINT + 4 + 0x4f50;
    s.cpu.gpr[1] = SP;
    s.cpu.cr = 0x7654_3210;
    s.cpu.xer = guest_cpu::XER_SO;
    s.cpu.msr = 0x1030 | guest_cpu::MSR_FP;
    s.cpu.lr = PARK;
    put(&mut s, HINT, &[0, 1f32.to_bits()]);
    s
}

fn run(s: &mut System, pc: u32, end: u64) -> bool {
    s.slices.borrow_mut().end = end;
    if pc == TAIL {
        s.try_accounted_heap_call(
            pc,
            end,
            heap::HeapOperation::ExpAlloc(heap::ExpAllocDirection::Tail),
        )
    } else {
        s.run_native(pc)
    }
}

fn compare(s: &mut System, pc: u32, stop: u32) {
    s.cpu.pc = pc;
    let saved = s.mem.ram(STATE, 0x1000).unwrap().to_vec();
    let mut reference = s.cpu.clone();
    for _ in 0..256 {
        reference.step(&mut s.mem).unwrap();
        if reference.pc == stop {
            break;
        }
    }
    assert_eq!(reference.pc, stop);
    let expected = s.mem.ram(STATE, 0x1000).unwrap().to_vec();
    s.mem
        .ram_mut(STATE, 0x1000)
        .unwrap()
        .copy_from_slice(&saved);
    let before = s.native_report();
    let end = s.cpu.cycles + SLICE;
    assert!(run(s, pc, end), "declined {pc:x}");
    assert_eq!(s.native_report(), (before.0 + 1, before.1));
    assert!(same_cpu_state(&mut s.cpu, &mut reference), "CPU {pc:x}");
    assert_eq!(s.cpu.calls, reference.calls);
    assert_eq!(s.mem.ram(STATE, 0x1000).unwrap(), expected, "RAM {pc:x}");
}

fn reject(s: &mut System, pc: u32, budget: u64) {
    s.cpu.pc = pc;
    let saved = s.mem.ram(STATE, 0x1000).unwrap().to_vec();
    let mut before = s.cpu.clone();
    let validated = s.native_report();
    assert!(!run(s, pc, before.cycles + budget), "{pc:x}");
    assert!(same_cpu_state(&mut s.cpu, &mut before));
    assert_eq!(s.native_report(), validated);
    assert_eq!(s.mem.ram(STATE, 0x1000).unwrap(), saved);
}

fn corrupt(s: &mut System, pc: u32, at: u32) {
    let word = s.mem.read_u32(at).unwrap();
    s.mem.write_u32(at, 0).unwrap();
    reject(s, pc, SLICE);
    s.mem.write_u32(at, word).unwrap();
}

#[test]
fn e1_sdk_matrices_match_scheduled_registers_and_rounding() {
    let mut s = setup(&DiscFixture::new(), "smne-matrices");
    for pc in [INVERSE, QUAT] {
        for dest in [OUT, DATA] {
            for v in [1.0f32, 0.32, -11.723, 1.375] {
                s.cpu.gpr[3..5].copy_from_slice(&if pc == INVERSE {
                    [DATA, dest]
                } else {
                    [dest, DATA]
                });
                let values = [
                    v, 0.11, -3.0, 5.25, -0.3, 2.0, 0.75, 6.0, 7.0, -0.8, 9.0, 12.0,
                ];
                put(&mut s, DATA, &values.map(f32::to_bits));
                compare(&mut s, pc, PARK);
            }
        }
        s.cpu.gpr[3..5].copy_from_slice(&[DATA, OUT]);
        corrupt(&mut s, pc, pc + 4);
        reject(&mut s, pc, 1);
        s.cpu.msr &= !guest_cpu::MSR_FP;
        reject(&mut s, pc, SLICE);
        s.cpu.msr |= guest_cpu::MSR_FP;
    }
    put(&mut s, DATA, &[0; 12]);
    s.cpu.gpr[3..5].copy_from_slice(&[DATA, OUT]);
    compare(&mut s, INVERSE, PARK);
    assert_eq!(s.cpu.gpr[3], 0);
}

#[test]
fn e1_sdk_queue_init_and_returning_receives_match_ppc() {
    let mut s = setup(&DiscFixture::new(), "smne-queue");
    s.cpu.gpr[3] = DATA;
    put(&mut s, DATA, &[0x1234, 0x5678]);
    corrupt(&mut s, INIT, INIT + 8);
    compare(&mut s, INIT, PARK);
    for ee in [0, guest_cpu::MSR_EE] {
        s.cpu.msr = (s.cpu.msr & !guest_cpu::MSR_EE) | ee;
        for (used, flags, out) in [(1, 1, OUT), (2, 0, 0), (0, 0, OUT)] {
            put(&mut s, DATA, &[0, 0, 0, 0, DATA + 32, 2, 1, used, 11, 22]);
            s.cpu.gpr[3..6].copy_from_slice(&[DATA, out, flags]);
            corrupt(&mut s, RECEIVE, RECEIVE + 0x28);
            reject(&mut s, RECEIVE, 1);
            compare(&mut s, RECEIVE, PARK);
        }
    }
    s.cpu.gpr[3..6].copy_from_slice(&[DATA, OUT, 1]);
    reject(&mut s, RECEIVE, SLICE);
    s.mem.write_u32(DATA + 28, 1).unwrap();
    s.mem.write_u32(DATA, OUT).unwrap();
    reject(&mut s, RECEIVE, SLICE);
    s.mem.write_u32(DATA, 0).unwrap();
    s.cpu.gpr[4] = (SP - 8) ^ 0x4000_0000;
    reject(&mut s, RECEIVE, SLICE);
}

#[test]
fn e1_sdk_tail_selects_first_or_best_and_preserves_carve_frame() {
    let mut s = setup(&DiscFixture::new(), "smne-tail");
    let head = DATA + 0x80;
    let tail = DATA + 0x100;
    s.mem.ram_mut(DATA, 0x200).unwrap().fill(0);
    put(&mut s, DATA, &[u32::from_be_bytes(*b"EXPH")]);
    put(&mut s, DATA + 0x18, &[head, DATA + 0x200]);
    put(&mut s, DATA + 0x3c, &[head, tail]);
    put(&mut s, head, &[0x4652_0000, 0x40, 0, tail]);
    put(&mut s, tail, &[0x4652_0000, 0x80, head, 0]);
    for (mode, request, selected) in [(0, 32, tail), (1, 32, head), (1, 128, tail), (0, 256, 0)] {
        s.mem.write_u16(DATA + 0x4e, mode).unwrap();
        s.cpu.gpr[1] = SP;
        s.cpu.lr = PARK;
        s.cpu.gpr[3..6].copy_from_slice(&[DATA, request, 16]);
        corrupt(&mut s, TAIL, TAIL + 0x7c);
        reject(&mut s, TAIL, 1);
        compare(&mut s, TAIL, if selected == 0 { PARK } else { CARVE });
        if selected != 0 {
            assert_eq!(s.cpu.gpr[4], selected);
        }
    }
    s.cpu.gpr[3..6].copy_from_slice(&[DATA, 32, 16]);
    s.mem.write_u32(tail + 8, tail).unwrap();
    reject(&mut s, TAIL, SLICE);
    s.mem.write_u32(tail + 8, head).unwrap();
    let owner = STATE + 0x900;
    s.mem.write_u32(CURRENT_THREAD, owner).unwrap();
    s.mem.write_u32(DATA + 0x38, 4).unwrap();
    put(&mut s, DATA + 0x28, &[owner + 4, 1]);
    reject(&mut s, TAIL, SLICE);
    put(&mut s, DATA + 0x28, &[owner, 0]);
    reject(&mut s, TAIL, SLICE);
    s.mem.write_u32(DATA + 0x2c, 1).unwrap();
    compare(&mut s, TAIL, CARVE);
}
