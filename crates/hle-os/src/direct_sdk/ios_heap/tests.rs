//! Differential checks and fault-retry tests for all 66 IOS heap blocks.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const NODE_A: u32 = 0x8004_0200;
const NODE_B: u32 = 0x8005_0200;
const NODE_C: u32 = 0x8006_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 1024, NODE_A, NODE_B, NODE_C, 0x803d_9e00] {
        m.mark_code(addr, 16384).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        7,
        8,
        16,
        31,
        32,
        64,
        128,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
        MAGIC_FREE,
        MAGIC_USED,
        MAGIC_ALIGNED,
    ][i as usize % 16];
    let sp = STACK + n;
    let a = NODE_A + n;
    let b = NODE_B + n;
    let d = NODE_C + n;
    let slot = HEAPS + (i % 8) * 16;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = a;
    c.gpr[4] = b;
    c.gpr[5] = a;
    c.gpr[6] = b;
    c.gpr[7] = a;
    c.gpr[8] = a;
    c.gpr[9] = d;
    c.gpr[28] = i % 8;
    c.gpr[29] = i % 8;
    c.gpr[30] = v;
    c.gpr[31] = i % 8;

    for base in [sp, a, b, d, HEAPS] {
        for off in (0..=160).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 4, 8, 12, 16, 20, 24, 28, 32] {
            m.write_u32(base + off, v).unwrap();
        }
    }

    match pc {
        0x8022_5da8 => c.gpr[29] = if i % 2 == 0 { a & !31 } else { a + 1 },
        0x8022_5db0 => m.write_u32(HEAPS, if i % 2 == 0 { 0 } else { v }).unwrap(),
        0x8022_5dc4 | 0x8022_5dd4 => {
            c.gpr[4] = HEAPS;
            m.write_u32(HEAPS + 16, if i % 2 == 0 { 0 } else { v })
                .unwrap();
            m.write_u32(HEAPS + 32, if i % 2 == 0 { 0 } else { v })
                .unwrap();
        }
        0x8022_5e38 => c.gpr[31] = v,
        0x8022_5e48 => {
            c.gpr[31] = i % 8;
            c.gpr[30] = 0x1000 + v;
            c.gpr[29] = if i < 32 {
                a
            } else {
                // Partial overlap into desc + 12 that still leaves a valid MEM1 pointer.
                (slot + 14 + (i % 2)) | MIRROR
            };
        }
        0x8022_5ee0 | 0x8022_5f08 => {
            c.gpr[28] = v;
            c.gpr[29] = v;
        }
        0x8022_5f18 => {
            c.gpr[28] = i % 8;
            m.write_u32(slot, if i % 2 == 0 { 0 } else { a }).unwrap();
        }
        0x8022_5f38 => {
            c.gpr[4] = slot;
            c.gpr[30] = [32, 64, 128, 256][i as usize % 4];
        }
        0x8022_5f48 => {
            c.gpr[8] = a;
            c.gpr[30] = [32, 64, 128, 256][i as usize % 4];
            c.gpr[6] = c.gpr[30] - 1;
            c.gpr[29] = v;
        }
        0x8022_5f74 => {
            c.gpr[7] = v;
            c.gpr[29] = seed & 0xff;
            c.gpr[0] = (i % 8) * 16;
        }
        0x8022_5f80 | 0x8022_5fa4 => c.gpr[5] = if i % 2 == 0 { 0 } else { v },
        0x8022_5f88 => {
            c.gpr[5] = b;
            c.gpr[7] = v;
        }
        0x8022_5f9c => c.gpr[8] = if i % 2 == 0 { 0 } else { v },
        0x8022_5fac => {
            c.gpr[5] = a;
            c.gpr[30] = [32, 64, 128, 256][i as usize % 4];
            c.gpr[29] = (i % 8) * 32;
            m.write_u32(a + 4, (i % 12) * 32).unwrap();
        }
        0x8022_5fd4 => {
            c.gpr[5] = a;
            if i < 32 {
                c.gpr[29] = (i % 4) * 32;
                c.gpr[8] = (i % 4) * 8;
            } else {
                // Force tail to overlap a + 4..a + 16 via uncached mirror.
                c.gpr[29] = (-(12i32) + (i % 8) as i32) as u32;
                c.gpr[8] = MIRROR;
            }
            m.write_u32(a + 12, if i % 3 == 0 { 0 } else { b }).unwrap();
        }
        0x8022_600c => {
            c.gpr[5] = a;
            c.gpr[6] = if i < 32 { b } else { (a + n) | MIRROR };
            c.gpr[9] = if i % 2 == 0 { 0 } else { d };
        }
        0x8022_603c => {
            c.gpr[5] = a;
            c.gpr[4] = if i < 32 { b } else { (a + n) | MIRROR };
            m.write_u32(a + 12, if i % 2 == 0 { 0 } else { d }).unwrap();
        }
        0x8022_6050 => {
            c.gpr[5] = a;
            c.gpr[4] = if i < 32 { b } else { (a + n) | MIRROR };
            c.gpr[8] = if i % 2 == 0 { 0 } else { v };
        }
        0x8022_6074 => {
            c.gpr[31] = a + 32;
            c.gpr[5] = b;
        }
        0x8022_60f0 => c.gpr[29] = v,
        0x8022_60f8 => {
            c.gpr[29] = i % 8;
            m.write_u32(slot, if i % 2 == 0 { 0 } else { a }).unwrap();
        }
        0x8022_611c => {
            c.gpr[4] = a;
            c.gpr[30] = a.wrapping_add([0, 15, 16, 17, 64][i as usize % 5]);
        }
        0x8022_6128 => {
            c.gpr[5] = slot;
            c.gpr[4] = a;
            m.write_u32(slot + 8, 64).unwrap();
            c.gpr[30] = a.wrapping_add([32, 64, 65, 128][i as usize % 4]);
        }
        0x8022_6138 => {
            c.gpr[30] = a + 32;
            m.write_u32(a + 16, v).unwrap();
        }
        0x8022_614c => {
            c.gpr[6] = a;
            m.write_u32(a + 8, b).unwrap();
            m.write_u32(b, v).unwrap();
        }
        0x8022_6160 => {
            c.gpr[6] = a;
            c.gpr[5] = if i < 32 {
                slot
            } else {
                (a.wrapping_sub(12) + n) | MIRROR
            };
        }
        0x8022_6184 => {
            c.gpr[0] = v;
            c.gpr[6] = [0, 7, 32, 0x8000_0000][i as usize % 4];
        }
        0x8022_618c => c.gpr[0] = if i % 2 == 0 { 0 } else { v },
        0x8022_6190 | 0x8022_6198 => c.gpr[7] = if i % 2 == 0 { 0 } else { v },
        0x8022_61a0 => {
            c.gpr[6] = v;
            c.gpr[7] = [0, 8, 64, 0x8000_0000][i as usize % 4];
        }
        0x8022_61a8 => {
            c.gpr[6] = a;
            c.gpr[7] = if i < 32 {
                b
            } else {
                (a.wrapping_sub(4) + (i % 8)) | MIRROR
            };
            m.write_u32(b + 12, if i % 2 == 0 { 0 } else { d }).unwrap();
        }
        0x8022_61cc => {
            c.gpr[6] = a;
            c.gpr[5] = if i < 32 { slot } else { (a + n) | MIRROR };
            c.gpr[4] = if i % 2 == 0 { 0 } else { b };
        }
        0x8022_61e8 => {
            c.gpr[4] = b;
            c.gpr[6] = if i % 2 == 0 { 0 } else { a };
        }
        0x8022_61ec => c.gpr[6] = if i % 2 == 0 { 0 } else { v },
        0x8022_61f4 => {
            c.gpr[6] = a;
            m.write_u32(a + 4, 32).unwrap();
            m.write_u32(a + 12, if i % 2 == 0 { a + 48 } else { b })
                .unwrap();
        }
        0x8022_621c | 0x8022_6220 => {
            c.gpr[6] = a;
            c.gpr[5] = b;
            c.gpr[4] = if i < 32 {
                d
            } else {
                (a.wrapping_sub(4) + (i % 8)) | MIRROR
            };
            m.write_u32(a + 8, if i % 2 == 0 { 0 } else { d }).unwrap();
        }
        0x8022_6240 => {
            c.gpr[5] = a;
            m.write_u32(a + 4, 32).unwrap();
            m.write_u32(a + 12, if i % 2 == 0 { a + 48 } else { b })
                .unwrap();
        }
        0x8022_6268 | 0x8022_626c => {
            c.gpr[5] = a;
            c.gpr[6] = b;
            c.gpr[4] = if i < 32 {
                d
            } else {
                (a.wrapping_sub(4) + (i % 4)) | MIRROR
            };
        }
        _ => {}
    }

    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for j in 0..32 {
            assert_eq!(c.gpr[j], expected.gpr[j], "r{j} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_ios_heap() {
    recorded(0x8022_5d80..0x8022_62b0, 66, memory, select, differential)
}

#[test]
fn create_init_faults_cleanly_when_tag_store_corrupts_head_pointer() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.pc = 0x8022_5e48;
    c.gpr[31] = 0;
    c.gpr[30] = 0x100;
    // Exact mirror overlap onto desc + 12 turns the reloaded head into 0xbabe_0000 (invalid RAM).
    c.gpr[29] = (HEAPS + 12) | MIRROR;
    decline(create::init, &mut c, &mut m);
}

#[test]
fn late_faults_leave_no_partial_state() {
    let mut m = memory();

    let mut c = Cpu::new();
    c.pc = 0x8022_5d80;
    c.gpr[1] = END - 4;
    decline(enter_two_args, &mut c, &mut m);

    c.pc = 0x8022_5eb0;
    c.gpr[1] = END - 4;
    decline(alloc::enter, &mut c, &mut m);

    c.pc = 0x8022_5e90;
    c.gpr[1] = END - 0x24;
    decline(epilogue::<29>, &mut c, &mut m);

    c.pc = 0x8022_6088;
    c.gpr[1] = END - 0x24;
    decline(epilogue::<28>, &mut c, &mut m);

    // alloc::split: first store valid, final tail.next store out of range.
    c = Cpu::new();
    c.pc = 0x8022_5fd4;
    c.gpr[5] = NODE_A;
    c.gpr[29] = (END - 12).wrapping_sub(NODE_A).wrapping_sub(HEADER);
    c.gpr[8] = 0;
    decline(alloc::split, &mut c, &mut m);

    // alloc::claim<true, true>: r6 valid, node.prev out of range.
    c = Cpu::new();
    c.pc = 0x8022_600c;
    c.gpr[6] = NODE_B;
    c.gpr[5] = END - 8;
    decline(alloc::claim::<true, true>, &mut c, &mut m);

    // alloc::next<true>: read valid, head store invalid.
    c = Cpu::new();
    c.pc = 0x8022_603c;
    c.gpr[5] = NODE_A;
    c.gpr[4] = END - 12;
    decline(alloc::next::<true>, &mut c, &mut m);

    // alloc::detach: read valid, r4.prev valid, r5.next invalid.
    c = Cpu::new();
    c.pc = 0x8022_6050;
    c.gpr[5] = END - 12;
    c.gpr[4] = NODE_B;
    decline(alloc::detach, &mut c, &mut m);

    // alloc::align_header: tag valid, back-pointer invalid.
    c = Cpu::new();
    c.pc = 0x8022_6074;
    c.gpr[31] = END + 8;
    decline(alloc::align_header, &mut c, &mut m);

    // free::used_header: first read valid, dereferenced header invalid.
    c = Cpu::new();
    c.pc = 0x8022_614c;
    c.gpr[6] = NODE_A;
    m.write_u32(NODE_A + 8, END).unwrap();
    decline(free::used_header, &mut c, &mut m);

    // free::insert_after: r6 valid, r7.next invalid.
    c = Cpu::new();
    c.pc = 0x8022_61a8;
    c.gpr[6] = NODE_A;
    c.gpr[7] = END - 12;
    decline(free::insert_after, &mut c, &mut m);

    // free::insert_head: r6 valid, r5.head invalid.
    c = Cpu::new();
    c.pc = 0x8022_61cc;
    c.gpr[6] = NODE_A;
    c.gpr[5] = END - 12;
    decline(free::insert_head, &mut c, &mut m);

    // free::merge_next<true>: link store valid, next.size invalid.
    c = Cpu::new();
    c.pc = 0x8022_621c;
    c.gpr[4] = NODE_C;
    c.gpr[6] = NODE_A;
    c.gpr[5] = END - 4;
    decline(free::merge_next::<true>, &mut c, &mut m);

    // free::merge_prev<true>: link store valid, node.size invalid.
    c = Cpu::new();
    c.pc = 0x8022_6268;
    c.gpr[4] = NODE_C;
    c.gpr[5] = NODE_A;
    c.gpr[6] = END - 4;
    decline(free::merge_prev::<true>, &mut c, &mut m);
}

#[test]
fn overlapping_reloads_match_store_order() {
    let mut m = memory();

    // alloc::next<true> with 1-byte shifted mirror overlap on r5 + 12.
    let mut c = Cpu::new();
    c.pc = 0x8022_603c;
    c.gpr[5] = NODE_A;
    c.gpr[4] = (NODE_A + 1) | MIRROR;
    m.write_u32(NODE_A + 12, 0x1122_3344).unwrap();
    m.write_u32(NODE_A + 16, 0x5566_7788).unwrap();
    assert_eq!(alloc::next::<true>(&mut c, &mut m), Some(0x8022_6050));
    assert_eq!(c.gpr[0], 0x1122_3344);
    assert_eq!(c.gpr[4], 0x1111_2233);

    // free::insert_after with prev == node via mirror: r7 + 12 overwrites r6 + 12 with node.
    c = Cpu::new();
    c.pc = 0x8022_61a8;
    c.gpr[6] = NODE_A;
    c.gpr[7] = NODE_A | MIRROR;
    m.write_u32(NODE_A + 12, 0).unwrap();
    assert_eq!(free::insert_after(&mut c, &mut m), Some(0x8022_61c4));
    assert_eq!(c.gpr[0], 0);
    assert_eq!(c.gpr[4], NODE_A);
    assert_eq!(word(&m, NODE_A + 8), Some(NODE_A | MIRROR));
    assert_eq!(word(&m, NODE_A + 12), Some(NODE_A));
}
