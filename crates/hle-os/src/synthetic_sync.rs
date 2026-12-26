//! Compare the checked live paths with single-stepped E1 instructions.
use super::*;
use crate::integer_sync::{AX_SERVICE, CODE, GKI_DISABLE, GKI_ENABLE, LOCK, UNLOCK};
use crate::threads::{FPU_OWNER, INSTALL_CONTEXT};

const DEPTH: u32 = 0x803a_52c8;
const THREAD: u32 = STATE + 0x1000;
const MUTEX: u32 = STATE + 0x1400;
const HINT: u32 = STATE + 0x1500;
const SP: u32 = STATE + 0x100;

fn nested(fixture: &DiscFixture, name: &str) -> System {
    let mut system = direct(fixture, name, unexpected_mask_adapter);
    system.cpu.gpr[3] = 1;
    system.record_link(HEADER);
    system.set_native_direct_nest(true);
    system.direct.integer_leaves = true;
    system.in_native = true;
    system.direct.thread = THREAD;
    system.mem.write_u32(CURRENT_THREAD, THREAD).unwrap();
    system.mem.ram_mut(STATE, 0x1600).unwrap().fill(0);
    system.mem.write_u16(THREAD + 0x2c8, 2).unwrap();
    system.mem.write_u32(THREAD + 0x2d0, 12).unwrap();
    system.mem.write_u32(THREAD + 0x2d4, 12).unwrap();
    system.mem.ram_mut(DEPTH, 0x58).unwrap().fill(0);
    for &(pc, words) in CODE {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(pc + i as u32 * 4, word).unwrap();
        }
    }
    for pc in [
        GKI_DISABLE,
        GKI_ENABLE,
        LOCK,
        UNLOCK,
        AX_SERVICE,
        INSTALL_CONTEXT,
    ] {
        system.register_native_void(pc, unexpected_mask_adapter);
    }
    system.cpu.gpr.fill(0xdead_beef);
    system.cpu.gpr[1] = SP;
    system.cpu.gpr[3] = MUTEX;
    system.cpu.gpr[13] = HINT + 0x4f7c;
    system.cpu.gpr[28..].copy_from_slice(&[28, 29, 30, 31]);
    system.cpu.lr = PARK | 3;
    system.cpu.msr = 0x1030;
    system.cpu.fpr[1] = [12.5, -7.25];
    system.cpu.cr = 0x8675_4321;
    system.cpu.xer = guest_cpu::XER_SO | guest_cpu::XER_OV;
    system.slices.borrow_mut().end = system.cpu.cycles + SLICE;
    system
}

fn snapshot(mem: &Mem) -> Vec<u8> {
    [
        mem.ram(STATE, 0x1600).unwrap(),
        mem.ram(DEPTH, 0x58).unwrap(),
        mem.ram(0x8000_00c0, 0x1c).unwrap(),
    ]
    .concat()
}

fn decline(system: &mut System, pc: u32) {
    system.cpu.pc = pc;
    let mut before = system.cpu.clone();
    let ram = snapshot(&system.mem);
    let counters = (system.direct.calls, system.steps, system.cpu.calls);
    assert!(!system.run_native(pc), "{pc:x}");
    assert!(same_cpu_state(&mut before, &mut system.cpu));
    assert_eq!(ram, snapshot(&system.mem));
    assert_eq!(
        counters,
        (system.direct.calls, system.steps, system.cpu.calls)
    );
}

fn compare(system: &mut System, pc: u32, cycles: u64) {
    system.cpu.pc = pc;
    system.cpu.gpr[3] = MUTEX;
    system.mem.ram_mut(SP - 48, 56).unwrap().fill(0xa5);
    let ram = snapshot(&system.mem);
    let mut original = system.cpu.clone();
    for _ in 0..cycles {
        original.step(&mut system.mem).unwrap();
    }
    assert_eq!(original.pc, PARK);
    let expected = snapshot(&system.mem);
    system
        .mem
        .ram_mut(STATE, 0x1600)
        .unwrap()
        .copy_from_slice(&ram[..0x1600]);
    system
        .mem
        .ram_mut(DEPTH, 0x58)
        .unwrap()
        .copy_from_slice(&ram[0x1600..0x1658]);
    system
        .mem
        .ram_mut(0x8000_00c0, 0x1c)
        .unwrap()
        .copy_from_slice(&ram[0x1658..]);
    system.slices.borrow_mut().end = original.cycles;
    decline(system, pc);
    system.slices.borrow_mut().end += 1;
    let calls = system.direct.calls;
    assert!(system.run_native(pc), "{pc:x}");
    assert_eq!(system.direct.calls, calls + 1);
    assert_eq!(system.cpu.calls, original.calls);
    assert!(same_cpu_state(&mut original, &mut system.cpu), "{pc:x}");
    assert_eq!(expected, snapshot(&system.mem));
}

#[test]
fn ax_service_clean_voice_matches_ppc_and_declines_dirty_or_invalid_inputs() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "ax-service");
    const VOICE: u32 = MUTEX;
    const TABLE_PTR: u32 = STATE + 0x200;
    const TABLE: u32 = STATE + 0x400;
    const COUNT: u32 = TABLE_PTR + 0x10;
    s.cpu.gpr[13] = TABLE_PTR + 0x5078;
    s.mem.write_u32(TABLE_PTR, TABLE).unwrap();
    s.mem.write_u32(COUNT, u32::MAX).unwrap();
    s.mem.write_u32(VOICE + 0x18, 2).unwrap();
    s.mem.ram_mut(VOICE + 0x28, 0x80).unwrap().fill(0xee);
    for (offset, value) in [
        (0x10, 0x1234),
        (0x6a, 0x5678),
        (0x7a, 0x9abc),
        (0x7c, 0xdef0),
    ] {
        s.mem.write_u16(TABLE + 2 * 0x140 + offset, value).unwrap();
    }
    compare(&mut s, AX_SERVICE, 36);
    assert_eq!(s.mem.read_u32(COUNT), Ok(0));
    assert_eq!(s.mem.read_u32(VOICE + 0xa2), Ok(0x9abc_def0));
    s.slices.borrow_mut().end += SLICE;
    for (addr, bad) in [
        (VOICE + 0x1c, 1),
        (VOICE + 0x1c, 0x8000_0000),
        (VOICE + 0x18, u32::MAX),
        (TABLE_PTR, 0xcc00_0000),
        (TABLE_PTR, (VOICE ^ 0x4000_0000) - 2 * 0x140),
        (AX_SERVICE + 0x48, 0x6000_0000),
        (0x801a_2b0c, 0x6000_0000),
    ] {
        let saved = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, AX_SERVICE);
        s.mem.write_u32(addr, saved).unwrap();
    }
    for (reg, bad) in [(1, VOICE + 0x20), (3, 0x817f_fff0), (13, 4)] {
        let saved = s.cpu.gpr[reg];
        s.cpu.gpr[reg] = bad;
        decline(&mut s, AX_SERVICE);
        s.cpu.gpr[reg] = saved;
    }
}

#[test]
fn direct_context_install_matches_ppc_for_raw_owner_and_rejects_changed_code() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "install-context");
    const CONTEXT: u32 = MUTEX;
    for owner in [CONTEXT, CONTEXT ^ 0x4000_0000, 0] {
        s.mem.write_u32(FPU_OWNER, owner).unwrap();
        s.mem.write_u32(0x8000_00d4, 0x5555_5555).unwrap();
        s.mem.write_u32(0x8000_00c0, 0xaaaa_aaaa).unwrap();
        s.mem
            .write_u32(
                CONTEXT + 0x19c,
                if owner == CONTEXT { 0x9032 } else { 0xb032 },
            )
            .unwrap();
        s.cpu.msr = 0x1030;
        compare(
            &mut s,
            INSTALL_CONTEXT,
            if owner == CONTEXT { 14 } else { 16 },
        );
    }
    s.slices.borrow_mut().end += SLICE;
    for offset in [4, 12, 0x18, 0x50, 0x54] {
        let saved = s.mem.read_u32(INSTALL_CONTEXT + offset).unwrap();
        s.mem
            .write_u32(INSTALL_CONTEXT + offset, 0x6000_0000)
            .unwrap();
        decline(&mut s, INSTALL_CONTEXT);
        s.mem.write_u32(INSTALL_CONTEXT + offset, saved).unwrap();
    }
    for bad in [0, 0x8000_00c0, CONTEXT + 1, 0x817f_ff00, 0xcc00_0000] {
        s.cpu.gpr[3] = bad;
        decline(&mut s, INSTALL_CONTEXT);
    }
}

#[test]
fn gki_matches_ppc_for_nested_push_and_zero_mask_pop() {
    let fixture = DiscFixture::new();
    let mut system = nested(&fixture, "gki");
    for depth in [0, 1, 19] {
        system.mem.write_u8(DEPTH, depth).unwrap();
        system
            .mem
            .write_u32(DEPTH + 4 + u32::from(depth) * 4, 7)
            .unwrap();
        compare(&mut system, GKI_DISABLE, 22);
        compare(&mut system, GKI_ENABLE, 16);
    }
}

#[test]
fn gki_rejects_invalid_depth_mask_frame_and_code_without_writes() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gki-fallback");
    decline(&mut s, GKI_ENABLE);
    for depth in [20, 255] {
        s.mem.write_u8(DEPTH, depth).unwrap();
        decline(&mut s, GKI_DISABLE);
    }
    decline(&mut s, GKI_ENABLE);
    s.mem.write_u8(DEPTH, 1).unwrap();
    s.mem.write_u32(DEPTH + 4, 1).unwrap();
    decline(&mut s, GKI_ENABLE);
    for sp in [4, SP + 1, (DEPTH | 0x4000_0000) + 16] {
        s.cpu.gpr[1] = sp;
        decline(&mut s, GKI_DISABLE);
    }
    s.cpu.gpr[1] = SP;
    s.mem.write_u32(DEPTH + 4, 0).unwrap();
    for (pc, at) in [(GKI_DISABLE, GKI_DISABLE + 12), (GKI_ENABLE, 0x801b_1194)] {
        s.mem.write_u32(at, 0x6000_0000).unwrap();
        decline(&mut s, pc);
    }
}

#[test]
fn mutex_matches_ppc_for_first_recursive_and_linked_ownership() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "mutex");
    compare(&mut s, LOCK, 55);
    compare(&mut s, LOCK, 47);
    compare(&mut s, UNLOCK, 42);
    compare(&mut s, UNLOCK, 99);
    let other = MUTEX + 0x20;
    for offset in [0x2f4, 0x2f8] {
        s.mem.write_u32(THREAD + offset, other).unwrap();
    }
    s.mem.write_u32(other + 8, THREAD).unwrap();
    s.mem.write_u32(other + 12, 1).unwrap();
    compare(&mut s, LOCK, 54);
    compare(&mut s, UNLOCK, 98);
}

#[test]
fn mutex_declines_contention_inheritance_bad_lists_and_scheduler_work() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "mutex-fallback");
    decline(&mut s, UNLOCK);
    compare(&mut s, LOCK, 55);
    s.cpu.gpr[3] = MUTEX;
    s.slices.borrow_mut().end += SLICE;
    for (addr, bad) in [
        (MUTEX + 8, THREAD + 0x800),
        (MUTEX + 12, 0),
        (THREAD + 0x2d0, 11),
        (THREAD + 0x2f8, 0),
        (MUTEX, THREAD + 0x800),
        (MUTEX + 4, THREAD + 0x800),
        (MUTEX + 16, MUTEX),
        (0x801b_4b34, 0),
    ] {
        let saved = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, LOCK);
        decline(&mut s, UNLOCK);
        s.mem.write_u32(addr, saved).unwrap();
    }
    s.mem.write_u32(MUTEX + 12, i32::MAX as u32).unwrap();
    decline(&mut s, LOCK);
    s.mem.write_u32(MUTEX + 12, 1).unwrap();
    s.mem.write_u32(HINT, 1).unwrap();
    decline(&mut s, UNLOCK);
    s.mem.write_u32(HINT, 0).unwrap();
    s.mem.write_u32(0x801b_5e4c, 0).unwrap();
    decline(&mut s, UNLOCK);
}

#[test]
fn checked_sync_requires_nested_e1_integer_mode_and_unobserved_code() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "sync-gates");
    for pc in [GKI_DISABLE, LOCK, AX_SERVICE, INSTALL_CONTEXT] {
        s.in_native = false;
        decline(&mut s, pc);
        s.in_native = true;
        s.direct.integer_leaves = false;
        decline(&mut s, pc);
        s.direct.integer_leaves = true;
        s.version = Version::E2;
        decline(&mut s, pc);
        s.version = Version::E1;
        s.gx_trace_sites = vec![pc + 4];
        decline(&mut s, pc);
        s.gx_trace_sites.clear();
        for flag in [guest_cpu::MSR_FP, MSR_EE, guest_cpu::MSR_FP_FORCE] {
            s.cpu.msr |= flag;
            assert!(s.try_direct_sync(pc).is_none());
            s.cpu.msr &= !flag;
        }
    }
}
