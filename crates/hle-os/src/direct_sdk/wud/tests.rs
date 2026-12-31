//! CPU-step parity, mirrored stores, and failures before publication.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const SDA: u32 = 0x8005_0000;
const BANK: u32 = 0x9001_0800;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for a in [STACK - 768, SDA - 0x5100, BANK - 256, BANK + 0x1f00, STATE] {
        m.mark_code(a, 4096).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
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
        15,
        16,
        19,
        0xa7,
        255,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let n = i % 4;
    let base = BANK + n;
    let sp = STACK + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[1] = sp;
    c.gpr[13] = SDA;
    c.gpr[0] = v;
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[5] = base;
    c.gpr[6] = v;
    c.gpr[7] = base;
    c.gpr[16] = v;
    c.gpr[17] = v;
    c.gpr[21] = base;
    c.gpr[25] = base;
    c.gpr[27] = base;
    c.gpr[29] = v;
    c.gpr[30] = base;
    c.gpr[31] = base;
    for off in (0..=100).step_by(4) {
        m.write_u32(sp + off, seed.wrapping_add(off)).unwrap();
    }
    for off in [292, 548] {
        m.write_u32(sp + off, seed).unwrap();
    }
    m.write_u16(sp + 10, v as u16).unwrap();
    for a in [
        STATE + 14,
        STATE + 15,
        STATE + 16,
        STATE + 0x708,
        base + 14,
        base + 89,
        base + 92,
        base + 0x13d,
        base + 0x1a4,
        base + 0x6e9,
        base + 0x708,
        base + 0x8b8,
        base + 0x1f60,
        SDA - 0x4b2b,
        SDA - 0x4b43,
    ] {
        m.write_u8(a, v as u8).unwrap();
    }
    for a in [
        STATE + 8,
        STATE + 0x6ec,
        STATE + 0x6f0,
        STATE + 0x6f4,
        base + 0x740,
        SDA - 0x4b38,
        SDA - 0x4b50,
        SDA - 0x4b24,
        SDA - 0x5004,
    ] {
        m.write_u32(a, v).unwrap();
    }
    m.write_u32(
        0x8000_00f8,
        if i < 16 {
            0
        } else if i < 32 {
            4000
        } else {
            seed
        },
    )
    .unwrap();
    m.write_u32(SDA - 0x4b20, if i < 32 { v } else { seed })
        .unwrap();
    m.write_u8(SDA - 0x4b2a, if i < 32 { v as u8 } else { 0 })
        .unwrap();
    for j in 0..6 {
        m.write_u8(base + 64 + j, seed.wrapping_add(j) as u8)
            .unwrap();
    }
    match pc {
        0x801f_1cd4 | 0x801f_1d78 => c.gpr[27] = v,
        0x801f_20f8 => c.gpr[3] = base,
        0x801f_2144 => c.gpr[21] = v,
        0x801f_2bcc => {
            c.gpr[4] = v.wrapping_add([0, 499, 500, 501, u32::MAX, seed, 1, 2][i as usize % 8])
        }
        0x801f_2e3c | 0x801f_2ea0 | 0x801f_2ebc => {
            c.gpr[29] = base;
            c.gpr[12] = if i < 32 {
                base + 0x500
            } else {
                (base + 1) | MIRROR
            };
            c.gpr[11] = if i < 32 { base + 0x700 } else { base + 2 };
            for reg in [0, 4, 5, 6, 7, 8, 9, 10, 24, 25, 26, 27] {
                c.gpr[reg] &= 0xff;
            }
        }
        0x801f_1ed8 if i >= 32 => c.gpr[30] = (sp + 21 + n - 15) | MIRROR,
        0x801f_3190 if i >= 32 => c.gpr[13] = (sp + 0x4b50 - 4) | MIRROR,
        0x801f_3284 if i >= 32 => c.gpr[13] = (sp + 0x4b50 + 12 + n) | MIRROR,
        0x801f_35f4 if i >= 32 => c.gpr[7] = (sp + 8 + n - 0x70a) | MIRROR,
        0x801f_3afc => c.gpr[30] = v,
        0x801f_3ce0 if i >= 32 => c.gpr[13] = (sp - 4 + 0x4b2b) | MIRROR,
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
fn recorded_stack() {
    recorded(0x801e_ff00..0x801f_1f70, 37, memory, select, differential)
}
#[test]
fn recorded_devices() {
    recorded(0x801f_1f70..0x801f_2b80, 33, memory, select, differential)
}
#[test]
fn recorded_init() {
    recorded(0x801f_2b80..0x801f_2df0, 13, memory, select, differential)
}
#[test]
fn recorded_slots() {
    recorded(0x801f_2df0..0x801f_3190, 34, memory, select, differential)
}
#[test]
fn recorded_callbacks() {
    recorded(0x801f_3190..0x801f_3cb0, 39, memory, select, differential)
}
#[test]
fn recorded_completion() {
    recorded(0x801f_3cb0..0x801f_4030, 14, memory, select, differential)
}
#[test]
fn late_faults_are_atomic() {
    let mut m = memory();
    let mut c = setup(0x801f_2e3c, 2, &mut m);
    c.gpr[3] = 0;
    c.gpr[12] = END - 4;
    decline(slots::next, &mut c, &mut m);
    c.gpr[12] = BANK;
    c.gpr[29] = END - 8;
    decline(slots::next, &mut c, &mut m);
    c.gpr[31] = END - 0x6f0;
    decline(callbacks::reset, &mut c, &mut m);
    c.gpr[7] = END - 0x70a;
    decline(callbacks::send, &mut c, &mut m);
    c.gpr[13] = END + 0x4b2a;
    decline(callbacks::received, &mut c, &mut m);
    c.gpr[21] = END - 95;
    decline(devices::publish, &mut c, &mut m);
    c.gpr[1] = END - 32;
    decline(stack::publish, &mut c, &mut m);
}
#[test]
fn request_reads_between_mirrored_stores() {
    let mut m = memory();
    let mut c = setup(0x801f_35f4, 0, &mut m);
    c.gpr[7] = (STACK + 9 - 0x70a) | MIRROR;
    c.gpr[4] = 0x2345;
    assert_eq!(callbacks::send(&mut c, &mut m), Some(0x8020_5cec));
    assert_eq!(c.gpr[3], 0x45);
    assert_eq!(word(&m, STACK + 8), Some(0x2345_2345));
    assert_eq!(word(&m, STACK + 12), Some(0x0001_0000));
}
#[test]
fn resumed_fill_skips_completed_fields() {
    let mut m = memory();
    let mut c = setup(0x801f_2ebc, 1, &mut m);
    for r in [0, 4, 5, 6, 7, 8, 10, 24, 25, 27] {
        c.gpr[r] = 8;
    }
    c.gpr[26] = 0;
    c.gpr[9] = END.wrapping_sub(c.gpr[29]);
    c.gpr[28] = 0x1234_5678;
    m.write_u16(c.gpr[12], 0xabcd).unwrap();
    assert_eq!(slots::resume(&mut c, &mut m), Some(0x801f_2f00));
    assert_eq!(half(&m, c.gpr[12]), Some(0xabcd));
    assert_eq!(half(&m, c.gpr[11]), Some(0x5678));
    assert_eq!(word(&m, BANK + 9), Some(0x1234_5678));
}

#[test]
fn both_device_lists_link_all_slots_in_record_order() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = BANK;
    c.pc = 0x801f_2f00;
    m.ram_mut(BANK + 20, 208).unwrap().fill(0xa5);
    // Follow actual block exits, including the null link at each end.
    for _ in 0..64 {
        let run: Native = match c.pc {
            0x801f_2f00 => slots::extra,
            0x801f_2f20 => slots::record,
            0x801f_2f3c => slots::null::<0x801f_2f54>,
            0x801f_2f44 => slots::previous::<true, 32, 0x801f_2f68>,
            0x801f_2f54 => slots::none::<true, 32, 0x801f_2f68>,
            0x801f_2f68 => slots::pair::<true>,
            0x801f_2fa0 => slots::previous::<true, 44, 0x801f_2fc4>,
            0x801f_2fbc => slots::null::<0x801f_2fd4>,
            0x801f_2fc4 => slots::advance::<true, true>,
            0x801f_2fd4 => slots::advance::<true, false>,
            0x801f_2fe4 => slots::main,
            0x801f_3008 => slots::device,
            0x801f_3014 => slots::null::<0x801f_302c>,
            0x801f_301c => slots::previous::<false, 112, 0x801f_3040>,
            0x801f_302c => slots::none::<false, 112, 0x801f_3040>,
            0x801f_3040 => slots::pair::<false>,
            0x801f_306c => slots::previous::<false, 124, 0x801f_3090>,
            0x801f_3088 => slots::null::<0x801f_30a0>,
            0x801f_3090 => slots::advance::<false, true>,
            0x801f_30a0 => slots::advance::<false, false>,
            0x801f_30b4 => break,
            _ => panic!("unexpected pool initialization exit"),
        };
        c.pc = run(&mut c, &mut m).unwrap();
    }
    assert_eq!(c.pc, 0x801f_30b4);
    for (head, last, records) in [(BANK + 28, 5, EXTRA), (BANK + 108, 9, MAIN)] {
        assert_eq!(word(&m, head - 8), Some(head));
        assert_eq!(word(&m, head - 4), Some(head + 12 * last));
        for i in 0..=last {
            let node = head + 12 * i;
            let slot = if records == EXTRA { last - i } else { i };
            assert_eq!(word(&m, node), Some(BANK + records + slot * 96));
            assert_eq!(word(&m, node + 4), Some(if i == 0 { 0 } else { node - 12 }));
            assert_eq!(
                word(&m, node + 8),
                Some(if i == last { 0 } else { node + 12 })
            );
        }
    }
}
