//! Device database, callback and HCI field checks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;
const ID: u32 = BTM + 0x1974;
const HCI_SIZE: u32 = 0x803d_16cc;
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
        8,
        15,
        16,
        127,
        128,
        255,
        0xffff,
        0x8000_0000,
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
    c.gpr[3] = event;
    c.gpr[4] = slot;
    c.gpr[5] = slot;
    c.gpr[25] = v;
    c.gpr[26] = v;
    c.gpr[27] = v;
    c.gpr[28] = event;
    c.gpr[29] = v;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, event, slot] {
        for off in (0..=32).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        m.write_u32(addr + 16, v).unwrap();
    }
    for off in [0x76, 0x64e, 0x1fa6, 0x27be] {
        m.write_u8(slot + off, v as u8).unwrap();
    }
    for off in [0x645, 0x64e, 0x1fa6, 0x27bd, 0x27c0] {
        m.write_u8(BTM + off, v as u8).unwrap();
    }
    for off in [0x58c, 0x5a8, 0x5c4, 0x5e0, 0x620, 0x1974] {
        m.write_u32(BTM + off, v).unwrap();
    }
    m.write_u32(slot + 0x568, v).unwrap();
    m.write_u8(event, v as u8).unwrap();
    m.write_u16(event + 1, v as u16).unwrap();
    match pc {
        0x8020_200c | 0x8020_203c | 0x8020_22c4 | 0x8020_22dc | 0x8020_2320 | 0x8020_2d94
        | 0x8020_2dd4 | 0x8020_2e0c => c.gpr[3] = v,
        0x8020_2018 | 0x8020_22e8 | 0x8020_29c8 => c.gpr[31] = v,
        0x8020_29b4 => c.gpr[30] = v,
        0x8020_20ec if i >= 32 => c.gpr[30] = (event + 2 + n - 16) | MIRROR,
        0x8020_2370 if i >= 48 => c.gpr[31] = (sp + n - 4) | MIRROR,
        0x8020_2370 if i >= 32 => c.gpr[31] = (ID - 24 + n) | MIRROR,
        0x8020_2a20 if i >= 32 => c.gpr[3] = (sp - 32 + n) | MIRROR,
        0x8020_2e7c | 0x8020_2f44 if i >= 32 => c.gpr[3] = (sp - 16 + n) | MIRROR,
        0x8020_2e94 if i >= 32 => c.gpr[3] = (HCI_SIZE - 5 + n) | MIRROR,
        0x8020_2f64 if i >= 32 => c.gpr[5] = (event + 1 + n - 0x636) | MIRROR,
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
fn recorded_database() {
    recorded(0x8020_1514..0x8020_2680, 30, memory, select, differential)
}
#[test]
fn recorded_reset() {
    recorded(0x8020_2680..0x8020_2e7c, 44, memory, select, differential)
}
#[test]
fn recorded_replies() {
    recorded(0x8020_2e7c..0x8020_3000, 10, memory, select, differential)
}

#[test]
fn publication_reads_id_after_handle_and_restores_after_writes() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[31] = (ID - 24) | MIRROR;
    c.gpr[3] = 0xffff;
    m.write_u32(ID, 0xffff).unwrap();
    m.write_u32(STACK + 20, 0x1237).unwrap();
    assert_eq!(devices::publish(&mut c, &mut m), Some(0x1234));
    assert_eq!(word(&m, ID - 12), Some(u32::MAX));
    assert_eq!(word(&m, ID), Some(0));
    assert_eq!(c.gpr[4], u32::MAX);
    c.gpr[1] = STACK;
    c.gpr[31] = (STACK + 8) | MIRROR;
    m.write_u32(ID, 0x567b).unwrap();
    assert_eq!(devices::publish(&mut c, &mut m), Some(0x5678));
    assert_eq!(c.lr, 0x567b);
}
#[test]
fn aliased_size_becomes_count_before_limit_is_written() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = (HCI_SIZE - 4) | MIRROR;
    c.pc = 0x8020_2e94;
    m.write_u16(HCI_SIZE - 3, 0xfeff).unwrap();
    assert_eq!(replies::buffers(&mut c, &mut m), Some(0x8021_544c));
    assert_eq!(word(&m, HCI_SIZE), Some(0xfffe_0002));
    assert_eq!(c.gpr[3], 0xfeff);
    assert_eq!(c.gpr[0], 0x10002);
}
#[test]
fn version_preserves_padding_and_updates_retry_count() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[3] = EVENT;
    c.gpr[5] = SLOT;
    m.ram_mut(EVENT + 1, 8)
        .unwrap()
        .copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    m.ram_mut(SLOT + 0x636, 10).unwrap().fill(0xaa);
    assert_eq!(replies::version(&mut c, &mut m), Some(0x8020_2fdc));
    assert_eq!(
        m.ram(SLOT + 0x636, 10).unwrap(),
        &[1, 0xaa, 3, 2, 4, 0xaa, 6, 5, 8, 7]
    );
    assert_eq!(m.ram(BTM + 0x64e, 2).unwrap(), &[4, 4]);
}
#[test]
fn invalid_final_fields_are_retryable() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = EVENT;
    c.gpr[28] = END - 7;
    c.gpr[30] = SLOT;
    decline(devices::values, &mut c, &mut m);
    c.gpr[31] = END - 0x85;
    decline(devices::inquiry, &mut c, &mut m);
    c.gpr[31] = END - 0x27be;
    decline(reset::defaults, &mut c, &mut m);
    c.gpr[31] = END - 0x16a7;
    decline(reset::scan_defaults, &mut c, &mut m);
    c.gpr[31] = SLOT;
    c.gpr[1] = END - 23;
    decline(devices::publish, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[3] = END - 5;
    decline(replies::buffers, &mut c, &mut m);
    c.gpr[3] = END - 8;
    c.gpr[5] = SLOT;
    decline(replies::version, &mut c, &mut m);
    c.gpr[3] = 0xcc00_0000;
    decline(reset::timeout, &mut c, &mut m);
}
