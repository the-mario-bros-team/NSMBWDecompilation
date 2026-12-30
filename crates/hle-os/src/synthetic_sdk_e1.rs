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
fn e1_blocking_receive_reaches_sleep_with_sdk_interrupt_hooks() {
    let mut s = setup(&DiscFixture::new(), "sdk-receive-sleep");
    s.register_interrupt_mask(0x801b_1140, interrupts::InterruptMask::Disable);
    s.register_interrupt_mask(0x801b_1180, interrupts::InterruptMask::Restore);
    check_sleep(&mut s);
}

#[test]
fn e1_blocking_receive_reaches_sleep_without_nested_hooks() {
    let mut s = setup(&DiscFixture::new(), "sdk-receive-alone");
    check_sleep(&mut s);
}

const DISABLE: u32 = 0x801b_1140;
const THREAD: u32 = STATE + 0x900;

fn prepare_sleep(s: &mut System) {
    // AudioSoundThreadProc passes r1 + 8, flag 1, and a four-word ring
    // immediately after the queue. The SDK hands control to OSSleepThread.
    put(s, CURRENT_THREAD, &[THREAD]);
    s.mem.write_u16(THREAD + 0x2c8, 2).unwrap();
    put(s, DATA, &[0, 0, 0, 0, DATA + 32, 4, 0, 0]);
    s.cpu.gpr[3..6].copy_from_slice(&[DATA, SP + 8, 1]);
    s.cpu.msr = 0x9032;
    s.cpu.pc = RECEIVE;
    s.cpu.lr = 0x8017_4598;
}

fn check_sleep(s: &mut System) {
    prepare_sleep(s);
    compare_sleep(s);
}

fn compare_sleep(s: &mut System) {
    let op = s
        .message_thread_operation(s.native_body(RECEIVE).unwrap())
        .unwrap();
    let saved = s.mem.ram(STATE, 0x1000).unwrap().to_vec();
    let mut reference = s.cpu.clone();
    for _ in 0..48 {
        reference.step(&mut s.mem).unwrap();
        if reference.pc == 0x801b_5c90 {
            break;
        }
    }
    assert_eq!(reference.pc, 0x801b_5c90);
    assert_eq!(reference.lr, RECEIVE + 0x58);
    assert_eq!(reference.gpr[3], DATA + 8);
    let expected = s.mem.ram(STATE, 0x1000).unwrap().to_vec();
    s.mem
        .ram_mut(STATE, 0x1000)
        .unwrap()
        .copy_from_slice(&saved);
    let before = s.native_report();
    assert!(s.try_accounted_thread(RECEIVE, s.cpu.cycles + SLICE, op));
    assert_eq!(s.native_report(), (before.0 + 1, before.1));
    assert!(same_cpu_state(&mut s.cpu, &mut reference));
    assert_eq!(s.cpu.calls, reference.calls);
    assert_eq!(s.mem.ram(STATE, 0x1000).unwrap(), expected);
}

fn blocking_receive() -> System {
    let mut s = setup(&DiscFixture::new(), "sdk-receive-guard");
    s.register_interrupt_mask(DISABLE, interrupts::InterruptMask::Disable);
    prepare_sleep(&mut s);
    s
}

fn decline_sleep(s: &mut System, budget: u64) {
    let op = s
        .message_thread_operation(s.native_body(RECEIVE).unwrap())
        .unwrap();
    let saved = s.mem.ram(STATE, 0x1000).unwrap().to_vec();
    let mut before = s.cpu.clone();
    let validated = s.native_report();
    let remaining = s.accounted_budget(RECEIVE);
    assert!(!s.try_accounted_thread(RECEIVE, before.cycles + budget, op));
    assert!(same_cpu_state(&mut s.cpu, &mut before));
    assert_eq!(s.cpu.calls, before.calls);
    assert_eq!(s.native_report(), validated);
    assert_eq!(s.accounted_budget(RECEIVE), remaining);
    assert_eq!(s.mem.ram(STATE, 0x1000).unwrap(), saved);
}

#[test]
fn e1_blocking_receive_accounts_audio_queue_at_field_dispatch() {
    // Reconstruct the pre-sleep state from the E1 audio thread's linkage
    // and queue. Park at the handoff so the scheduler stays guest-owned.
    let mut s = blocking_receive();
    let thread = 0x80d1_c288;
    let queue = thread + 0x318;
    let sp = 0x80d2_05e8;
    put(&mut s, CURRENT_THREAD, &[thread]);
    put(&mut s, thread + 0x2c8, &[2 << 16, 0, 4, 4, u32::MAX, 0]);
    put(
        &mut s,
        queue,
        &[0, 0, 0, 0, queue + 32, 4, 0, 0, 1, 1, 1, 1],
    );
    put(&mut s, sp, &[0x80d2_0618, 0, 1]);
    s.cpu.gpr[1] = sp;
    s.cpu.gpr[3..6].copy_from_slice(&[queue, sp + 8, 1]);
    s.register_interrupt_mask(0x801b_1180, interrupts::InterruptMask::Restore);
    s.set_sdk_accounted_budget([RECEIVE, DISABLE].into_iter(), 256);
    put(&mut s, 0x801b_5c90, &[0x4800_0000]);
    s.run_field(s.cpu.cycles + SLICE).unwrap();
    assert_eq!(s.cpu.pc, 0x801b_5c90);
    assert_eq!(s.cpu.lr, RECEIVE + 0x58);
    assert_eq!(s.cpu.gpr[3], queue + 8);
    assert_eq!(s.mem.read_u32(sp + 4).unwrap(), 0x8017_4598);
    assert_eq!(s.native_per_body(), vec![(RECEIVE, 1, 0, 0)]);
}

#[test]
fn e1_receive_budget_boundary_matches_decoded_sleep_dispatch() {
    // In the SDK replay the receive budget runs out during boot. Compare
    // both sides of that boundary, including the rest of the hardware slice.
    let fixture = DiscFixture::new();
    let mut checked = setup(&fixture, "receive-budget");
    let mut original = setup(&fixture, "receive-decoded");
    for s in [&mut checked, &mut original] {
        s.register_interrupt_mask(DISABLE, interrupts::InterruptMask::Disable);
        s.set_native_accounted(true, 0); // OSDisableInterrupts already exhausted
        put(s, 0x801b_5c90, &[0x4800_0000]); // park at OSSleepThread
    }
    checked.set_sdk_accounted_budget([RECEIVE].into_iter(), 1);
    for (lr, msr) in [(0x8017_4598, 0x9032), (0x8027_b9a0, 0xb032)] {
        for s in [&mut checked, &mut original] {
            prepare_sleep(s);
            s.cpu.gpr[1] = SP;
            s.cpu.lr = lr;
            s.cpu.msr = msr;
            s.run_field(s.cpu.cycles + SLICE).unwrap();
            assert_eq!(s.cpu.pc, 0x801b_5c90);
            assert_eq!(s.mem.read_u32(SP + 4), Ok(lr));
        }
        assert_eq!(checked.native_per_body(), vec![(RECEIVE, 1, 0, 0)]);
        assert_eq!(original.native_report(), (0, 0));
        assert!(same_cpu_state(&mut checked.cpu, &mut original.cpu));
        assert_eq!(checked.cpu.calls, original.cpu.calls);
        assert_eq!(checked.steps, original.steps);
        assert_eq!(
            checked.mem.ram(STATE, 0x1000),
            original.mem.ram(STATE, 0x1000)
        );
    }
}

#[test]
fn e1_blocking_receive_preserves_already_masked_state() {
    let mut s = blocking_receive();
    s.cpu.msr &= !guest_cpu::MSR_EE;
    compare_sleep(&mut s);
    assert_eq!(s.cpu.gpr[29], 0);
}

#[test]
fn e1_blocking_receive_null_output_and_high_flags() {
    let mut s = blocking_receive();
    s.cpu.gpr[4] = 0;
    s.cpu.gpr[5] = u32::MAX;
    compare_sleep(&mut s);
    assert_eq!(s.cpu.gpr[30], 1);
}

#[test]
fn e1_blocking_receive_charges_only_the_outer_sdk_budget() {
    let mut s = blocking_receive();
    s.set_sdk_accounted_budget([RECEIVE, DISABLE].into_iter(), 1);
    compare_sleep(&mut s);
    assert_eq!(s.accounted_budget(RECEIVE), 0);
    assert_eq!(s.accounted_budget(DISABLE), 1);
    prepare_sleep(&mut s);
    decline_sleep(&mut s, SLICE);
}

#[test]
fn e1_blocking_receive_after_disable_budget_exhaustion() {
    let mut s = blocking_receive();
    s.set_sdk_accounted_budget([DISABLE].into_iter(), 0);
    compare_sleep(&mut s);
    assert_eq!(s.accounted_budget(DISABLE), 0);
}

#[test]
fn e1_blocking_receive_declines_a_different_nested_body() {
    let mut s = setup(&DiscFixture::new(), "sdk-wrong-disable");
    s.register_interrupt_mask(DISABLE, interrupts::InterruptMask::Enable);
    prepare_sleep(&mut s);
    decline_sleep(&mut s, SLICE);
}

#[test]
fn e1_blocking_receive_checks_disable_words() {
    let mut s = blocking_receive();
    for at in (DISABLE..DISABLE + 20).step_by(4) {
        let word = s.mem.read_u32(at).unwrap();
        put(&mut s, at, &[0x6000_0000]);
        decline_sleep(&mut s, SLICE);
        put(&mut s, at, &[word]);
    }
}

#[test]
fn e1_blocking_receive_checks_even_the_post_sleep_epilogue() {
    let mut s = blocking_receive();
    put(&mut s, RECEIVE + 0xd8, &[0x6000_0000]);
    decline_sleep(&mut s, SLICE);
}

#[test]
fn e1_blocking_receive_respects_trace_sites() {
    let mut s = blocking_receive();
    for site in [DISABLE, DISABLE + 8, RECEIVE + 0x54] {
        s.gx_trace_sites = vec![site];
        decline_sleep(&mut s, SLICE);
    }
}

#[test]
fn e1_blocking_receive_declines_output_overlapping_saved_lr() {
    let mut s = blocking_receive();
    s.cpu.gpr[4] = SP + 4;
    decline_sleep(&mut s, SLICE);
}

#[test]
fn e1_blocking_receive_declines_a_suspended_thread() {
    let mut s = blocking_receive();
    put(&mut s, THREAD + 0x2cc, &[1]);
    decline_sleep(&mut s, SLICE);
}

#[test]
fn e1_blocking_receive_declines_stale_sender_links() {
    let mut s = blocking_receive();
    put(&mut s, DATA + 4, &[THREAD]);
    decline_sleep(&mut s, SLICE);
}

#[test]
fn e1_blocking_receive_does_not_commit_partial_prefix() {
    let mut s = blocking_receive();
    for end in [1, 11, 14, 17, 21] {
        decline_sleep(&mut s, end);
    }
    compare_sleep(&mut s);
}

#[test]
fn e1_blocking_receive_uses_return_path_when_ring_has_data() {
    let mut s = blocking_receive();
    s.cpu.lr = PARK;
    put(&mut s, DATA + 24, &[3, 1, 1, 2, 3, 4]);
    assert!(s
        .message_thread_operation(s.native_body(RECEIVE).unwrap())
        .is_none());
    compare(&mut s, RECEIVE, PARK);
    assert_eq!(s.mem.read_u32(SP + 8).unwrap(), 4);
    assert_eq!(s.mem.read_u32(DATA + 24).unwrap(), 0);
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

#[test]
fn short_receive_rejects_redirected_calls_and_aliased_frames() {
    let mut s = setup(&DiscFixture::new(), "short-receive");
    put(&mut s, DATA, &[0, 0, 0, 0, DATA + 32, 2, 1, 1, 11, 22]);
    s.cpu.gpr[3..6].copy_from_slice(&[DATA, OUT, 0]);
    // The short wrapper saves r30 and r29 before moving its arguments.
    put(
        &mut s,
        RECEIVE + 0x10,
        &[0x93c1_0018, 0x93a1_0014, 0x7c7f_1b78, 0x7c9d_2378],
    );
    let calls = [
        (0x20, 0x4bff_ec61),
        (0x74, 0x4800_384d),
        (0x88, 0x4bff_ec39),
    ];
    for (offset, call) in calls {
        put(&mut s, RECEIVE + offset, &[call]);
    }
    assert!(s.receive_uses_short_prologue());
    for (offset, call) in calls {
        put(&mut s, RECEIVE + offset, &[call + 4]);
        assert!(!s.receive_uses_short_prologue());
        put(&mut s, RECEIVE + offset, &[call]);
    }
    for saved in [SP - 8, SP - 0x28, SP + 4] {
        s.cpu.gpr[4] = saved ^ 0x4000_0000;
        assert!(!s.receive_uses_short_prologue());
    }
}
