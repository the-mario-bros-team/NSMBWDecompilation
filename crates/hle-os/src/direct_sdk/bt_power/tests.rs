//! Power range, callback, service and remote name record checks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;
const DEST: u32 = BTM + 0x190c;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, EVENT, BTM - 0x600] {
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
        3,
        4,
        5,
        6,
        7,
        8,
        16,
        23,
        24,
        128,
        255,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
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
    c.gpr[2] = 0x8006_0000;
    c.gpr[3] = event;
    c.gpr[4] = slot;
    c.gpr[5] = event;
    c.gpr[7] = slot;
    c.gpr[12] = v;
    c.gpr[20] = v;
    c.gpr[21] = event;
    c.gpr[22] = v;
    c.gpr[24] = slot;
    c.gpr[25] = seed;
    c.gpr[26] = event;
    c.gpr[27] = v;
    c.gpr[28] = event;
    c.gpr[29] = slot;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, event, slot, BTM] {
        for off in (0..=64).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [8, 14, 15, 32, 33, 0x119, 0x558, 0x564, 0x16ae] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        m.write_u32(addr + 0x554, seed).unwrap();
        m.write_u16(addr + 12, v as u16).unwrap();
    }
    for off in [0x565, 0x185d, 0x199e, 0x64e, 0x27c0, 52 + 0x119] {
        m.write_u8(BTM + off, v as u8).unwrap();
    }
    for off in [0, 4, 8, 12] {
        m.write_u32(0x802f_7050 + off, seed.rotate_left(off))
            .unwrap();
    }
    m.write_u32(BTM + 0x167c, seed).unwrap();
    match pc & 0xffff {
        0x592c | 0x5988 | 0x59f8 | 0x5a98 | 0x5b0c | 0x5d00 | 0x5d5c | 0x5fec | 0x6308 | 0x6404
        | 0x6448 | 0x6470 | 0x660c | 0x66c8 | 0x795c | 0x7974 => c.gpr[3] = v,
        0x5998 => c.gpr[30] = v,
        0x59c0 => c.gpr[24] = v,
        0x5a74 | 0x79b8 => c.gpr[28] = v,
        0x5ab0 | 0x5d18 | 0x626c => c.gpr[5] = v,
        0x5abc if i >= 32 => c.gpr[4] = (event + 1 + n) | MIRROR,
        0x5d64 | 0x5d74 | 0x6318 | 0x631c | 0x66d4 | 0x67e0 | 0x798c | 0x7994 | 0x79ac => {
            c.gpr[29] = v
        }
        0x5d88 | 0x67f0 => c.gpr[30] = i % 4,
        0x5dac => {
            c.gpr[26] = n;
            m.write_u8(c.gpr[2] - 0x4c80 + n, n as u8).unwrap();
            m.write_u8(c.gpr[2] - 0x4c7c + n, v as u8).unwrap();
        }
        0x5e30 => {
            c.gpr[27] = i % 2;
            if i >= 32 {
                c.gpr[29] = (event + 1 + n - 10 * (i % 2)) | MIRROR;
            }
        }
        0x6020 if i >= 32 => c.gpr[31] = (sp + 20 - 32 + n) | MIRROR,
        0x6330 => c.gpr[7] = v,
        0x6374 => c.gpr[26] = v,
        0x6554 => {
            c.gpr[30] = i % 4;
            m.write_u16(slot + 52 + STRIDE * (i % 4), v as u16).unwrap();
        }
        0x667c if i >= 32 => c.gpr[1] = (ACTIVE - 20 - n) | MIRROR,
        0x6740 => c.gpr[29] = i % 4,
        0x76fc if i >= 48 => c.gpr[3] = (sp - 16 + n) | MIRROR,
        0x76fc if i >= 32 => c.gpr[3] = (DEST - 4 - n) | MIRROR,
        0x7a2c if i >= 32 => c.gpr[30] = (BTM + 0x27c0 - 14) | MIRROR,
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
fn recorded_requests() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("80205a1c\t"));
    recorded(
        0x8020_5088..0x8020_5cec,
        if multi { 32 } else { 31 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8020_5cec..0x8020_63b8,
        if multi { 41 } else { 38 },
        memory,
        select,
        differential,
    )
}
#[test]
fn recorded_changes() {
    recorded(0x8020_63b8..0x8020_6c70, 39, memory, select, differential)
}
#[test]
fn recorded_services() {
    recorded(0x8020_6c70..0x8020_8000, 31, memory, select, differential)
}

#[test]
fn range_reads_pairs_before_writing_and_reloads_the_next_pair() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[28] = EVENT;
    c.gpr[29] = (EVENT + 2) | MIRROR;
    for i in 0..5 {
        m.write_u16(EVENT + 2 * i, (10 + i) as u16).unwrap();
    }
    c.pc = 0x8020_5e30;
    assert_eq!(power::install(&mut c, &mut m), Some(0x8020_5e70));
    assert_eq!(c.gpr[4], 11);
    assert_eq!(c.gpr[3], 13);
    for (i, v) in [10, 11, 11, 13, 13].into_iter().enumerate() {
        assert_eq!(half(&m, EVENT + 2 + i as u32 * 2), Some(v));
    }
    assert_eq!(byte(&m, EVENT + 35), Some(1));
}
#[test]
fn name_copy_observes_overlap_and_stops_after_one_chunk() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8020_5abc;
    c.gpr[26] = EVENT;
    c.gpr[4] = (EVENT + 1) | MIRROR;
    c.gpr[5] = 16;
    c.ctr = 2;
    m.write_u8(EVENT, 0x71).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(name::transfer(&mut c, &mut m), Some(c.pc));
    assert_eq!(c.ctr, 1);
    assert_eq!(c.gpr[5], 8);
    assert_eq!(m.ram(EVENT + 1, 8).unwrap(), &[0x71; 8]);
    assert_eq!(byte(&m, EVENT + 9), Some(0));
    assert_ne!(m.code_epoch(), epoch);
}
#[test]
fn callback_pairs_reload_from_mirrored_storage() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = (DEST - 4) | MIRROR;
    c.pc = 0x8020_76fc;
    for i in 0..6 {
        m.write_u32(DEST - 4 + i * 4, i + 1).unwrap();
    }
    assert_eq!(service::register(&mut c, &mut m), Some(0x8020_7760));
    for (i, v) in [1, 2, 2, 4, 4, 6].into_iter().enumerate() {
        assert_eq!(word(&m, DEST + i as u32 * 4), Some(v));
    }
}
#[test]
fn invalid_ranges_and_callbacks_preserve_state() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = END - 23;
    decline(service::register, &mut c, &mut m);
    c.gpr[28] = EVENT;
    c.gpr[29] = END - 33;
    decline(power::install, &mut c, &mut m);
    c.gpr[29] = SLOT;
    c.gpr[28] = END - 9;
    decline(power::install, &mut c, &mut m);
    c.gpr[26] = EVENT;
    c.gpr[4] = END - 7;
    decline(name::transfer, &mut c, &mut m);
    c.gpr[30] = END - 14;
    decline(service::name::<true>, &mut c, &mut m);
    c.gpr[30] = END - 15;
    decline(service::replace, &mut c, &mut m);
    c.gpr[1] = END - 23;
    c.gpr[31] = SLOT;
    decline(power::finish_slot, &mut c, &mut m);
    decline(command::complete, &mut c, &mut m);
    c.gpr[3] = 0xcc00_0000;
    c.gpr[1] = STACK;
    decline(service::register, &mut c, &mut m);
}
