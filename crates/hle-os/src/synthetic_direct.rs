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
    system.set_native_direct_nest(true);
    system.register_native(INNER, inner);
    system.mem.write_u32(INNER, 0x3863_0001).unwrap(); // addi r3,r3,1
    system.mem.write_u32(INNER + 4, 0x4e80_0020).unwrap(); // blr
    enter(&mut system, 7);
    assert_eq!(system.cpu.gpr[3], 107 + 8);
    assert_eq!(system.native_direct_report(), Some(([2, 2, 1, 0], Vec::new())));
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
