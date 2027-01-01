//! BTM callbacks, power requests and active connections share one session.
use super::*;
use crate::direct_sdk::{checks::NoIo, select};
use guest_cpu::direct::Session;

const ALIAS: u32 = 0x4000_0000;
const INPUT: u32 = 0x9001_0200;

#[test]
fn restored_links_and_listener_edits_survive_completion() {
    let mut m = Mem::new(Box::new(NoIo));
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    init(&mut m).unwrap();
    assert_eq!(default_timeout(&m), Some(32000));
    for i in 0..4 {
        let p = FIRST + STRIDE * i;
        let entry = POOL + SIZE * i;
        create(&mut m, p | ALIAS, 17 + i as u16, i as u8).unwrap();
        assert_eq!(handle(&m, p), Some(17 + i as u16));
        m.write_u16(p, 0x200 + i as u16).unwrap();
        assert_eq!(handle(&m, p | ALIAS), Some(0x200 + i as u16));
        m.write_u8(entry + 33, 0x71).unwrap();
        allocate(&mut m, entry | ALIAS).unwrap();
        assert_eq!(changed(&m, entry), Some(0x71));
        wait(&mut m, (BTM + SIZE * i) | ALIAS).unwrap();
        assert_eq!(state(&m, entry), Some(4));
        change(&mut m, BTM + SIZE * i, 2, 100 + i as u16).unwrap();
        assert_eq!(state(&m, entry | ALIAS), Some(2));
        assert_eq!(half(&m, entry + 30), Some(100 + i as u16));
    }
    assert_eq!(index(&m, FIRST + 1, FIRST, STRIDE), None);
    assert_eq!(index(&m, POOL + 4 * SIZE, POOL, SIZE), None);
    submit(&mut m, 3, 0).unwrap();
    for i in 0..2 {
        let p = BTM + 8 * i;
        m.write_u8(p + 0x558, 3).unwrap();
        m.write_u32(p + 0x554, 0x8000_0133 + i).unwrap();
        assert_eq!(mask(&m, p | ALIAS), Some(3));
        assert_eq!(listener_callback(&m, p), Some(0x8000_0133 + i));
    }
    m.write_u8((ACTIVE + 1) | ALIAS, 1).unwrap();
    m.write_u32((BTM + 0x55c) | ALIAS, 0x9000_0703).unwrap();
    complete(&mut m).unwrap();
    assert_eq!(pending(&m, BTM), Some(4));
    assert_eq!(source(&m), Some(1));
    assert_eq!(listener_callback(&m, BTM + 8), Some(0x9000_0703));
    reset(&mut m).unwrap();
    assert_eq!(source(&m), Some(1));
    assert_eq!(word(&m, BTM + 0x55c), Some(0x9000_0703));
    with_native_state(|h: &mut Manager| {
        for (i, l) in h.links.iter().enumerate() {
            assert_eq!((l.handle, l.active, l.role), (0x200 + i as u16, 1, i as u8));
        }
        let c = &h.controller;
        assert_eq!(c.listeners[1].callback, 0x9000_0703);
        assert!(c.listeners.iter().all(|l| l.mask == 0));
        assert_eq!((c.pending, c.source), (4, 1));
    })
    .unwrap();
    drop(session);
    let _fresh = Session::start_with_native(&[], false, false, select).unwrap();
    with_native_state(|h: &mut Manager| {
        assert!(h.links.iter().all(|l| l.active == 0));
        assert_eq!(h.controller.listeners[1].callback, 0);
    })
    .unwrap();
}

#[test]
fn grouped_loads_handle_mirrors_and_truncated_fields() {
    let mut m = Mem::new(Box::new(NoIo));
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    m.track_writes();
    for delta in -10i32..=10 {
        let src = (POOL + 10).wrapping_add_signed(delta);
        let mut reference = [0u8; 30];
        for (i, b) in reference.iter_mut().enumerate() {
            *b = i as u8 + 1;
        }
        m.ram_mut(POOL, 30).unwrap().copy_from_slice(&reference);
        let from = (src - POOL) as usize;
        for (i, len) in [(0, 4), (4, 4), (8, 2)] {
            reference.copy_within(from + i..from + i + len, 10 + i);
        }
        let (_, tail, attempt, dst) = install(&mut m, POOL, src | ALIAS, 1).unwrap();
        assert_eq!(dst, POOL + 10);
        assert_eq!(m.ram(POOL, 30).unwrap(), reference);
        assert_eq!(tail, u32::from(half(&m, dst + 8).unwrap()));
        assert_eq!(attempt, u32::from(half(&m, dst + 4).unwrap()));
    }
    const END: u32 = 0x8180_0000;
    m.clear_dirty();
    assert!(install(&mut m, POOL, END - 9, 1).is_none());
    assert!(create(&mut m, END - 0x11a, 2, 1).is_none());
    assert!(remote_features(&mut m, FIRST, END - 7).is_none());
    assert!(local_features(&mut m, BTM, END - 7).is_none());
    assert_eq!(m.dirty_pages().next(), None);
    assert_eq!(allocate(&mut m, END - 33), Some(()));
    assert_eq!(state(&m, END - 33), Some(0));
    m.write_u16(INPUT + 8, 0x1277).unwrap();
    assert_eq!(install(&mut m, POOL, INPUT, 3).unwrap().1, 0x1277);
    assert_eq!(state(&m, POOL), Some(0));
    assert_eq!(changed(&m, POOL), Some(1));
}

#[test]
fn all_links_and_power_listeners_match_e1_in_one_session() {
    use crate::direct_sdk::checks::check;
    use guest_cpu::Cpu;

    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    const STACK: u32 = 0x8002_0800;
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for addr in [STACK - 256, BTM, INPUT, BTM + 0x2700] {
            m.mark_code(addr, 4096).unwrap();
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let mut blocks = std::collections::HashMap::new();
    for line in std::fs::read_to_string(path).unwrap().lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x8020_0200..0x8020_6900).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = select(pc, &words) {
            for mem in [&mut m, &mut oracle] {
                for (i, w) in words.iter().enumerate() {
                    mem.write_u32(pc + 4 * i as u32, *w).unwrap();
                }
            }
            blocks.insert(pc, (words.len(), run));
        }
    }
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut c = Cpu::new();
    for i in 0..4 {
        let p = FIRST + i * STRIDE;
        let slot = POOL + i * SIZE;
        let link = BTM + i * STRIDE;
        let base = BTM + i * SIZE;
        let id = i % 2;
        let listener = BTM + 8 * id;
        for mem in [&mut m, &mut oracle] {
            mem.ram_mut(slot, SIZE as usize).unwrap().fill(0);
            for j in 0..2 {
                mem.write_u32(BTM + 0x554 + j * 8, 0x8000_3003 + 4 * j)
                    .unwrap();
                mem.write_u8(BTM + 0x558 + j * 8, 3).unwrap();
            }
            for j in 0..12 {
                mem.write_u8(INPUT + j, (i * 16 + j) as u8).unwrap();
            }
            mem.write_u8(INPUT + 8, 0x12).unwrap();
            mem.write_u8(p + 0x10f, 0x5e).unwrap();
            mem.write_u16(POLICY, 5).unwrap();
        }
        let mut step = |pc, inputs: &[(usize, u32)]| {
            let &(count, run) = &blocks[&pc];
            c.pc = pc;
            c.gpr[1] = STACK;
            for &(r, value) in inputs {
                c.gpr[r] = value;
            }
            // A guest callback can replace the next callback or change
            // the source while the native manager is waiting for the CPU.
            for mem in [&mut m, &mut oracle] {
                match pc {
                    0x8020_6658 => mem
                        .write_u32((listener + 0x554) | ALIAS, 0x9000_1123)
                        .unwrap(),
                    0x8020_667c => mem.write_u8((ACTIVE + 1) | ALIAS, 1 - id as u8).unwrap(),
                    0x8020_6554 => mem.write_u16(p | ALIAS, 0x201 + i as u16).unwrap(),
                    _ => {}
                }
            }
            let mut expected = c.clone();
            m.clear_dirty();
            oracle.clear_dirty();
            for _ in 0..count {
                expected.step(&mut oracle).unwrap();
            }
            assert_eq!(run(&mut c, &mut m), Some(expected.pc), "{pc:x} slot {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= count as u64;
            check(&c, &expected, &m, &oracle);
        };
        step(0x8020_0270, &[]);
        step(0x8020_2f64, &[(3, INPUT), (5, BTM | ALIAS)]);
        step(0x8020_303c, &[(3, INPUT), (31, BTM)]);
        step(0x8020_3094, &[(4, 24), (31, BTM | ALIAS)]);
        step(0x8020_30a8, &[]);
        step(
            0x8020_03fc,
            &[(31, p | ALIAS), (4, i), (27, 0x101 + i), (28, id)],
        );
        step(0x8020_6020, &[(31, slot)]);
        step(0x8020_0ec4, &[(31, p), (4, 0x101 + i)]);
        step(0x8020_0ed0, &[(3, (p + 0x10c) | ALIAS)]);
        step(0x8020_0f30, &[]);
        step(0x8020_0f54, &[]);
        step(0x8020_0f8c, &[(31, p)]);
        step(0x8020_0fa0, &[]);
        step(0x8020_0c84, &[(29, POLICY | ALIAS), (31, p)]);
        step(0x8020_0fc4, &[]);
        step(0x8020_101c, &[(29, p | ALIAS)]);
        step(0x8020_1038, &[]);
        for j in 0..2 {
            let src = if j == 0 { INPUT } else { (slot + 7) | ALIAS };
            step(0x8020_5e14, &[(27, j)]);
            step(0x8020_5e30, &[(28, src), (29, slot | ALIAS)]);
            step(0x8020_62e4, &[(30, slot + j * 10)]);
        }
        step(0x8020_6404, &[(28, slot), (3, 2)]);
        step(0x8020_6448, &[(31, 0)]);
        step(0x8020_6454, &[]);
        step(0x8020_6484, &[]);
        step(0x8020_6498, &[(29, id), (30, i)]);
        step(0x8020_6554, &[(4, BTM), (31, INPUT)]);
        step(0x8020_65ac, &[]);
        step(0x8020_65ec, &[(3, 0)]);
        step(0x8020_660c, &[]);
        step(0x8020_661c, &[(5, base | ALIAS)]);
        step(0x8020_6630, &[]);
        step(0x8020_6644, &[]);
        step(0x8020_6658, &[]);
        step(0x8020_667c, &[]);
        step(0x8020_6740, &[(27, 2), (28, i + 20), (29, i)]);
        step(0x8020_6790, &[]);
        step(0x8020_67ac, &[]);
        step(0x8020_67c4, &[(31, link)]);
        step(0x8020_67b8, &[(24, (BTM + 8) | ALIAS)]);
        step(0x8020_67c4, &[(31, link)]);
        step(0x8020_67f0, &[(30, i * STRIDE)]);
        step(0x8020_5f74, &[]);
        step(0x8020_5f8c, &[]);
        step(0x8020_5fa4, &[]);
    }
}
