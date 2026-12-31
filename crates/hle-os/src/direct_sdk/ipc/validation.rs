//! Synthetic IPC calls, including state changes at cache and interrupt boundaries.
use super::super::checks::{check, decline, recorded, NoIo};
use super::{submit, vectors, Cpu, Mem, Native, FLUSH};
use guest_cpu::Stop;
use guest_mem::CHUNK;

const REQUEST: u32 = 0x8001_1000;
const TABLE: u32 = 0x9001_2000;
const QUEUE: u32 = 0x803d_9e80;
const STACK: u32 = 0x8001_8040;
const PENDING: u32 = 0x8001_4010;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [REQUEST, TABLE, QUEUE, STACK, PENDING] {
        m.mark_code(addr, 64).unwrap();
    }
    m
}

fn cpu_at(pc: u32, i: u32) -> Cpu {
    let mut cpu = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    cpu.pc = pc;
    cpu.cr = 0xcdef_0123 ^ seed;
    cpu.xer = seed;
    cpu.lr = seed.rotate_left(11);
    cpu.calls = 9;
    cpu.cycles = 78;
    cpu.gpr = std::array::from_fn(|j| seed.wrapping_add(j as u32 * 51));
    cpu.gpr[1] = STACK;
    cpu.gpr[13] = PENDING + 0x5d18;
    cpu.gpr[3] = REQUEST;
    cpu.gpr[4] = if i % 3 == 0 { 0 } else { seed };
    cpu.gpr[28] = REQUEST;
    cpu.gpr[29] = cpu.gpr[4];
    cpu.gpr[31] = if i % 2 == 0 { seed } else { 0 };
    if pc >= 0x8022_5770 {
        cpu.gpr[26] = i % 4;
        cpu.gpr[27] = 8;
        cpu.gpr[28] = 16;
        cpu.gpr[29] = REQUEST;
        cpu.gpr[30] = if i % 2 == 0 { TABLE } else { 0 };
    }
    match pc & 0xffff {
        0x4910 | 0x5784 if i % 2 == 0 => cpu.gpr[3] = 0,
        0x498c | 0x4a4c => {
            cpu.gpr[0] = if i < 32 { i } else { seed };
            cpu.gpr[4] = if i < 32 {
                0
            } else if i % 2 == 0 {
                seed
            } else {
                seed.rotate_left(13)
            };
        }
        0x49b8 if i % 4 == 1 => cpu.gpr[28] = (QUEUE + 4) | 0x4000_0000,
        0x4a80 => cpu.gpr[4] = REQUEST,
        0x4adc => cpu.gpr[3] = seed,
        0x4b0c | 0x4b10 if i % 2 == 0 => cpu.gpr[28] = 0,
        0x57f4 | 0x57f8 => {
            cpu.gpr[4] = if i % 3 == 0 {
                (REQUEST + 20) | 0x4000_0000
            } else {
                TABLE
            };
            cpu.gpr[3] = i % 4;
        }
        0x5848 | 0x584c => {
            cpu.gpr[3] = if i % 3 == 0 {
                REQUEST | 0x4000_0000
            } else {
                TABLE
            };
            cpu.gpr[28] = 16 + (i % 4);
        }
        _ => {}
    }
    cpu
}

fn seed(m: &mut Mem, i: u32) {
    let value = i.wrapping_mul(0x4567_0123);
    let (queued, done) = match i % 4 {
        0 => (value, value),
        1 => (value, 0),
        2 => (0, value),
        _ => (1, u32::MAX),
    };
    for (a, v) in [
        (QUEUE, done),
        (QUEUE + 4, queued),
        (QUEUE + 8, i % 16),
        (QUEUE + 12, 15 - i % 16),
        (
            QUEUE + 16 + (i % 16) * 4,
            if i & 1 == 0 { 0 } else { REQUEST },
        ),
        (PENDING, value),
        (PENDING + 4, !value),
        (REQUEST + 4, value),
        (REQUEST + 8, !value),
        (REQUEST + 16, i % 10),
        (REQUEST + 20, i % 5),
        (REQUEST + 24, TABLE),
        (REQUEST + 40, if i % 2 == 0 { 0 } else { value }),
        (TABLE + 16, if i % 2 == 0 { 0 } else { value }),
        (TABLE + 20, value),
        (TABLE + 24, if i % 2 == 0 { value } else { 0 }),
        (TABLE + 28, !value),
        (STACK + 36, value),
    ] {
        m.write_u32(a, v).unwrap();
    }
    m.clear_dirty();
}

fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
    let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
    for i in 0..64u32 {
        let mut c = cpu_at(pc, i);
        seed(mem, i);
        seed(oracle, i);
        let mut expected = c.clone();
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, mem), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert!(
            c.gpr == expected.gpr
                && c.cr == expected.cr
                && c.xer == expected.xer
                && c.lr == expected.lr,
            "state {pc:x} case {i}"
        );
        check(&c, &expected, mem, oracle);
    }
    let mut c = cpu_at(pc, 4);
    seed(mem, 4);
    seed(oracle, 4);
    match pc & 0xffff {
        0x4910 | 0x5770 => c.gpr[1] = END - 4,
        0x49b8 | 0x4b0c => c.gpr[28] = END - 4,
        0x4a20 | 0x4aa4 | 0x4b20 => c.gpr[13] = END + 0x5d18,
        0x4a80 => c.gpr[4] = END - 40,
        0x4b2c | 0x589c => c.gpr[1] = END - 36,
        0x57a0 => c.gpr[3] = END - 24,
        0x57c0 | 0x57d8 | 0x581c | 0x5830 => {
            let offset = if pc < 0x8022_5800 { 24 } else { 16 };
            let bytes = if matches!(pc & 0xffff, 0x57c0 | 0x581c) {
                4
            } else {
                0
            };
            for b in [&mut *mem, &mut *oracle] {
                b.write_u32(REQUEST + 24, END - offset - bytes).unwrap();
                b.clear_dirty();
            }
        }
        0x57f4 | 0x57f8 | 0x5804 => c.gpr[29] = END - 20,
        0x5848 | 0x584c | 0x5858 => c.gpr[29] = END - 16,
        0x5864 | 0x588c => c.gpr[29] = END - 24,
        _ => return,
    }
    let mut expected = c.clone();
    let fault = step(&mut expected, oracle);
    assert!(matches!(fault, Err(Stop::Fault { .. })), "fault {pc:x}");
    decline(run, &mut c, mem);
    assert!(step(&mut c, mem) == fault);
    check(&c, &expected, mem, oracle);
}

#[test]
fn checked_submission_matches_steps_and_rejects_patches() {
    recorded(
        0x8022_4910..0x8022_4b50,
        25,
        memory,
        submit::select,
        differential,
    );
}

#[test]
fn checked_vector_calls_match_steps_and_reject_patches() {
    recorded(
        0x8022_5770..0x8022_58b0,
        21,
        memory,
        vectors::select,
        differential,
    );
}

#[test]
fn queue_publication_reloads_the_descriptor_and_notifies_every_store() {
    let mut m = memory();
    seed(&mut m, 1);
    let mut c = cpu_at(0x8022_49b8, 1);
    let view = m.view();
    let chunk = view.offset(QUEUE, 80).unwrap() / CHUNK;
    view.watch(chunk);
    let before = view.chunk_gen(chunk);
    assert_eq!(submit::enqueue(&mut c, &mut m), Some(0x8022_6370));
    assert_eq!(view.chunk_gen(chunk), before + 3);
    assert_eq!(c.gpr[4], 15);
    assert_eq!(
        m.read_u32(QUEUE + 16 + 14 * 4),
        Ok((QUEUE + 4) | 0x4000_0000)
    );
    assert_eq!((c.calls, c.lr), (10, 0x8022_49f8));
    m.write_u32(QUEUE + 12, 16).unwrap();
    decline(submit::enqueue, &mut c, &mut m);
    c.gpr[13] = (QUEUE | 0x4000_0000) + 0x5d18;
    decline(submit::dequeue, &mut c, &mut m);
}

#[test]
fn reloads_the_new_table_and_count_after_cache_service() {
    let mut m = memory();
    seed(&mut m, 2);
    let mut c = cpu_at(0x8022_57c0, 2);
    let old = m.read_u32(TABLE + 24).unwrap();
    assert_eq!(vectors::flush::<true>(&mut c, &mut m), Some(FLUSH));
    assert_eq!(c.gpr[3], old);
    let replacement = TABLE + 128;
    m.write_u32(REQUEST + 24, replacement).unwrap();
    m.write_u32(replacement + 24, 0x8123_4000).unwrap();
    m.write_u32(REQUEST + 20, 4).unwrap();
    assert_eq!(vectors::reload::<true>(&mut c, &mut m), Some(0x8022_57ec));
    assert_eq!(vectors::adjust::<5>(&mut c, &mut m), Some(0x8022_57f8));
    assert_eq!(
        vectors::advance::<true, false>(&mut c, &mut m),
        Some(0x8022_57c0)
    );
    assert_eq!(m.read_u32(replacement + 24), Ok(0x0123_4000));
    assert_eq!(m.read_u32(TABLE + 24), Ok(old));
}

#[test]
fn devices_and_truncated_frames_decline_before_writing() {
    let mut m = memory();
    let mut c = cpu_at(0x8022_4910, 1);
    for p in [0xcc00_0000, END - 4] {
        c.gpr[1] = p;
        decline(submit::enter, &mut c, &mut m);
        c.gpr[3] = p;
        decline(vectors::initialize, &mut c, &mut m);
        c.gpr[29] = p;
        decline(vectors::publish, &mut c, &mut m);
    }
}
