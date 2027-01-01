//! Multi-block packet queue operations, including edits at ABI boundaries.
use super::*;
use crate::direct_sdk::checks::{check, decline, NoIo};
use crate::direct_sdk::gki_records::queue;
use crate::direct_sdk::gki_records::select;
use guest_cpu::{direct::Session, Cpu};

const Q: u32 = 0x9001_0801;
const A: u32 = 0x8003_0400;
const B: u32 = A + 32;
const C: u32 = B + 32;
const MIRROR: u32 = 0x4000_0000;

fn contents(m: &Mem) -> Option<Vec<u32>> {
    let key = m.view().offset(Q, 10).unwrap();
    with_native_state(|lists: &mut Queues| {
        let list = lists.0.get(&key)?;
        let mut result = Vec::new();
        let mut data = list.queue.first;
        for _ in 0..list.queue.count {
            let header = &list.headers[&data];
            assert_eq!(header.status, 2);
            result.push(data - 8);
            if header.next == 0 {
                assert_eq!(data, list.queue.last);
                break;
            }
            data = header.next + 8;
        }
        assert_eq!(result.len(), list.queue.count as usize);
        assert_eq!(result.len(), list.headers.len());
        Some(result)
    })?
}

fn fill(m: &mut Mem, c: &mut Cpu) {
    c.gpr[3] = Q;
    queue::init(c, m).unwrap();
    for block in [A, B, C] {
        c.gpr[29] = if block == B { Q | MIRROR } else { Q };
        c.gpr[30] = block + 8;
        c.gpr[31] = block;
        if block == A {
            queue::publish::<true>(c, m).unwrap();
        } else {
            queue::append(c, m).unwrap();
            queue::publish::<false>(c, m).unwrap();
        }
    }
    assert_eq!(contents(m), Some(vec![A, B, C]));
}

#[test]
fn drop_stale_links_and_resume_after_reset() {
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let mut c = Cpu::new();
    fill(&mut m, &mut c);
    // The checkpoint replaced only the first link, leaving both ends intact.
    m.write_u32(A | MIRROR, C).unwrap();
    c.gpr[30] = Q;
    queue::inspect(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[3], C);
    queue::advance(&mut c, &mut m).unwrap();
    queue::take::<false>(&mut c, &mut m).unwrap();
    assert_eq!(contents(&m), None);
    assert_eq!(word(&m, Q), Some(C + 8));
    assert_eq!(c.gpr[4], 2);
    fill(&mut m, &mut c);
    c.gpr[3] = Q | MIRROR;
    queue::init(&mut c, &mut m).unwrap();
    assert_eq!(contents(&m), None);
    fill(&mut m, &mut c);
    drop(session);
    let _new = Session::start_with_native(&[], false, true, select).unwrap();
    assert_eq!(contents(&m), None);
}

#[test]
fn failed_stores_do_not_consume_packets_and_changed_counts_use_full_registers() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    fill(&mut m, &mut c);
    c.gpr[30] = Q;
    c.gpr[31] = 0x8180_0002;
    decline(queue::take::<false>, &mut c, &mut m);
    assert_eq!(contents(&m), Some(vec![A, B, C]));
    c.gpr[30] = C + 40;
    c.gpr[31] = C + 32;
    queue::append(&mut c, &mut m).unwrap();
    m.write_u16(Q + 8, 0xffff).unwrap();
    queue::publish::<false>(&mut c, &mut m).unwrap();
    assert_eq!(contents(&m), None);
    assert_eq!(c.gpr[4], 0x10000);
    assert_eq!(m.read_u16(Q + 8), Ok(0));
}

#[test]
fn three_packets_match_e1_after_every_block() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut blocks = HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if (0x801f_6f90..0x801f_7aa0).contains(&pc) {
            let words: Vec<_> = fields
                .skip(1)
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            if let Some(run) = select(pc, &words) {
                blocks.insert(pc, (words, run));
            }
        }
    }
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(Q, 10).unwrap();
        m.mark_code(A, 128).unwrap();
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut step = |pc, c: &mut Cpu, m: &mut Mem| {
        c.pc = pc;
        let mut reference = c.clone();
        let (words, run) = &blocks[&pc];
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in words {
            reference.step(&mut oracle).unwrap();
        }
        assert_eq!(run(c, m), Some(reference.pc));
        reference.finish_native_leaf(0);
        reference.pc = pc;
        reference.cycles -= words.len() as u64;
        check(c, &reference, m, &oracle);
    };
    let mut c = Cpu::new();
    c.gpr[3] = Q;
    step(0x801f_6f90, &mut c, &mut m);
    for block in [A, B, C] {
        c.gpr[29] = Q;
        c.gpr[30] = block + 8;
        c.gpr[31] = block;
        step(0x801f_7750, &mut c, &mut m);
        if block != A {
            step(0x801f_775c, &mut c, &mut m);
        }
        step(
            if block == A { 0x801f_7768 } else { 0x801f_776c },
            &mut c,
            &mut m,
        );
    }
    assert_eq!(contents(&m), Some(vec![A, B, C]));
    c.gpr[30] = Q | MIRROR;
    for remaining in [vec![B, C], vec![C], vec![]] {
        step(0x801f_792c, &mut c, &mut m);
        if remaining.is_empty() {
            step(0x801f_7948, &mut c, &mut m);
        } else {
            step(0x801f_793c, &mut c, &mut m);
            step(0x801f_7954, &mut c, &mut m);
        }
        assert_eq!(contents(&m), Some(remaining));
    }
}
