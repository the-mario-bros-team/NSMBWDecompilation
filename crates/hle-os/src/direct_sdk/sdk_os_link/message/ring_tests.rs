//! Queue operations spanning dispatch, guest edits and a new session.
use super::*;
use crate::direct_sdk::checks::{decline, NoIo};
use guest_cpu::direct::Session;

const QUEUE: u32 = 0x8000_5000;
const DATA: u32 = 0x9000_8000;
const OUT: u32 = 0x8000_6000;
const MIRROR: u32 = 0x4000_0000;

fn fixture() -> (Cpu, Mem) {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    c.gpr[1] = 0x8000_9000;
    c.gpr[29] = QUEUE;
    c.gpr[30] = DATA;
    c.gpr[31] = 3;
    assert_eq!(init_finish(&mut c, &mut m), Some(0));
    (c, m)
}

fn send(c: &mut Cpu, m: &mut Mem, value: u32) {
    c.pc = 0x801b_2448;
    c.gpr[28] = QUEUE;
    c.gpr[29] = value;
    assert_eq!(send_check_space(c, m), Some(0x801b_2458));
    c.pc = 0x801b_2458;
    assert_eq!(send_enqueue(c, m), Some(0x801b_5d80));
    assert_eq!(c.gpr[3], QUEUE + 8);
    assert_eq!(c.lr, 0x801b_248c);
}

fn receive(c: &mut Cpu, m: &mut Mem, expected: u32) {
    c.pc = 0x801b_252c;
    c.gpr[31] = QUEUE | MIRROR;
    c.gpr[28] = OUT;
    assert_eq!(recv_dequeue(c, m), Some(0x801b_5d80));
    assert_eq!(word(m, OUT), Some(expected));
    assert_eq!(c.gpr[3], QUEUE | MIRROR);
    assert_eq!(c.lr, 0x801b_2570);
}

#[test]
fn host_fifo_survives_wrap_and_guest_replacement_but_not_session_exit() {
    let session = Session::start_with_native(&[], false, true, crate::direct_sdk::select).unwrap();
    let (mut c, mut m) = fixture();
    send(&mut c, &mut m, 15);
    send(&mut c, &mut m, 4);
    receive(&mut c, &mut m, 15);
    send(&mut c, &mut m, 8);
    send(&mut c, &mut m, 42);
    assert_eq!(word(&m, DATA), Some(42));
    assert_eq!(word(&m, QUEUE + 0x1c), Some(3));
    assert_eq!(send_check_space(&mut c, &mut m), Some(0x801b_2428));
    assert_eq!(ring::contents(&m, QUEUE), Some(vec![4, 8, 42]));

    // A write through the other RAM mirror replaces the head, even when
    // the descriptor and write-generation counters did not change.
    m.raw_write_u32((DATA + 4) | MIRROR, 77);
    receive(&mut c, &mut m, 77);
    assert_eq!(ring::contents(&m, QUEUE), Some(vec![8, 42]));
    receive(&mut c, &mut m, 8);
    assert_eq!((c.gpr[0], c.gpr[5], c.gpr[7]), (0, 1, 3));
    drop(session);
    let _session = Session::start_with_native(&[], false, true, crate::direct_sdk::select).unwrap();
    assert_eq!(ring::contents(&m, QUEUE), None);
    receive(&mut c, &mut m, 42);
    assert_eq!(ring::contents(&m, QUEUE), Some(vec![]));
}

#[test]
fn changing_the_descriptor_or_declining_never_pops_the_wrong_word() {
    let _session = Session::start_with_native(&[], false, true, crate::direct_sdk::select).unwrap();
    let (mut c, mut m) = fixture();
    send(&mut c, &mut m, 11);
    c.pc = 0x801b_252c;
    c.gpr[31] = QUEUE;
    c.gpr[28] = 0xcc00_0000;
    decline(recv_dequeue, &mut c, &mut m);
    assert_eq!(ring::contents(&m, QUEUE), Some(vec![11]));
    m.write_u32(QUEUE + 0x10, DATA + 0x100).unwrap();
    m.write_u32(QUEUE + 0x18, 2).unwrap();
    m.write_u32(DATA + 0x108, 88).unwrap();
    receive(&mut c, &mut m, 88);
    assert_eq!(word(&m, QUEUE + 0x18), Some(0));
    assert_eq!(ring::contents(&m, QUEUE), Some(vec![]));
}

#[test]
fn reinitialization_and_an_interrupt_between_check_and_send() {
    let _session = Session::start_with_native(&[], false, true, crate::direct_sdk::select).unwrap();
    let (mut c, mut m) = fixture();
    send(&mut c, &mut m, 11);
    c.pc = 0x801b_2448;
    assert_eq!(send_check_space(&mut c, &mut m), Some(0x801b_2458));
    m.write_u32(QUEUE + 0x1c, 0).unwrap();
    c.pc = 0x801b_2458;
    c.gpr[29] = 12;
    assert_eq!(send_enqueue(&mut c, &mut m), Some(0x801b_5d80));
    // The old count selected the slot. Increment the count in live RAM.
    assert_eq!(word(&m, DATA + 4), Some(12));
    assert_eq!(word(&m, QUEUE + 0x1c), Some(1));
    c.gpr[29] = QUEUE | MIRROR;
    c.gpr[30] = DATA;
    c.gpr[31] = 3;
    assert_eq!(init_finish(&mut c, &mut m), Some(0));
    assert_eq!(ring::contents(&m, QUEUE), None);
    send(&mut c, &mut m, 13);
    receive(&mut c, &mut m, 13);
}

#[test]
fn recorded_fifo_transfers_match_single_steps_with_live_records() {
    use crate::direct_sdk::checks::{check, recorded};

    fn memory() -> Mem {
        let (_, mut m) = fixture();
        for a in [QUEUE, DATA, OUT] {
            m.mark_code(a, 128).unwrap();
        }
        m
    }

    fn compare_transfer(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
        let send = pc == 0x801b_2458;
        let _session =
            Session::start_with_native(&[], false, false, crate::direct_sdk::select).unwrap();
        for capacity in [1, 2, 3, 8] {
            for first in 0..capacity {
                for n in 0..capacity {
                    let used = n + u32::from(!send);
                    for output in [OUT, (QUEUE + 0x15) | MIRROR, DATA | MIRROR] {
                        let mut c = Cpu::new();
                        c.pc = pc;
                        c.gpr[4] = used;
                        c.gpr[6] = capacity;
                        c.gpr[28] = if send { QUEUE } else { output };
                        c.gpr[29] = 0x1122_3344;
                        c.gpr[31] = QUEUE | MIRROR;
                        for mem in [&mut *m, &mut *oracle] {
                            let buffer = if send && output != OUT { output } else { DATA };
                            mem.write_u32(QUEUE + 16, buffer).unwrap();
                            mem.write_u32(QUEUE + 20, capacity).unwrap();
                            mem.write_u32(QUEUE + 24, first).unwrap();
                            mem.write_u32(QUEUE + 28, used).unwrap();
                            for i in 0..capacity {
                                mem.write_u32(DATA + 4 * i, i + n * 256).unwrap();
                            }
                            mem.clear_dirty();
                        }
                        let mut expected = c.clone();
                        for _ in 0..len {
                            expected.step(oracle).unwrap();
                        }
                        assert_eq!(run(&mut c, m), Some(expected.pc));
                        expected.finish_native_leaf(0);
                        expected.pc = pc;
                        expected.cycles -= len as u64;
                        check(&c, &expected, m, oracle);
                        if output == OUT {
                            let words = ring::contents(m, QUEUE).unwrap();
                            assert_eq!(
                                words.len(),
                                (if send { used + 1 } else { used - 1 }) as usize
                            );
                        }
                    }
                }
            }
        }
    }

    recorded(
        0x801b_2458..0x801b_252d,
        2,
        memory,
        |pc, words| match pc {
            0x801b_2458 | 0x801b_252c => select(pc, words),
            _ => None,
        },
        compare_transfer,
    );
}
