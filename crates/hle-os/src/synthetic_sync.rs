//! Compare the checked live paths with single-stepped E1 instructions.
use super::*;
use crate::integer_sync::{AX_AUX_A, AX_AUX_B, AX_AUX_C, DVD_FIRST, DVD_POP, DVD_UNLINK, WUD_BUSY};
use crate::integer_sync::{AX_CALLBACK, SC_STATUS, SPEAKER_EXEC, SPEAKER_UPDATE};
use crate::integer_sync::{
    AX_SERVICE, AX_SHORT, CANCEL, CODE, DEQUEUE, END_PAD, ENQUEUE, FREEBUF, GETBUF, GETPOOLBUF,
    GKI_DISABLE, GKI_ENABLE, GKI_SEND, LOCK, READ_MBOX, RECEIVE, SEND, SEND_EVENT, TRY_LOCK,
    TV_FORMAT, UNLOCK, WAKE_THREAD, WPAD_INIT,
};
use crate::integer_sync::{AX_VOICE, DVD_WORK, GX_THREAD, OS_GET_TIME};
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
    system.mem.ram_mut(READY, GKI_SIZE).unwrap().fill(0);
    for &(pc, words) in CODE {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(pc + i as u32 * 4, word).unwrap();
        }
    }
    for pc in [
        GKI_DISABLE,
        GKI_ENABLE,
        GKI_SEND,
        CANCEL,
        END_PAD,
        WPAD_INIT,
        ENQUEUE,
        WAKE_THREAD,
        FREEBUF,
        LOCK,
        UNLOCK,
        AX_SERVICE,
        INSTALL_CONTEXT,
        integer_sync::USB_LOG,
    ] {
        system.register_native_void(pc, unexpected_mask_adapter);
    }
    for pc in [
        SEND, SEND_EVENT, READ_MBOX, GETBUF, GETPOOLBUF, DEQUEUE, TRY_LOCK, TV_FORMAT,
    ] {
        system.register_native(pc, unexpected_mask_adapter);
    }
    system.register_native_pair(OS_GET_TIME, unexpected_mask_adapter);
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
        mem.ram(READY, GKI_SIZE).unwrap(),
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
    compare_arg(system, pc, MUTEX, cycles);
}

fn compare_arg(system: &mut System, pc: u32, arg: u32, cycles: u64) {
    system.cpu.pc = pc;
    system.cpu.gpr[3] = arg;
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
        .copy_from_slice(&ram[0x1658..0x1674]);
    system
        .mem
        .ram_mut(READY, GKI_SIZE)
        .unwrap()
        .copy_from_slice(&ram[0x1674..]);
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

const QUEUE: u32 = MUTEX;
const RING: u32 = STATE + 0x600;
const OUTPUT: u32 = STATE + 0x700;
const MBOX: u32 = 0x803c_dbc8;
const READY: u32 = MBOX - 0x100;
const POOL: u32 = 0x803c_dcc8;
const BLOCK: u32 = STATE + 0x800;
const POOL_MASK: u32 = 0x803c_dd98;
const GKI_SIZE: usize = (POOL_MASK + 12 - READY) as usize;

fn free_pool(s: &mut System, next: u32, peak: u16) {
    s.mem.write_u32(POOL, BLOCK).unwrap();
    s.mem
        .write_u32(POOL + 4, if next == 0 { BLOCK } else { next })
        .unwrap();
    s.mem.write_u16(POOL + 8, 32).unwrap();
    s.mem
        .write_u16(POOL + 10, if next == 0 { 1 } else { 2 })
        .unwrap();
    s.mem.write_u16(POOL + 12, 0).unwrap();
    s.mem.write_u16(POOL + 14, peak).unwrap();
    s.mem.write_u32(BLOCK, next).unwrap();
    s.mem.write_u32(BLOCK + 4, 0x02f0_00aa).unwrap();
    s.mem.write_u32(BLOCK + 40, 0xddba_ddba).unwrap();
    s.mem.write_u8(POOL_MASK + 2, 2).unwrap();
    s.mem.write_u8(POOL_MASK + 11, 1).unwrap();
}

#[test]
fn gki_allocations_match_ppc_for_pool_scans_peak_and_last_block() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gki-alloc");
    s.mem.write_u8(DEPTH, 19).unwrap();
    for (pc, arg, base) in [(GETBUF, 32, 120), (GETPOOLBUF, 2, 87)] {
        for next in [0, BLOCK + 0x80] {
            for peak in [0, 1] {
                free_pool(&mut s, next, peak);
                let cost = base + 2 * u64::from(next == 0) + 2 * u64::from(peak == 0);
                compare_arg(&mut s, pc, arg, cost);
                assert_eq!(s.cpu.gpr[3], BLOCK + 8);
                assert_eq!(s.mem.read_u32(BLOCK + 4), Ok(0x0202_0100));
            }
        }
    }
    // Size miss, restricted, full, then available. The first scan stops
    // before checking the restriction mask.
    free_pool(&mut s, 0, 0);
    s.mem.write_u16(POOL_MASK, 1 << 1).unwrap();
    s.mem.write_u16(POOL_MASK + 2, 0x0001).unwrap();
    s.mem.write_u16(POOL_MASK + 4, 0x0302).unwrap();
    s.mem.write_u8(POOL_MASK + 11, 4).unwrap();
    s.mem.write_u16(POOL - 32 + 8, 8).unwrap();
    s.mem.write_u16(POOL - 16 + 8, 16).unwrap();
    s.mem.write_u16(POOL + 16 + 8, 24).unwrap();
    s.mem.write_u16(POOL + 16 + 10, 1).unwrap();
    s.mem.write_u16(POOL + 16 + 12, 1).unwrap();
    compare_arg(&mut s, GETBUF, 16, 120 + 14 + 12 + 18 + 4);
}

#[test]
fn gki_allocation_declines_exhaustion_bad_metadata_aliases_and_changed_code() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gki-alloc-fallback");
    free_pool(&mut s, 0, 0);
    for (pc, arg) in [(GETBUF, 0), (GETBUF, 33), (GETPOOLBUF, 9)] {
        s.cpu.gpr[3] = arg;
        decline(&mut s, pc);
    }
    for (pc, arg) in [(GETBUF, 16), (GETPOOLBUF, 2)] {
        s.cpu.gpr[3] = arg;
        for (at, value) in [
            (POOL, 0),
            (POOL, SP - 16),
            (POOL + 4, 0),
            (POOL + 12, 1 << 16),
            (BLOCK, BLOCK ^ 0x4000_0000),
            (BLOCK + 4, 0x02f0_0100),
            (BLOCK + 40, 0),
            (pc + 4, 0x6000_0000),
            (0x801f_8720, 0x3860_0001),
        ] {
            let saved = s.mem.read_u32(at).unwrap();
            s.mem.write_u32(at, value).unwrap();
            decline(&mut s, pc);
            s.mem.write_u32(at, saved).unwrap();
        }
    }
    s.cpu.gpr[3] = 16;
    for (at, value) in [(POOL_MASK + 11, 10), (POOL_MASK + 2, 9), (POOL_MASK + 1, 4)] {
        let saved = s.mem.ram(at, 1).unwrap()[0];
        s.mem.write_u8(at, value).unwrap();
        decline(&mut s, GETBUF);
        s.mem.write_u8(at, saved).unwrap();
    }
}

#[test]
fn gki_queue_matches_ppc_for_empty_append_link_and_drain() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gki-queue");
    s.mem.write_u16(POOL + 8, 32).unwrap();
    compare(&mut s, DEQUEUE, 59);
    for (i, cycles) in [95, 97, 97].into_iter().enumerate() {
        let block = BLOCK + i as u32 * 0x80;
        s.mem.write_u32(block + 4, 0x0202_0100).unwrap();
        s.mem.write_u32(block + 40, 0xddba_ddba).unwrap();
        s.cpu.gpr[4] = block + 8;
        compare(&mut s, ENQUEUE, cycles);
    }
    for i in 0..3 {
        compare(&mut s, DEQUEUE, 72);
        assert_eq!(s.cpu.gpr[3], BLOCK + 8 + i * 0x80);
    }
    compare(&mut s, DEQUEUE, 59);
    assert_eq!(s.cpu.gpr[3], 0);
}

#[test]
fn gki_queue_declines_malformed_links_bad_buffer_and_patched_helpers() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gki-queue-fallback");
    s.mem.write_u16(POOL + 8, 32).unwrap();
    s.mem.write_u32(BLOCK + 4, 0x0202_0100).unwrap();
    s.cpu.gpr[4] = BLOCK + 8;
    decline(&mut s, ENQUEUE);
    s.mem.write_u32(BLOCK + 40, 0xddba_ddba).unwrap();
    for pc in [ENQUEUE, DEQUEUE] {
        for bad in [QUEUE + 1, SP - 16, 0xcc00_0000] {
            s.cpu.gpr[3] = bad;
            decline(&mut s, pc);
        }
        s.cpu.gpr[3] = QUEUE;
        for (at, bad) in [
            (QUEUE, BLOCK + 8),
            (QUEUE + 4, BLOCK + 8),
            (QUEUE + 8, 0xffff_0000),
            (pc, 0),
            (GKI_DISABLE, 0),
        ] {
            let saved = s.mem.read_u32(at).unwrap();
            s.mem.write_u32(at, bad).unwrap();
            decline(&mut s, pc);
            s.mem.write_u32(at, saved).unwrap();
        }
    }
    s.mem.write_u32(QUEUE, BLOCK + 8).unwrap();
    s.mem.write_u32(QUEUE + 4, BLOCK + 8).unwrap();
    s.mem.write_u16(QUEUE + 8, 1).unwrap();
    s.mem.write_u8(BLOCK + 6, 2).unwrap();
    s.mem.write_u32(BLOCK, BLOCK).unwrap();
    decline(&mut s, DEQUEUE);
}

#[test]
fn cancel_alarm_matches_inactive_ppc_and_declines_active_or_patched() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "inactive-cancel");
    compare(&mut s, CANCEL, 33);
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = MUTEX;
    s.mem.write_u32(MUTEX, THREAD).unwrap();
    decline(&mut s, CANCEL);
    s.mem.write_u32(MUTEX, 0).unwrap();
    s.mem.write_u32(0x801a_b73c, 0).unwrap();
    decline(&mut s, CANCEL);
}

#[test]
fn empty_wake_matches_ppc_but_waiters_and_rescheduling_decline() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "empty-wake");
    for ee in [0, MSR_EE] {
        s.cpu.msr = 0x1030 | ee;
        compare(&mut s, WAKE_THREAD, if ee == 0 { 39 } else { 40 });
        s.slices.borrow_mut().end += SLICE;
        s.cpu.gpr[3] = QUEUE;
        for at in [QUEUE, HINT] {
            s.mem.write_u32(at, THREAD).unwrap();
            decline(&mut s, WAKE_THREAD);
            s.mem.write_u32(at, 0).unwrap();
        }
    }
    for bad in [0, QUEUE + 1, SP ^ 0x4000_0000, 0xcc00_0000] {
        s.cpu.gpr[3] = bad;
        decline(&mut s, WAKE_THREAD);
    }
    s.cpu.gpr[3] = QUEUE;
    s.mem.write_u32(0x801b_5e4c, 0x6000_0000).unwrap();
    decline(&mut s, WAKE_THREAD);
}

#[test]
fn bta_send_tail_matches_ppc_and_declines_before_masking() {
    use crate::integer_sync::BTA_SEND;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "bta-send");
    s.register_native_void(BTA_SEND, unexpected_mask_adapter);
    let slot = s.cpu.gpr[13] - 0x5d80;
    let config = STATE + 0x900;
    s.mem.write_u32(slot, config).unwrap();
    s.mem.write_u8(config + 2, 3).unwrap();
    s.mem.write_u8(0x803d_1755, 2).unwrap();
    s.mem.write_u8(READY + 2, 1).unwrap();
    s.mem.write_u16(POOL + 8, 0x20).unwrap();
    s.mem.write_u32(BLOCK + 0x28, 0xddba_ddba).unwrap();
    for (head, cycles) in [(0, 179), (BLOCK + 0x80, 181)] {
        s.mem.write_u32(MBOX + 12, head).unwrap();
        s.mem.write_u32(MBOX + 0x8c, BLOCK + 0x80).unwrap();
        s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
        compare_arg(&mut s, BTA_SEND, BLOCK + 8, cycles);
    }
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = BLOCK + 8;
    s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
    s.mem.write_u32(MBOX + 12, 0).unwrap();
    for (addr, bad) in [
        (slot, 0),
        (slot, 0xcc00_0000),
        (config, 0x400),
        (BTA_SEND + 24, 0),
        (GKI_SEND, 0),
    ] {
        let saved = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, BTA_SEND);
        s.mem.write_u32(addr, saved).unwrap();
    }
}

#[test]
fn gki_send_matches_ppc_for_stale_tail_append_and_pending_events() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gki-send");
    s.mem.write_u8(READY + 2, 1).unwrap();
    s.mem.write_u16(POOL + 8, 0x20).unwrap();
    s.mem.write_u8(DEPTH, 19).unwrap();
    for (head, cycles) in [(0, 172), (BLOCK + 0x80, 174)] {
        s.cpu.gpr[4..6].copy_from_slice(&[3, BLOCK + 8]);
        s.mem.write_u16(READY + 12, 0x5010).unwrap();
        s.mem.write_u32(MBOX + 12, head).unwrap();
        s.mem.write_u32(MBOX + 0x8c, BLOCK + 0x80).unwrap();
        s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
        s.mem.write_u32(BLOCK + 0x28, 0xddba_ddba).unwrap();
        compare_arg(&mut s, GKI_SEND, 2, cycles);
        assert_eq!(s.mem.read_u16(READY + 12), Ok(0x5018));
    }
    s.slices.borrow_mut().end += SLICE;
    s.mem.write_u32(MBOX + 12, 0).unwrap();
    s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
    s.cpu.gpr[3..6].copy_from_slice(&[2, 3, BLOCK + 8]);
    for (reg, bad) in [(3, 8), (4, 4), (5, BLOCK + 9)] {
        let saved = s.cpu.gpr[reg];
        s.cpu.gpr[reg] = bad;
        decline(&mut s, GKI_SEND);
        s.cpu.gpr[reg] = saved;
    }
    for (addr, bad) in [
        (READY, 0),
        (DEPTH, 20 << 24),
        (BLOCK + 4, 0x0203_0200),
        (BLOCK + 0x28, 0),
        (MBOX + 12, BLOCK),
        (0x801f_86d8, 0x6000_0000),
    ] {
        let saved = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, GKI_SEND);
        s.mem.write_u32(addr, saved).unwrap();
    }
}

#[test]
fn ax_short_copies_match_ppc_in_both_directions_and_reject_aliases() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "ax-short");
    for (pc, words) in AX_SHORT.iter().copied().chain(
        crate::integer_copy::INTEGER_CODE
            .iter()
            .map(|&(off, words)| (crate::MEMCPY.0 + off as u32, words)),
    ) {
        for (i, &word) in words.iter().enumerate() {
            s.mem.write_u32(pc + i as u32 * 4, word).unwrap();
        }
    }
    const PTR: u32 = STATE + 0x200;
    s.cpu.gpr[13] = PTR + 0x5078;
    let voice = STATE + 0x800;
    for (flag, forward, backward) in [
        (0x10, 106, 53),
        (0x80, 67, 60),
        (0x0200_0000, 91, 84),
        (0x0400_0000, 63, 62),
        (0x0800_0000, 45, 44),
    ] {
        s.mem.write_u32(voice + 0x1c, flag).unwrap();
        for (table, cost) in [(STATE + 0x400, forward), (STATE + 0xc00, backward)] {
            s.mem.write_u32(PTR, table).unwrap();
            s.mem.ram_mut(table, 0x140).unwrap().fill(0xa5);
            for (i, b) in s
                .mem
                .ram_mut(voice + 0x28, 0x140)
                .unwrap()
                .iter_mut()
                .enumerate()
            {
                *b = i as u8;
            }
            compare_arg(&mut s, AX_SERVICE, voice, 95 + cost);
        }
    }
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = voice;
    for (addr, bad) in [
        (voice + 0x1c, 0x90),
        (PTR, voice ^ 0x4000_0000),
        (PTR, STATE + 0x402),
        (0x801a_2a44, 0x6000_0000),
        (crate::MEMCPY.0, 0x6000_0000),
    ] {
        let saved = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, AX_SERVICE);
        s.mem.write_u32(addr, saved).unwrap();
    }
}

fn ring(s: &mut System, used: u32) {
    for (i, word) in [0, 0, 0, 0, RING, 3, 2, used].into_iter().enumerate() {
        s.mem.write_u32(QUEUE + i as u32 * 4, word).unwrap();
    }
    s.mem.write_u32(RING + 8, 0x1122_3344).unwrap();
    s.cpu.gpr[3..6].copy_from_slice(&[QUEUE, OUTPUT, 1]);
}

#[test]
fn ready_messages_match_ppc_including_wake_frames_and_wraparound() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "messages");
    for ee in [0, MSR_EE] {
        for flags in [0, 1, 0xffff_ffff] {
            for (pc, arg, cycles) in [
                (SEND, 0xabcdef12, 93),
                (RECEIVE, OUTPUT, 98),
                (RECEIVE, 0, 93),
            ] {
                ring(&mut s, 1);
                s.cpu.gpr[4] = arg;
                s.cpu.gpr[5] = flags;
                s.cpu.msr = 0x1030 | ee;
                compare(&mut s, pc, cycles + u64::from(ee != 0));
            }
        }
    }
}

#[test]
fn nested_receive_needs_no_sleeping_adapter() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "receive-no-adapter");
    ring(&mut s, 1);
    assert!(s.native_body(RECEIVE).is_none());
    let result = s
        .call_in_place(RECEIVE, &[QUEUE, OUTPUT, 1], &[], SP)
        .unwrap();
    assert_eq!(result.r3, 1);
    assert_eq!(s.direct.calls, 1);
    assert_eq!(s.mem.read_u32(OUTPUT), Ok(0x1122_3344));
    assert_eq!(s.mem.read_u32(QUEUE + 0x1c), Ok(0));
}

#[test]
fn messages_decline_sleep_wake_reschedule_and_invalid_ram_before_stores() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "message-fallback");
    for (pc, blocked, wake) in [(SEND, 3, QUEUE + 8), (RECEIVE, 0, QUEUE)] {
        ring(&mut s, blocked);
        decline(&mut s, pc);
        s.cpu.gpr[5] = 0;
        decline(&mut s, pc);
        ring(&mut s, 1);
        for (addr, bad) in [
            (wake, THREAD),
            (wake + 4, THREAD),
            (HINT, 1),
            (QUEUE + 0x18, 3),
            (QUEUE + 0x10, SP - 16),
            (QUEUE + 0x10, 0x817f_fffc),
            (pc + 4, 0),
            (0x801b_5e4c, 0),
            (0x801b_1194, 0),
        ] {
            let saved = s.mem.read_u32(addr).unwrap();
            s.mem.write_u32(addr, bad).unwrap();
            decline(&mut s, pc);
            s.mem.write_u32(addr, saved).unwrap();
        }
    }
    for out in [QUEUE, RING ^ 0x4000_0000, SP - 48, 0xcc00_0000] {
        s.cpu.gpr[4] = out;
        decline(&mut s, RECEIVE);
    }
}

#[test]
fn mbox_matches_ppc_for_empty_last_and_linked_buffers() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "mbox");
    for (arg, head, next) in [(0, 0, 0), (1, BLOCK, 0), (3, BLOCK, BLOCK + 0x80)] {
        s.mem.write_u8(DEPTH, 2).unwrap();
        s.mem.write_u32(DEPTH + 12, 0x1234).unwrap();
        s.mem.write_u32(MBOX + 4 * arg, head).unwrap();
        s.mem.write_u32(BLOCK, next).unwrap();
        s.mem.write_u8(BLOCK + 6, 2).unwrap();
        compare_arg(&mut s, READ_MBOX, arg, if head == 0 { 75 } else { 82 });
    }
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = 4;
    decline(&mut s, READ_MBOX);
    s.cpu.gpr[3] = 0;
    for bad in [MBOX ^ 0x4000_0000, SP - 48, 0xcc00_0000] {
        s.mem.write_u32(MBOX, bad).unwrap();
        decline(&mut s, READ_MBOX);
    }
    s.mem.write_u32(MBOX, BLOCK).unwrap();
    s.mem.write_u32(0x801f_8720, 0x3860_0001).unwrap();
    decline(&mut s, READ_MBOX);
}

#[test]
fn freebuf_matches_ppc_and_rejects_corruption_and_logging_paths() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "freebuf");
    for tail in [0, BLOCK + 0x80] {
        for used in [0, 2] {
            s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
            s.mem.write_u32(BLOCK + 0x28, 0xddba_ddba).unwrap();
            s.mem.write_u32(POOL, tail).unwrap();
            s.mem.write_u32(POOL + 4, tail).unwrap();
            s.mem.write_u16(POOL + 8, 0x20).unwrap();
            s.mem.write_u16(POOL + 12, used).unwrap();
            s.mem.write_u32(BLOCK + 0x80, 0).unwrap();
            let cycles = 103 + u64::from(tail != 0) + 2 * u64::from(used != 0);
            compare_arg(&mut s, FREEBUF, BLOCK + 8, cycles);
        }
    }
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = BLOCK + 8;
    decline(&mut s, FREEBUF); // double free
    s.mem.write_u32(POOL, 0).unwrap();
    s.mem.write_u32(POOL + 4, 0).unwrap();
    s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
    for (addr, bad) in [
        (BLOCK + 4, 0x0903_0100),
        (BLOCK + 4, 0x0203_0200),
        (BLOCK + 0x28, 0),
        (DEPTH, 0xff00_0000),
        (GKI_DISABLE + 12, 0),
    ] {
        let saved = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, FREEBUF);
        s.mem.write_u32(addr, saved).unwrap();
    }
    for bad in [0, BLOCK + 9, 0xcc00_0008] {
        s.cpu.gpr[3] = bad;
        decline(&mut s, FREEBUF);
    }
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
fn vi_format_matches_ppc_for_all_targets_and_rejects_table_changes() {
    const MODE: u32 = STATE + 0x380;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "vi-format");
    s.cpu.gpr[13] = MODE + 0x4e50;
    for mode in (0..=9).chain([u32::MAX]) {
        let (cost, result) = match mode {
            0 | 3 | 6..=8 => (35, 0),
            1 | 4 => (34, 1),
            2 | 5 => (33, mode),
            _ => (27, mode),
        };
        s.mem.write_u32(MODE, mode).unwrap();
        s.cpu.ctr = 0x1234_5678;
        compare(&mut s, TV_FORMAT, cost);
        assert_eq!(s.cpu.gpr[3], result);
    }
    s.slices.borrow_mut().end += SLICE;
    s.mem.write_u32(MODE, 1).unwrap();
    for at in [TV_FORMAT + 0x34, 0x8034_057c, 0x801b_1140, 0x801b_1180] {
        let saved = s.mem.read_u32(at).unwrap();
        s.mem.write_u32(at, 0).unwrap();
        decline(&mut s, TV_FORMAT);
        s.mem.write_u32(at, saved).unwrap();
    }
    s.cpu.gpr[1] = MODE + 16;
    decline(&mut s, TV_FORMAT);
}

#[test]
fn repeat_wpad_init_matches_ppc_and_declines_first_initialization() {
    const FLAG: u32 = STATE + 0x300;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "wpad-repeat");
    s.cpu.gpr[13] = FLAG + 0x4c10;
    s.mem.write_u8(FLAG, 1).unwrap();
    s.mem.write_u32(FLAG + 0xc0, 0).unwrap();
    decline(&mut s, WPAD_INIT);
    s.mem.write_u32(FLAG + 0xc0, 3).unwrap();
    s.mem.write_u8(FLAG, 0).unwrap();
    decline(&mut s, WPAD_INIT);
    s.mem.write_u8(FLAG, 1).unwrap();
    for flags in [0, guest_cpu::MSR_FP | MSR_EE] {
        s.cpu.msr = 0x1030 | flags;
        s.mem.write_u32(FLAG + 0x10, 0xbad).unwrap();
        compare(&mut s, WPAD_INIT, 33);
        assert_eq!(s.mem.read_u32(FLAG + 0x10), Ok(1));
    }
    s.slices.borrow_mut().end += SLICE;
    for at in [WPAD_INIT + 0x20, 0x801f_31b0, 0x801f_3298] {
        let saved = s.mem.read_u32(at).unwrap();
        s.mem.write_u32(at, 0).unwrap();
        decline(&mut s, WPAD_INIT);
        s.mem.write_u32(at, saved).unwrap();
    }
    s.cpu.gpr[1] = FLAG + 0x20;
    decline(&mut s, WPAD_INIT);
}

#[test]
fn end_pad_matches_empty_manager_and_declines_callbacks_and_aliases() {
    const SLOT: u32 = STATE + 0x300;
    const MANAGER: u32 = STATE + 0x400;
    const TABLE: u32 = STATE + 0x500;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "empty-pad");
    s.cpu.gpr[13] = SLOT + 0x5220;
    s.mem.write_u32(SLOT, MANAGER).unwrap();
    s.mem.write_u32(MANAGER + 0x10, TABLE).unwrap();
    s.mem.write_u32(TABLE + 12, 0x802b_d970).unwrap();
    for flags in [0, guest_cpu::MSR_FP | MSR_EE] {
        s.cpu.msr = 0x1030 | flags;
        s.cpu.ctr = 0xdead_beef;
        compare(&mut s, END_PAD, 28);
        assert_eq!(s.cpu.ctr, 0x802b_d970);
    }
    s.slices.borrow_mut().end += SLICE;
    for (at, bad) in [
        (SLOT, 0),
        (SLOT, 0xcc00_0000),
        (MANAGER + 0x10, 0),
        (MANAGER + 0x18, 1),
        (MANAGER + 0x18, u32::MAX),
        (TABLE + 12, 0x802b_d974),
        (0x8016_f420, 0),
        (0x802b_db18, 0),
    ] {
        let saved = s.mem.read_u32(at).unwrap();
        s.mem.write_u32(at, bad).unwrap();
        decline(&mut s, END_PAD);
        s.mem.write_u32(at, saved).unwrap();
    }
    s.cpu.gpr[1] = (TABLE + 0x20) ^ 0x4000_0000;
    decline(&mut s, END_PAD);
}

#[test]
fn try_lock_matches_ppc_for_new_linked_recursive_and_busy_mutex() {
    const OTHER: u32 = STATE + 0x600;
    const BUSY: u32 = STATE + 0xa00;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "try-lock");
    for flags in [0, MSR_EE, guest_cpu::MSR_FP, guest_cpu::MSR_FP | MSR_EE] {
        let ee = u64::from(flags & MSR_EE != 0);
        s.cpu.msr = 0x1030 | flags;
        s.mem.ram_mut(MUTEX, 0x38).unwrap().fill(0);
        s.mem.write_u32(THREAD + 0x2f4, 0).unwrap();
        s.mem.write_u32(THREAD + 0x2f8, 0).unwrap();
        compare(&mut s, TRY_LOCK, 53 + ee);
        assert_eq!(s.cpu.gpr[3], 1);
        compare(&mut s, TRY_LOCK, 45 + ee);
        compare_arg(&mut s, TRY_LOCK, MUTEX + 0x20, 52 + ee);
        assert_eq!(s.mem.read_u32(MUTEX + 16), Ok(MUTEX + 0x20));
        s.mem.write_u16(OTHER + 0x2c8, 1).unwrap();
        s.mem.write_u32(OTHER + 0x2f4, BUSY).unwrap();
        s.mem.write_u32(OTHER + 0x2f8, BUSY).unwrap();
        s.mem.write_u32(BUSY + 8, OTHER).unwrap();
        s.mem.write_u32(BUSY + 12, 1).unwrap();
        compare_arg(&mut s, TRY_LOCK, BUSY, 41 + ee);
        assert_eq!(s.cpu.gpr[3], 0);
    }
}

#[test]
fn try_lock_rejects_broken_lists_overflow_and_patched_helpers() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "try-lock-fallback");
    compare(&mut s, TRY_LOCK, 53);
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = MUTEX;
    for (at, bad) in [
        (MUTEX + 8, STATE + 0x600),
        (MUTEX + 12, i32::MAX as u32),
        (THREAD + 0x2f8, 0),
        (MUTEX + 16, MUTEX),
        (TRY_LOCK + 0x1c, 0),
        (0x801b_4b30, 0),
        (0x801b_1180, 0),
    ] {
        let saved = s.mem.read_u32(at).unwrap();
        s.mem.write_u32(at, bad).unwrap();
        decline(&mut s, TRY_LOCK);
        s.mem.write_u32(at, saved).unwrap();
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
fn ax_aux_registers_distinct_callback_and_context_slots() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "aux");
    s.cpu.gpr[13] = HINT + 0x5140;
    for (i, pc) in [AX_AUX_A, AX_AUX_B, AX_AUX_C].into_iter().enumerate() {
        s.register_native_void(pc, unexpected_mask_adapter);
        let index = i as u32;
        s.cpu.gpr[4] = BLOCK + index;
        compare_arg(&mut s, pc, PARK + index * 4, 33);
    }
    for i in 0..3 {
        assert_eq!(s.mem.read_u32(HINT - i * 4).unwrap(), PARK + i * 4);
        assert_eq!(s.mem.read_u32(HINT - i * 4 - 12).unwrap(), BLOCK + i);
    }
}

#[test]
fn ax_aux_removal_leaves_buffer_clear_to_guest() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "aux-null");
    s.cpu.gpr[13] = HINT + 0x5140;
    s.cpu.gpr[3] = 0;
    s.mem.ram_mut(HINT - 20, 40).unwrap().fill(0xaa);
    for pc in [AX_AUX_A, AX_AUX_B, AX_AUX_C] {
        s.register_native_void(pc, unexpected_mask_adapter);
        decline(&mut s, pc);
    }
}

#[test]
fn ax_aux_rejects_bad_sda_and_physical_frame_alias() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "aux-alias");
    s.register_native_void(AX_AUX_A, unexpected_mask_adapter);
    for base in [1, 0xcc00_6000, (SP ^ 0x4000_0000) + 0x5140, HINT + 1] {
        s.cpu.gpr[13] = base;
        decline(&mut s, AX_AUX_A);
    }
}

const DVD_HEADS: u32 = 0x8039_58b0;

fn dvd_lists(s: &mut System, first: u32) {
    for i in 0..4 {
        let head = DVD_HEADS + i * 8;
        s.mem
            .write_u32(head, if i < first { head } else { BLOCK + 8 * i })
            .unwrap();
    }
}

#[test]
fn dvd_first_returns_highest_priority_link_without_removing_it() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-peek");
    s.register_native(DVD_FIRST, unexpected_mask_adapter);
    for first in 0..4 {
        dvd_lists(&mut s, first);
        let before = s.mem.ram(DVD_HEADS, 32).unwrap().to_vec();
        compare(&mut s, DVD_FIRST, 33 + 5 * u64::from(first));
        assert_eq!(s.cpu.gpr[3], BLOCK + 8 * first);
        assert_eq!(s.mem.ram(DVD_HEADS, 32).unwrap(), before);
    }
}

#[test]
fn dvd_first_and_pop_exhaust_all_sentinels() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-empty");
    dvd_lists(&mut s, 4);
    for (pc, cycles) in [(DVD_FIRST, 49), (DVD_POP, 53)] {
        s.register_native(pc, unexpected_mask_adapter);
        compare(&mut s, pc, cycles);
        assert_eq!((s.cpu.gpr[3], s.cpu.ctr), (0, 0));
    }
}

#[test]
fn dvd_pop_defers_nonempty_lists_before_interrupt_restore() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-pop");
    s.register_native(DVD_POP, unexpected_mask_adapter);
    for first in 0..4 {
        dvd_lists(&mut s, first);
        let before = s.mem.ram(DVD_HEADS, 32).unwrap().to_vec();
        decline(&mut s, DVD_POP);
        assert_eq!(s.mem.ram(DVD_HEADS, 32).unwrap(), before);
    }
}

#[test]
fn dvd_unlink_short_circuits_missing_neighbors() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-null");
    s.register_native(DVD_UNLINK, unexpected_mask_adapter);
    for (prev, next, cycles) in [(0, 0, 30), (0, HINT, 30), (HINT, 0, 32)] {
        s.mem.write_u32(BLOCK, next).unwrap();
        s.mem.write_u32(BLOCK + 4, prev).unwrap();
        compare_arg(&mut s, DVD_UNLINK, BLOCK, cycles);
        assert_eq!(s.cpu.gpr[3], 0);
    }
}

fn dvd_node(s: &mut System, prev: u32, next: u32) {
    s.mem.write_u32(BLOCK, next).unwrap();
    s.mem.write_u32(BLOCK + 4, prev).unwrap();
    s.mem.write_u32(prev, BLOCK).unwrap();
    s.mem.write_u32(next + 4, BLOCK).unwrap();
}

#[test]
fn dvd_unlink_singleton_restores_both_sentinel_links() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-one");
    s.register_native(DVD_UNLINK, unexpected_mask_adapter);
    dvd_node(&mut s, HINT, HINT);
    compare_arg(&mut s, DVD_UNLINK, BLOCK, 33);
    assert_eq!(s.mem.read_u32(HINT).unwrap(), HINT);
    assert_eq!(s.mem.read_u32(HINT + 4).unwrap(), HINT);
}

#[test]
fn dvd_unlink_preserves_removed_node_links() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-linked");
    s.register_native(DVD_UNLINK, unexpected_mask_adapter);
    dvd_node(&mut s, MUTEX, HINT);
    compare_arg(&mut s, DVD_UNLINK, BLOCK, 33);
    assert_eq!(s.mem.read_u32(BLOCK).unwrap(), HINT);
    assert_eq!(s.mem.read_u32(BLOCK + 4).unwrap(), MUTEX);
}

#[test]
fn dvd_unlink_rejects_broken_backlinks_and_overlaps() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-broken");
    s.register_native(DVD_UNLINK, unexpected_mask_adapter);
    s.cpu.gpr[3] = BLOCK;
    for at in [MUTEX, HINT + 4, BLOCK, BLOCK + 4] {
        dvd_node(&mut s, MUTEX, HINT);
        s.mem.write_u32(at, BLOCK + 4).unwrap();
        decline(&mut s, DVD_UNLINK);
    }
    for node in [0, SP - 8, BLOCK + 1, 0xcc00_5000] {
        s.cpu.gpr[3] = node;
        decline(&mut s, DVD_UNLINK);
    }
}

#[test]
fn wud_clean_settings_skip_sc_and_preserve_volatile_arguments() {
    use crate::integer_sync::WUD_UPDATE_SC;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "wud-clean");
    s.register_native_void(WUD_UPDATE_SC, unexpected_mask_adapter);
    s.cpu.gpr[13] = HINT + 0x4b1c;
    s.mem.write_u32(HINT, 0x00ff_ffff).unwrap();
    for so in [0, guest_cpu::XER_SO] {
        s.cpu.xer = so;
        compare(&mut s, WUD_UPDATE_SC, 10);
    }
}

#[test]
fn wud_dirty_settings_and_aliased_flags_decline_before_frame_stores() {
    use crate::integer_sync::WUD_UPDATE_SC;
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "wud-dirty");
    s.register_native_void(WUD_UPDATE_SC, unexpected_mask_adapter);
    s.cpu.gpr[13] = HINT + 0x4b1c;
    for dirty in [1, 255] {
        s.mem.write_u8(HINT, dirty).unwrap();
        decline(&mut s, WUD_UPDATE_SC);
    }
    s.cpu.gpr[13] = ((SP + 4) ^ 0x4000_0000) + 0x4b1c;
    decline(&mut s, WUD_UPDATE_SC);
    s.cpu.gpr[13] = HINT + 0x4b1c;
    s.mem.write_u8(HINT, 0).unwrap();
    s.mem.write_u32(WUD_UPDATE_SC + 0x14, 0).unwrap();
    decline(&mut s, WUD_UPDATE_SC);
}

#[test]
fn wud_idle_ignores_the_unused_state_byte() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "wud-idle");
    s.register_native(WUD_BUSY, unexpected_mask_adapter);
    s.mem
        .ram_mut(0x803a_312c, 5)
        .unwrap()
        .copy_from_slice(&[0, 0, 255, 4, 6]);
    compare(&mut s, WUD_BUSY, 39);
    assert_eq!(s.cpu.gpr[3], 0);
}

#[test]
fn wud_busy_matches_all_four_short_circuit_costs() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "wud-busy");
    s.register_native(WUD_BUSY, unexpected_mask_adapter);
    for (index, cycles) in [(0, 29), (1, 32), (3, 35), (4, 38)] {
        let mut state = [0, 0, 0, 4, 6];
        state[index] = 255;
        s.mem
            .ram_mut(0x803a_312c, 5)
            .unwrap()
            .copy_from_slice(&state);
        compare(&mut s, WUD_BUSY, cycles);
        assert_eq!(s.cpu.gpr[3], 1);
    }
}

#[test]
fn masked_sdk_rejects_modified_prologues_and_restore_helper() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "sdk-patched");
    dvd_lists(&mut s, 4);
    s.cpu.gpr[13] = HINT + 0x5140;
    for pc in [
        AX_AUX_A, AX_AUX_B, AX_AUX_C, DVD_FIRST, DVD_POP, DVD_UNLINK, WUD_BUSY,
    ] {
        if matches!(pc, AX_AUX_A | AX_AUX_B | AX_AUX_C) {
            s.register_native_void(pc, unexpected_mask_adapter);
        } else {
            s.register_native(pc, unexpected_mask_adapter);
        }
        for at in [pc + 8, 0x801b_1180] {
            let old = s.mem.read_u32(at).unwrap();
            s.mem.write_u32(at, 0).unwrap();
            decline(&mut s, pc);
            s.mem.write_u32(at, old).unwrap();
        }
    }
}

#[test]
fn masked_sdk_cannot_write_frames_over_global_state() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "sdk-frame");
    dvd_lists(&mut s, 4);
    for (pc, base) in [
        (DVD_FIRST, DVD_HEADS),
        (DVD_POP, DVD_HEADS),
        (WUD_BUSY, 0x803a_312c),
    ] {
        s.register_native(pc, unexpected_mask_adapter);
        s.cpu.gpr[1] = (base + 16) ^ 0x4000_0000;
        decline(&mut s, pc);
    }
}

#[test]
fn ax_voice_state_matches_both_restores_and_halfword_stores() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "voice");
    s.register_native_void(AX_VOICE, unexpected_mask_adapter);
    for (old, state, cycles) in [
        (0, 0, 31),
        (1, 1, 31),
        (0, 1, 36),
        (1, 0, 38),
        (0, 65536, 36),
    ] {
        s.mem.write_u16(BLOCK + 0x38, old).unwrap();
        s.mem.write_u32(BLOCK + 0x1c, 0x100).unwrap();
        s.mem.write_u32(BLOCK + 0x20, 0x1357).unwrap();
        s.cpu.gpr[4] = state;
        compare_arg(&mut s, AX_VOICE, BLOCK, cycles);
    }
    s.slices.borrow_mut().end += SLICE;
    for bad in [0, BLOCK + 1, (SP - 0x30) ^ 0x4000_0000, 0xcc00_0000] {
        s.cpu.gpr[3] = bad;
        decline(&mut s, AX_VOICE);
    }
}

#[test]
fn dvd_queue_predicate_matches_early_exits_and_ctr() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "dvd-queues");
    s.register_native(DVD_WORK, unexpected_mask_adapter);
    for (first, cycles) in [30, 35, 40, 45, 46].into_iter().enumerate() {
        for i in 0..4 {
            let head = 0x8039_58b0 + 8 * i;
            s.mem
                .write_u32(head, if i as usize >= first { BLOCK } else { head })
                .unwrap();
        }
        let queues = s.mem.ram(0x8039_58b0, 32).unwrap().to_vec();
        compare(&mut s, DVD_WORK, cycles);
        assert_eq!(s.mem.ram(0x8039_58b0, 32).unwrap(), queues);
    }
}

#[test]
fn gx_current_thread_matches_owner_swap_and_sdk_guards_fail_closed() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "gx-owner");
    s.register_native(GX_THREAD, unexpected_mask_adapter);
    s.register_native(DVD_WORK, unexpected_mask_adapter);
    s.register_native_void(AX_VOICE, unexpected_mask_adapter);
    s.cpu.gpr[13] = HINT + 0x4db4;
    for previous in [0, THREAD, BLOCK] {
        s.mem.write_u32(HINT, previous).unwrap();
        compare(&mut s, GX_THREAD, 34);
        assert_eq!(s.cpu.gpr[3], previous);
        assert_eq!(s.mem.read_u32(HINT).unwrap(), THREAD);
    }
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3] = BLOCK;
    for (pc, patch) in [
        (GX_THREAD, 0x801b_4b30),
        (GX_THREAD, GX_THREAD + 0x24),
        (AX_VOICE, AX_VOICE + 0x3c),
        (DVD_WORK, DVD_WORK + 0x3c),
        (DVD_WORK, 0x801b_1180),
        (AX_VOICE, 0x801b_1140),
    ] {
        let old = s.mem.read_u32(patch).unwrap();
        s.mem.write_u32(patch, 0).unwrap();
        decline(&mut s, pc);
        s.mem.write_u32(patch, old).unwrap();
    }
    s.cpu.gpr[13] = CURRENT_THREAD + 0x4db4;
    decline(&mut s, GX_THREAD);
    s.cpu.gpr[1] = 0x8039_58c0;
    decline(&mut s, DVD_WORK);
}

#[test]
fn frame_heap_and_null_free_match_ppc_and_reject_side_effects() {
    use crate::integer_sync::{EXP_FREE, FRAME_ALLOC};
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "heap");
    s.register_native_void(EXP_FREE, unexpected_mask_adapter);
    s.register_native(FRAME_ALLOC, unexpected_mask_adapter);
    s.cpu.gpr[4] = 0;
    compare_arg(&mut s, EXP_FREE, BLOCK, 15);
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[4] = BLOCK + 0x80;
    decline(&mut s, EXP_FREE);
    s.mem
        .write_u32(BLOCK, u32::from_be_bytes(*b"FRMH"))
        .unwrap();
    s.mem.write_u32(BLOCK + 0x18, BLOCK + 0x48).unwrap();
    s.mem.write_u32(BLOCK + 0x1c, BLOCK + 0x200).unwrap();
    for (size, align, cost) in [
        (17, 32i32, 45),
        (0, 4, 46),
        (512, 16, 41),
        (17, -32, 42),
        (0, -4, 43),
        (512, -16, 39),
    ] {
        s.mem.write_u32(BLOCK + 0x3c, BLOCK + 0x54).unwrap();
        s.mem.write_u32(BLOCK + 0x40, BLOCK + 0x1ec).unwrap();
        s.cpu.gpr[4..6].copy_from_slice(&[size, align as u32]);
        compare_arg(&mut s, FRAME_ALLOC, BLOCK, cost);
    }
    s.slices.borrow_mut().end += SLICE;
    s.cpu.gpr[3..6].copy_from_slice(&[BLOCK, 16, 16]);
    for (addr, bad) in [
        (BLOCK + 0x38, 4),
        (BLOCK + 0x38, 1),
        (BLOCK + 0x40, BLOCK),
        (FRAME_ALLOC + 0x9c, 0),
    ] {
        let old = s.mem.read_u32(addr).unwrap();
        s.mem.write_u32(addr, bad).unwrap();
        decline(&mut s, FRAME_ALLOC);
        s.mem.write_u32(addr, old).unwrap();
    }
    s.cpu.gpr[5] = 12;
    decline(&mut s, FRAME_ALLOC);
    // A wrapping guest edge could look like a successful front allocation.
    s.cpu.gpr[4..6].copy_from_slice(&[i32::MAX as u32, 8]);
    decline(&mut s, FRAME_ALLOC);
}

#[test]
fn ax_empty_callback_and_stable_sc_status_match_ppc() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "ax-sc");
    s.register_native_void(AX_CALLBACK, unexpected_mask_adapter);
    s.register_native(SC_STATUS, unexpected_mask_adapter);
    s.cpu.gpr[13] = HINT + 0x4c30;
    let head = s.cpu.gpr[13] - 0x5180;
    s.mem.write_u32(head, 0).unwrap();
    compare(&mut s, AX_CALLBACK, 21);
    for status in [0, 1, 2, 0xff] {
        s.mem.write_u8(HINT, status).unwrap();
        compare(&mut s, SC_STATUS, 31);
        assert_eq!(s.cpu.gpr[3], u32::from(status));
    }
    s.slices.borrow_mut().end += SLICE;
    for (pc, at, bad) in [
        (AX_CALLBACK, head, BLOCK),
        (AX_CALLBACK, AX_CALLBACK + 0x8c, 0),
        (SC_STATUS, HINT, 3 << 24),
        (SC_STATUS, SC_STATUS + 0x24, 0),
        (SC_STATUS, 0x801b_1180, 0),
    ] {
        let old = s.mem.read_u32(at).unwrap();
        s.mem.write_u32(at, bad).unwrap();
        decline(&mut s, pc);
        s.mem.write_u32(at, old).unwrap();
    }
    s.cpu.gpr[13] = ((SP - 8) ^ 0x4000_0000) + 0x4c30;
    decline(&mut s, SC_STATUS);
}

#[test]
fn speaker_update_matches_ppc_without_issuing_commands() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "speaker");
    for pc in [SPEAKER_UPDATE, SPEAKER_EXEC] {
        s.register_native_void(pc, unexpected_mask_adapter);
    }
    s.mem.write_u8(BLOCK + 5, 1).unwrap();
    s.mem.write_u32(BLOCK + 12, 2).unwrap();
    compare_arg(&mut s, SPEAKER_UPDATE, BLOCK, 3);
    s.mem.write_u8(BLOCK + 5, 0).unwrap();
    for (first, second) in [(0, 0), (0, 9), (u32::MAX, 2)] {
        s.mem.write_u32(BLOCK + 12, first).unwrap();
        s.mem.write_u32(BLOCK + 16, second).unwrap();
        compare_arg(&mut s, SPEAKER_UPDATE, BLOCK, 18);
        compare_arg(&mut s, SPEAKER_EXEC, BLOCK, 7);
    }
    s.slices.borrow_mut().end += SLICE;
    for command in 1..=3 {
        s.cpu.gpr[4] = command;
        decline(&mut s, SPEAKER_EXEC);
        for offset in [12, 16] {
            s.mem.write_u32(BLOCK + offset, command).unwrap();
            decline(&mut s, SPEAKER_UPDATE);
            s.mem.write_u32(BLOCK + offset, 0).unwrap();
        }
    }
    s.mem.write_u32(SPEAKER_EXEC + 24, 0).unwrap();
    decline(&mut s, SPEAKER_UPDATE);
    s.cpu.gpr[3] = 0xcc00_0000;
    decline(&mut s, SPEAKER_UPDATE);
}

#[test]
fn fp_off_wrappers_keep_masked_sdk_calls_on_the_checked_path() {
    let mut direct = Direct::default();
    // DVDCompareDiscHeader, NANDGetRelativeName and a world-map path lookup.
    let wrappers = [0x801d_0710, 0x801d_a2d0, 0x800f_71f0];
    for pc in wrappers {
        assert!(direct.needs_fpu_restore(pc, 0));
    }
    direct.integer_leaves = true;
    for pc in wrappers {
        assert!(!direct.needs_fpu_restore(pc, 0));
        assert!(direct.needs_fpu_restore(pc, MSR_EE));
    }
    for pc in [AX_VOICE, GX_THREAD, DVD_WORK, 0x801b_1140, 0x801b_1180] {
        assert!(direct.needs_fpu_restore(pc, 0));
    }
}

#[test]
fn verified_tail_wrappers_require_the_linked_integer_entry() {
    let mut direct = Direct::default();
    direct.integer_leaves = true;
    for pc in [0x8025_44a0, 0x8025_44d0] {
        assert!(!direct.needs_fpu_restore(pc, 0));
        assert!(direct.needs_fpu_restore(pc, MSR_EE));
        assert!(direct.needs_fpu_restore(pc + 4, 0));
    }
    for (module, offset) in [(2, 0x7bea0), (3, 0x52b0), (4, 0x2c00)] {
        let pc = 0x8100_0000 + module * 0x10000;
        let at = RelAddress {
            module,
            section: 1,
            offset,
        };
        direct.register_rel_leaf(RelAddress { section: 2, ..at }, pc, 0);
        direct.register_rel_leaf(at, pc, 2);
        assert!(direct.needs_fpu_restore(pc, 0));
        direct.register_rel_leaf(at, pc, 1);
        assert!(!direct.needs_fpu_restore(pc, 0));
        assert!(direct.needs_fpu_restore(pc, MSR_EE));
        assert!(direct.needs_fpu_restore(pc + 4, 0));
    }
}

#[test]
fn checked_sync_requires_nested_e1_integer_mode_and_unobserved_code() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "sync-gates");
    s.in_native = false;
    decline(&mut s, SEND);
    s.in_native = true;
    for pc in [GKI_DISABLE, AX_SERVICE, INSTALL_CONTEXT, OS_GET_TIME] {
        s.in_native = false;
        let saved_links = core::mem::take(&mut s.linked);
        decline(&mut s, pc);
        s.linked = saved_links;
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
    // LOCK/UNLOCK accept MSR_FP and MSR_EE, but still reject MSR_FP_FORCE and E2.
    for pc in [LOCK, UNLOCK] {
        s.direct.integer_leaves = false;
        decline(&mut s, pc);
        s.direct.integer_leaves = true;
        s.version = Version::E2;
        decline(&mut s, pc);
        s.version = Version::E1;
        s.cpu.msr |= guest_cpu::MSR_FP_FORCE;
        assert!(s.try_direct_sync(pc).is_none());
        s.cpu.msr &= !guest_cpu::MSR_FP_FORCE;
    }
}

#[test]
fn os_get_time_and_top_level_fpu_off_sync_match_powerpc() {
    let fixture = DiscFixture::new();
    for (in_native, base_hi, base_lo, cycles) in [
        (true, 0x0000_0123u32, 0x0000_0456u32, 1000u64),
        (false, 0x1234_5678u32, 0xffff_fffe, 2000u64),
    ] {
        let mut s = nested(&fixture, "os-get-time");
        s.in_native = in_native;
        s.cpu.cycles = cycles;
        s.slices.borrow_mut().end = cycles + SLICE;
        s.mem.write_u32(0x8000_30d8, base_hi).unwrap();
        s.mem.write_u32(0x8000_30dc, base_lo).unwrap();
        let tb_before = s.cpu.tb_reads;
        compare(&mut s, OS_GET_TIME, 43);
        assert_eq!(s.cpu.tb_reads, tb_before + 3);
    }
    // Top-level interrupt-context GKI_DISABLE and INSTALL_CONTEXT match PowerPC.
    let mut gki = nested(&fixture, "top-level-gki");
    gki.in_native = false;
    compare(&mut gki, GKI_DISABLE, 22);
    let mut ctx = nested(&fixture, "top-level-ctx");
    ctx.in_native = false;
    ctx.mem.write_u32(FPU_OWNER, THREAD).unwrap();
    compare_arg(&mut ctx, INSTALL_CONTEXT, THREAD, 14);
}

#[test]
fn mutex_lock_and_unlock_match_powerpc_with_fp_and_ee_enabled_and_top_level() {
    let fixture = DiscFixture::new();
    let mutex = STATE + 0x200;
    for (in_native, msr) in [
        (true, guest_cpu::MSR_FP | MSR_EE),
        (false, guest_cpu::MSR_FP | MSR_EE),
        (false, 0),
    ] {
        // Unowned lock -> recursive lock -> recursive unlock -> final release + empty wake.
        let mut s = nested(&fixture, "mutex-fp-ee");
        s.in_native = in_native;
        s.cpu.msr = msr;
        let thread = s.mem.read_u32(CURRENT_THREAD).unwrap();
        s.mem.write_u32(thread + 0x2d0, 16).unwrap();
        s.mem.write_u32(thread + 0x2d4, 16).unwrap();
        s.mem.write_u32(thread + 0x2f4, 0).unwrap();
        s.mem.write_u32(thread + 0x2f8, 0).unwrap();
        for off in (0..0x18).step_by(4) {
            s.mem.write_u32(mutex + off, 0).unwrap();
        }
        let ee_extra = u64::from(msr & MSR_EE != 0);
        compare_arg(&mut s, LOCK, mutex, 55 + ee_extra);
        compare_arg(&mut s, LOCK, mutex, 47 + ee_extra);
        compare_arg(&mut s, UNLOCK, mutex, 42 + ee_extra);
        compare_arg(&mut s, UNLOCK, mutex, 99 + ee_extra);
    }
}

#[test]
fn fpu_off_msr_helpers_and_64bit_runtime_leaves_work_with_ee_clear() {
    let fixture = DiscFixture::new();
    let mut s = nested(&fixture, "msr-fp-off");
    s.register_native_msr(MSR_GET, unexpected_mask_adapter);
    s.register_native_msr(MSR_SET, unexpected_mask_adapter);
    s.mem.write_u32(MSR_GET, 0x7c60_00a6).unwrap();
    s.mem.write_u32(MSR_GET + 4, 0x4e80_0020).unwrap();
    s.mem.write_u32(MSR_SET, 0x7c60_0124).unwrap();
    s.mem.write_u32(MSR_SET + 4, 0x4e80_0020).unwrap();

    // Direct top-level FPU+EE off calls.
    s.in_native = false;
    compare(&mut s, MSR_GET, 2);
    assert_eq!(s.cpu.gpr[3], 0x1030);
    compare_arg(&mut s, MSR_SET, 0x1032, 2);
    assert_eq!(s.cpu.msr, 0x1032);
    // Slice-end poll defers to PowerPC.
    s.slices.borrow_mut().end = s.cpu.cycles + 2;
    decline(&mut s, MSR_GET);
    decline(&mut s, MSR_SET);

    // Nested MSR fast path also works when FPU+EE are off.
    s.in_native = true;
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
    let r = s.nested_msr(MSR_GET, &[0], &[]).expect("nested MSR_GET");
    assert_eq!(r.r3, 0x1032);
    let r = s.nested_msr(MSR_SET, &[0x1030], &[]).expect("nested MSR_SET");
    assert_eq!(r.r3, 0x1030);
    assert_eq!(s.cpu.msr, 0x1030);

    // Pure-integer 64-bit runtime leaves and audited AX/cache/BT/alarm helpers are in fp_off::DOL.
    for pc in [
        0x801a_08f0,
        0x801a_0e90,
        0x801a_2270,
        0x801a_2b10,
        0x801a_b2f0,
        0x801a_c4d0,
        0x801a_c500,
        0x801f_9c10,
        0x801f_f91c,
        0x8022_5770,
        0x802d_cdd8,
        0x802d_cec4,
        0x802d_cffc,
        0x802d_d0e0,
        0x802d_d1ec,
        0x802d_d210,
    ] {
        assert!(!s.direct.needs_fpu_restore(pc, 0));
        assert!(s.direct.needs_fpu_restore(pc, MSR_EE));
    }

    // Checked USB_LOG (0x801EE9A0) matches PowerPC when cr1.EQ == 0 and log flag == 0,
    // and declines without writing when cr1.EQ != 0 (FP varargs) or log flag != 0.
    {
        let mut s = nested(&fixture, "usb-log");
        s.in_native = false;
        s.cpu.msr = 0;
        s.cpu.cr = 0x8000_0000; // cr1.EQ (bit 25) == 0
        s.mem.write_u8(s.cpu.gpr[13] - 0x4b58, 0).unwrap();
        compare(&mut s, integer_sync::USB_LOG, 22);

        // Declines when cr1.EQ == 1 (FP varargs present)
        s.cpu.cr = 1 << 25;
        decline(&mut s, integer_sync::USB_LOG);

        // Declines when log byte != 0
        s.cpu.cr = 0;
        s.mem.write_u8(s.cpu.gpr[13] - 0x4b58, 1).unwrap();
        decline(&mut s, integer_sync::USB_LOG);

        // Top-level FPU+EE-off WAKE_THREAD on an empty queue matches PowerPC.
        s.mem.write_u32(MUTEX, 0).unwrap();
        s.mem.write_u32(MUTEX + 4, 0).unwrap();
        s.mem.write_u32(HINT, 0).unwrap();
        compare(&mut s, integer_sync::WAKE_THREAD, 39);
    }

    // `replace` answers AXFXDelay callbacks natively when aux_effects is on,
    // and returns immediately without touching RAM when aux_effects is off.
    let addrs = Addrs::with_memcpy(false);
    for (idx, active_off) in [(DELAY_EXP, 0x34u32), (DELAY_EXP_DPL2, 0x3cu32)] {
        let pc = addrs.return_at_once[idx];
        let state = 0x8000_2000u32;
        s.mem.write_u32(state + active_off, 0x3).unwrap();
        s.cpu.lr = 0x8000_1234;
        s.cpu.pc = pc;
        s.cpu.gpr[3] = 0x8000_2100;
        s.cpu.gpr[4] = state;
        assert!(replace(&mut s.cpu, &mut s.mem, &addrs, pc, false));
        assert_eq!(s.cpu.pc, 0x8000_1234);
        assert_eq!(s.mem.read_u32(state + active_off), Ok(0x3));

        s.cpu.pc = pc;
        assert!(replace(&mut s.cpu, &mut s.mem, &addrs, pc, true));
        assert_eq!(s.cpu.pc, 0x8000_1234);
        assert_eq!(s.mem.read_u32(state + active_off), Ok(0x1));
    }
}

#[test]
fn gki_send_event_and_send_msg_match_powerpc_with_fp_and_ee_enabled_or_clear() {
    let fixture = DiscFixture::new();
    for (in_native, msr, direct_thread) in [
        (false, 0u32, THREAD),
        (true, 0u32, THREAD),
        (true, guest_cpu::MSR_FP | MSR_EE, THREAD ^ 4),
    ] {
        let mut s = nested(&fixture, "gki-send-event");
        s.in_native = in_native;
        s.cpu.msr = msr;
        s.direct.thread = direct_thread;
        let ee_extra = u64::from(msr & MSR_EE != 0);
        // Valid task (< 8): ORs event halfword into task event mask under GKI interrupt stack.
        s.mem.write_u16(READY + 8 + 2 * 2, 0x0010).unwrap();
        s.cpu.gpr[4] = 0x0005;
        compare_arg(&mut s, SEND_EVENT, 2, 51 + ee_extra);
        assert_eq!(s.mem.read_u16(READY + 8 + 2 * 2), Ok(0x0015));
        // Invalid task (>= 8): returns 1 immediately without touching GKI mask stack.
        for bad_task in [8u32, 9] {
            s.cpu.gpr[4] = 0x0001;
            compare_arg(&mut s, SEND_EVENT, bad_task, 17);
            assert_eq!(s.cpu.gpr[3], 1);
        }
        // GKI_send_msg on empty & non-empty mailbox with FP/EE either on or off.
        s.mem.write_u16(0x803c_dca8 + 16 * 2 + 8, 32).unwrap();
        s.mem.write_u8(READY + 2, 1).unwrap();
        for (head, base_cycles) in [(0u32, 172u64), (BLOCK + 0x80, 174u64)] {
            s.mem.write_u32(MBOX + 12, head).unwrap();
            s.mem.write_u32(MBOX + 0x8c, BLOCK + 0x80).unwrap();
            s.mem.write_u32(BLOCK + 0x80, 0).unwrap();
            s.mem.write_u32(BLOCK + 4, 0x0203_0100).unwrap();
            s.mem.write_u32(BLOCK + 0x28, 0xddba_ddba).unwrap();
            s.cpu.gpr[4..6].copy_from_slice(&[3, BLOCK + 8]);
            compare_arg(&mut s, GKI_SEND, 2, base_cycles + 2 * ee_extra);
        }
    }
    // WPAD/USB/BT pure-integer helpers are in fp_off::DOL, while SEND_EVENT stays out of fp_off::DOL.
    let s = nested(&fixture, "wpad-fp-off");
    for pc in [
        0x801d_d530,
        0x801d_eb70,
        0x801e_ec10,
        0x801f_6480,
        0x8020_1cd8,
    ] {
        assert!(!s.direct.needs_fpu_restore(pc, 0));
        assert!(s.direct.needs_fpu_restore(pc, MSR_EE));
    }
    assert!(s.direct.needs_fpu_restore(SEND_EVENT, 0));
}
