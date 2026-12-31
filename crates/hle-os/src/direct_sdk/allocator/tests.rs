//! Heap and list helpers with synthetic state and optional recorded code.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const STACK: u32 = 0x8002_0100;
const HEAP: u32 = 0x9003_0100;
const NODE: u32 = 0x8004_0100;
const TAIL: u32 = 0x9005_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, HEAP, NODE, TAIL] {
        m.mark_code(addr - 128, 512).unwrap();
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
        15,
        16,
        63,
        64,
        72,
        99,
        100,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let heap = HEAP + n;
    let node = NODE + n;
    let tail = TAIL + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[1] = sp;
    c.gpr[3] = heap;
    c.gpr[4] = v;
    c.gpr[5] = 1 << (i % 8);
    c.gpr[6] = node;
    c.gpr[8] = !c.gpr[5].wrapping_sub(1);
    c.gpr[9] = c.gpr[8];
    c.gpr[11] = node;
    c.gpr[12] = node;
    c.gpr[27] = heap;
    c.gpr[28] = v;
    c.gpr[29] = heap;
    c.gpr[30] = heap;
    c.gpr[31] = heap;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, heap, node, tail] {
        for j in (0..160).step_by(4) {
            m.write_u32(addr - 48 + j, seed.rotate_left(j % 31) ^ j)
                .unwrap();
        }
    }
    m.write_u32(heap + 24, node).unwrap();
    m.write_u32(heap + 28, node.wrapping_add(v)).unwrap();
    m.write_u32(heap + 56, i).unwrap();
    m.write_u32(heap + 60, node).unwrap();
    m.write_u32(heap + 64, node.wrapping_add(v)).unwrap();
    m.write_u16(heap + 78, i as u16).unwrap();
    m.write_u32(node + 4, if i & 16 == 0 { v } else { seed })
        .unwrap();
    m.write_u32(node + 12, v).unwrap();
    match pc {
        0x801d_40d8 => c.gpr[11] = v,
        0x801d_40f8 | 0x801d_41d4 => c.gpr[12] = v,
        0x801d_4100 | 0x801d_44ac | 0x801d_44c8 => c.gpr[31] = v,
        0x801d_41ac => c.gpr[10] = v,
        0x801d_41cc => c.gpr[11] = v,
        0x801d_4380 | 0x801d_4b80 if i >= 16 => c.gpr[3] = seed,
        0x801d_43a8 | 0x801d_4ba8 => c.gpr[6] = heap.wrapping_add(v),
        0x801d_43d4 if i >= 32 => m.write_u32(heap + 24, (sp | MIRROR) + n + 8).unwrap(),
        0x801d_4490 | 0x801d_4c70 => c.gpr[30] = v,
        0x801d_4524 => {
            c.gpr[4] = node + 16;
            c.gpr[5] = v;
        }
        0x801d_4564 => {
            c.gpr[30] = node;
            c.gpr[29] = v;
        }
        0x801d_46ac => {
            c.gpr[29] = v;
            c.gpr[30] = if i < 32 { node } else { (sp | MIRROR) + 4 + n };
        }
        0x801d_46d0 | 0x801d_4824 => c.gpr[3] = v,
        0x801d_4748 => {
            c.gpr[31] = if i < 32 {
                node + 16
            } else {
                (sp | MIRROR) + 16 + n
            }
        }
        0x801d_4780 => c.gpr[5] = node,
        0x801d_489c => c.gpr[31] = v,
        0x801d_48b4 => {
            c.gpr[31] = c.gpr[5];
            c.gpr[4] = c.gpr[8];
        }
        0x801d_48fc => c.gpr[6] = v,
        0x801d_4964 => c.gpr[30] = v,
        0x801d_4c8c => c.gpr[29] = v,
        0x801d_4c94 => {
            c.gpr[29] = c.gpr[5];
            c.gpr[30] = v;
        }
        0x801d_4ef0 => c.gpr[31] = v,
        0x801d_4f04 => {
            c.gpr[31] = if i < 32 {
                node
            } else {
                (heap | MIRROR) + 48 + i - 32
            }
        }
        0x801d_504c => m.write_u32(heap + 28, node).unwrap(),
        0x801d_5540 => m.write_u32(heap, node).unwrap(),
        0x801d_55e0 => m.write_u32(heap, v).unwrap(),
        0x801d_55ec | 0x801d_5618 | 0x801d_56d0 => {
            c.gpr[4] = node;
            m.write_u32(heap + 4, tail).unwrap();
            m.write_u16(heap + 8, v as u16).unwrap();
            m.write_u16(heap + 10, n as u16).unwrap();
            if pc == 0x801d_55ec && i >= 32 {
                c.gpr[4] = (heap | MIRROR) + 8 - n;
            }
            if pc == 0x801d_5618 && i >= 32 {
                m.write_u32(heap + 4, (heap | MIRROR) + 4 - n).unwrap();
            }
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
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    for r in [1, 3, 4, 5, 6, 11, 12, 27, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == result);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_head() {
    recorded(0x801d_4060..0x801d_4140, 10, memory, select, differential);
}
#[test]
fn recorded_tail() {
    recorded(0x801d_4140..0x801d_4210, 8, memory, select, differential);
}
#[test]
fn recorded_creation_and_allocation() {
    recorded(0x801d_4380..0x801d_4510, 14, memory, select, differential);
}
#[test]
fn recorded_resize_and_free() {
    recorded(0x801d_4510..0x801d_47e0, 21, memory, select, differential);
}
#[test]
fn recorded_queries() {
    recorded(0x801d_47e0..0x801d_4aa0, 22, memory, select, differential);
}
#[test]
fn recorded_frame() {
    recorded(0x801d_4b80..0x801d_50b0, 26, memory, select, differential);
}
#[test]
fn recorded_allocators_and_lists() {
    recorded(0x801d_54a0..0x801d_56e0, 12, memory, select, differential);
}

#[test]
fn only_forward_search_publishes_mode_in_r7() {
    let mut m = memory();
    for tail in [false, true] {
        let mut c = example(if tail { 0x801d_4140 } else { 0x801d_4060 }, 0, &mut m);
        c.gpr[7] = 0x1122_3344;
        m.write_u16(HEAP + 78, 0xabcd).unwrap();
        if tail {
            assert_eq!(scan::begin::<true>(&mut c, &mut m), Some(0x801d_41cc));
            assert_eq!(c.gpr[7], 0x1122_3344);
        } else {
            assert_eq!(scan::begin::<false>(&mut c, &mut m), Some(0x801d_40f8));
            assert_eq!(c.gpr[7], 0xabcd);
        }
    }
}

#[test]
fn resize_reloads_size_after_lock() {
    let mut m = memory();
    let mut c = example(0x801d_4524, 0, &mut m);
    c.gpr[5] = 31;
    m.write_u32(NODE + 4, 16).unwrap();
    m.write_u32(HEAP + 56, 4).unwrap();
    assert_eq!(expand::resize(&mut c, &mut m), Some(0x801d_4550));
    c.pc = 0x801d_4550;
    assert_eq!(
        check_lock::<3, 0x801d_4564>(&mut c, &mut m),
        Some(0x801d_455c)
    );
    c.pc = 0x801d_455c;
    assert_eq!(lock(&mut c, &mut m), Some(0x801b_2e60));
    c.pc = c.lr;
    m.write_u32(NODE + 4, 48).unwrap();
    assert_eq!(expand::current(&mut c, &mut m), Some(0x801d_46ac));
    assert_eq!((c.gpr[26], c.gpr[29]), (48, 32));
    c.pc = 0x801d_46ac;
    assert_eq!(expand::shrink(&mut c, &mut m), Some(0x801d_4210));
    assert_eq!(word(&m, STACK + 8), Some(NODE + 48));
    assert_eq!(word(&m, STACK + 12), Some(NODE + 64));
    assert_eq!(word(&m, NODE + 4), Some(32));
}

#[test]
fn capacity_preserves_carry_for_negative_alignment() {
    let mut m = memory();
    for (value, magnitude, carry) in [
        (0, 0, false),
        (16, 16, false),
        (0xffff_fff0, 16, true),
        (0x8000_0000, 0x8000_0000, false),
    ] {
        let mut c = example(0x801d_4860, 0, &mut m);
        c.gpr[4] = value;
        assert_eq!(scan::maximum(&mut c, &mut m), Some(0x801d_489c));
        assert_eq!(c.gpr[31], magnitude);
        assert_eq!(c.xer & guest_cpu::XER_CA != 0, carry);
    }
}

#[test]
fn embedded_links_follow_the_stride_and_only_the_count_wraps() {
    let mut m = memory();
    let mut c = example(0x801d_55c0, 0, &mut m);
    c.gpr[4] = 12;
    assert_eq!(list::init(&mut c, &mut m), Some(c.lr & !3));
    c.pc = 0x801d_55ec;
    c.gpr[4] = NODE;
    assert_eq!(list::first(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(word(&m, HEAP + 4), Some(NODE));
    m.write_u16(HEAP + 8, u16::MAX).unwrap();
    c.pc = 0x801d_5618;
    c.gpr[4] = TAIL;
    assert_eq!(list::tail(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(word(&m, TAIL + 12), Some(NODE));
    assert_eq!(word(&m, NODE + 16), Some(TAIL));
    assert_eq!(half(&m, HEAP + 8), Some(0));
    assert_eq!(c.gpr[0], 65536);
    c.pc = 0x801d_56d0;
    c.gpr[4] = NODE;
    assert_eq!(list::next(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(c.gpr[3], TAIL);
}

#[test]
fn tail_declines_redirects_and_invalid_previous_links_before_writes() {
    let mut m = memory();
    let mut c = example(0x801d_5618, 0, &mut m);
    for field in [4, 10] {
        c.gpr[4] = (HEAP | MIRROR) + field;
        decline(list::tail, &mut c, &mut m);
    }
    c.gpr[4] = NODE;
    m.write_u32(HEAP + 4, END - 7).unwrap();
    decline(list::tail, &mut c, &mut m);
}

#[test]
fn saved_state_reloads_aliased_heap_fields_in_order() {
    let mut m = memory();
    let mut c = example(0x801d_4f04, 0, &mut m);
    c.gpr[31] = (HEAP | MIRROR) + 60;
    c.gpr[29] = NODE;
    c.gpr[28] = 17;
    assert_eq!(frame::push(&mut c, &mut m), Some(0x801d_4f38));
    assert_eq!(word(&m, HEAP + 60), Some(17));
    assert_eq!(word(&m, HEAP + 64), Some(NODE));
    assert_eq!(word(&m, HEAP + 68), Some(c.gpr[31]));
    assert_eq!(word(&m, HEAP + 72), Some(NODE));
}

#[test]
fn bad_second_destinations_never_leave_partial_state() {
    let mut m = memory();
    let mut c = example(0x801d_43d4, 0, &mut m);
    m.write_u32(HEAP + 24, END - 15).unwrap();
    decline(expand::init, &mut c, &mut m);
    c.pc = 0x801d_46ac;
    c.gpr[30] = END - 7;
    decline(expand::shrink, &mut c, &mut m);
    c.pc = 0x801d_4f04;
    c.gpr[27] = 0xcc00_0000;
    c.gpr[31] = NODE;
    decline(frame::push, &mut c, &mut m);
}

#[test]
fn allocator_tail_call_preserves_link_and_call_count() {
    let mut m = memory();
    let mut c = example(0x801d_5540, 0, &mut m);
    let before = (c.lr, c.calls);
    m.write_u32(NODE, 0x8000_4003).unwrap();
    assert_eq!(list::invoke(&mut c, &mut m), Some(0x8000_4000));
    assert_eq!(c.ctr, 0x8000_4003);
    assert_eq!((c.lr, c.calls), before);
}
