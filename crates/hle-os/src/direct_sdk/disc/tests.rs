//! Synthetic drive state and optional comparison with recorded E1 blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const STACK: u32 = 0x8002_0800;
const FILE: u32 = 0x9003_0100;
const DATA: u32 = 0x8004_0100;
const NODE: u32 = 0x9005_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
const SDA: u32 = 0x8006_8000;
const HEADS: u32 = 0x8039_58b0;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK,
        FILE,
        DATA,
        NODE,
        HEADS,
        HISTORY,
        SDA - ACTIVE,
        SDA - 0x6064,
    ] {
        m.mark_code(addr - 256, 512).unwrap();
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
        9,
        10,
        13,
        14,
        15,
        16,
        31,
        32,
        33,
        35,
        36,
        38,
        40,
        41,
        42,
        43,
        46,
        47,
        127,
        128,
        255,
        0x80000,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 32];
    let sp = STACK + n;
    let file = FILE + n;
    let data = DATA + n;
    let node = NODE + n;
    let head = HEADS + 8 * n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = file;
    c.gpr[4] = node;
    c.gpr[5] = data;
    c.gpr[6] = v;
    c.gpr[7] = data;
    c.gpr[10] = node;
    c.gpr[11] = file;
    c.gpr[12] = data;
    c.gpr[13] = SDA;
    c.gpr[23] = file;
    c.gpr[24] = n;
    c.gpr[25] = v;
    c.gpr[26] = file;
    c.gpr[27] = file;
    c.gpr[28] = data;
    c.gpr[29] = file;
    c.gpr[30] = v;
    c.gpr[31] = node;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = if i < 3 { i } else { !seed };
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, file, node, data, SDA - 0x4d90, SDA - 0x4d10] {
        for j in (0..64).step_by(4) {
            m.write_u32(addr + j, seed ^ j).unwrap();
        }
    }
    for addr in [file, node, data] {
        m.write_u8(addr, v as u8).unwrap();
        m.write_u32(addr + 8, v).unwrap();
        m.write_u32(addr + 12, v).unwrap();
        m.write_u32(addr + 20, v).unwrap();
        m.write_u32(addr + 32, if n == 1 { v } else { seed })
            .unwrap();
        m.write_u32(addr + 52, v).unwrap();
        m.write_u32(addr + 56, v).unwrap();
    }
    m.write_u32(node + 16, data).unwrap();
    m.write_u32(SDA - TABLE, data).unwrap();
    m.write_u32(SDA - 0x4d28, i).unwrap();
    m.write_u32(SDA - HISTORY_INDEX, i % 5).unwrap();
    m.write_u32(SDA - ACTIVE, file).unwrap();
    m.write_u32(SDA - 0x4cd8, node).unwrap();
    m.write_u32(SDA - COMMAND, v).unwrap();
    m.write_u32(SDA - 0x6064, v).unwrap();
    m.write_u32(SDA - 0x6078, v).unwrap();
    m.write_u32(SDA - 0x4cb8, v).unwrap();
    m.write_u32(0x8000_0038, v).unwrap();
    m.write_u32(head, if n == 1 { head } else { node }).unwrap();
    m.write_u32(head + 4, file).unwrap();
    match pc & 0xffff {
        0xa828 | 0xa8e0 => c.gpr[29] = n,
        0xa860 | 0xa9a4 => c.gpr[3] = n,
        0xa9c0 => {
            c.gpr[7] = 0;
            if i >= 32 {
                c.gpr[4] = ((SDA - TABLE) | MIRROR) - 48;
                m.write_u32(file + 4, DATA).unwrap();
                m.write_u32(SDA - 0x4d28, 0).unwrap();
            }
        }
        0xaa88 | 0xaab8 => c.gpr[29] = v,
        0xab74 | 0xaba4 | 0xe344 | 0xe364 | 0xe534 | 0xe5c8 | 0x08e8 => c.gpr[31] = v,
        0xae48 => {
            c.gpr[30] = data;
            c.gpr[31] = if i >= 32 {
                (data | MIRROR) + 7 - 0x5a44
            } else {
                file
            };
        }
        0xdd60 => c.gpr[30] = n,
        0xde08 | 0xf098 => c.gpr[0] = n,
        0xde90 if i >= 32 => m.write_u32(file + 20, seed.wrapping_add(0x80001)).unwrap(),
        0xe54c if i >= 32 => m
            .write_u32(SDA - ACTIVE, ((SDA - 0x4d40) | MIRROR) - 32)
            .unwrap(),
        0xea24 if i >= 32 => c.gpr[3] = ((SDA - ACTIVE) | MIRROR) - 40,
        0xecc0 | 0xedb0 if i >= 32 => c.gpr[3] = ((SDA - 0x6064) | MIRROR) - 8,
        0xee1c | 0xed34 => c.gpr[3] = data,
        0xfad0 => {
            c.gpr[30] = n;
            if i >= 32 {
                m.write_u32(head + 4, (head | MIRROR) + 4).unwrap();
            }
        }
        0xfb5c => {
            c.gpr[31] = n;
            m.write_u32(head, node).unwrap();
            m.write_u32(node, if i >= 32 { head | MIRROR } else { file })
                .unwrap();
        }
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
    for r in [1, 3, 4, 5, 7, 10, 11, 12, 13, 23, 26, 27, 28, 29, 30, 31] {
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
fn recorded_lookup() {
    recorded(0x801c_a650..0x801c_aa00, 41, memory, select, differential);
}
#[test]
fn recorded_file() {
    recorded(0x801c_aa00..0x801c_ad30, 29, memory, select, differential);
}
#[test]
fn recorded_init() {
    recorded(0x801c_ad30..0x801c_da10, 12, memory, select, differential);
}
#[test]
fn recorded_state() {
    recorded(0x801c_da10..0x801c_e2e0, 36, memory, select, differential);
}
#[test]
fn recorded_completion() {
    recorded(0x801c_e2e0..0x801c_ecc0, 37, memory, select, differential);
}
#[test]
fn recorded_requests() {
    recorded(0x801c_ecc0..0x801c_fa70, 46, memory, select, differential);
}
#[test]
fn recorded_queues_and_errors() {
    recorded(0x801c_fa70..0x801d_1060, 22, memory, select, differential);
}

#[test]
fn mirrored_start_redirects_file_length() {
    let mut m = memory();
    let mut c = example(0x801c_a9c0, 32, &mut m);
    m.write_u32(SDA - TABLE, NODE).unwrap();
    m.write_u32(DATA + 8, 123).unwrap();
    m.write_u32(NODE + 8, 456).unwrap();
    assert_eq!(lookup::open(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(word(&m, SDA - TABLE), Some(DATA));
    assert_eq!(word(&m, SDA - TABLE + 4), Some(123));
    assert_eq!(c.gpr[5], 123);
}

#[test]
fn invalid_redirect_leaves_descriptor_untouched() {
    let mut m = memory();
    let mut c = example(0x801c_a9c0, 32, &mut m);
    m.write_u32(FILE + 4, END - 8).unwrap();
    decline(lookup::open, &mut c, &mut m);
    assert_eq!(word(&m, SDA - TABLE), Some(DATA));
}

#[test]
fn signed_read_offset_preserves_shift_carry() {
    let mut m = memory();
    for (offset, words, carry) in [(-5, -2, 1), (-4, -1, 0), (3, 0, 0), (4, 1, 0)] {
        let mut c = example(0x801c_aab8, 0, &mut m);
        c.gpr[29] = offset as u32;
        c.gpr[30] = NODE;
        m.write_u32(FILE + 48, 12).unwrap();
        assert_eq!(file::submit::<true>(&mut c, &mut m), Some(0x801c_ecc0));
        assert_eq!(c.gpr[6], (12 + words) as u32);
        assert_eq!((c.xer >> 29) & 1, carry);
        assert_eq!(word(&m, FILE + 56), Some(NODE));
    }
}

#[test]
fn queue_unlinks_before_clearing_node() {
    let mut m = memory();
    let mut c = example(0x801c_fa70, 0, &mut m);
    assert_eq!(queue::init(&mut c, &mut m), Some(c.lr & !3));
    for i in 0..4 {
        let head = HEADS + i * 8;
        c.pc = 0x801c_fad0;
        c.gpr[30] = i;
        c.gpr[31] = NODE;
        assert_eq!(queue::insert(&mut c, &mut m), Some(RESTORE));
        assert_eq!(
            (word(&m, head), word(&m, head + 4)),
            (Some(NODE), Some(NODE))
        );
        c.pc = 0x801c_fb5c;
        c.gpr[31] = i;
        assert_eq!(queue::unlink(&mut c, &mut m), Some(RESTORE));
        assert_eq!(
            (word(&m, head), word(&m, head + 4)),
            (Some(head), Some(head))
        );
        assert_eq!(
            (word(&m, NODE), word(&m, NODE + 4)),
            (Some(head), Some(head))
        );
        c.pc = c.lr;
        assert_eq!(queue::detach(&mut c, &mut m), Some(0x801c_fbac));
        assert_eq!((word(&m, NODE), word(&m, NODE + 4)), (Some(0), Some(0)));
    }
}

#[test]
fn bad_successor_prevents_partial_unlink() {
    let mut m = memory();
    let mut c = example(0x801c_fb5c, 0, &mut m);
    m.write_u32(NODE, END - 4).unwrap();
    decline(queue::unlink, &mut c, &mut m);
    assert_eq!(word(&m, HEADS), Some(NODE));
}

#[test]
fn transfer_limit_and_word_addressing() {
    let mut m = memory();
    let mut c = example(0x801c_de90, 0, &mut m);
    m.write_u32(FILE + 20, 0x80005).unwrap();
    m.write_u32(FILE + 32, 4).unwrap();
    m.write_u32(FILE + 16, 6).unwrap();
    m.write_u32(FILE + 24, DATA).unwrap();
    assert_eq!(state::remaining(&mut c, &mut m), Some(0x801c_dea8));
    c.pc = 0x801c_dea8;
    assert_eq!(state::chunk::<true>(&mut c, &mut m), Some(DISABLE));
    assert_eq!(word(&m, FILE + 28), Some(0x80000));
    c.pc = 0x801c_df40;
    assert_eq!(state::read(&mut c, &mut m), Some(0x801d_2f20));
    assert_eq!((c.gpr[3], c.gpr[4], c.gpr[5]), (DATA + 4, 0x80000, 7));
}

#[test]
fn cancellation_overlapping_progress_is_reloaded() {
    let mut m = memory();
    let mut c = example(0x801c_e54c, 32, &mut m);
    m.write_u32(SDA - 0x4d40, u32::MAX).unwrap();
    c.gpr[4] = 1;
    assert_eq!(completion::advance(&mut c, &mut m), Some(0x801c_e5c8));
    assert_eq!(c.gpr[0], 0);
    assert_eq!(word(&m, SDA - 0x4d40), Some(0));
}

#[test]
fn cancel_calls_client_with_saved_command() {
    let mut m = memory();
    let mut c = example(0x801c_f0b8, 0, &mut m);
    c.gpr[30] = NODE + 3;
    assert_eq!(request::callback(&mut c, &mut m), Some(NODE));
    assert_eq!((c.gpr[3], c.gpr[4]), (0, FILE));
    assert_eq!((c.ctr, c.lr, c.calls), (NODE + 3, 0x801c_f0cc, 8));
}

#[test]
fn short_command_declines_before_frame_save() {
    let mut m = memory();
    let mut c = example(0x801c_ecc0, 0, &mut m);
    c.gpr[3] = END - 40;
    decline(request::begin::<false>, &mut c, &mut m);
    c.pc = 0x801c_edb0;
    decline(request::begin::<true>, &mut c, &mut m);
}
