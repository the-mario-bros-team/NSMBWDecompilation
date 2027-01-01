//! Alarm ownership across the timer interrupt, period changes and RAM aliases.
use super::*;
use crate::direct_sdk::{
    alarms,
    checks::{check, decline, NoIo},
};
use guest_cpu::{direct::Session, Cpu};

const A: u32 = 0x8003_0080;
const B: u32 = A + 64;
const C: u32 = B + 64;
const Q: u32 = 0x9000_0181;
const MIRROR: u32 = 0x4000_0000;

fn state(m: &Mem, addr: u32) -> (Queue, Alarm) {
    let key = m.view().offset(addr, 40).unwrap();
    with_native_state(|r: &mut Alarms| (r.queue, r.nodes[&key])).unwrap()
}

#[test]
fn periodic_rearm_uses_the_live_registers_after_restore() {
    let session = Session::start_with_native(&[], false, true, alarms::select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    c.gpr[13] = Q + 0x5000;
    c.gpr[3] = A;
    c.gpr[7] = 0x8000_0100;
    m.write_u32(Q, A).unwrap();
    m.write_u64(A + PERIOD, 3).unwrap();
    m.write_u64(A + START, u64::MAX - 1).unwrap();
    alarms::insert(&mut c, &mut m).unwrap();
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    alarms::periodic_start(&mut c, &mut m).unwrap();
    // The block resumes with the saved period, while a checkpoint has
    // replaced its backing record and the queue.
    m.write_u64((A | MIRROR) + PERIOD, 11).unwrap();
    m.write_u64((A | MIRROR) + START, 77).unwrap();
    m.write_u32(Q | MIRROR, B).unwrap();
    c.gpr[25] = 3;
    c.gpr[26] = 0;
    c.gpr[4] = 0;
    alarms::reschedule(&mut c, &mut m).unwrap();
    let (q, a) = state(&m, A);
    assert_eq!(
        (a.start, a.period, a.fire, a.handler),
        (77, 11, 1, 0x8000_0100)
    );
    assert_eq!((q.head, c.gpr[7]), (B, B));
    assert_ne!(c.xer & guest_cpu::XER_CA, 0);
    c.gpr[31] = A;
    c.gpr[3] = 0x8180_0000;
    decline(alarms::take_handler::<true>, &mut c, &mut m);
    assert_eq!(state(&m, A), (q, a));
    assert!(insert(&m, A, (A | MIRROR) + 2).is_none());
    assert!(update::<false>(&m, (A | MIRROR) + PREV, A).is_none());
    c.gpr[31] = A | MIRROR;
    m.write_u64(A + PERIOD, 0).unwrap();
    assert_eq!(
        alarms::take_handler::<false>(&mut c, &mut m),
        Some(0x801a_b8a8)
    );
    assert_eq!(c.gpr[30], a.handler);
    assert_eq!(state(&m, A).1.handler, 0);
    drop(session);
    let _new = Session::start_with_native(&[], false, true, alarms::select).unwrap();
    records(|r| assert!(r.nodes.is_empty() && r.queue == Queue::default()));
}

#[test]
fn insert_before_tail_and_drain_match_e1_between_dispatches() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut blocks = HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x801a_b304..0x801a_b924).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = alarms::select(pc, &words) {
            blocks.insert(pc, (words, run));
        }
    }
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(A, 192).unwrap();
        m.mark_code(Q, 8).unwrap();
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        m.write_u32(Q, A).unwrap();
        m.write_u32(Q + 4, A).unwrap();
        for (node, fire) in [(A, 10), (B, 20), (C, 30)] {
            m.write_u32(node, node + 48).unwrap();
            m.write_u64(node + FIRE, fire).unwrap();
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let _session = Session::start_with_native(&[], false, false, alarms::select).unwrap();
    let mut step = |pc, c: &mut Cpu, m: &mut Mem| {
        c.pc = pc;
        let mut reference = c.clone();
        let (words, run) = &blocks[&pc];
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in words {
            reference.step(&mut oracle).unwrap();
        }
        let next = reference.pc;
        assert_eq!(run(c, m), Some(next), "{pc:x}");
        reference.finish_native_leaf(0);
        reference.pc = pc;
        reference.cycles -= words.len() as u64;
        check(c, &reference, m, &oracle);
        next
    };
    let mut c = Cpu::new();
    c.gpr[13] = Q + 0x5000;
    c.gpr[30] = C;
    step(0x801a_b48c, &mut c, &mut m);
    step(0x801a_b4ac, &mut c, &mut m);
    c.gpr[30] = B;
    c.gpr[7] = C;
    step(0x801a_b3e4, &mut c, &mut m);
    step(0x801a_b400, &mut c, &mut m);
    let (q, b) = state(&m, B);
    assert_eq!(q, Queue { head: A, tail: C });
    assert_eq!((b.prev, b.next), (A, C));
    assert_eq!(state(&m, A).1.next, B);
    assert_eq!(state(&m, C).1.prev, B);
    for (node, successor) in [(A, B), (B, C), (C, 0)] {
        c.gpr[3] = 0;
        c.gpr[4] = 30;
        let mut pc = step(0x801a_b784, &mut c, &mut m);
        assert_eq!(c.gpr[31], node);
        for _ in 0..5 {
            pc = step(pc, &mut c, &mut m);
            if pc == 0x801a_b8a8 {
                break;
            }
        }
        assert_eq!(pc, 0x801a_b8a8);
        assert_eq!(c.gpr[30], node + 48);
        let (q, a) = state(&m, node);
        assert_eq!((q.head, a.handler), (successor, 0));
        if successor != 0 {
            assert_eq!(state(&m, successor).1.prev, 0);
        }
    }
    assert_eq!(state(&m, C).0, Queue::default());
}
