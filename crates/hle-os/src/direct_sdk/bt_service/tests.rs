//! Synthetic service records and mirrored packet fields.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const PACKET: u32 = 0x8004_0200;
const LINK: u32 = 0x8005_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, PACKET, LINK, CONTEXT, LAST] {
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
        8,
        9,
        16,
        25,
        64,
        255,
        65535,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
    let p = PACKET + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = slot;
    c.gpr[4] = p;
    c.gpr[5] = v;
    c.gpr[6] = slot;
    c.gpr[7] = v;
    c.gpr[9] = i;
    c.gpr[24] = v;
    c.gpr[25] = v;
    c.gpr[26] = v;
    c.gpr[27] = p;
    c.gpr[28] = p;
    c.gpr[29] = p;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, p, slot, LINK, CONTEXT] {
        for off in (0..=180).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 2, 6, 8, 9, 32, 36, 49, 53, 54, 89, 169] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        for off in [4, 20, 22, 40, 50] {
            m.write_u16(addr + off, v as u16).unwrap();
        }
    }
    m.write_u32(slot + 16, LINK).unwrap();
    m.write_u32(LAST, v).unwrap();
    m.write_u16(LAST + 6, v as u16).unwrap();
    m.write_u8(CONTEXT + 0x650, v as u8).unwrap();
    match pc & 0x3ffff {
        0x16b48 | 0x16b68 | 0x16b88 | 0x16ba8 | 0x16c08 | 0x16e94 | 0x1708c | 0x17370 | 0x17fc4
        | 0x18064 | 0x1f2cc | 0x1f2f4 | 0x1f330 | 0x1f478 | 0x1f4b8 | 0x1f4f8 | 0x1f524
        | 0x1f564 | 0x1f60c | 0x1fa70 => c.gpr[3] = v,
        0x16c18 => {
            c.gpr[29] = seed;
            c.gpr[28] = v;
        }
        0x16e58 | 0x16ff0 if i >= 32 => {
            c.gpr[3] = (sp - 20) | MIRROR;
            c.gpr[31] = LINK;
        }
        0x16ec4 => {
            c.gpr[30] = seed;
            if i >= 32 {
                c.gpr[29] = (slot - 2 + n) | MIRROR;
            }
        }
        0x170c0 | 0x173a4 if i >= 32 => {
            c.gpr[30] = (slot - 2 + n) | MIRROR;
            c.gpr[31] = (slot + 23 + n) | MIRROR;
        }
        0x170f0 if i >= 32 => c.gpr[4] = (slot + 1 + n) | MIRROR,
        0x17124 if i >= 32 => c.gpr[4] = (slot + 31 + n) | MIRROR,
        0x17f88 | 0x17f94 | 0x1ec60 => c.gpr[4] = v,
        0x17fcc => c.gpr[5] = slot,
        0x18310 if i >= 32 => c.gpr[4] = (slot + 26 + n) | MIRROR,
        0x187c0 => c.gpr[31] = 0x803d_0000,
        0x1ecc0 | 0x1ece8 | 0x1ee68 | 0x1eebc => c.gpr[28] = v,
        0x1ee7c => {
            c.gpr[4] = i % 4;
            c.gpr[29] = if i >= 32 {
                (p + 8 + 20 * (i % 4)) | MIRROR
            } else {
                slot
            };
        }
        0x1f300 | 0x1f33c | 0x1f394 | 0x1f3ec | 0x1f444 | 0x1f484 | 0x1f4c4 | 0x1f504 | 0x1f530
        | 0x1f570 => c.gpr[31] = v,
        0x1f44c | 0x1f48c | 0x1f4cc | 0x1f538 if i >= 32 => c.gpr[29] = (sp + 7 - i % 8) | MIRROR,
        0x1f590 if i >= 32 => c.gpr[1] = (LAST - 36 + n) | MIRROR,
        0x1fda8 => {
            c.gpr[4] = i % 20;
            if i >= 32 {
                c.gpr[1] = (slot - 2 + n) | MIRROR;
            }
        }
        0x1fdf4 => m.write_u16(slot + 6, (i % 21) as u16).unwrap(),
        0x1ffb4 | 0x1ffbc | 0x1ffdc | 0x20000 | 0x20178 => c.gpr[31] = v,
        0x20190 => c.gpr[5] = i % 26,
        0x201bc | 0x20258 => {
            c.gpr[27] = v;
            if i >= 32 {
                c.gpr[29] = (slot + n) | MIRROR;
            }
        }
        0x20230 => c.gpr[27] = v,
        0x20238 => c.gpr[28] = v,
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
fn recorded_peers() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("80216b5c\t"));
    recorded(
        0x8021_6aac..0x8021_7f88,
        if multi { 43 } else { 34 },
        memory,
        select,
        differential,
    );
    recorded(
        0x8021_7f88..0x8021_ec2c,
        if multi { 32 } else { 31 },
        memory,
        select,
        differential,
    );
}

#[test]
fn recorded_discovery() {
    recorded(0x8021_ec2c..0x8021_ff38, 59, memory, select, differential)
}

#[test]
fn recorded_attributes() {
    recorded(0x8021_ff38..0x8022_02d0, 25, memory, select, differential)
}

#[test]
fn stack_save_redirects_the_identifier() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[3] = (STACK - 20) | MIRROR;
    c.gpr[4] = SLOT;
    c.gpr[31] = LINK;
    m.write_u8(LINK + 49, 0xff).unwrap();
    assert_eq!(peer::request(&mut c, &mut m), Some(0x8021_7034));
    assert_eq!(byte(&m, LINK + 49), Some(0));
    assert_eq!(byte(&m, STACK + 33), Some(0));
    assert_eq!(c.gpr[5], 255);
}

#[test]
fn attribute_commit_observes_overlapping_pointer() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[29] = SLOT | MIRROR;
    c.gpr[30] = SLOT;
    c.gpr[27] = 7;
    m.write_u32(SLOT + 4, 12).unwrap();
    records::commit(&mut c, &mut m).unwrap();
    assert_eq!(word(&m, SLOT + 4), Some(SLOT + 12 + 0x138 + 7));
}

#[test]
fn uuid_pairs_reload_between_stores() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[29] = SLOT;
    c.gpr[27] = (SLOT - 8) | MIRROR;
    for i in 0..5 {
        m.write_u32(SLOT + 4 * i, i + 1).unwrap();
    }
    discovery::copy(&mut c, &mut m).unwrap();
    for i in 0..5 {
        assert_eq!(word(&m, SLOT + 8 + 4 * i), Some(1 + i % 2));
    }
}

#[test]
fn late_failures_leave_no_writes() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[3] = (STACK - 20) | MIRROR;
    c.gpr[4] = SLOT;
    c.gpr[31] = END;
    decline(peer::connect, &mut c, &mut m);
    decline(peer::request, &mut c, &mut m);
    c.gpr[1] = END - 39;
    c.gpr[3] = PACKET;
    decline(peer::header, &mut c, &mut m);
    c.gpr[29] = END - 10;
    c.gpr[30] = SLOT;
    decline(records::publish, &mut c, &mut m);
    c.gpr[4] = SLOT;
    c.gpr[3] = END - 3;
    decline(service::mtu, &mut c, &mut m);
}
