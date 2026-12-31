//! CPU parity, late faults, mirrored buffers and ordered list updates.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const BANK: u32 = 0x9001_0800;
const SDA: u32 = 0x8005_0000;
const EVENT: u32 = 0x8003_0400;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for a in [
        STACK - 768,
        SDA - 0x5100,
        BANK - 256,
        EVENT - 256,
        STATE,
        STATE + 0x2100,
    ] {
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
        6,
        8,
        9,
        10,
        12,
        16,
        251,
        255,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let n = i % 4;
    let base = BANK + n;
    let sp = STACK + n;
    let event = EVENT + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = event + 0x4cc8;
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[6] = v;
    c.gpr[8] = v;
    c.gpr[13] = SDA;
    c.gpr[25] = v;
    c.gpr[26] = base;
    c.gpr[27] = v;
    c.gpr[28] = base;
    c.gpr[29] = event;
    c.gpr[30] = base;
    c.gpr[31] = base;
    for off in (0..=96).step_by(4) {
        m.write_u32(sp + off, seed.wrapping_add(off)).unwrap();
        m.write_u32(event + off, seed.rotate_left(off)).unwrap();
    }
    for off in [100, 264, 268, 276] {
        m.write_u32(sp + off, seed).unwrap();
    }
    for off in [0x4b20, 0x5048, 0x4b28] {
        m.write_u32(SDA - off, if off == 0x4b28 { seed } else { v })
            .unwrap();
    }
    m.write_u8(SDA - 0x4b1c, v as u8).unwrap();
    for off in [1, 6, 89, 91, 92, 0x13d, 0x4fd, 0x6e4, 0x6e5] {
        m.write_u8(base + off, v as u8).unwrap();
    }
    for off in [6, 7, 91] {
        m.write_u8(event + off, v as u8).unwrap();
    }
    for off in [0xe8, 0xec, 0xf0, 0xf4, 0x6ec, 0x6f0, 0x740] {
        m.write_u32(
            base + off,
            if off == 0xe8 || off == 0xf0 { seed } else { v },
        )
        .unwrap();
    }
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u16(event + 4, v as u16).unwrap();
    m.write_u16(event + 94, seed as u16).unwrap();
    match pc {
        0x801f_405c | 0x801f_40a8 | 0x801f_40bc | 0x801f_4144 => c.gpr[30] = v,
        0x801f_40f4 | 0x801f_4160 => {
            c.gpr[4] = event;
            c.gpr[5] = i % 8;
            let dst = if i < 32 {
                sp
            } else {
                (event + 4 + i % 8 + n) | MIRROR
            };
            c.gpr[6] = dst;
            c.gpr[7] = dst;
        }
        0x801f_4350 if i >= 32 => c.gpr[2] = (sp - [32, 10, 8, 4][n as usize] + 0x4cc8) | MIRROR,
        0x801f_4418 | 0x801f_444c | 0x801f_60ec | 0x801f_60f4 => c.gpr[29] = v,
        0x801f_4584 if i >= 32 => c.gpr[29] = (sp + 8 + n - 87) | MIRROR,
        0x801f_47fc => c.gpr[30] = v,
        0x801f_480c | 0x801f_694c | 0x801f_6954 => c.gpr[28] = v,
        0x801f_4c7c => {
            c.gpr[31] = i % 10;
            m.write_u32(base + 100, event).unwrap();
            m.write_u32(base + 108 + (i % 10) * 12, seed).unwrap();
        }
        0x801f_4ca8 => {
            c.gpr[28] = 0;
            c.gpr[31] = base + 108;
            let prev = if i < 32 { event } else { (base + 96) | MIRROR };
            m.write_u32(base + 112, prev).unwrap();
            m.write_u32(base + 116, event + 16).unwrap();
            m.write_u32(base + 104, event).unwrap();
        }
        0x801f_4ce8 => {
            c.gpr[31] = base + 108;
            m.write_u32(base + 100, event).unwrap();
            m.write_u32(base + 112, event + 32).unwrap();
            m.write_u32(
                base + 116,
                if i < 32 {
                    event + 12
                } else {
                    (base + 96) | MIRROR
                },
            )
            .unwrap();
        }
        0x801f_4d14 | 0x801f_5de8 => c.gpr[31] = v,
        0x801f_52a4 | 0x801f_64b8 => {
            c.gpr[25] = i % 9;
            c.gpr[3] = i % 16;
            m.write_u32(0x8034_6c90 + (i % 9) * 4, seed).unwrap();
            m.write_u32(0x8034_7378 + (i % 16) * 4, seed).unwrap();
        }
        0x801f_55a4 => c.gpr[26] = v,
        0x801f_5618 if i >= 32 => c.gpr[29] = (base + 89 - 0x6e5) | MIRROR,
        0x801f_5ce4 | 0x801f_6564 | 0x801f_687c => c.gpr[3] = base,
        0x801f_5d78 | 0x801f_6844 if i >= 32 => c.gpr[29] = (sp + n) | MIRROR,
        0x801f_6594 if i >= 32 => {
            c.gpr[29] = (base + 82) | MIRROR;
            c.gpr[30] = base + 86 - 0x6e4;
        }
        0x801f_68ec => {
            c.gpr[4] = if i < 32 {
                event
            } else {
                (base + 0x744 - n) | MIRROR
            }
        }
        0x801f_6a10 => c.gpr[6] = base,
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
fn recorded_setup() {
    recorded(0x801f_4030..0x801f_44c0, 40, memory, select, differential)
}
#[test]
fn recorded_registration() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("801f4ca8\t"));
    recorded(
        0x801f_44c0..0x801f_5260,
        if multi { 37 } else { 32 },
        memory,
        select,
        differential,
    )
}
#[test]
fn recorded_stack() {
    recorded(0x801f_5260..0x801f_5cd0, 22, memory, select, differential)
}
#[test]
fn recorded_link() {
    recorded(0x801f_5cd0..0x801f_63b0, 30, memory, select, differential)
}
#[test]
fn recorded_hid() {
    recorded(0x801f_63b0..0x801f_6ac0, 48, memory, select, differential)
}

#[test]
fn faults_leave_no_partial_writes() {
    let mut m = memory();
    let mut c = setup(0x801f_4ce8, 0, &mut m);
    m.write_u32(BANK + 100, END - 4).unwrap();
    decline(registry::relink, &mut c, &mut m);
    c.gpr[28] = 0;
    m.write_u32(BANK + 104, END).unwrap();
    decline(registry::unlink, &mut c, &mut m);
    c.gpr[28] = BANK;
    c.gpr[30] = END - 0x6e4;
    decline(hid::connect, &mut c, &mut m);
    c.gpr[4] = END - 5;
    c.gpr[30] = BANK;
    decline(hid::limits, &mut c, &mut m);
    c.gpr[29] = END - 95;
    decline(registry::register, &mut c, &mut m);
    c.gpr[29] = END - 21;
    decline(events::payload, &mut c, &mut m);
    c.gpr[2] = END + 0x4cc8 - 6;
    decline(setup::init, &mut c, &mut m);
    c.gpr[13] = END + 0x4b20;
    decline(setup::header, &mut c, &mut m);
    c.gpr[1] = END - 39;
    decline(hid::arguments, &mut c, &mut m);
}
#[test]
fn moving_a_middle_slot_repairs_both_neighbors() {
    let mut m = memory();
    let mut c = Cpu::new();
    let first = BANK + 108;
    let middle = first + 12;
    let last = middle + 12;
    for (addr, value) in [
        (BANK + 100, first),
        (BANK + 104, last),
        (first + 8, middle),
        (middle + 4, first),
        (middle + 8, last),
        (last + 4, middle),
    ] {
        m.write_u32(addr, value).unwrap();
    }
    c.gpr[30] = BANK;
    c.gpr[31] = middle;
    c.gpr[28] = 12;
    c.pc = 0x801f_4ca8;
    assert_eq!(registry::unlink(&mut c, &mut m), Some(0x802d_f098));
    assert_eq!(word(&m, first + 8), Some(last));
    assert_eq!(registry::relink(&mut c, &mut m), Some(0x801f_4d24));
    for (addr, value) in [
        (BANK + 100, middle),
        (BANK + 104, last),
        (first + 4, middle),
        (middle + 4, 0),
        (middle + 8, first),
        (last + 4, first),
    ] {
        assert_eq!(word(&m, addr), Some(value));
    }
}
#[test]
fn queue_counts_wrap_only_in_storage() {
    let mut m = memory();
    let mut c = setup(0x801f_6594, 13, &mut m);
    assert_eq!(hid::connect(&mut c, &mut m), Some(LOOKUP));
    assert_eq!(byte(&m, BANK + 1 + 0x6e4), Some(0));
    assert_eq!((c.gpr[4], c.gpr[0]), (255, 256));
}
#[test]
fn mirrored_byte_copy_observes_previous_store() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x801f_40f4;
    c.gpr[4] = BANK;
    c.gpr[7] = (BANK + 5) | MIRROR;
    c.ctr = 1;
    m.write_u8(BANK + 8, 42).unwrap();
    assert_eq!(setup::copy::<8>(&mut c, &mut m), Some(0x801f_4144));
    assert_eq!(m.ram(BANK + 9, 8).unwrap(), &[42; 8]);
}
