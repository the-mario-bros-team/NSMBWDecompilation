//! Direct mode (`NSMBW_RUST_BODIES=direct`): bodies on the live machine.

use super::*;

const BODY: u32 = 0x817f_1000;
const MTMSR: u32 = 0x817f_1040;
const STORE_SP: u32 = 0x817f_1060;

/// Boots with `BODY` as an original that adds 1 to r3 in a 0x20-byte frame.
fn direct(fixture: &DiscFixture, name: &str, body: NativeBody) -> System {
    let mut system = fixture.boot(name);
    system.set_native_lockstep(false, 0);
    system.register_native(BODY, body);
    for (address, words) in [
        (BODY, &[0x9421_ffe0, 0x3863_0001, 0x3821_0020, 0x4e80_0020][..]),
        (MTMSR, &[0x7c60_0124, 0x4e80_0020]),          // mtmsr r3; blr
        (STORE_SP, &[0x9023_0000, 0x4e80_0020]),       // stw r1,0(r3); blr
    ] {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(address + 4 * i as u32, word).unwrap();
        }
    }
    system
}

fn enter(system: &mut System, r3: u32) {
    system.cpu.msr |= guest_cpu::MSR_FP;
    system.cpu.pc = BODY;
    system.cpu.gpr[1] = STATE + 0x100;
    system.cpu.gpr[3] = r3;
    system.cpu.gpr[30] = 0x3030;
    system.cpu.lr = PARK;
    system.run_field(system.cpu.cycles + SLICE).unwrap();
}

#[test]
fn rel_skip_uses_loaded_pc_and_keeps_other_calls_checked() {
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("rel-live-skip");
    system.set_native_lockstep(true, 1);
    system.set_native_rel_skip([ACTOR + 4].into_iter().collect());
    // Deliberately omit the actor's store. An adjacent skip must not mask it.
    let broken: NativeBody = |_, g, _| g[3];
    system.register_native_rel(RelAddress { offset: 4, ..ENTRY }, broken, 0);
    assert_eq!(system.native_count(), 0);
    assert_eq!(system.native_rel_pending(), 0);
    system.register_native_rel(ENTRY, broken, 0);
    assert_eq!(system.native_count(), 1);
    system.cpu.pc = ACTOR;
    // Keep the actor's data outside the validator's stack scratch window.
    system.cpu.gpr[1] = 0x8170_0000;
    system.cpu.gpr[3] = STATE;
    system.cpu.lr = PARK;
    system.run_slice(5, |_, _, _| true).unwrap();
    assert_eq!(system.mem.read_u32(STATE), Ok(103));
    assert_eq!(system.native_per_body(), vec![(ACTOR, 0, 1, 0)]);
}

#[test]
fn original_frame_checks_the_whole_window_and_reads_live_mirrors() {
    let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
    let last = 0x8180_0000 - 32;
    let sp = 0x8170_0000;
    mem.write_u32(last, 0x9421_ffe0).unwrap();
    assert_eq!(original_frame(&mem, last, sp), Some(32));
    mem.write_u32(last | 0x4000_0000, 0x9421_fff0).unwrap();
    assert_eq!(original_frame(&mem, last, sp), Some(16));
    mem.write_u32(last + 4, 0x9421_ffe0).unwrap();
    for addr in [last + 4, 0xcc00_0000, 0xffff_fffc] {
        assert_eq!(original_frame(&mem, addr, sp), None);
    }
}

#[test]
fn delayed_rel_frame_stops_at_control_flow() {
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("rel-frame");
    system.native_frame = (BODY, 0x8170_0000, 0);
    // Module 3, section 1 + 0x31ac0. The other three copies relocate the lfs.
    for (i, word) in [
        0x3ca0_80ad,
        0x3c80_8043,
        0xc025_eba8,
        0x3ca0_8043,
        0xc004_bb08,
        0x9421_ffe0,
    ]
    .into_iter()
    .enumerate()
    {
        system.mem.write_u32(BODY + 4 * i as u32, word).unwrap();
    }
    assert_eq!(system.frame_base() + 8, 0x816f_ffe8);
    system.mem.write_u32(BODY + 20, 0x6000_0000).unwrap();
    system.mem.write_u32(BODY + 24, 0x6000_0000).unwrap();
    system.mem.write_u32(BODY + 28, 0x9421_fff0).unwrap();
    assert_eq!(original_frame(&system.mem, BODY, 0x8040_0000), Some(16));
    for stop in [
        0x4800_0005, // bl
        0x4082_0008, // bne
        0x4e80_0020, // blr
        0x4e80_0420, // bctr
        0x4c00_0064, // rfi
        0x4400_0002, // sc
        0x0c00_0000, // twi
        0x7c00_0008, // tw
    ] {
        system.mem.write_u32(BODY + 20, stop).unwrap();
        assert_eq!(original_frame(&system.mem, BODY, 0x8040_0000), Some(0));
    }
    system.mem.write_u32(BODY + 20, 0x6000_0000).unwrap();
    system.mem.write_u32(BODY + 28, 0x6000_0000).unwrap();
    system.mem.write_u32(BODY + 32, 0x9421_ffe0).unwrap();
    assert_eq!(original_frame(&system.mem, BODY, 0x8040_0000), Some(0));
}

#[test]
fn nested_compiled_call_keeps_stack_effects_and_rejects_replaced_code() {
    use guest_cpu::direct::{instruction, Entry, Session};
    use guest_cpu::fast;

    static STORE: &[Entry] = &[Entry {
        pc: STORE_SP,
        words: &[0x9023_0000, 0x4e80_0020],
        run: |c, m| {
            instruction::<false>(c, m, 0x9023_0000, fast::stw)?;
            instruction::<false>(c, m, 0x4e80_0020, fast::bclr)
        },
    }];
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "direct-compiled", |_, g, _| g[3]);
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    let caller = (s.cpu.gpr, s.cpu.pc, s.cpu.lr);
    let start = (s.cpu.cycles, s.steps);
    let guard = Session::start(&[STORE], false, true).unwrap();
    let result = s
        .call_in_place(STORE_SP, &[STATE], &[], STATE + 128)
        .unwrap();
    assert_eq!(result.r3, STATE);
    assert_eq!(s.mem.read_u32(STATE), Ok(STATE + 128));
    assert_eq!(caller, (s.cpu.gpr, s.cpu.pc, s.cpu.lr));
    assert_eq!((s.cpu.cycles - start.0, s.steps - start.1), (2, 2));
    assert_eq!(guard.totals().compiled, 2);

    s.mem.write_u32(STORE_SP, 0x9023_0004).unwrap();
    s.mem.write_u32(STATE + 4, 42).unwrap();
    assert!(s
        .call_in_place(STORE_SP, &[STATE], &[], STATE + 128)
        .is_err());
    assert_eq!(s.mem.read_u32(STATE + 4), Ok(42));
    assert_eq!(guard.totals().first_miss, Some(STORE_SP));
    assert_eq!(guard.totals().interpreted, 0);
}

#[test]
fn host_call_stops_before_fetching_the_argument_record_after_a_native_return() {
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "host-native-return", |rt, g, _| {
        rt.memory().read_u32(g[3] + 12).unwrap()
    });
    let caller = (system.cpu.pc, system.cpu.lr, system.cpu.gpr, system.cpu.msr);
    let mut record = [0u8; 16];
    record[12..].copy_from_slice(&42u32.to_be_bytes());
    let session = guest_cpu::direct::Session::start(&[], true, true).unwrap();
    assert_eq!(system.call_guest(BODY, &[CALL_SCRATCH], &record), Ok(42));
    assert_eq!(
        caller,
        (system.cpu.pc, system.cpu.lr, system.cpu.gpr, system.cpu.msr)
    );
    assert_eq!(system.mem.ram(CALL_SCRATCH, 16), Some(&record[..]));
    assert_eq!(session.totals(), guest_cpu::direct::Totals::default());
    assert_eq!(
        system.native_direct_report(),
        Some(([1, 0, 0, 0], Vec::new()))
    );
}

/// What `OSDisableInterrupts` as a Rust body needs: its `mtmsr` must last.
#[test]
fn guest_calls_keep_machine_state_and_the_live_stack() {
    unsafe fn body(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        rt.call_registers(MTMSR, &[guest_cpu::MSR_FP | 0x1000], &[]).unwrap();
        rt.call_registers(STORE_SP, &[STATE], &[]).unwrap();
        g[3] + 1
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-msr", body);
    enter(&mut system, 41);
    assert_eq!(system.cpu.pc, PARK);
    assert_eq!(system.cpu.gpr[3], 42);
    assert_eq!(system.cpu.gpr[30], 0x3030);
    assert_eq!(system.cpu.gpr[1], STATE + 0x100);
    assert_eq!(system.cpu.msr, guest_cpu::MSR_FP | 0x1000);
    // Below the original's own frame.
    assert_eq!(system.mem.read_u32(STATE), Ok(STATE + 0x100 - 0x20));
    assert_eq!(system.native_direct_report(), Some(([1, 2, 0, 0], Vec::new())));
}

#[test]
fn accesses_cost_cycles_only_when_asked() {
    unsafe fn body(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        for _ in 0..100 {
            rt.memory().read_u32(STATE).unwrap();
        }
        g[3]
    }
    let fixture = DiscFixture::new();
    let mut spent = Vec::new();
    for (name, per_access) in [("direct-free", 0), ("direct-charged", 3)] {
        let mut system = direct(&fixture, name, body);
        system.set_native_direct_cycles(per_access);
        // One call, with no field around it to round the clock up.
        system.cpu.msr |= guest_cpu::MSR_FP;
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.lr = PARK;
        let before = system.cpu.cycles;
        assert!(system.run_native(BODY));
        spent.push(system.cpu.cycles - before);
    }
    assert_eq!(spent, [0, 300]);
}

#[test]
fn a_panicking_body_and_a_thread_main_go_back_to_the_original() {
    unsafe fn body(_rt: &mut (dyn GuestRuntime + 'static), _g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        panic!("wrong body");
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-off", body);
    system.cpu.msr |= guest_cpu::MSR_FP;
    system.cpu.gpr[1] = STATE + 0x100;
    system.cpu.lr = OS_EXIT_THREAD.0;
    assert!(!system.run_native(BODY));
    assert_eq!(system.native_direct_report(), Some(([0; 4], Vec::new())));
    enter(&mut system, 41);
    assert_eq!(system.cpu.gpr[3], 42);
    assert_eq!(system.native_direct_report(), Some(([1, 0, 0, 0], vec![(BODY, DirectOff::Panicked)])));
}

/// A body reached through another body's guest call runs as Rust as well,
/// unless the call came to it on another thread.
#[test]
fn bodies_nest_on_one_thread() {
    const INNER: u32 = 0x817f_1080;
    unsafe fn outer(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        let first = rt.call_registers(INNER, &[g[3]], &[]).unwrap().r3;
        rt.memory().write_u32(CURRENT_THREAD, 0x8123_0000).unwrap();
        first + rt.call_registers(INNER, &[g[3]], &[]).unwrap().r3
    }
    unsafe fn inner(_rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        g[3] + 100
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-nested", outer);
    // Nesting starts only after the first module links.
    system.cpu.gpr[3] = 1;
    system.record_link(HEADER);
    system.set_native_direct_nest(true);
    system.register_native(INNER, inner);
    system.mem.write_u32(INNER, 0x3863_0001).unwrap(); // addi r3,r3,1
    system.mem.write_u32(INNER + 4, 0x4e80_0020).unwrap(); // blr
    enter(&mut system, 7);
    assert_eq!(system.cpu.gpr[3], 107 + 8);
    assert_eq!(system.native_direct_report(), Some(([2, 2, 1, 0], Vec::new())));
}

#[path = "synthetic_sync.rs"]
mod synthetic_sync;

#[test]
fn nested_list_next_preserves_registers_and_reads_live_links() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-list", |_, _, _| 0);
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    s.register_native_list_next(BODY, |_, _, _| panic!("unexpected full adapter"));
    s.cpu.gpr[4..11].copy_from_slice(&[4, 5, 6, 7, 8, 9, 10]);
    s.cpu.fpr[1][0] = 7.5;
    let saved = (s.cpu.gpr, s.cpu.lr, s.cpu.pc, s.cpu.cycles, s.steps);
    let node = STATE + 0x80;
    s.mem.write_u32(STATE, node).unwrap();
    set_native_r4(91);
    set_native_f1(92.0);
    let head = s.call_registers(BODY, &[STATE, 0], &[]).unwrap();
    assert_eq!((head.r3, head.r4, head.f1), (node, 0, 7.5));
    assert_eq!(head.r5_r10, [5, 6, 7, 8, 9, 10]);
    assert_eq!((take_native_r4(), take_native_f1()), (None, None));
    for (offset, next) in [(0, node + 32), (0x8100, node + 64), (0, 0)] {
        s.mem.write_u16(STATE + 10, offset).unwrap();
        s.mem.write_u32(node + u32::from(offset) + 4, next).unwrap();
        let result = s.call_registers(BODY, &[STATE, node], &[]).unwrap();
        assert_eq!((result.r3, result.r4), (next, node));
    }
    assert_eq!(
        saved,
        (s.cpu.gpr, s.cpu.lr, s.cpu.pc, s.cpu.cycles, s.steps)
    );
    assert_eq!(s.native_direct_report(), Some(([4, 4, 0, 0], vec![])));
    assert_eq!(s.native_nested_calls(), 4);
    assert_eq!(s.direct.poll_at, s.cpu.cycles + POLL_CYCLES);
}

#[test]
fn list_scan_stops_at_first_match_budget_or_tail() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "list-scan", |_, _, _| 0);
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    s.register_native_list_next(BODY, |_, _, _| panic!("unexpected full adapter"));
    let [a, b, c] = [STATE + 64, STATE + 128, STATE + 192];
    s.mem.write_u16(STATE + 10, 8).unwrap();
    s.mem.write_u32(STATE, a).unwrap();
    for (node, next, id) in [(a, b, 5), (b, c, 7), (c, 0, 7)] {
        s.mem.write_u32(node + 12, next).unwrap();
        s.mem.write_u32(node + 16, id).unwrap();
    }
    let miss = |m: &Mem, node| ram_alarm_cancel::word(m, node + 16) != Some(7);
    assert_eq!(s.scan_list(BODY, STATE, 0, 10, &miss), Some((b, 1)));
    assert_eq!(s.scan_list(BODY, STATE, 0, 0, &miss), Some((a, 0)));
    assert_eq!(s.scan_list(BODY, STATE, b, 10, &miss), Some((c, 0)));
    let all = |_: &Mem, _: u32| true;
    assert_eq!(s.scan_list(BODY, STATE, 0, 10, &all), Some((0, 3)));
    assert_eq!(s.native_direct_report(), Some(([8, 8, 0, 0], vec![])));
    assert_eq!(s.native_nested_calls(), 8);

    // A malformed later link cannot commit even the first call. A cycle
    // must still return to the caller and its runaway-access counter.
    s.mem.write_u32(b + 12, 0xcc00_0000).unwrap();
    assert_eq!(s.scan_list(BODY, STATE, 0, 10, &all), None);
    assert_eq!(s.native_nested_calls(), 8);
    s.mem.write_u32(b + 12, a).unwrap();
    assert_eq!(s.scan_list(BODY, STATE, 0, u32::MAX, &all), Some((b, 1023)));
    assert_eq!(s.native_nested_calls(), 1032);
}

#[test]
fn nested_list_next_declines_non_ram_observed_and_rebound_calls() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "list-fallback", |_, _, _| 1);
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    let args = &[STATE, 0];
    assert!(s.nested_list_next(BODY, args, &[]).is_none());
    s.register_native_list_next(BODY, |_, _, _| 2);
    for invalid in [
        [0xcc00_0000, 0],
        [STATE, 0xcc00_0000],
        [u32::MAX, 1],
        [STATE, u32::MAX],
    ] {
        assert!(s.nested_list_next(BODY, &invalid, &[]).is_none());
    }
    assert!(s.nested_list_next(BODY, &[STATE], &[]).is_none());
    assert!(s.nested_list_next(BODY, args, &[1.0]).is_none());
    s.direct.polling = true;
    assert!(s.nested_list_next(BODY, args, &[]).is_none());
    s.direct.polling = false;
    s.slices.borrow_mut().end = s.cpu.cycles;
    assert!(s.nested_list_next(BODY, args, &[]).is_none());
    s.slices.borrow_mut().end += SLICE;
    s.set_native_direct_cycles(1);
    assert!(s.nested_list_next(BODY, args, &[]).is_none());
    assert_eq!(s.native_direct_report(), Some(([0; 4], vec![])));
    assert_eq!(s.call_registers(BODY, args, &[]).unwrap().r3, 2);
    s.set_native_direct_cycles(0);
    s.register_native(BODY, |_, _, _| 3);
    assert_eq!(s.call_registers(BODY, args, &[]).unwrap().r3, 3);
    assert_eq!(s.native_nested_calls(), 2);
}

#[test]
fn nested_adapter_crosses_a_slice_without_replaying_the_call() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-slice", |rt, g, _| {
        let mem = rt.memory();
        let value = mem.read_u32(STATE).unwrap();
        mem.write_u32(STATE, value + 1).unwrap();
        g[3] + 1
    });
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.set_native_direct_cycles(SLICE);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.mem.write_u32(STATE, 0).unwrap();
    let end = s.cpu.cycles + SLICE;
    s.slices.borrow_mut().end = end;
    let saved = (
        s.cpu.gpr, s.cpu.lr, s.cpu.pc, s.cpu.cr, s.cpu.ctr, s.cpu.xer,
    );
    let result = s.call_in_place(BODY, &[41], &[], STATE + 0x100).unwrap();
    assert_eq!(result.r3, 42);
    assert_eq!(s.mem.read_u32(STATE), Ok(1));
    assert_eq!(s.native_nested_calls(), 1);
    assert_eq!(s.slices.borrow().end, end + SLICE);
    assert_eq!(
        saved,
        (s.cpu.gpr, s.cpu.lr, s.cpu.pc, s.cpu.cr, s.cpu.ctr, s.cpu.xer)
    );
}

#[test]
fn nested_msr_matches_wrapped_guest_and_preserves_the_caller() {
    unsafe fn read(
        rt: &mut (dyn GuestRuntime + 'static),
        _: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        rt.call_registers(MSR_GET, &[0], &[]).unwrap().r3
    }
    unsafe fn write(
        rt: &mut (dyn GuestRuntime + 'static),
        g: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        rt.call_registers(MSR_SET, &[g[3]], &[]).unwrap();
        0
    }
    let fixture = DiscFixture::new();
    let run = |fast| {
        let mut s = direct(&fixture, "nested-msr", |_, _, _| 0);
        s.record_link(HEADER);
        s.set_native_direct_nest(true);
        s.in_native = true;
        s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
        s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
        s.cpu.msr = guest_cpu::MSR_FP | MSR_EE;
        s.cpu.gpr[4] = 0xabcd;
        s.cpu.fpr[1][0] = 15.5;
        for (pc, op) in [(MSR_GET, 0x7c60_00a6), (MSR_SET, 0x7c60_0124)] {
            s.mem.write_u32(pc, op).unwrap();
            s.mem.write_u32(pc + 4, 0x4e80_0020).unwrap();
        }
        if fast {
            s.register_native_msr(MSR_GET, read);
            s.register_native_msr(MSR_SET, write);
        } else {
            s.register_native(MSR_GET, read);
            s.register_native_void(MSR_SET, write);
        }
        let saved = (s.cpu.gpr, s.cpu.fpr, s.cpu.lr, s.cpu.pc);
        let start = (s.cpu.cycles, s.steps);
        let value = s.call_registers(MSR_GET, &[], &[]).unwrap();
        assert_eq!(value.r3, guest_cpu::MSR_FP | MSR_EE);
        assert_eq!(value.r4, 0xabcd);
        assert_eq!(value.f1, 15.5);
        let written = s
            .call_registers(MSR_SET, &[guest_cpu::MSR_FP], &[])
            .unwrap();
        assert_eq!(written.r3, guest_cpu::MSR_FP);
        assert_eq!(s.cpu.msr, guest_cpu::MSR_FP);
        assert_eq!((s.cpu.gpr, s.cpu.fpr, s.cpu.lr, s.cpu.pc), saved);
        assert_eq!((s.cpu.cycles - start.0, s.steps - start.1), (4, 4));
        assert_eq!(s.native_nested_calls(), 2);
        assert_eq!(s.native_direct_report(), Some(([2, 4, 0, 0], vec![])));
        if fast {
            s.slices.borrow_mut().end = s.cpu.cycles + 2;
            assert!(s.nested_msr(MSR_SET, &[0], &[]).is_none());
            s.slices.borrow_mut().end += SLICE;
            assert!(s.nested_msr(MSR_SET, &[0], &[1.0]).is_none());
            assert!(s.nested_msr(MSR_GET, &[0, 1], &[]).is_none());
            assert!(s.nested_msr(MSR_GET, &[], &[]).is_some());
            s.mem.write_u32(MSR_GET, 0x3860_002a).unwrap();
            assert!(s.nested_msr(MSR_GET, &[], &[]).is_none());
            assert_eq!(s.call_registers(MSR_GET, &[], &[]).unwrap().r3, 42);
            s.mem.write_u32(MSR_GET, 0x7c60_00a6).unwrap();
            s.register_native(MSR_GET, |_, _, _| 99);
            assert!(s.nested_msr(MSR_GET, &[], &[]).is_none());
            assert_eq!(s.call_registers(MSR_GET, &[], &[]).unwrap().r3, 99);
        }
    };
    run(false);
    run(true);
}

#[test]
fn nested_strcmp_respects_patched_guest_code() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-strcmp-patch", |_, _, _| 0);
    s.register_native(STRCMP.0, |_, _, _| 0);
    s.set_native_direct_nest(true);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    let start = (s.cpu.cycles, s.steps);
    let saved = (s.cpu.gpr, s.cpu.cr, s.cpu.lr, s.cpu.pc);
    s.mem.write_u32(STRCMP.0, 0x3860_002a).unwrap(); // li r3,42
    s.mem.write_u32(STRCMP.0 + 4, 0x4e80_0020).unwrap(); // blr
    let result = s.call_in_place(STRCMP.0, &[STATE, STATE], &[], STATE + 0x100).unwrap();
    assert_eq!(result.r3, 42);
    assert_eq!((s.cpu.cycles, s.steps), (start.0 + 2, start.1 + 2));
    assert_eq!(saved, (s.cpu.gpr, s.cpu.cr, s.cpu.lr, s.cpu.pc));
    assert!(s.direct.strcmp_code.is_none());
}

#[test]
fn top_level_direct_strcmp_fires_with_strcmp_in_special() {
    #[rustfmt::skip]
    const E1_STRCMP_WORDS: [u32; 71] = [
        0x88a30000, 0x88040000, 0x7c002851, 0x4182000c, 0x7c030378, 0x4e800020, 0x548007be,
        0x546607be, 0x7c003040, 0x408200c0, 0x2c060000, 0x41820058, 0x2c050000, 0x4082000c,
        0x38600000, 0x4e800020, 0x20060003, 0x7c0903a6, 0x2c000000, 0x41820030, 0x8ca30001,
        0x8c040001, 0x7c002851, 0x4182000c, 0x7c030378, 0x4e800020, 0x2c050000, 0x4082000c,
        0x38600000, 0x4e800020, 0x4200ffd8, 0x38630001, 0x38840001, 0x80e30000, 0x3ca08081,
        0x38c58080, 0x81040000, 0x3ca7feff, 0x38a5feff, 0x7ca53878, 0x7ca03039, 0x40820028,
        0x4800001c, 0x84e30004, 0x85040004, 0x3ca7feff, 0x3805feff, 0x7c003039, 0x4082000c,
        0x7c074040, 0x4182ffe4, 0x88a30000, 0x88040000, 0x7c002851, 0x4182000c, 0x7c030378,
        0x4e800020, 0x2c050000, 0x4082000c, 0x38600000, 0x4e800020, 0x8ca30001, 0x8c040001,
        0x7c002851, 0x4182000c, 0x7c030378, 0x4e800020, 0x2c050000, 0x4082ffe4, 0x38600000,
        0x4e800020,
    ];
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "top-level-strcmp", |_, _, _| 0);
    for (i, &w) in E1_STRCMP_WORDS.iter().enumerate() {
        s.mem.write_u32(STRCMP.0 + 4 * i as u32, w).unwrap();
    }
    s.register_native(STRCMP.0, |_, _, _| 0);
    s.set_native_direct_nest(true);
    let lhs = STATE;
    let rhs = STATE + 0x40;
    s.mem.ram_mut(lhs, 12).unwrap().copy_from_slice(b"hello_world\0");
    s.mem.ram_mut(rhs, 12).unwrap().copy_from_slice(b"hello_worlD\0");
    s.cpu.pc = STRCMP.0;
    s.cpu.lr = PARK;
    s.cpu.gpr[3] = lhs;
    s.cpu.gpr[4] = rhs;
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    assert!(s.addrs.special.binary_search(&STRCMP.0).is_ok());
    assert!(s.try_direct_strcmp(true));
    assert_eq!(s.cpu.gpr[3], u32::from(b'd').wrapping_sub(u32::from(b'D')));
    assert_eq!(s.cpu.pc, PARK);
    assert_eq!(s.direct.calls, 1);
}

#[test]
fn nested_adapter_declines_unsafe_entries_without_counting_a_call() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-guards", |_, _, _| 1);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.set_native_direct_nest(true);
    assert!(s.nested_function(BODY).is_none());
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    assert!(s.nested_function(BODY).is_some());
    s.direct.thread ^= 4;
    assert!(s.nested_function(BODY).is_none());
    s.direct.thread ^= 4;
    s.direct.polling = true;
    assert!(s.nested_function(BODY).is_none());
    s.direct.polling = false;
    // Ordinary recursive bodies may recurse natively up to MAX_DIRECT_DEPTH,
    // while privileged SPR/MSR self-forwarding shims still fall back.
    s.native_frame.0 = BODY;
    assert!(s.nested_function(BODY).is_some());
    s.direct.depth = MAX_DIRECT_DEPTH;
    assert!(s.nested_function(BODY).is_none());
    s.direct.depth = 0;
    const HID0_SHIM: u32 = 0x801a_9b40;
    s.register_native(HID0_SHIM, |_, _, _| 0);
    s.native_frame.0 = HID0_SHIM;
    assert!(s.nested_function(HID0_SHIM).is_none());
    s.native_frame.0 = 0;
    s.cpu.msr = 0;
    assert!(s.nested_function(BODY).is_none());
    s.cpu.msr = guest_cpu::MSR_FP;
    s.direct.integer_leaves = true;
    for pc in [integer_sync::RECEIVE, integer_sync::LOCK, CALL_RETURN] {
        s.register_native(pc, |_, _, _| 2);
        assert!(s.nested_function(pc).is_none());
    }
    s.direct.off.insert(BODY, DirectOff::Slept);
    assert!(s.nested_function(BODY).is_none());
    assert_eq!(s.native_nested_calls(), 0);
    assert_eq!(s.direct.other_thread, 0);
}

#[test]
fn nested_bindings_follow_replacement_collisions_and_removal() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-bindings", |_, g, _| g[3] + 1);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.set_native_direct_nest(true);
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    s.native_frame = (ACTOR, STATE + 0x100, 0);

    let other = BODY - (BodyFilter::SLOTS as u32 * 16);
    let call = |s: &mut System, pc| s.call_registers(pc, &[10], &[]).unwrap().r3;
    assert_eq!(call(&mut s, BODY), 11);
    s.register_native(BODY, |_, g, _| g[3] + 2);
    assert_eq!(call(&mut s, BODY), 12);
    s.register_native(other, |_, g, _| g[3] + 3);
    assert_eq!(call(&mut s, other), 13);
    assert_eq!(call(&mut s, BODY), 12);
    s.set_native_direct_nest(false);
    assert!(s.nested_function(BODY).is_none());
    s.set_native_direct_nest(true);
    assert_eq!(call(&mut s, BODY), 12);
    s.retain_native(|pc| pc == other);
    assert!(s.nested_function(BODY).is_none());
    assert_eq!(call(&mut s, other), 13);
    assert_eq!(s.native_nested_calls(), 6);
}

#[test]
fn nested_integer_adapter_preserves_live_inputs_for_full_calls_and_replacement() {
    const CHILD: u32 = BODY + 0x100;
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-inputs", |_, _, _| 0);
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.cpu.msr = guest_cpu::MSR_FP;
    s.cpu.fpr[31][1] = 6.25;
    s.in_native = true;
    s.direct.thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    s.native_frame = (ACTOR, STATE + 0x100, 0);
    s.register_native(CHILD, |_, g, f| {
        assert_eq!(hook_entry_lr(), CALL_RETURN);
        assert_eq!((f[1][0], f[31][1]), (7.5, 6.25));
        g[3] + 2
    });
    s.register_native_gpr(
        BODY,
        |rt, g, _| rt.call_registers(CHILD, &[g[3]], &[]).unwrap().r3,
        false,
    );
    assert!(s.nested_function(BODY).unwrap().gpr_only);
    let result = s.call_registers(BODY, &[11], &[7.5]).unwrap();
    assert_eq!((result.r3, result.f1), (13, 7.5));
    s.register_native(BODY, |_, g, f| {
        assert_eq!(hook_entry_lr(), CALL_RETURN);
        assert_eq!((f[1][0], f[31][1]), (8.5, 6.25));
        g[3] + 3
    });
    assert!(!s.nested_function(BODY).unwrap().gpr_only);
    assert_eq!(s.call_registers(BODY, &[21], &[8.5]).unwrap().r3, 24);
    assert_eq!(s.native_nested_calls(), 3);
    assert!(s.direct.off.is_empty());
}

#[test]
fn nested_argument_setup_preserves_unwritten_registers_and_paired_lanes() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-args", |_, g, _| g[3]);
    let words = [1, 2, 3, 4, 5, 6, 7, 8];
    let floats = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5];
    for n in 0..=8 {
        for m in 0..=8 {
            s.cpu.gpr = std::array::from_fn(|i| 100 + i as u32);
            s.cpu.fpr = std::array::from_fn(|i| [50.0 + i as f64, -1.0 - i as f64]);
            s.cpu.lr = PARK;
            s.cpu.pc = ACTOR;
            let mut gprs = s.cpu.gpr;
            let mut fprs = s.cpu.fpr;
            gprs[3..3 + n].copy_from_slice(&words[..n]);
            for i in 0..m {
                fprs[1 + i][0] = floats[i];
            }
            s.set_call_args(BODY, &words[..n], &floats[..m]);
            assert_eq!(s.cpu.gpr, gprs);
            assert_eq!(s.cpu.fpr, fprs);
            assert_eq!((s.cpu.pc, s.cpu.lr), (BODY, CALL_RETURN));
        }
    }
    let saved = (s.cpu.gpr, s.cpu.fpr, s.cpu.pc, s.cpu.lr);
    assert!(s.call_in_place(ACTOR, &[0; 9], &[], STATE).is_err());
    assert!(s.call_in_place(ACTOR, &[], &[0.0; 9], STATE).is_err());
    assert_eq!(saved, (s.cpu.gpr, s.cpu.fpr, s.cpu.pc, s.cpu.lr));
}

#[test]
fn nested_adapter_passes_registers_and_restores_the_outer_frame() {
    const PAIR: u32 = BODY + 0x100;
    const FLOAT: u32 = BODY + 0x140;
    unsafe fn outer(
        rt: &mut (dyn GuestRuntime + 'static),
        _: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        let frame = rt.frame_base();
        let pair = rt.call_registers(PAIR, &[11, 12, 13], &[7.5]).unwrap();
        assert_eq!((pair.r3, pair.r4), (21, 22));
        assert_eq!(pair.r5_r10, [13, 6, 7, 8, 9, 10]);
        let float = rt.call_registers(FLOAT, &[], &[]).unwrap();
        assert_eq!((float.r3, float.r4, float.f1), (41, 4, 8.5));
        assert_eq!(rt.frame_base(), frame);
        assert_eq!(hook_entry_lr(), PARK);
        pair.r3 + pair.r4
    }
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-registers", outer);
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.cpu.gpr[4..11].copy_from_slice(&[4, 5, 6, 7, 8, 9, 10]);
    s.register_native_pair(PAIR, |_, g, f| {
        assert_eq!(hook_entry_lr(), CALL_RETURN);
        assert_eq!(g[1], STATE + 0xe0);
        assert_eq!(f[1][0], 7.5);
        set_native_r4(g[4] + 10);
        g[3] + 10
    });
    s.register_native_float(FLOAT, |_, g, f| {
        assert_eq!(g[5], 5);
        set_native_f1(f[1][0] + 1.0);
        0
    });
    enter(&mut s, 41);
    assert_eq!(s.native_nested_calls(), 2);
    assert_eq!(s.cpu.gpr[3], 43);
    assert_eq!(s.cpu.fpr[1][0], 8.5);
    assert_eq!(s.cpu.pc, PARK);
}

#[test]
fn nested_panic_restores_the_outer_watchdog_body() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-watchdog", |rt, _, _| {
        let result = rt.call_registers(STORE_SP, &[STATE], &[]).unwrap();
        assert_eq!(result.r3, STATE);
        RUNNING_BODY.with(Cell::get)
    });
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.register_native(STORE_SP, |_, _, _| panic!("use the original"));
    enter(&mut s, 0);
    assert_eq!(s.cpu.gpr[3], BODY);
    assert_eq!(RUNNING_BODY.with(Cell::get), 0);
    assert_eq!(s.direct.off.get(&STORE_SP), Some(&DirectOff::Panicked));
}

#[test]
fn nested_adapter_panic_runs_original_once_and_disables_adapter() {
    unsafe fn outer(
        rt: &mut (dyn GuestRuntime + 'static),
        _: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        let a = rt.call_registers(BODY, &[11], &[]).unwrap();
        let b = rt.call_registers(BODY, &[12], &[]).unwrap();
        a.r3 + b.r3
    }
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "nested-panic", |_, _, _| panic!("fall back"));
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.set_native_direct_nest(true);
    s.register_native(BODY + 0x100, outer);
    s.cpu.msr |= guest_cpu::MSR_FP;
    s.cpu.gpr[1] = STATE + 0x100;
    s.cpu.lr = PARK;
    assert!(s.run_native(BODY + 0x100));
    assert_eq!(s.cpu.gpr[3], 25);
    assert_eq!(s.native_nested_calls(), 0);
    assert_eq!(s.native_inconclusive(), 1);
    assert_eq!(s.direct.off.get(&BODY), Some(&DirectOff::Panicked));
}

/// The hand-written bodies reach privileged instructions this way.
#[test]
fn a_body_calling_itself_gets_the_original() {
    unsafe fn body(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        rt.call_registers(BODY, &[g[3]], &[]).unwrap().r3 + 100
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-self", body);
    system.set_native_direct_nest(true);
    enter(&mut system, 7);
    assert_eq!(system.cpu.gpr[3], 108);
    assert_eq!(system.native_direct_report(), Some(([1, 1, 0, 0], Vec::new())));
}

#[test]
fn integer_leaf_preserves_the_suspended_threads_fprs() {
    const LEAF: u32 = 0x801F_8720;
    unsafe fn task_id(
        _: &mut (dyn GuestRuntime + 'static),
        _: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        2
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-integer", task_id);
    system.register_native(LEAF, task_id);
    system.cpu.msr &= !(MSR_EE | guest_cpu::MSR_FP);
    system.cpu.gpr[1] = STATE + 0x100;
    system.cpu.lr = PARK;
    system.cpu.fpr[1] = [12.5, -8.0];
    let saved = (system.cpu.msr, system.cpu.fpr);
    assert!(!system.run_native(LEAF));
    system.direct.integer_leaves = true;
    assert!(!system.run_native(BODY));
    assert!(system.run_native(LEAF));
    assert_eq!(system.cpu.gpr[3], 2);
    assert_eq!((system.cpu.msr, system.cpu.fpr), saved);
    assert_eq!(
        system.native_direct_report(),
        Some(([1, 0, 0, 2], Vec::new()))
    );
}

#[test]
fn fp_off_rel_eligibility_follows_the_binding() {
    unsafe fn stub(
        _: &mut (dyn GuestRuntime + 'static),
        _: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        7
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-rel-leaf", stub);
    system.direct.integer_leaves = true;
    let at = RelAddress {
        module: 1,
        section: 1,
        offset: 0x70,
    };
    system.register_native_kind(at, BODY, stub, 0);
    assert!(!system.direct.needs_fpu_restore(BODY, 0));
    assert!(system.direct.needs_fpu_restore(BODY, MSR_EE));
    system.register_native_kind(RelAddress { module: 2, ..at }, BODY, stub, 0);
    assert!(system.direct.needs_fpu_restore(BODY, 0));
    system.register_native_kind(RelAddress { section: 2, ..at }, BODY, stub, 0);
    assert!(system.direct.needs_fpu_restore(BODY, 0));
    system.register_native_kind(at, BODY, stub, 2);
    assert!(system.direct.needs_fpu_restore(BODY, 0));
    system.register_native_kind(at, STORE_SP, stub, 1);
    assert!(!system.direct.needs_fpu_restore(STORE_SP, 0));
    system.register_native(STORE_SP, stub);
    assert!(system.direct.needs_fpu_restore(STORE_SP, 0));
}

unsafe fn unexpected_mask_adapter(
    _: &mut (dyn GuestRuntime + 'static),
    _: &[u32; 32],
    _: &[[f64; 2]; 32],
) -> u32 {
    panic!("must not enter the adapter's guest MSR calls")
}

#[test]
fn fp_off_memcpy_requires_opt_in_and_no_interior_hook() {
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-copy", unexpected_mask_adapter);
    let pc = MEMCPY.0;
    system.register_native(pc, unexpected_mask_adapter);
    for &(offset, words) in integer_copy::INTEGER_CODE {
        for (i, &word) in words.iter().enumerate() {
            system
                .mem
                .write_u32(pc + (offset + 4 * i) as u32, word)
                .unwrap();
        }
    }
    system.cpu.pc = pc;
    system.cpu.lr = PARK;
    system.cpu.msr = 0x1030;
    system.cpu.gpr[3..6].copy_from_slice(&[STATE, STATE + 32, 4]);
    system.slices.borrow_mut().end = system.cpu.cycles + SLICE;
    system.mem.write_u32(STATE, 0).unwrap();
    system.mem.write_u32(STATE + 32, 0x1234_5678).unwrap();
    assert!(!system.run_native(pc));
    system.direct.integer_leaves = true;
    assert!(system.run_native(pc));
    assert_eq!(system.mem.read_u32(STATE), Ok(0x1234_5678));
    assert_eq!(system.cpu.pc, PARK);
    assert_eq!(system.direct.calls, 1);
    system.cpu.pc = pc;
    system.register_native(pc + 4, unexpected_mask_adapter);
    assert!(!system.run_native(pc));
}

#[test]
fn fp_off_balanced_pairs_require_ee_clear() {
    let direct = Direct {
        integer_leaves: true,
        ..Direct::default()
    };
    for pc in [
        0x8022_5eb0,
        0x8022_60c0,
        0x801b_4b70,
        0x801b_4bb0,
        0x801f_3530,
    ] {
        assert!(!direct.needs_fpu_restore(pc, 0));
        assert!(direct.needs_fpu_restore(pc, MSR_EE));
    }
    for pc in [0x801b_1160, 0x801b_1180, 0x801f_8670, MEMCPY.0] {
        assert!(direct.needs_fpu_restore(pc, 0));
    }
}

#[test]
fn fp_off_interrupt_masks_match_guest_and_pending_polls() {
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-mask", unexpected_mask_adapter);
    for (pc, code, arg, enables) in [
        (0x801B_1140, &interrupts::DISABLE[..], 1, false),
        (0x801B_1160, &interrupts::ENABLE[..], 0, true),
        (0x801B_1180, &interrupts::RESTORE[..], 0, false),
        (0x801B_1180, &interrupts::RESTORE[..], 1, true),
        (0x801B_1180, &interrupts::RESTORE[..], u32::MAX, true),
    ] {
        system.register_native(pc, unexpected_mask_adapter);
        for (i, &word) in code.iter().enumerate() {
            system.mem.write_u32(pc + 4 * i as u32, word).unwrap();
        }
        system.cpu.pc = STORE_SP;
        system.mem.write_u32(STORE_SP, 0x7d16_03a6).unwrap(); // mtdec r8
        system.cpu.gpr[8] = 0;
        system.cpu.step(&mut system.mem).unwrap();
        system.cpu.cycles += 64;
        assert!(system.cpu.decrementer_pending());
        system.cpu.pc = pc;
        system.cpu.lr = PARK | 3;
        system.cpu.msr = 0x1030;
        system.cpu.gpr[3] = arg;
        system.cpu.cr = 0xdead_beef;
        system.cpu.xer = guest_cpu::XER_SO;
        system.cpu.fpr[1] = [1.25, -0.5];
        let mut original = system.cpu.clone();
        for _ in 0..code.len() {
            original.step(&mut system.mem).unwrap();
            if original.pc == PARK {
                break;
            }
        }
        assert_eq!(original.pc, PARK);
        system.direct.integer_leaves = false;
        assert!(!system.run_native(pc));
        system.direct.integer_leaves = true;
        system.slices.borrow_mut().end = system.cpu.cycles + 3;
        assert!(!system.run_native(pc));
        system.slices.borrow_mut().end = system.cpu.cycles + SLICE;
        assert!(system.run_native(pc));
        assert!(same_cpu_state(&mut original, &mut system.cpu));
        system.finish_slice(&mut 0);
        if enables {
            assert_eq!(system.cpu.pc, 0x900);
            assert_eq!(system.cpu.spr[guest_cpu::SPR_SRR0], PARK);
        } else {
            assert_eq!(system.cpu.pc, PARK);
            assert!(system.cpu.decrementer_pending());
        }
        system.mem.write_u32(pc, 0x6000_0000).unwrap();
        system.cpu.pc = pc;
        system.cpu.msr = 0;
        assert!(!system.run_native(pc));
    }
}

#[test]
fn fp_off_interrupt_restore_polls_at_the_same_branch_as_guest() {
    const RESTORE: u32 = 0x801B_1180;
    let fixture = DiscFixture::new();
    // With only 3 cycles left the first beq polls while EE is still clear.
    // With 8 left the BLR polls after EE is set. With 9 left Rust can finish.
    for left in [3, 8, 9] {
        let mut guest = fixture.boot(&format!("mask-guest-{left}"));
        let mut native = direct(
            &fixture,
            &format!("mask-native-{left}"),
            unexpected_mask_adapter,
        );
        native.direct.integer_leaves = true;
        native.register_native(RESTORE, unexpected_mask_adapter);
        for system in [&mut guest, &mut native] {
            let start = RESTORE - 4 * (SLICE as u32 - left);
            for pc in (start..RESTORE).step_by(4) {
                system.mem.write_u32(pc, 0x6000_0000).unwrap();
            }
            system.mem.write_u32(RESTORE - 4, 0x4800_0004).unwrap();
            for (i, &word) in interrupts::RESTORE.iter().enumerate() {
                system.mem.write_u32(RESTORE + 4 * i as u32, word).unwrap();
            }
            system.cpu.pc = start;
            system.cpu.lr = PARK;
            system.cpu.gpr[3] = 1;
            system.cpu.msr = 0x1030;
            system.mem.write_u32(0xcc00_3004, hw::INT_VI).unwrap();
            system.mem.write_u16(0xcc00_2030, 0x9000).unwrap();
            assert!(system.hw.borrow().interrupt_pending());
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            if left == 3 {
                assert_eq!(system.cpu.pc, RESTORE + 12);
                assert_eq!(system.cpu.msr & MSR_EE, 0);
            } else {
                assert_eq!(system.cpu.pc, 0x500);
                assert_eq!(system.cpu.spr[guest_cpu::SPR_SRR0], PARK);
                assert_eq!(system.cpu.spr[guest_cpu::SPR_SRR1] & MSR_EE, MSR_EE);
            }
        }
        assert_eq!(native.direct.calls, u64::from(left == 9));
        assert!(same_cpu_state(&mut guest.cpu, &mut native.cpu));
    }
}

/// A live body sees the special registers the CPU had at entry, and they
/// are cleared again once it returns.
#[test]
fn live_body_reads_hook_entry_special_registers() {
    unsafe fn body(_rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _f: &[[f64; 2]; 32]) -> u32 {
        let r = hook_entry();
        assert_eq!(r.lr, PARK);
        assert_eq!((r.cr, r.ctr, r.xer, r.fpscr), (0x2800_0042, 0x8010_0000, 0x2000_0004, 0x4000));
        assert_eq!((r.dar, r.dsisr), (0xCC00_8000, 0x0800_0000));
        assert_ne!(r.msr & guest_cpu::MSR_FP, 0);
        assert_eq!(hook_entry_lr(), r.lr);
        g[3] + 1
    }
    let fixture = DiscFixture::new();
    let mut system = direct(&fixture, "direct-hook-entry", body);
    system.cpu.cr = 0x2800_0042;
    system.cpu.ctr = 0x8010_0000;
    system.cpu.xer = 0x2000_0004;
    system.cpu.fpscr = 0x4000;
    system.cpu.spr[guest_cpu::SPR_DAR] = 0xCC00_8000;
    system.cpu.spr[guest_cpu::SPR_DSISR] = 0x0800_0000;
    enter(&mut system, 41);
    assert_eq!(system.cpu.gpr[3], 42);
    assert_eq!(system.native_direct_report(), Some(([1, 0, 0, 0], Vec::new())));
    assert_eq!(hook_entry(), guest_cpu::HookEntryRegs::default());
}

#[test]
fn original_frame_reads_aligned_stwux_prologues() {
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("frame-stwux");
    // mr r12,r1 ; li r11,0 ; subfic r11,r11,-16352 ; stwux r1,r1,r11
    for (i, w) in [0x7c2c_0b78, 0x3960_0000, 0x216b_c020, 0x7c21_596e].into_iter().enumerate() {
        system.mem.write_u32(BODY + 4 * i as u32, w).unwrap();
    }
    assert_eq!(original_frame(&system.mem, BODY, 0x8040_0000), Some(0x3fe0));
}

mod tb_replay {
    use super::*;

    const ORIG: u32 = 0x817f_2000;
    const TBLEAF: u32 = 0x817f_2080;

    /// Original: spin 300 iterations, then `mftb r4; stw r4,0(r3); blr`.
    /// The leaf is `mftb r3; blr`.
    fn run(body: NativeBody, replay_budget: bool) -> (Vec<(u32, u64, u64, u64)>, u32) {
        let fixture = DiscFixture::new();
        let mut s = fixture.boot("tb-replay");
        let original = [
            0x38a0_012c, // li r5,300
            0x38a5_ffff, // addi r5,r5,-1
            0x2c05_0000, // cmpwi r5,0
            0x4082_fff8, // bne -8
            0x7c8c_42e6, // mftb r4
            0x9083_0000, // stw r4,0(r3)
            0x4e80_0020, // blr
        ];
        for (i, w) in original.into_iter().enumerate() {
            s.mem.write_u32(ORIG + 4 * i as u32, w).unwrap();
        }
        s.mem.write_u32(TBLEAF, 0x7c6c_42e6).unwrap();
        s.mem.write_u32(TBLEAF + 4, 0x4e80_0020).unwrap();
        s.mem.write_u32(STATE, 0).unwrap();
        s.set_native_lockstep(true, 1);
        s.register_native(ORIG, body);
        s.cpu.msr &= !MSR_EE;
        s.cpu.pc = ORIG;
        s.cpu.lr = PARK;
        s.cpu.gpr[1] = 0x8170_0000;
        s.cpu.gpr[3] = STATE;
        let _ = replay_budget;
        s.run_slice(5000, |_, _, pc| pc != ORIG + 24).unwrap();
        (s.native_per_body(), s.mem.read_u32(STATE).unwrap())
    }

    unsafe fn exact(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        let t = rt.call_registers(TBLEAF, &[], &[]).unwrap().r3;
        rt.memory().write_u32(g[3], t).unwrap();
        g[3]
    }
    unsafe fn off_by_one(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        let t = rt.call_registers(TBLEAF, &[], &[]).unwrap().r3;
        rt.memory().write_u32(g[3], t + 1).unwrap();
        g[3]
    }
    unsafe fn skips_the_read(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        rt.memory().write_u32(g[3], 0x1234).unwrap();
        g[3]
    }
    unsafe fn reads_twice(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        let t = rt.call_registers(TBLEAF, &[], &[]).unwrap().r3;
        rt.call_registers(TBLEAF, &[], &[]).unwrap();
        rt.memory().write_u32(g[3], t).unwrap();
        g[3]
    }
    unsafe fn wrong_register(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        let t = rt.call_registers(TBLEAF, &[], &[]).unwrap().r3;
        rt.memory().write_u32(g[3], t).unwrap();
        g[3] + 1
    }

    #[test]
    fn a_timebase_dependent_call_validates_against_the_replayed_reads() {
        let (report, state) = run(exact, true);
        assert_ne!(state, 0);
        assert_eq!(report, vec![(ORIG, 1, 0, 0)]);
    }

    #[test]
    fn one_wrong_byte_or_register_still_fails() {
        for body in [off_by_one as NativeBody, skips_the_read, wrong_register] {
            let (report, _) = run(body, true);
            assert_eq!(report, vec![(ORIG, 0, 1, 0)]);
        }
    }

    #[test]
    fn an_unmatched_read_is_inconclusive_not_validated() {
        let (report, _) = run(reads_twice, true);
        assert_eq!(report, vec![(ORIG, 0, 0, 1)]);
    }
}

mod replace_lockstep {
    use super::*;

    fn call_sqrt(system: &mut System, body: NativeBody) {
        let at = system.addrs.sqrt;
        system.set_native_lockstep(true, 1);
        system.register_native_float(at, body);
        system.cpu.msr |= guest_cpu::MSR_FP;
        system.cpu.pc = at;
        system.cpu.gpr[1] = 0x8170_0000;
        system.cpu.fpr[1][0] = 4.0;
        system.cpu.lr = PARK;
        system.run_slice(5, |_, _, _| true).unwrap();
        assert_eq!(system.cpu.fpr[1][0], 2.0);
    }

    unsafe fn good(_: &mut (dyn GuestRuntime + 'static), _: &[u32; 32], f: &[[f64; 2]; 32]) -> u32 {
        set_native_f1(f[1][0].sqrt());
        0
    }

    unsafe fn bad(_: &mut (dyn GuestRuntime + 'static), _: &[u32; 32], f: &[[f64; 2]; 32]) -> u32 {
        set_native_f1(f[1][0].sqrt() + 1.0);
        0
    }

    #[test]
    fn replaced_sqrt_validates_and_never_leaks() {
        let fixture = DiscFixture::new();
        let mut system = fixture.boot("replace-sqrt-good");
        call_sqrt(&mut system, good);
        assert!(system.native_pending.is_none());
        assert_eq!(system.native_report(), (1, 0));
        assert_eq!(system.native_inconclusive(), 0);
    }

    #[test]
    fn replaced_sqrt_with_mutated_body_still_fails() {
        let fixture = DiscFixture::new();
        let mut system = fixture.boot("replace-sqrt-bad");
        call_sqrt(&mut system, bad);
        assert!(system.native_pending.is_none());
        assert_eq!(system.native_report(), (0, 1));
    }

    #[test]
    fn replaced_update_buffer_closes_inconclusive() {
        let fixture = DiscFixture::new();
        let mut system = fixture.boot("replace-reverb");
        let at = system.addrs.update_buffer;
        system.set_native_lockstep(true, 1);
        system.register_native(at, |_, g, _| g[3]);
        system.cpu.pc = at;
        system.cpu.gpr[1] = 0x8170_0000;
        system.cpu.lr = PARK;
        assert!(!system.before(at));
        assert!(system.native_pending.is_none());
        assert_eq!(system.native_inconclusive(), 1);
    }
}

mod si_snapshot {
    use super::*;

    const AT: u32 = 0x801B_A800;

    /// Reads SISR, writes it back (clearing the error bits), returns it.
    unsafe fn reads_sisr(rt: &mut (dyn GuestRuntime + 'static), _: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        let v = rt.memory().read_u32(0xCD00_6438).unwrap();
        rt.memory().write_u32(0xCD00_6438, v).unwrap();
        v
    }

    unsafe fn wrong(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], f: &[[f64; 2]; 32]) -> u32 {
        reads_sisr(rt, g, f) ^ 1
    }

    fn run(name: &str, body: NativeBody) -> System {
        let fixture = DiscFixture::new();
        let mut system = fixture.boot(name);
        system.set_native_lockstep(true, 1);
        system.register_native(AT, body);
        // lis r4,0xCD00 ; lwz r3,0x6438(r4) ; stw r3,0x6438(r4) ; blr
        for (i, w) in [0x3c80_cd00, 0x8064_6438, 0x9064_6438, 0x4e80_0020].into_iter().enumerate() {
            system.mem.write_u32(AT + 4 * i as u32, w).unwrap();
        }
        // Start a transfer on channel 0: TCINT|COMERR and SISR NOREP0 set.
        system.mem.write_u32(0xCD00_6434, 1).unwrap();
        assert_ne!(system.mem.read_u32(0xCD00_6438).unwrap(), 0);
        system.cpu.pc = AT;
        system.cpu.gpr[1] = 0x8170_0000;
        system.cpu.lr = PARK;
        system.run_slice(5, |_, _, _| true).unwrap();
        system
    }

    #[test]
    fn complete_transfer_checks_against_the_entry_sisr() {
        let system = run("si-snapshot-good", reads_sisr);
        assert_eq!(system.native_report(), (1, 0));
        assert_eq!(system.native_inconclusive(), 0);
    }

    #[test]
    fn complete_transfer_mutation_still_fails() {
        let system = run("si-snapshot-bad", wrong);
        assert_eq!(system.native_report(), (0, 1));
    }
}

#[test]
fn direct_ptmf_scall_matches_powerpc_and_chains_native_target() {
    let fixture = DiscFixture::new();
    let mut s = direct(&fixture, "direct-ptmf", |_, g, _| g[3].wrapping_add(0x55));
    s.cpu.msr = guest_cpu::MSR_FP;
    s.set_native_direct_nest(true);
    s.direct.integer_leaves = true;
    s.cpu.gpr[3] = 1;
    s.record_link(HEADER);
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    for (i, &w) in PTMF_SCALL_CODE.iter().enumerate() {
        s.mem.write_u32(PTMF_SCALL + 4 * i as u32, w).unwrap();
    }

    const OBJ: u32 = STATE + 0x200;
    const DESC: u32 = STATE + 0x300;
    const VTABLE: u32 = STATE + 0x400;
    const TARGET: u32 = BODY;
    s.mem.write_u32(OBJ + 0x10, VTABLE).unwrap();
    s.mem.write_u32(VTABLE + 0x0c, TARGET | 2).unwrap();

    // 1. Direct PTMF (vtable_index = -1, 8 cycles) and virtual PTMF (vtable_index = 0 and 12, 10 cycles).
    for (delta, index, raw_target, cycles) in [
        (4i32, -1i32, TARGET | 1, 8u64),
        (0i32, 0i32, 0x10u32, 10u64),
        (8i32, 12i32, 0x08u32, 10u64),
    ] {
        if index == 0 {
            s.mem.write_u32(VTABLE, TARGET).unwrap();
        }
        s.mem.write_u32(DESC, delta as u32).unwrap();
        s.mem.write_u32(DESC + 4, index as u32).unwrap();
        s.mem.write_u32(DESC + 8, raw_target).unwrap();

        s.cpu.pc = PTMF_SCALL;
        s.cpu.lr = PARK;
        s.cpu.gpr[3] = OBJ;
        s.cpu.gpr[12] = DESC;
        s.cpu.cr = 0x0123_4567;
        s.cpu.xer = guest_cpu::XER_SO;

        let mut ppc = s.cpu.clone();
        for _ in 0..cycles {
            ppc.step(&mut s.mem).unwrap();
        }
        assert_eq!(ppc.pc, TARGET);
        let resolved = s.try_direct_ptmf(true).expect("PTMF should resolve");
        assert_eq!(resolved, TARGET);
        assert!(same_cpu_state(&mut ppc, &mut s.cpu));
    }

    // 2. Patched thunk declines without mutating CPU state.
    s.mem.write_u32(PTMF_SCALL + 4, 0x6000_0000).unwrap();
    s.cpu.pc = PTMF_SCALL;
    s.cpu.gpr[3] = OBJ;
    s.cpu.gpr[12] = DESC;
    let mut snap = s.cpu.clone();
    assert!(s.try_direct_ptmf(true).is_none());
    assert!(same_cpu_state(&mut snap, &mut s.cpu));

    // 3. Restored thunk in `before()` chains immediately into the registered target body.
    s.mem.write_u32(PTMF_SCALL + 4, PTMF_SCALL_CODE[1]).unwrap();
    s.mem.write_u32(DESC, 0).unwrap();
    s.mem.write_u32(DESC + 4, (-1i32) as u32).unwrap();
    s.mem.write_u32(DESC + 8, TARGET).unwrap();
    s.cpu.pc = PTMF_SCALL;
    s.cpu.lr = PARK;
    s.cpu.gpr[3] = OBJ;
    s.cpu.gpr[12] = DESC;
    assert!(!s.before(PTMF_SCALL));
    assert_eq!(s.cpu.pc, PARK);
    assert_eq!(s.cpu.gpr[3], OBJ.wrapping_add(0x55));
}
