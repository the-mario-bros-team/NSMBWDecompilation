//! Synthetic records and optional comparisons with recorded E1 blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const STACK: u32 = 0x8002_0800;
const FILE: u32 = 0x9003_0100;
const REQUEST: u32 = 0x8004_0100;
const PATH: u32 = 0x9005_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
const SDA: u32 = 0x8006_6000;
const TABLE: u32 = 0x802f_6b38;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, FILE, REQUEST, PATH, SDA - STATUS, TABLE] {
        m.mark_code(addr - 1024, 2048).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        47,
        127,
        128,
        255,
        0x4000,
        -9,
        -12,
        -23,
        -100,
        -101,
        -102,
        -114,
        -116,
        -117,
        -1,
        i32::MIN,
        i32::MAX,
        seed as i32,
    ][i as usize % 27] as u32;
    let sp = STACK + i;
    let file = FILE + n;
    let req = REQUEST + n;
    let path = PATH + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = req;
    c.gpr[5] = path;
    c.gpr[6] = file;
    c.gpr[13] = SDA;
    c.gpr[25] = path;
    c.gpr[26] = v;
    c.gpr[27] = file;
    c.gpr[28] = file;
    c.gpr[29] = file;
    c.gpr[30] = v;
    c.gpr[31] = req;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = if i < 3 { i } else { !seed };
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, file, req, path, TABLE] {
        for j in (0..40).step_by(4) {
            m.write_u32(addr + j, seed ^ j).unwrap();
        }
    }
    m.write_u32(sp, sp + 128).unwrap();
    m.write_u32(sp + 132, seed | 3).unwrap();
    m.write_u32(SDA - STATUS, v).unwrap();
    m.write_u32(req + 4, seed | 3).unwrap();
    m.write_u32(req + 8, file).unwrap();
    m.write_u8(req, v as u8).unwrap();
    m.write_u8(file, v as u8).unwrap();
    m.write_u8(sp + 0x188, v as u8).unwrap();
    for offset in [0x88, 0x89, 0x8a] {
        m.write_u8(file + offset, v as u8).unwrap();
    }
    match pc & 0xffff {
        0x8a9c if i >= 32 => c.gpr[27] = (req | MIRROR) + 4,
        0x907c | 0xae40 => c.gpr[30] = file,
        0x9090 | 0x99a4 | 0x9a10 | 0xadb4 => c.gpr[31] = v,
        0x9538 | 0x9540 | 0x99f4 => c.gpr[27] = v,
        0x9568 | 0xa648 | 0xabcc => c.gpr[29] = v,
        0x97ec if i >= 32 => {
            m.write_u32(req + 8, (req | MIRROR) + 8).unwrap();
            c.gpr[3] = if n == 1 { req + 8 + 3 - 0x89 } else { file };
        }
        0x990c if i >= 32 => c.gpr[29] = (req | MIRROR) + 4,
        0x9f1c if i >= 32 => m.write_u32(req + 8, (req | MIRROR) + 11 - 0x89).unwrap(),
        0xa284 => c.gpr[30] = i,
        0xa5b8 if i >= 32 => c.gpr[6] = (path | MIRROR) + 4,
        0xa5e4 | 0xa5f0 => {
            c.gpr[4] = i * 4;
            let base = if pc & 0xffff == 0xa5e4 {
                sp + 0x140
            } else {
                path
            };
            m.write_u32(base + i * 4, if n == 0 { v } else { seed })
                .unwrap();
        }
        0xa650 => {
            c.gpr[30] = i;
            c.gpr[29] = v;
            m.write_u32(sp + 0x144 + 4 * i, seed).unwrap();
        }
        0xa770 => {
            c.gpr[3] = i;
            c.gpr[30] = path;
            m.write_u8(path + i - 1, v as u8).unwrap();
        }
        0xae70 if i >= 32 => c.gpr[13] = (sp | MIRROR) + 4 + STATUS,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
    for i in 0..64 {
        let mut c = example(pc, i, m);
        let mut expected = example(pc, i, oracle);
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for reg in 0..32 {
            assert_eq!(c.gpr[reg], expected.gpr[reg], "r{reg} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    for r in [1, 3, 4, 5, 6, 13, 27, 28, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        // Some blocks still write fixed RAM even with invalid arguments.
        assert_eq!(run(&mut c, m), Some(expected.pc), "fixed RAM {pc:x}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        check(&c, &expected, m, oracle);
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == result);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_reads() {
    recorded(0x801d_89f0..0x801d_94a0, 17, memory, select, differential);
}
#[test]
fn recorded_async() {
    recorded(0x801d_94a0..0x801d_9950, 34, memory, select, differential);
}
#[test]
fn recorded_safe() {
    recorded(0x801d_9950..0x801d_a1f0, 33, memory, select, differential);
}
#[test]
fn recorded_components() {
    recorded(0x801d_a1f0..0x801d_a550, 27, memory, select, differential);
}
#[test]
fn recorded_errors() {
    recorded(0x801d_a550..0x801d_a6e0, 16, memory, select, differential);
}
#[test]
fn recorded_absolute() {
    recorded(0x801d_a6e0..0x801d_a860, 12, memory, select, differential);
}
#[test]
fn recorded_service() {
    recorded(0x801d_a860..0x801d_b840, 43, memory, select, differential);
}

#[test]
fn completion_observes_replaced_file_and_callback() {
    let mut m = memory();
    let mut c = example(0x801d_970c, 0, &mut m);
    c.gpr[30] = PATH;
    assert_eq!(file::open::<false>(&mut c, &mut m), Some(0x801d_94a0));
    assert_eq!(word(&m, REQUEST + 4), Some(PATH));
    assert_eq!(word(&m, REQUEST + 8), Some(FILE));
    m.write_u32(REQUEST + 4, PATH + 7).unwrap();
    m.write_u32(REQUEST + 8, (REQUEST | MIRROR) + 8).unwrap();
    c.pc = 0x801d_97ec;
    c.gpr[3] = FILE + 32;
    c.gpr[4] = REQUEST;
    assert_eq!(file::opened(&mut c, &mut m), Some(PATH + 4));
    assert_eq!((c.ctr, c.lr), (PATH + 7, 0x801d_981c));
    assert_eq!(word(&m, REQUEST + 8), Some(FILE + 32));
    assert_eq!(m.ram(FILE + 32 + 0x89, 2), Some(&[2, 1][..]));
}

#[test]
fn late_redirect_to_device_leaves_request_intact() {
    let mut m = memory();
    let mut c = example(0x801d_97ec, 0, &mut m);
    let slot = (REQUEST | MIRROR) + 8;
    m.write_u32(REQUEST + 8, slot).unwrap();
    c.gpr[3] = 0xcc00_0000;
    decline(file::opened, &mut c, &mut m);
    assert_eq!(word(&m, REQUEST + 8), Some(slot));
    m.write_u32(REQUEST + 8, END - 0x8a).unwrap();
    decline(file::closed, &mut c, &mut m);
}

#[test]
fn path_terminators_are_preflighted_together() {
    let mut m = memory();
    let mut c = example(0x801d_a284, 0, &mut m);
    c.gpr[27] = PATH;
    c.gpr[28] = END;
    m.write_u8(PATH, 47).unwrap();
    decline(path::terminate, &mut c, &mut m);
    assert_eq!(byte(&m, PATH), Some(47));
    c.gpr[28] = PATH | MIRROR;
    assert_eq!(path::terminate(&mut c, &mut m), Some(0x801d_a2ac));
    assert_eq!(byte(&m, PATH), Some(0));
}

#[test]
fn error_pair_reads_both_words_before_writing() {
    let mut m = memory();
    let mut c = example(0x801d_a5b8, 0, &mut m);
    c.gpr[5] = TABLE - 4;
    c.gpr[6] = TABLE | MIRROR;
    c.ctr = 1;
    m.write_u32(TABLE, 100).unwrap();
    m.write_u32(TABLE + 4, 200).unwrap();
    assert_eq!(errors::pair(&mut c, &mut m), Some(0x801d_a5cc));
    assert_eq!(
        (word(&m, TABLE + 4), word(&m, TABLE + 8)),
        (Some(100), Some(200))
    );
    assert_eq!(c.ctr, 0);
    c.gpr[6] = END - 8;
    decline(errors::pair, &mut c, &mut m);
}

#[test]
fn stats_frame_restores_every_stack_alignment() {
    let mut m = memory();
    for i in 0..32 {
        let mut c = example(0x801d_9040, i, &mut m);
        let saved = (c.gpr[1], c.gpr[30], c.gpr[31], c.lr);
        assert_eq!(file::length(&mut c, &mut m), Some(INITIALIZED));
        assert_eq!(c.gpr[1] & 31, 0);
        c.pc = 0x801d_90ac;
        assert_eq!(unwind::<30>(&mut c, &mut m), Some(saved.3 & !3));
        assert_eq!((c.gpr[1], c.gpr[30], c.gpr[31], c.lr), saved);
    }
}

#[test]
fn safe_open_checks_state_before_writing_handle() {
    let mut m = memory();
    let mut c = example(0x801d_9a10, 0, &mut m);
    c.gpr[28] = END - 4;
    decline(safe::opened, &mut c, &mut m);
    c.gpr[28] = FILE;
    c.gpr[3] = 25;
    c.gpr[31] = 1;
    assert_eq!(safe::opened(&mut c, &mut m), Some(0x801d_9a30));
    assert_eq!(word(&m, FILE), Some(25));
    assert_eq!(byte(&m, FILE + 0x89), Some(2));
}

#[test]
fn initialized_only_after_final_status() {
    let mut m = memory();
    let mut c = example(0x801d_a550, 0, &mut m);
    for status in [0, 1, 2, 3, u32::MAX] {
        m.write_u32(SDA - STATUS, status).unwrap();
        assert_eq!(service::initialized(&mut c, &mut m), Some(c.lr & !3));
        assert_eq!(c.gpr[3], u32::from(status == 2));
    }
}
