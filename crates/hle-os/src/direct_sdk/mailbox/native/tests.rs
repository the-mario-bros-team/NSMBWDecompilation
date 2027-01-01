//! Check queues independently of the CPU and across E1's split calls.
use super::*;
use crate::direct_sdk::checks::{check, NoIo};
use crate::direct_sdk::select;
use guest_cpu::{direct::Session, Cpu};
use std::collections::HashMap;

const BLOCK: u32 = 0x9000_2000;
const MIRROR: u32 = 0x4000_0000;

fn pending(index: usize) -> Option<Vec<u32>> {
    with_native_state(|boxes: &mut Mailboxes| {
        boxes.0[index].messages.iter().map(|m| m.block).collect()
    })
}

#[test]
fn all_task_slots_are_independent_and_a_changed_link_invalidates_only_one() {
    let mut m = Mem::new(Box::new(NoIo));
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    for i in 0..32 {
        let head = HEADS + 4 * i;
        let block = BLOCK + 32 * i;
        let task = (i / 4) as u8;
        let first = send::<true>(&m, head, block, task).unwrap();
        assert_eq!((first.block, first.status, first.task), (block, 2, task));
        m.write_u32(head, block).unwrap();
        m.write_u32(head + 128, block).unwrap();
        m.write_u32(block, block + 16).unwrap();
        send::<false>(&m, head | MIRROR, block + 16, task).unwrap();
        m.write_u32(head + 128, block + 16).unwrap();
        assert_eq!(pending(i as usize), Some(vec![block, block + 16]));
    }
    m.write_u32(BLOCK, 0).unwrap();
    assert!(receive(&m, HEADS, BLOCK, word(&m, BLOCK).unwrap()).is_none());
    assert_eq!(pending(0), Some(vec![]));
    assert_eq!(pending(1), Some(vec![BLOCK + 32, BLOCK + 48]));
    assert_eq!(pending(31), Some(vec![BLOCK + 992, BLOCK + 1008]));
    drop(session);
    assert_eq!(pending(1), None);
    let _new = Session::start_with_native(&[], false, true, select).unwrap();
    assert_eq!(pending(1), Some(vec![]));
}

#[test]
fn aliased_headers_and_stale_tail_cannot_supply_host_links() {
    let mut m = Mem::new(Box::new(NoIo));
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    assert!(send::<true>(&m, HEADS, (HEADS - 3) | MIRROR, 0).is_none());
    assert!(send::<true>(&m, HEADS + 128, BLOCK, 0).is_none());
    assert!(send::<true>(&m, HEADS, 0x817f_fff9, 0).is_none());
    m.write_u32(HEADS + 128, 0xcc00_0000).unwrap();
    send::<true>(&m, HEADS, BLOCK, 0).unwrap();
    m.write_u32(HEADS, BLOCK).unwrap();
    m.write_u32(BLOCK, BLOCK + 32).unwrap();
    assert!(send::<false>(&m, HEADS, BLOCK + 32, 0).is_none());
    assert_eq!(pending(0), Some(vec![]));
}

#[test]
fn sends_and_reads_match_e1_through_drain_and_refill() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let mut blocks = HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if (0x801f_7530..=0x801f_7630).contains(&pc) {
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
        m.mark_code(HEADS, 256).unwrap();
        m.mark_code(BLOCK, 128).unwrap();
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut step = |pc, c: &mut Cpu| {
        c.pc = pc;
        let mut reference = c.clone();
        let (words, run) = &blocks[&pc];
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in words {
            reference.step(&mut oracle).unwrap();
        }
        assert_eq!(run(c, &mut m), Some(reference.pc));
        reference.finish_native_leaf(0);
        reference.pc = pc;
        reference.cycles -= words.len() as u64;
        check(c, &reference, &m, &oracle);
    };
    let mut c = Cpu::new();
    for _ in 0..2 {
        for block in [BLOCK, BLOCK + 16] {
            c.gpr[28..].copy_from_slice(&[2, 3, 0x803a_531c, block]);
            step(0x801f_7530, &mut c);
            if block == BLOCK {
                step(0x801f_755c, &mut c);
            } else {
                step(0x801f_7550, &mut c);
                step(0x801f_7560, &mut c);
            }
        }
        assert_eq!(pending(11), Some(vec![BLOCK, BLOCK + 16]));
        c.gpr[31] = 2;
        for block in [BLOCK, BLOCK + 16] {
            step(0x801f_7608, &mut c);
            step(0x801f_7630, &mut c);
            assert_eq!(c.gpr[30], block + 8);
        }
        assert_eq!(pending(11), Some(vec![]));
        step(0x801f_7608, &mut c);
        assert_eq!(c.gpr[4], 0);
    }
    assert_eq!(word(&m, HEADS + 44 + 128), Some(BLOCK + 16));
}
