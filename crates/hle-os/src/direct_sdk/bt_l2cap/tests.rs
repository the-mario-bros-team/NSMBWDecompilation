//! Synthetic L2CAP records with mirrored pointers and watched pages.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const PACKET: u32 = 0x8004_0200;
const SERVICE: u32 = 0x8005_0200;
const LINK: u32 = 0x8006_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;
const BUFFERS: u32 = BASE + 0x1650;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK - 512,
        SLOT,
        PACKET,
        SERVICE,
        LINK,
        TRACE,
        BUFFERS,
        PACKET + 65536,
    ] {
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
        29,
        30,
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
    c.gpr[5] = p;
    c.gpr[25] = v;
    c.gpr[26] = v;
    c.gpr[27] = slot;
    c.gpr[28] = slot;
    c.gpr[29] = slot;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, p, slot, SERVICE, LINK] {
        for off in (0..=124).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [52, 54, 65] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        for off in [2, 20, 22, 40, 58, 120] {
            m.write_u16(addr + off, v as u16).unwrap();
        }
        m.write_u32(addr + 4, v).unwrap();
    }
    m.write_u32(slot + 16, LINK).unwrap();
    m.write_u32(slot + 48, SERVICE).unwrap();
    m.write_u8(TRACE, v as u8).unwrap();
    m.write_u16(TRACE + 4, v as u16).unwrap();
    m.write_u16(BUFFERS + 124, seed as u16).unwrap();
    m.write_u16(BUFFERS + 126, seed as u16).unwrap();
    match pc & 0xffff {
        0x2674 | 0x2c64 | 0x2d1c | 0x2f34 | 0x3690 if i >= 32 => {
            c.gpr[1] = (TRACE + 16 - n) | MIRROR
        }
        0x2718 | 0x2c04 => c.gpr[29] = v,
        0x2754 | 0x2768 | 0x2b64 | 0x2b9c | 0x2cb4 | 0x2d70 | 0x2f94 | 0x3220 | 0x3228 | 0x3ce0
        | 0x46f8 | 0x4740 | 0x4754 | 0x4768 | 0x48b4 | 0x4968 | 0x4ae0 | 0x4b3c => c.gpr[3] = v,
        0x27a0 if i >= 32 => c.gpr[5] = (slot - 4 + i % 16) | MIRROR,
        0x2bcc | 0x3a90 => c.gpr[27] = v,
        0x324c | 0x32f0 | 0x36e8 | 0x3a9c | 0x3c78 | 0x4040 => {
            c.gpr[0] = i;
            c.gpr[25] = i;
            for table in [
                0x8034_a950,
                0x8034_aa10,
                0x8034_ab78,
                0x8034_ad74,
                0x8034_af08,
                0x8034_af94,
            ] {
                m.write_u32(table + i * 4, seed | 3).unwrap();
            }
        }
        0x3470 if i >= 32 => m
            .write_u32(slot + 16, (slot + 4 - 40 + n) | MIRROR)
            .unwrap(),
        0x36dc | 0x49d4 | 0x4b10 | 0x4b38 => c.gpr[30] = v,
        0x3afc | 0x46fc => c.gpr[28] = v,
        0x458c | 0x45c0 => c.gpr[4] = v,
        0x4624 => {
            c.gpr[28] = p;
            c.gpr[5] = v;
            c.gpr[31] = BUFFERS;
        }
        0x4690 => {
            c.gpr[28] = p;
            c.gpr[3] = match i % 4 {
                0 => p + 8,
                1 => (p + 2) | MIRROR,
                2 => (slot + 19) | MIRROR,
                _ => slot + 16,
            };
        }
        0x4948 if i >= 32 => c.gpr[1] = (slot + 26 + n) | MIRROR,
        0x4e24 if i >= 32 => c.gpr[3] = (TRACE + 4 - 54 - n) | MIRROR,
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
fn recorded_api() {
    recorded(0x8021_2674..0x8021_3240, 43, memory, select, differential)
}
#[test]
fn recorded_state() {
    recorded(0x8021_3240..0x8021_4578, 55, memory, select, differential)
}
#[test]
fn recorded_peer() {
    recorded(0x8021_4578..0x8021_4f04, 60, memory, select, differential)
}

#[test]
fn callback_pairs_preserve_overlap() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[30] = SLOT;
    c.gpr[5] = (SLOT + 4) | MIRROR;
    for i in 0..10 {
        m.write_u32(SLOT + i * 4, 100 + i).unwrap();
    }
    api::install(&mut c, &mut m).unwrap();
    for i in 0..10 {
        assert_eq!(word(&m, SLOT + 8 + i * 4), Some(100 + i % 2));
    }
}

#[test]
fn low_byte_redirects_the_high_byte_read() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[27] = SLOT;
    c.gpr[28] = (SLOT + 3) | MIRROR;
    c.gpr[31] = BUFFERS;
    c.gpr[5] = 16;
    m.write_u32(SLOT + 16, LINK).unwrap();
    m.write_u16(LINK + 40, 0x1220).unwrap();
    m.write_u16(LINK + 32 + 40, 0x4500).unwrap();
    peer::handle(&mut c, &mut m).unwrap();
    assert_eq!(half(&m, SLOT + 19), Some(0x2065));
}

#[test]
fn invalid_second_handle_declines_before_frame_update() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[27] = SLOT;
    c.gpr[28] = (SLOT + 3) | MIRROR;
    c.gpr[31] = BUFFERS;
    c.gpr[5] = 16;
    m.write_u32(SLOT + 16, END - 256).unwrap();
    m.write_u16(END - 256 + 40, 0x12ff).unwrap();
    decline(peer::handle, &mut c, &mut m);
}

#[test]
fn late_faults_leave_state_retryable() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[30] = SLOT;
    c.gpr[5] = PACKET;
    c.gpr[1] = END - 39;
    decline(api::install, &mut c, &mut m);
    c.gpr[28] = SLOT;
    m.write_u32(SLOT + 16, LINK).unwrap();
    m.write_u32(SLOT + 48, END - 3).unwrap();
    decline(state::verify_link, &mut c, &mut m);
    c.gpr[3] = PACKET;
    c.gpr[28] = SLOT;
    c.gpr[27] = END - 23;
    decline(peer::header, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[3] = END - 7;
    decline(link::timeout, &mut c, &mut m);
}
