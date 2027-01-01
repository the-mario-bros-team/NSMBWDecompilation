//! Exercise consecutive native operations and list edits across interrupts.
use super::*;
use crate::direct_sdk::checks::{check, decline, recorded, NoIo};
use guest_cpu::direct::{with_native_state, Session};

const NODE: u32 = 0x9000_2000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(HEADS, 32).unwrap();
    m.mark_code(NODE, 4096).unwrap();
    m
}

fn contents(priority: usize) -> Vec<u32> {
    with_native_state(|lists: &mut Waiting| lists.0[priority].iter().copied().collect()).unwrap()
}

#[test]
fn queues_keep_priority_order_and_observe_interrupt_edits() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut c = Cpu::new();
    let mut m = memory();
    assert_eq!(init(&mut c, &mut m), Some(0));
    for priority in 0..4 {
        let base = NODE + priority * 256;
        let head = HEADS + priority * 8;
        let nodes = [base, base + 64, base + 128];
        for node in nodes {
            c.gpr[30] = priority;
            c.gpr[31] = node;
            assert_eq!(insert(&mut c, &mut m), Some(RESTORE));
        }
        assert_eq!(contents(priority as usize), nodes);
        c.gpr[4] = head;
        assert_eq!(scan::<true, false>(&mut c, &mut m), Some(0x801c_fb54));
        assert_eq!(c.gpr[0], base);
        c.gpr[31] = priority;
        assert_eq!(unlink(&mut c, &mut m), Some(RESTORE));
        assert_eq!(c.gpr[31], base);
        assert_eq!(contents(priority as usize), nodes[1..]);
        assert_eq!(word(&m, base), Some(base + 64));
        assert_eq!(detach(&mut c, &mut m), Some(0x801c_fbac));

        // Guest replaces the successor without changing either sentinel.
        let replacement = base + 192;
        m.raw_write_u32((base + 64) | 0x4000_0000, replacement);
        m.write_u32(replacement, base + 128).unwrap();
        c.gpr[31] = priority;
        assert_eq!(unlink(&mut c, &mut m), Some(RESTORE));
        assert_eq!(word(&m, head), Some(replacement));
        assert_eq!(word(&m, replacement + 4), Some(head));
        assert!(contents(priority as usize).is_empty());
    }
    c.gpr[30] = 0;
    c.gpr[31] = NODE;
    init(&mut c, &mut m).unwrap();
    insert(&mut c, &mut m).unwrap();
    assert_eq!(contents(0), [NODE]);
    init(&mut c, &mut m).unwrap();
    assert!(contents(0).is_empty());
}

#[test]
fn invalid_successor_cannot_publish_an_unlink() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut c = Cpu::new();
    let mut m = memory();
    init(&mut c, &mut m).unwrap();
    c.gpr[31] = NODE;
    insert(&mut c, &mut m).unwrap();
    m.raw_write_u32(NODE, 0x817f_fffc);
    c.gpr[31] = 0;
    decline(unlink, &mut c, &mut m);
    assert_eq!(word(&m, HEADS), Some(NODE));
    assert_eq!(word(&m, HEADS + 4), Some(NODE));
}

#[test]
fn recorded_native_waiting_lists_match_steps() {
    recorded(
        0x801c_fa70..0x801c_fbec,
        7,
        memory,
        |pc, words| match pc {
            0x801c_fa70 | 0x801c_fad0 | 0x801c_fb34 | 0x801c_fb48 | 0x801c_fb5c | 0x801c_fbd0
            | 0x801c_fbe0 => select(pc, words),
            _ => None,
        },
        |pc, len, run, m, oracle| {
            let _session = Session::start_with_native(&[], false, false, select).unwrap();
            for i in 0..64u32 {
                let priority = i % 4;
                let head = HEADS + priority * 8;
                let mut c = Cpu::new();
                c.gpr[1] = 0x8001_0000;
                c.pc = pc;
                c.lr = !i;
                c.cr = i.rotate_right(3);
                for mem in [&mut *oracle, &mut *m] {
                    let mut seed = Cpu::new();
                    init(&mut seed, mem).unwrap();
                    let count = i / 4 % 4;
                    for n in 0..count {
                        seed.gpr[30] = priority;
                        seed.gpr[31] = NODE + n * 64;
                        insert(&mut seed, mem).unwrap();
                    }
                    if i >= 32 && count > 0 {
                        mem.raw_write_u32(NODE | 0x4000_0000, NODE + 256);
                    }
                    mem.clear_dirty();
                }
                c.gpr[4] = head;
                c.gpr[30] = priority;
                c.gpr[31] = if pc == 0x801c_fad0 {
                    NODE + 384
                } else {
                    priority
                };
                let mut expected = c.clone();
                for _ in 0..len {
                    expected.step(oracle).unwrap();
                }
                assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x}, case {i}");
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= len as u64;
                check(&c, &expected, m, oracle);
            }
        },
    );
}
