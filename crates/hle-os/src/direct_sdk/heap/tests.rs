//! Exercise the heap helpers with synthetic records. The optional E1
//! recording supplies code only, never heap contents.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const STACK: u32 = 0x8002_0100;
const LIST: u32 = 0x9003_0100;
const NODE: u32 = 0x8004_0100;
const NEXT: u32 = 0x9005_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, LIST, NODE, NEXT] {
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
        15,
        16,
        19,
        20,
        21,
        127,
        255,
        256,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let node = NODE + n;
    let list = LIST + n;
    let next = NEXT + n;
    c.pc = pc;
    c.calls = 3;
    c.cycles = 17;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[1] = sp;
    c.gpr[3] = list;
    c.gpr[4] = node;
    c.gpr[5] = next;
    c.gpr[6] = node;
    c.gpr[7] = v;
    c.gpr[8] = next;
    c.gpr[10] = next;
    c.gpr[13] = list + 0x4c70;
    c.gpr[26] = list;
    c.gpr[27] = v;
    c.gpr[28] = v;
    c.gpr[29] = node;
    c.gpr[30] = next;
    c.gpr[31] = node.wrapping_sub(v);
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, list, node, next] {
        for j in (0..112).step_by(4) {
            m.write_u32(addr - 40 + j, seed.rotate_left(j % 31) ^ j)
                .unwrap();
        }
    }
    m.write_u32(list, v).unwrap();
    m.write_u32(list + 4, seed).unwrap();
    m.write_u32(list + 12, v).unwrap();
    m.write_u32(list + 24, if i & 16 == 0 { v } else { seed })
        .unwrap();
    m.write_u32(list + 28, if i & 16 == 0 { seed } else { v })
        .unwrap();
    m.write_u32(node + 4, v).unwrap();
    m.write_u32(node + 8, v).unwrap();
    m.write_u32(node + 12, seed).unwrap();
    m.write_u32(sp + 8, node).unwrap();
    m.write_u32(sp + 12, node.wrapping_add(v)).unwrap();
    match pc {
        0x801d_3960 | 0x801d_3ad4 | 0x801d_3b04 | 0x801d_3b34 | 0x801d_3da0 | 0x801d_3dd0
        | 0x801d_3e00 | 0x801d_3990 | 0x801d_3ab4 | 0x801d_3ae4 | 0x801d_3b14 | 0x801d_3b44
        | 0x801d_3d80 | 0x801d_3db0 | 0x801d_3de0 => c.gpr[3] = v,
        0x801d_3e8c | 0x801d_3e90 => c.gpr[10] = v,
        0x801d_3ea0 | 0x801d_3ea4 => c.gpr[29] = next.wrapping_add(v),
        0x801d_3ecc | 0x801d_3f50 | 0x801d_4314 => c.gpr[8] = v,
        0x801d_3f20 | 0x801d_3f28 => c.gpr[6] = next.wrapping_add(v),
        0x801d_3f90 | 0x801d_42dc => c.gpr[4] = v,
        0x801d_4028 => c.gpr[3] = v,
        0x801d_4278 | 0x801d_4298 => c.gpr[6] = v,
        0x801d_42a0 => c.gpr[8] = v,
        0x801d_3fc4 if i >= 32 => c.gpr[26] = (node | MIRROR).wrapping_sub(i - 32),
        0x801d_4210 if i >= 32 => {
            c.gpr[4] = (sp | MIRROR) - 16 + n;
            c.gpr[3] = (sp | MIRROR) - 8 + n;
        }
        0x801d_42c0 if i >= 32 => c.gpr[8] = (sp | MIRROR) - 4 + n,
        0x801d_42f0 if i >= 32 => c.gpr[3] = (sp | MIRROR) + 4 + n,
        0x801d_3f04 | 0x801d_434c if i >= 32 => c.gpr[5] = (list | MIRROR) - 12 + n,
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
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    for r in [1, 3, 4, 5, 6, 8, 10, 26, 29, 30] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[13] = END + 0x4c70;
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
fn recorded_subtree() {
    recorded(0x801d_3880..0x801d_39c0, 14, memory, select, differential);
}
#[test]
fn recorded_registration() {
    recorded(0x801d_39c0..0x801d_3b80, 39, memory, select, differential);
}
#[test]
fn recorded_lookup() {
    recorded(0x801d_3cf0..0x801d_3e30, 26, memory, select, differential);
}
#[test]
fn recorded_split() {
    recorded(0x801d_3e30..0x801d_4060, 31, memory, select, differential);
}
#[test]
fn recorded_recycling() {
    recorded(0x801d_4210..0x801d_4380, 18, memory, select, differential);
}

#[test]
fn lookup_checks_each_bound_only_when_reached() {
    let mut m = memory();
    let mut c = example(0x801d_38ac, 0, &mut m);
    c.gpr[3] = END - 28;
    m.write_u32(END - 4, 10).unwrap();
    c.gpr[28] = 9;
    assert_eq!(
        search::low::<28, 0x801d_3984>(&mut c, &mut m),
        Some(0x801d_3984)
    );
    c.gpr[28] = 10;
    assert_eq!(
        search::low::<28, 0x801d_3984>(&mut c, &mut m),
        Some(0x801d_38b8)
    );
    c.pc = 0x801d_38b8;
    decline(search::high::<28, 0x801d_3984>, &mut c, &mut m);
    c.gpr[3] = NODE;
    m.write_u32(NODE + 28, 11).unwrap();
    assert_eq!(
        search::high::<28, 0x801d_3984>(&mut c, &mut m),
        Some(0x801d_38c4)
    );
    c.gpr[28] = 11;
    assert_eq!(
        search::high::<28, 0x801d_3984>(&mut c, &mut m),
        Some(0x801d_3984)
    );
}

#[test]
fn registration_preserves_children_until_list_initialization() {
    let mut m = memory();
    let mut c = example(0x801d_39d4, 0, &mut m);
    m.write_u32(LIST + 12, 0xabcdef).unwrap();
    c.gpr[3..8].copy_from_slice(&[LIST, 17, NODE, NEXT, 0x1234]);
    assert_eq!(search::initialize(&mut c, &mut m), Some(0x801d_55c0));
    assert_eq!(c.lr, 0x801d_39fc);
    assert_eq!((c.gpr[3], c.gpr[4]), (LIST + 12, 4));
    for (offset, value) in [(0, 17), (12, 0xabcdef), (24, NODE), (28, NEXT), (56, 0x34)] {
        assert_eq!(word(&m, LIST + offset), Some(value));
    }
}

#[test]
fn split_requires_a_header_and_one_more_word() {
    let mut m = memory();
    let mut c = example(0x801d_3ea4, 0, &mut m);
    for gap in [0, 15, 16, 19, 20, 21] {
        c.gpr[5] = NODE;
        c.gpr[29] = NODE + gap;
        assert_eq!(
            blocks::prefix::<false>(&mut c, &mut m),
            Some(if gap < 20 { 0x801d_3ec4 } else { 0x801d_3eb0 })
        );
        c.gpr[30] = NEXT;
        c.gpr[6] = NEXT + gap;
        assert_eq!(
            blocks::suffix::<false>(&mut c, &mut m),
            Some(if gap < 20 { 0x801d_3f48 } else { 0x801d_3f34 })
        );
    }
}

#[test]
fn used_header_and_free_header_keep_distinct_sizes_and_tags() {
    let mut m = memory();
    let mut c = example(0x801d_3fc4, 0, &mut m);
    c.gpr[28] = 1;
    c.gpr[30] = NODE + 64;
    c.gpr[31] = NODE - 9;
    m.write_u16(LIST + 16, 0xabcd).unwrap();
    m.write_u32(LIST + 12, NEXT).unwrap();
    assert_eq!(blocks::used(&mut c, &mut m), Some(0x801d_4014));
    assert_eq!(word(&m, NODE), Some(0x5544_89cd));
    assert_eq!(word(&m, NODE + 4), Some(48));
    assert_eq!(word(&m, NODE + 8), Some(NEXT));
    assert_eq!(word(&m, NODE + 12), Some(0));
    c.pc = 0x801d_4314;
    c.gpr[5] = NODE;
    c.gpr[6] = NODE + 16;
    c.gpr[8] = 0;
    assert_eq!(free::<5, 6, 0x801d_434c>(&mut c, &mut m), Some(0x801d_434c));
    assert_eq!(word(&m, NODE), Some(0x4652_0000));
    assert_eq!(word(&m, NODE + 4), Some(0));
}

#[test]
fn coalescing_reads_successor_after_stack_update() {
    let mut m = memory();
    let mut c = example(0x801d_42c0, 0, &mut m);
    let prev = (STACK | MIRROR) - 4;
    c.gpr[8] = prev;
    m.write_u32(STACK + 4, 0).unwrap();
    m.write_u32(STACK + 8, NEXT).unwrap();
    assert_eq!(recycle::merge_before(&mut c, &mut m), Some(0x801d_42dc));
    assert_eq!(c.gpr[4], prev);
    assert_eq!(word(&m, STACK + 8), Some(prev));
}

#[test]
fn incomplete_headers_and_invalid_links_decline_before_writing() {
    let mut m = memory();
    let mut c = example(0x801d_39d4, 0, &mut m);
    c.gpr[3] = END - 59;
    decline(search::initialize, &mut c, &mut m);
    c.pc = 0x801d_3fc4;
    c.gpr[26] = END - 17;
    decline(blocks::used, &mut c, &mut m);
    c.pc = 0x801d_4020;
    c.gpr[26] = LIST;
    c.gpr[29] = END - 15;
    decline(blocks::first_used, &mut c, &mut m);
    c.pc = 0x801d_4210;
    c.gpr[3] = 0xcc00_0000;
    decline(recycle::capture, &mut c, &mut m);
}

#[test]
fn wrapped_stack_frame_is_not_partially_saved() {
    let mut m = memory();
    let mut c = example(0x801d_3880, 0, &mut m);
    c.gpr[1] = 16;
    decline(search::begin::<false>, &mut c, &mut m);
    c.gpr[1] = END - 4;
    decline(search::begin::<false>, &mut c, &mut m);
}
