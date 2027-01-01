//! Check the shared controller state across call boundaries and RAM mirrors.
use super::*;
use crate::direct_sdk::{
    checks::{check, decline, NoIo},
    select, wpad,
};
use guest_cpu::direct::Session;

const CONTROL: u32 = 0x9000_1001;
const STD: u32 = CONTROL + wpad::CURSORS_160;
const EXT: u32 = CONTROL + wpad::CURSORS_5EC;
const MIRROR: u32 = 0x4000_0000;
const TIMERS: u32 = 0x8000_3ffc;

fn queue(m: &Mem, addr: u32) -> Queue {
    let key = m.view().offset(addr, 12).unwrap();
    with_native_state(|r: &mut Controllers| {
        r.queues
            .iter()
            .flatten()
            .find(|(k, _)| *k == key)
            .unwrap()
            .1
    })
    .unwrap()
}

#[test]
fn replace_buffer_between_calls_and_isolate_sessions() {
    assert_eq!(std::mem::size_of::<Queue>(), 12);
    assert_eq!(std::mem::offset_of!(Queue, base), 4);
    assert_eq!(std::mem::offset_of!(Queue, capacity), 8);
    assert_eq!(std::mem::size_of::<Timers>(), 12);
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    m.write_u32(STD, 0x1700_55aa).unwrap();
    m.write_u32(STD + 4, 0x9000_3000).unwrap();
    m.write_u32(STD + 8, 24).unwrap();
    count(&mut c, &m, STD, 17).unwrap();
    assert_eq!(c.gpr[17], (-23i32) as u32);
    m.write_u8(STD | MIRROR, 1).unwrap();
    assert_eq!(wrapped(&m, STD | MIRROR, c.gpr[17]), Some(1));
    assert_eq!(slot(&m, STD, false), Some((1, 0x9000_3000)));
    m.write_u32((STD + 4) | MIRROR, 0xffff_fff8).unwrap();
    m.write_u32((STD + 8) | MIRROR, 2).unwrap();
    advance(&mut c, &mut m, STD | MIRROR, false, 27).unwrap();
    assert_eq!(
        queue(&m, STD),
        Queue {
            front: 0,
            back: 0,
            base: 0xffff_fff8,
            capacity: 2
        }
    );
    assert_eq!(c.xer & XER_CA, XER_CA);
    advance(&mut c, &mut m, STD, true, 31).unwrap();
    assert_eq!(queue(&m, STD).back, 1);
    assert_eq!(m.read_u32(STD).unwrap(), 0x0001_55aa);
    assert_eq!(
        clear(&mut m, STD, 0).map(|q| (q.base, q.capacity)),
        Some((0xffff_fff8, 2))
    );
    assert_eq!(m.read_u32(STD).unwrap(), 0x55aa);
    with_native_state(|r: &mut Controllers| assert_eq!(r.queues.iter().flatten().count(), 1))
        .unwrap();
    for n in 0..16 {
        let addr = STD + n * 0x1000;
        m.write_u8(addr, n as u8).unwrap();
        count(&mut c, &m, addr, 17).unwrap();
        assert_eq!(queue(&m, addr).front, n as i8);
    }
    with_native_state(|r: &mut Controllers| assert_eq!(r.queues.iter().flatten().count(), 8))
        .unwrap();
    assert_eq!(slot(&m, STD, false), Some((0, 0xffff_fff8)));
    drop(session);
    let _other = Session::start_with_native(&[], false, true, select).unwrap();
    with_native_state(|r: &mut Controllers| assert!(r.queues.iter().all(Option::is_none))).unwrap();
}

#[test]
fn short_descriptors_touch_only_the_required_operands() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let mut c = Cpu::new();
    m.track_writes();
    let end = 0x8180_0000;
    m.write_u16(end - 2, 0x80ff).unwrap();
    assert_eq!(count(&mut c, &m, end - 2, 17), Some(32));
    assert_eq!((c.gpr[4], c.gpr[17]), (128, 127));
    assert_eq!(slot(&m, end - 8, true), Some((0, 0x80ff)));
    assert_eq!(slot(&m, end - 7, true), None);
    c.gpr[13] = end - 5 + 0x4c0e;
    decline(advance_counters, &mut c, &mut m);
    c.gpr[30] = end - 8;
    decline(|c, m| advance(c, m, c.gpr[30], true, 31), &mut c, &mut m);
    assert_eq!(clear(&mut m, end - 11, 0), None);
    assert_eq!(m.read_u16(end - 2).unwrap(), 0x80ff);
    assert!(slot(&m, 0xcc00_0000, false).is_none());
    with_native_state(|r: &mut Controllers| assert!(r.queues.iter().all(Option::is_none))).unwrap();
}

#[test]
fn controller_paths_share_the_same_queues_and_match_e1() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let pcs = [
        0x801d_ed84,
        0x801d_f034,
        0x801d_f0a0,
        0x801d_f0b4,
        0x801d_f0d8,
        0x801d_f318,
        0x801d_f338,
        0x801d_f4c4,
        0x801d_f760,
        0x801d_f78c,
        0x801e_26a4,
        0x801e_26c8,
        0x801e_26e4,
        0x801e_2704,
        0x801e_2724,
        0x801e_4de0,
        0x801e_4e04,
        0x801e_4e24,
        0x801e_4e44,
        0x801e_4e64,
        0x801e_540c,
    ];
    let mut blocks = std::collections::HashMap::new();
    for line in profile.lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !pcs.contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        if let Some(run) = select(pc, &words) {
            blocks.insert(pc, (words, run));
        }
    }
    assert_eq!(blocks.len(), pcs.len());
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(STD, 12).unwrap();
        m.mark_code(EXT, 12).unwrap();
        m.mark_code(TIMERS, 6).unwrap();
        for (&pc, (words, _)) in &blocks {
            for (i, &w) in words.iter().enumerate() {
                m.write_u32(pc + 4 * i as u32, w).unwrap();
            }
        }
        for (ring, pair, capacity) in [(STD, 0x1700_1234, 24), (EXT, 0x0b0b_abcd, 12)] {
            m.write_u32(ring, pair).unwrap();
            m.write_u32(ring + 4, ring + 12).unwrap();
            m.write_u32(ring + 8, capacity).unwrap();
        }
        m.write_u16(TIMERS, 10).unwrap();
        m.write_u16(TIMERS + 2, 0x055a).unwrap();
        m.write_u16(TIMERS + 4, 60_000).unwrap();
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
        let next = reference.pc;
        assert_eq!(run(c, m), Some(next), "{pc:x}");
        reference.finish_native_leaf(0);
        reference.pc = pc;
        reference.cycles -= words.len() as u64;
        check(c, &reference, m, &oracle);
        next
    };
    let mut c = Cpu::new();
    c.gpr[1] = 0x8000_1000;
    c.gpr[13] = TIMERS + 0x4c0e;
    c.gpr[24] = CONTROL;
    c.gpr[25] = CONTROL | MIRROR;
    c.gpr[31] = CONTROL;
    c.gpr[30] = 55;
    c.xer = guest_cpu::XER_SO | XER_CA;
    for pc in [
        0x801e_26a4,
        0x801e_26c8,
        0x801e_26e4,
        0x801e_2704,
        0x801e_2724,
    ] {
        step(pc, &mut c, &mut m);
    }
    assert_eq!(queue(&m, STD).back, 1);
    assert_eq!(step(0x801d_f0a0, &mut c, &mut m), 0x801d_f0b4);
    step(0x801d_f0b4, &mut c, &mut m);
    assert_eq!(c.gpr[17], 2);
    for pc in [0x801d_f0d8, 0x801d_f318, 0x801d_f338] {
        step(pc, &mut c, &mut m);
    }
    assert_eq!(queue(&m, STD).front, 0);
    c.gpr[30] = EXT | MIRROR;
    for pc in [
        0x801e_4de0,
        0x801e_4e04,
        0x801e_4e24,
        0x801e_4e44,
        0x801e_4e64,
        0x801d_ed84,
        0x801d_f034,
    ] {
        step(pc, &mut c, &mut m);
    }
    assert_eq!((queue(&m, EXT).front, queue(&m, EXT).back), (0, 0));
    c.gpr[27] = CONTROL;
    c.gpr[28] = 0x1ff;
    step(0x801d_f760, &mut c, &mut m);
    assert_eq!(queue(&m, STD).front, -1);
    c.gpr[28] = 0;
    step(0x801d_f78c, &mut c, &mut m);
    c.gpr[30] = STD;
    step(0x801e_540c, &mut c, &mut m);
    assert_eq!(queue(&m, STD).back, 0);
    for n in 0..3 {
        step(0x801d_f4c4, &mut c, &mut m);
        let expected = Timers {
            sense: n,
            check: n,
            afh: n,
        };
        with_native_state(|r: &mut Controllers| assert_eq!(r.timers, expected)).unwrap();
    }
    assert_eq!(m.ram(TIMERS + 3, 1), Some([0x5a].as_slice()));
}
