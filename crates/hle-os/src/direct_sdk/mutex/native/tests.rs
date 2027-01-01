//! Check ownership over several E1 dispatches in the same direct session.
use super::*;
use crate::direct_sdk::{
    checks::{check, decline, NoIo},
    mutex,
};
use guest_cpu::{direct::Session, Cpu};

const A: u32 = 0x8003_0080;
const B: u32 = A + 32;
const T: u32 = 0x9003_1000;
const U: u32 = T + 1024;
const MIRROR: u32 = 0x4000_0000;

fn state(m: &Mem, addr: u32, task: u32) -> (Mutex, Thread) {
    let mu = m.view().offset(addr + OWNER, 16).unwrap();
    let thread = m.view().offset(task + WAIT_MUTEX, 12).unwrap();
    with_native_state(|r: &mut Records| (r.locks[&mu], r.threads[&thread])).unwrap()
}

#[test]
fn sleeping_owner_changes_retry_and_failed_append() {
    let session = Session::start_with_native(&[], false, true, mutex::select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    c.gpr[28] = A;
    c.gpr[3] = U;
    m.write_u32(A + OWNER, T).unwrap();
    m.write_u32(A + mutex::COUNT, 1).unwrap();
    m.write_u32(U + mutex::PRIORITY, 7).unwrap();
    assert_eq!(
        mutex::check_owner::<true>(&mut c, &mut m),
        Some(0x801b_2edc)
    );
    assert_eq!(mutex::contend(&mut c, &mut m), Some(0x801b_4e50));
    assert_eq!((c.gpr[3], c.gpr[4]), (T, 7));
    assert_eq!(state(&m, A, U).1.waiting, A);
    assert_eq!(mutex::sleep(&mut c, &mut m), Some(0x801b_5c90));
    // A different thread released this lock and somebody acquired B
    // while the current thread was asleep.
    m.write_u32((A | MIRROR) + OWNER, 0).unwrap();
    m.write_u32((A | MIRROR) + mutex::COUNT, 0).unwrap();
    m.write_u32((U | MIRROR) + mutex::MUTEX_HEAD, B).unwrap();
    m.write_u32((U | MIRROR) + mutex::MUTEX_TAIL, B).unwrap();
    assert_eq!(mutex::retry(&mut c, &mut m), Some(0x801b_2e94));
    assert_eq!(state(&m, A, U).1.waiting, 0);
    assert_eq!(
        mutex::check_owner::<false>(&mut c, &mut m),
        Some(0x801b_2ea0)
    );
    assert_eq!(mutex::acquire(&mut c, &mut m), Some(0x801b_2ec4));
    assert_eq!(c.gpr[3], B);
    let before = state(&m, A, U);
    assert_eq!((before.0.owner, before.0.count), (U, 1));
    c.gpr[3] = 0xcc00_0020;
    decline(mutex::append::<true>, &mut c, &mut m);
    assert_eq!(state(&m, A, U), before);
    c.gpr[3] = B;
    mutex::append::<true>(&mut c, &mut m).unwrap();
    assert_eq!(state(&m, A, U).0.prev, B);
    assert_eq!(state(&m, B, U).0.next, A);
    assert!(append::<true>(&m, A, U, A | MIRROR).is_none());
    assert!(release::<true>(&m, A, (A | MIRROR) + 1, B).is_none());
    // Partial records still support the count-only block.
    c.gpr[28] = 0x8180_0000 - 16;
    m.write_u32(c.gpr[28] + mutex::COUNT, u32::MAX).unwrap();
    mutex::recursive(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[0], 0);
    drop(session);
    let _session = Session::start_with_native(&[], false, true, mutex::select).unwrap();
    records(|r| assert!(r.locks.is_empty() && r.threads.is_empty()));
    assert_eq!(inspect(&m, A | MIRROR).unwrap().owner, U);
}

#[test]
fn nested_lock_and_release_match_stepping_at_each_boundary() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut blocks = HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x801b_2e60..0x801b_3010).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = mutex::select(pc, &words) {
            blocks.insert(pc, (words, run));
        }
    }
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(A, 64).unwrap();
        m.mark_code(T + WAIT_MUTEX, 12).unwrap();
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let _session = Session::start_with_native(&[], false, false, mutex::select).unwrap();
    let mut run = |m: &mut Mem, addr, acquire| {
        let mut c = Cpu::new();
        c.gpr[3] = T;
        c.gpr[28] = addr;
        c.gpr[29] = addr;
        c.pc = if acquire { 0x801b_2e8c } else { 0x801b_2f68 };
        for _ in 0..12 {
            let pc = c.pc;
            let mut expected = c.clone();
            let (words, op) = &blocks[&pc];
            m.clear_dirty();
            oracle.clear_dirty();
            for _ in words {
                expected.step(&mut oracle).unwrap();
            }
            let next = expected.pc;
            assert_eq!(op(&mut c, m), Some(next), "{pc:x}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= words.len() as u64;
            check(&c, &expected, m, &oracle);
            if matches!(next, 0x801b_2f14 | 0x801b_2fe4 | 0x801b_5d80) {
                return;
            }
            c.pc = next;
        }
        panic!("no wake or restore")
    };
    run(&mut m, A, true);
    run(&mut m, A | MIRROR, true);
    assert_eq!(state(&m, A, T).0.count, 2);
    run(&mut m, B, true);
    let (second, t) = state(&m, B, T);
    assert_eq!((t.head, t.tail), (A, B));
    assert_eq!(second.prev, A);
    assert_eq!(state(&m, A, T).0.next, B);
    run(&mut m, A, false);
    assert_eq!(state(&m, A, T).0.count, 1);
    run(&mut m, B, false);
    assert_eq!(state(&m, B, T).0.owner, 0);
    let (first, t) = state(&m, A, T);
    assert_eq!((first.next, t.head, t.tail), (0, A, A));
    run(&mut m, A, false);
    assert_eq!(state(&m, A, T), (Mutex::default(), Thread::default()));
}
