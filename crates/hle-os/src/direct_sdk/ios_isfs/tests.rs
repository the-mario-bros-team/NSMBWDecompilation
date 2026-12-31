//! Differential, aliasing and fault-retry checks for IPC profiler and ISFS blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0800;
const BUF_A: u32 = 0x9001_0200;
const BUF_B: u32 = 0x9001_0400;
const OBJ: u32 = 0x8004_0200;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 1024, BUF_A, OBJ, SDA - 0x6000, 0x803d_9e00] {
        m.mark_code(addr, 16384).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let vals = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        31,
        32,
        64,
        0x7fff_ffff,
        0x8000_0000,
        0xffff_ffe0,
        u32::MAX - 1,
        u32::MAX,
        seed,
    ];
    let v = vals[i as usize % vals.len()];
    let v2 = vals[(i as usize + 5) % vals.len()];
    let sp = STACK + n;
    let a = BUF_A + n;
    let b = BUF_B + n;
    let obj = OBJ + n;
    let sda = SDA + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = obj;
    c.gpr[5] = a;
    c.gpr[6] = b;
    c.gpr[7] = b;
    c.gpr[8] = a;
    c.gpr[9] = b;
    c.gpr[12] = seed | n;
    c.gpr[13] = sda;
    c.gpr[27] = v;
    c.gpr[29] = obj;
    c.gpr[30] = v2;
    c.gpr[31] = obj;
    for addr in [sp, a, b, obj, REQ_CMDS, REQ_ADDRS] {
        for off in (0..=80).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
    }
    m.write_u32(a, v).unwrap();
    m.write_u32(b, v).unwrap();
    m.write_u32(REQ_ADDRS, v).unwrap();
    m.write_u32(REQ_CMDS, v2).unwrap();
    for off in [0x100, 0x104, 0x108] {
        m.write_u32(obj + off, v).unwrap();
    }
    for sub in [
        0x4ab8, 0x4ab4, 0x4ab0, 0x4aac, 0x4aa8, 0x4aa4, 0x4aa0, 0x4a9c, 0x5d10,
    ] {
        m.write_u32(sda - sub, v).unwrap();
    }
    m.write_u32(sda - 0x4aa4, seed).unwrap();
    m.write_u32(sda - 0x4aa0, v2).unwrap();
    match pc & 0xffff {
        0x62b0 if i >= 32 => {
            c.gpr[13] = (REQ_ADDRS + 0x4ab8 + (i % 16)) | MIRROR;
        }
        0x62d8 | 0x6330 | 0x6358 if i >= 32 => {
            c.gpr[6] = (a + (i % 12)) | MIRROR;
        }
        0x6370 | 0x6410 if i >= 32 => {
            c.gpr[13] = (REQ_ADDRS + 0x4ab8 - (i % 8)) | MIRROR;
        }
        0x63c0 => {
            c.gpr[7] = if i < 48 {
                i % 32
            } else {
                (i % 8).wrapping_neg()
            };
        }
        0x6438 | 0x6444 => {
            c.gpr[3] = v2;
            c.gpr[4] = v2;
            c.gpr[6] = a;
            c.gpr[7] = b;
        }
        0x6450 => {
            c.gpr[5] = if i < 48 {
                i % 32
            } else {
                (i % 8).wrapping_neg()
            };
        }
        0x6490 if i >= 32 => {
            c.gpr[13] = (sp - 16 + 0x4ab0 + (i % 24)) | MIRROR;
        }
        0x64e0 => {
            c.gpr[3] = v;
        }
        0x6568 | 0x6980 => {
            c.gpr[4] = v;
        }
        0x66ec if i >= 32 => {
            c.gpr[13] = (obj + 0x100 + 0x4aa8 - (i % 4)) | MIRROR;
        }
        0x6710 => {
            c.gpr[31] = v;
        }
        0x696c => {
            c.gpr[5] = v;
        }
        0x6a60 => {
            c.gpr[29] = v;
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
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_prof_and_isfs() {
    recorded(0x8022_62b0..0x8022_7000, 57, memory, select, differential)
}

#[test]
fn mirrored_stores_are_observed_by_subsequent_loads() {
    let mut m = memory();
    let mut c = Cpu::new();

    // prof::queue_start: counter store at r13-0x4ab8 aliases REQ_ADDRS via mirror.
    c.pc = 0x8022_6370;
    c.gpr[13] = (REQ_ADDRS + 0x4ab8) | MIRROR;
    m.write_u32(REQ_ADDRS, 0).unwrap();
    m.write_u32(REQ_ADDRS + 4, 5).unwrap();
    assert_eq!(prof::queue_start(&mut c, &mut m), Some(0x8022_63e0));
    assert_eq!(c.gpr[0], 1);
    assert_eq!(c.gpr[6], 1);
    assert_eq!(c.gpr[5], 6);

    // isfs::cb_finish: busy clear at r13-0x4aa8 aliases callback slot at r31+0x100.
    c.pc = 0x8022_66ec;
    c.gpr[31] = OBJ;
    c.gpr[13] = (OBJ + 0x100 + 0x4aa8) | MIRROR;
    m.write_u32(OBJ + 0x100, 0x8012_3456).unwrap();
    assert_eq!(isfs::cb_finish(&mut c, &mut m), Some(0x8022_6710));
    assert_eq!(c.gpr[12], 0);
    assert_eq!(word(&m, OBJ + 0x100), Some(0));

    // isfs::open_lib: stack save aliases init flag at r13-0x4ab0.
    c.pc = 0x8022_6490;
    c.gpr[1] = STACK;
    c.gpr[31] = 7;
    c.gpr[13] = (STACK - 4 + 0x4ab0) | MIRROR;
    m.write_u32(STACK - 4, 0).unwrap();
    assert_eq!(isfs::open_lib(&mut c, &mut m), Some(0x8022_64c4));
    assert_eq!(c.gpr[0], 7);
    assert_eq!(c.gpr[31], 0);
}

#[test]
fn late_faults_decline_without_partial_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[13] = SDA;
    c.gpr[29] = OBJ;
    c.gpr[31] = OBJ;

    // prof::init_head: second SDA word faults.
    c.gpr[13] = END + 0x4ab4;
    decline(prof::init_head, &mut c, &mut m);
    c.gpr[13] = SDA;

    // prof::init_loop: valid r5, bad r6 at offset +56.
    c.gpr[5] = BUF_A;
    c.gpr[6] = END - 58;
    decline(prof::init_loop, &mut c, &mut m);

    // prof::init_tail: valid r5, bad r6 at offset +0x3c.
    c.gpr[5] = BUF_A;
    c.gpr[6] = END - 0x3c;
    decline(prof::init_tail, &mut c, &mut m);

    // prof::queue_start: valid sda0, bad sda1.
    c.gpr[13] = END + 0x4ab4;
    decline(prof::queue_start, &mut c, &mut m);
    c.gpr[13] = SDA;

    // prof::queue_store & reply_clear: p_addr at 0x8000_0000 valid, p_cmd at 0x7fff_ff80 invalid.
    let edge_idx = 0x8000_0000u32.wrapping_sub(REQ_ADDRS) >> 2;
    c.gpr[7] = edge_idx;
    decline(prof::queue_store, &mut c, &mut m);
    c.gpr[5] = edge_idx;
    decline(prof::reply_clear, &mut c, &mut m);

    // isfs::open_lib: valid stack, bad init flag; then bad stack, valid init flag.
    c.gpr[13] = END + 0x4ab0;
    decline(isfs::open_lib, &mut c, &mut m);
    c.gpr[13] = SDA;
    c.gpr[1] = END - 4;
    decline(isfs::open_lib, &mut c, &mut m);
    c.gpr[1] = STACK;

    // isfs::align_buf: valid hi store at 0x8000_0000, bad lo/init below MEM1.
    c.gpr[13] = 0x8000_4aa0;
    decline(isfs::align_buf, &mut c, &mut m);
    c.gpr[13] = SDA;

    // isfs::cb_enter: bad stack leaves CR1 and r30/r31 intact.
    c.gpr[1] = END - 4;
    c.gpr[3] = u32::MAX;
    decline(isfs::cb_enter, &mut c, &mut m);
    c.gpr[1] = STACK;

    // isfs::cb_finish: valid busy store, bad callback load.
    c.gpr[31] = END - 0x100;
    decline(isfs::cb_finish, &mut c, &mut m);

    // isfs::cb_invoke: bad argument load leaves r3, ctr, lr and calls intact.
    c.gpr[31] = END - 0x104;
    decline(isfs::cb_invoke, &mut c, &mut m);
    c.gpr[31] = OBJ;

    // isfs::readdir_vecs: partial 16-byte buffer at end of RAM.
    c.gpr[29] = END - 12;
    decline(isfs::readdir_vecs, &mut c, &mut m);
    c.gpr[29] = OBJ;

    // isfs::readdir_ioctlv: bad fd load leaves argument registers and calls intact.
    c.gpr[13] = END + 0x5d10;
    decline(isfs::readdir_ioctlv, &mut c, &mut m);
    c.gpr[13] = SDA;

    // isfs::epilogue: bad stack leaves r3, r30, r31 and lr intact.
    c.gpr[1] = END - 20;
    decline(isfs::epilogue::<31>, &mut c, &mut m);
    decline(isfs::epilogue::<30>, &mut c, &mut m);
}
