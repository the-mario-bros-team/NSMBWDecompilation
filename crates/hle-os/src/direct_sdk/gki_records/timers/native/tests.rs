//! Session and CPU checks across the split timer-list operations.
use super::*;
use crate::direct_sdk::checks::{check, decline, NoIo};
use crate::direct_sdk::gki_records::{select, timers};
use guest_cpu::{direct::Session, Cpu};

const Q: u32 = 0x9001_0001;
const A: u32 = 0x8003_0000;
const B: u32 = A + 32;
const C: u32 = B + 32;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn state(m: &Mem, q: u32, node: u32) -> (List, Entry) {
    let list = m.view().offset(q, 12).unwrap();
    let index = m.view().offset(node, 23).unwrap();
    with_native_state(|r: &mut Records| (r.lists[&list], r.entries[&index])).unwrap()
}

#[test]
fn borrowed_links_check_aliases_and_revalidate_fields_on_resume() {
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let mut c = Cpu::new();
    c.gpr[3] = Q;
    c.gpr[4] = A;
    timers::init(&mut c, &mut m).unwrap();
    timers::schedule(&mut m, A, 0x502, 22).unwrap();
    timers::start(&mut c, &mut m).unwrap();
    timers::append::<false>(&mut c, &mut m).unwrap();
    assert_eq!(state(&m, Q, A).1.active, 0);
    timers::active(&mut c, &mut m).unwrap();
    assert_eq!(state(&m, Q, A).1.active, 1);
    // A guest update between branch and splice changes only the total
    // and one event. Both cached and uncached addresses share the record.
    m.write_u32((Q | MIRROR) + 8, 15).unwrap();
    m.write_u16((A | MIRROR) + 20, 10).unwrap();
    c.gpr[3] = Q | MIRROR;
    c.gpr[4] = B;
    c.gpr[5] = A;
    timers::schedule(&mut m, B, 3, 20).unwrap();
    timers::append::<true>(&mut c, &mut m).unwrap();
    let (q, a) = state(&m, Q, A);
    assert_eq!(
        q,
        List {
            first: A,
            last: B,
            total: 20
        }
    );
    assert_eq!((a.event, a.next), (10, B));
    assert_eq!(state(&m, Q, B).1.ticks, 5);
    assert!(insert::<true>(&m, Q, A | MIRROR, Some(A)).is_none());
    assert!(insert::<false>(&m, Q, (Q + 8) | MIRROR, Some(B)).is_none());
    assert!(insert::<false>(&m, Q, C, Some(A)).is_none());
    c.gpr[4] = C;
    c.gpr[5] = END;
    m.track_writes();
    decline(timers::append::<true>, &mut c, &mut m);
    assert_eq!(state(&m, Q, A), (q, a));
    c.gpr[4] = END - 22;
    decline(timers::reset, &mut c, &mut m);
    // Accessible deadline but no complete record at the RAM boundary.
    c.gpr[4] = END - 16;
    m.write_u32(END - 4, u32::MAX).unwrap();
    assert_eq!(timers::ticks(&m, c.gpr[4]), Some(u32::MAX));
    c.gpr[6] = B;
    timers::transfer(&mut c, &mut m).unwrap();
    assert_eq!(state(&m, Q, B).1.ticks, 4);
    drop(session);
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    records(|r| assert!(r.entries.is_empty() && r.lists.is_empty()));
    assert_eq!(timers::first_link(&m, Q), Some(A));
    assert_eq!(timers::event(&m, A), Some(10));
    assert_eq!(state(&m, Q, A), (q, a));
}

#[test]
fn compare_deadlines_and_unlinks_to_cpu_after_every_block() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut blocks = HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if (0x801f_8220..0x801f_84f0).contains(&pc) {
            let words: Vec<_> = fields
                .skip(1)
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            if let Some(run) = select(pc, &words) {
                blocks.insert(pc, (words, run));
            }
        }
    }
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(Q, 12).unwrap();
        m.mark_code(A, 96).unwrap();
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        for node in [A, B, C] {
            m.write_u32(node + 8, 0xfeed_0123).unwrap();
            m.write_u32(node + 16, 0x1234_5678).unwrap();
            m.write_u16(node + 20, 10).unwrap();
            m.write_u8(node + 23, 0xab).unwrap();
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut run = |m: &mut Mem, pc, node, delay: Option<u32>| {
        let mut c = Cpu::new();
        c.gpr[3] = Q;
        c.gpr[4] = node;
        c.pc = pc;
        c.lr = 0x8001_0000;
        if let Some(v) = delay {
            m.write_u32(node + 12, v).unwrap();
            oracle.write_u32(node + 12, v).unwrap();
        }
        for _ in 0..20 {
            let pc = c.pc;
            let (words, op) = &blocks[&pc];
            m.clear_dirty();
            oracle.clear_dirty();
            let mut expected = c.clone();
            for _ in words {
                expected.step(&mut oracle).unwrap();
            }
            let next = expected.pc;
            assert_eq!(op(&mut c, m), Some(next), "{pc:x}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= words.len() as u64;
            check(&c, &expected, m, &oracle);
            if next == c.lr {
                return;
            }
            c.pc = next;
        }
        panic!("timer did not return")
    };
    let add = 0x801f_82d0;
    let remove = 0x801f_83c0;
    run(&mut m, 0x801f_8220, A, None);
    run(&mut m, add, A, Some(u32::MAX));
    assert_eq!(word(&m, Q), Some(0));
    for (addr, delay) in [(A, 50), (B, 50), (C, 12)] {
        run(&mut m, add, addr, Some(delay));
    }
    assert_eq!(state(&m, Q, A).1.ticks, 38);
    assert_eq!(state(&m, Q, B).1.ticks, 0);
    assert_eq!(
        state(&m, Q, C).0,
        List {
            first: C,
            last: B,
            total: 50
        }
    );
    run(&mut m, remove, C, None);
    assert_eq!(state(&m, Q, A).1.ticks, 50);
    run(&mut m, remove, B, None);
    assert_eq!(state(&m, Q, A).1.next, 0);
    run(&mut m, remove, A, None);
    for node in [A, B, C] {
        assert_eq!(
            state(&m, Q, node),
            (
                List::default(),
                Entry {
                    event: 10,
                    ticks: 0x8000_0000,
                    ..Entry::default()
                }
            )
        );
    }
    run(&mut m, add, C, Some(0));
    run(&mut m, remove, C, None);
    run(&mut m, remove, C, None);
    assert_eq!(state(&m, Q, C).0, List::default());
}
