//! Differential, MMIO, aliasing and fault-retry checks for AI, AX, PPC and OS init blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_0800;
const BUF_A: u32 = 0x9001_0200;
const BUF_B: u32 = 0x9001_0800;
const OBJ: u32 = 0x8004_0200;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

#[derive(Debug, PartialEq, Eq)]
enum Io {
    Read(u32, u32),
    Write(u32, u32, u32),
}

#[derive(Clone)]
struct Bus {
    case: u32,
    seq: Rc<RefCell<u32>>,
    log: Rc<RefCell<Vec<Io>>>,
}

impl Bus {
    fn new(case: u32) -> Self {
        Self {
            case,
            seq: Rc::new(RefCell::new(0)),
            log: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl Mmio for Bus {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        match size {
            2 => assert!(matches!(
                addr,
                0xcc00_500a | 0xcc00_5030 | 0xcc00_5032 | 0xcc00_5036 | 0xcc00_503a
            )),
            4 => assert!(matches!(
                addr,
                0xcd00_6024 | 0xcd00_6c00 | 0xcd00_6c04 | 0xcd00_6c08 | 0xcd00_6c0c
            )),
            _ => panic!("unexpected io size {size} at {addr:#x}"),
        }
        let mut seq = self.seq.borrow_mut();
        let n = *seq;
        *seq += 1;
        self.log.borrow_mut().push(Io::Read(addr, size));
        let delta = if self.case & 1 == 0 { 0 } else { n };
        let val =
            addr ^ self.case.wrapping_mul(0x0101_0041) ^ (delta << 3) ^ ((self.case & 2) << 30);
        if size == 2 {
            val & 0xffff
        } else {
            val
        }
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        match size {
            2 => assert!(matches!(
                addr,
                0xcc00_500a | 0xcc00_5030 | 0xcc00_5032 | 0xcc00_5036
            )),
            4 => assert!(matches!(addr, 0xcd00_6c00 | 0xcd00_6c04 | 0xcd00_6c0c)),
            _ => panic!("unexpected io size {size} at {addr:#x}"),
        }
        self.log.borrow_mut().push(Io::Write(addr, size, value));
    }
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        0x8000_0000,
        0x8000_3000,
        STACK - 0x400,
        OBJ,
        BUF_A,
        SDA - 0x6400,
        0x8038_e500,
    ] {
        m.mark_code(addr, 0x4000).unwrap();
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
        14,
        15,
        16,
        17,
        18,
        32,
        47,
        48,
        49,
        127,
        128,
        255,
        256,
        0x0004_0000,
        0x0004_0001,
        0x0400_0000,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
        0x55aa_382d,
        u32::MAX,
    ];
    let v = vals[i as usize % vals.len()];
    let v2 = vals[(i as usize + 7) % vals.len()];
    let sp = STACK + n;
    let obj = OBJ + n;
    let a = BUF_A + n;
    let b = BUF_B + n;
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.cycles = i as u64;
    c.lr = seed | 3;
    c.ctr = i % 5;
    c.cr = !seed;
    c.xer = seed;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE } | (seed & 0x8000);
    c.fpscr = seed;
    let fbits = [
        0u64,
        1,
        0x8000_0000_0000_0000,
        0x7ff0_0000_0000_0012,
        0xfff8_abcd_ffff_1234,
        0x3ff1_2345_6789_abcd,
    ];
    c.fpr[31] = [
        f64::from_bits(fbits[i as usize % fbits.len()]),
        f64::from_bits(fbits[(i as usize + 2) % fbits.len()]),
    ];
    for spr in [920, 921, 952, 953, 954, 956, 957, 958, 1008, 1011, 1017] {
        c.spr[spr] = seed.rotate_left((spr & 31) as u32);
    }
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = obj;
    c.gpr[5] = a;
    c.gpr[6] = b;
    c.gpr[11] = a;
    c.gpr[12] = b;
    c.gpr[13] = sda;
    c.gpr[21] = v;
    c.gpr[24] = obj;
    c.gpr[28] = obj;
    c.gpr[29] = i % 20;
    c.gpr[30] = v2;
    c.gpr[31] = v;

    for base in [sp, obj, a, b] {
        for off in (0..=0x100).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off)).unwrap();
        }
    }
    for off in [0x0, 0xc, 0x28, 0x2c, 0x34, 0x48, 0x4c] {
        m.write_u32(obj + off, v).unwrap();
    }
    m.write_u32(obj, a).unwrap();
    m.write_u32(obj + 4, b).unwrap();
    m.write_u32(obj + 8, a + 0x100).unwrap();
    m.write_u32(obj + 0xc, i % 16).unwrap();

    for sub in [
        0x5010, 0x5014, 0x5020, 0x5038, 0x5048, 0x5190, 0x5194, 0x519c, 0x51a0, 0x51a4, 0x51a8,
        0x51ac, 0x51b0, 0x51b4, 0x51b8, 0x51bc, 0x51c0, 0x51c4, 0x51c8, 0x61e0,
    ] {
        m.write_u32(sda - sub, v).unwrap();
    }
    m.write_u32(sda - 0x5038, a).unwrap();
    m.write_u32(0x8000_0060, v).unwrap();
    m.write_u32(0x8000_00f8, 243_000_000u32.wrapping_add(v))
        .unwrap();
    m.write_u16(0x8000_30e6, (v & 0xffff) as u16).unwrap();
    m.write_u32(0x8000_3138, v2).unwrap();
    m.write_u32(0x8000_3140, seed).unwrap();
    m.write_u32(0x8000_3144, seed.rotate_right(9)).unwrap();
    m.write_u32(0x8000_3180, seed).unwrap();
    m.write_u8(0x8000_3194, v as u8).unwrap();
    m.write_u16(0x8038_e542, (seed & 0xffff) as u16).unwrap();
    m.write_u32(0x801a_b0b8, seed).unwrap();

    match pc {
        0x8019_f0b0 if i >= 32 => {
            c.gpr[13] = (sp - 16 + 0x5190 + (i % 20)) | MIRROR;
        }
        0x8019_f1f0 if i >= 32 => {
            c.gpr[13] = (sp - 32 + 0x51c8 + (i % 32)) | MIRROR;
        }
        0x8019_f2a0 | 0x8019_f2fc | 0x8019_f314 => {
            c.gpr[30] = if i < 32 {
                0xcd00_0000
            } else {
                (obj - 0x6c00) | MIRROR
            };
        }
        0x8019_f34c if i >= 32 => {
            c.gpr[13] = (sp + 0x51c8 + (i % 32)) | MIRROR;
        }
        0x8019_f4c0 | 0x8019_f4f8 | 0x8019_f50c | 0x8019_f540 | 0x8019_f554 => {
            c.gpr[31] = if i < 32 {
                0xcd00_0000
            } else {
                (obj - 0x6c00) | MIRROR
            };
        }
        0x8019_f660 => {
            c.gpr[3] = if i < 32 {
                m.write_u32(obj, if i & 1 == 0 { 0x55aa_382d } else { v })
                    .unwrap();
                obj
            } else {
                (sp - 16 + (i % 16)) | MIRROR
            };
        }
        0x8019_f6a4 => {
            if i < 48 {
                c.gpr[30] = obj;
                c.gpr[31] = b;
                m.write_u32(obj + 4, (i % 8) * 4).unwrap();
                m.write_u32(obj + 8, seed).unwrap();
                m.write_u32(obj + 12, v).unwrap();
            } else {
                // Physical base 0x0001_0000 aliases handle at 0x8001_0004:
                // writing base to base+4 makes fst = base + base = 0x0002_0000 (valid RAM).
                let phys = 0x0001_0000 + n * 4;
                c.gpr[30] = phys;
                c.gpr[31] = 0x8000_0000 | (phys + 4);
                m.write_u32(phys + 4, 0x10).unwrap();
                m.write_u32(phys + phys + 8, i).unwrap();
            }
        }
        0x801a_5c3c => {
            c.gpr[3] = a;
            c.gpr[4] = obj;
        }
        0x801a_5de4 => {
            c.gpr[4] = obj;
            c.gpr[11] = a;
            c.gpr[12] = b;
            c.gpr[31] = a + 0x100;
            if i >= 32 {
                c.gpr[11] = (obj + 0x2c) | MIRROR;
                c.gpr[12] = (obj + 0x4c) | MIRROR;
            }
        }
        0x801a_9e70 => {
            c.gpr[3] = obj;
        }
        0x801a_9ee0 if i >= 32 => {
            c.gpr[13] = (sp - 16 + 0x5010 + (i % 20)) | MIRROR;
        }
        0x801a_9efc => {
            c.gpr[3] = obj;
        }
        0x801a_a510 => {
            c.gpr[4] = obj;
            m.write_u32(obj + 0xc, v).unwrap();
        }
        0x801a_aeec => {
            c.gpr[24] = obj;
            c.gpr[29] = i % 32;
        }
        0x801a_afb0 => {
            c.gpr[4] = obj;
            c.gpr[5] = b;
            c.gpr[28] = a;
            if i >= 32 {
                c.gpr[13] = (obj + 0x34 + 0x5038) | MIRROR;
            }
        }
        0x801a_b020 | 0x801a_b040 => {
            c.gpr[3] = i * 17;
        }
        0x801a_b1ec => {
            c.gpr[3] = 0x8000_0000;
        }
        0x801a_b218 if i >= 32 => {
            c.gpr[13] = (0x8000_3180 + (i % 4) + 0x5020) | MIRROR;
        }
        _ => {}
    }

    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let actual = Bus::new(i);
        let reference = Bus::new(i);
        m.mmio = Box::new(actual.clone());
        oracle.mmio = Box::new(reference.clone());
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
        assert_eq!(*actual.log.borrow(), *reference.log.borrow());
    }
}

#[test]
fn recorded_ai_ax_ppc_os() {
    recorded(0x8019_f0b0..0x801a_b260, 155, memory, select, differential);
}

#[test]
fn fp_and_dec_boundary_declines_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.msr = 0;
    decline(ppc::mffpscr, &mut c, &mut m);
    decline(ppc::mtfpscr, &mut c, &mut m);
    decline(ppc::enable_ni, &mut c, &mut m);

    c.msr = MSR_FP;
    c.gpr[1] = END + 16;
    decline(ppc::mffpscr, &mut c, &mut m);
    decline(ppc::mtfpscr, &mut c, &mut m);

    c.cycles = u64::MAX;
    decline(ppc::mtdec, &mut c, &mut m);
}

#[test]
fn late_faults_and_table_overlap_decline_atomically() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[13] = SDA;
    c.gpr[30] = OBJ;
    c.gpr[31] = OBJ;

    // aid_enter: bad stack must not touch DSP MMIO.
    c.gpr[1] = END - 4;
    decline(ai::aid_enter, &mut c, &mut m);
    c.gpr[1] = STACK;

    // init_timers_b: valid SDA, bad non-MMIO r30 must not touch SDA.
    c.gpr[30] = 0xcc00_0000;
    decline(ai::init_timers_b, &mut c, &mut m);
    decline(ai::init_clear_rate, &mut c, &mut m);
    decline(ai::init_set_rate, &mut c, &mut m);
    c.gpr[31] = 0xcc00_0000;
    decline(ai::src_wait_a, &mut c, &mut m);
    decline(ai::src_wait_b, &mut c, &mut m);
    decline(ai::src_poll, &mut c, &mut m);
    decline(ai::src_compare, &mut c, &mut m);
    c.gpr[31] = OBJ;

    // arc_init_fill: valid handle/base/stack, bad fst+8 declines before any write.
    c.gpr[30] = OBJ;
    c.gpr[31] = BUF_B;
    m.write_u32(OBJ + 4, 0x7000_0000).unwrap();
    decline(ai::arc_init_fill, &mut c, &mut m);

    // ax::write_samples: bad third output pointer declines before writing r4+0xc.
    c.gpr[4] = OBJ;
    c.gpr[11] = BUF_A;
    c.gpr[12] = BUF_B;
    c.gpr[31] = END - 2;
    decline(ax::write_samples, &mut c, &mut m);

    // os_init::exc_fill_table: physical overlap with 0x8000_3000..0x8000_3034 declines.
    c.gpr[13] = (0x8000_3000 + 0x5038) | MIRROR;
    decline(os_init::exc_fill_table, &mut c, &mut m);
    c.gpr[13] = 0x8000_3032 + 0x5038;
    decline(os_init::exc_fill_table, &mut c, &mut m);
    c.gpr[13] = SDA;

    // os_init::exc_finish_table: bad r28 declines before storing r5.
    c.gpr[4] = OBJ;
    c.gpr[5] = BUF_B;
    c.gpr[28] = END - 2;
    m.write_u32(SDA - 0x5038, BUF_A).unwrap();
    decline(os_init::exc_finish_table, &mut c, &mut m);

    // os_init::gamename_copy: partial 5-byte destination at end of RAM declines.
    c.gpr[13] = END - 4 + 0x5020;
    decline(os_init::gamename_copy, &mut c, &mut m);
}

#[test]
fn mtdec_samples_timebase_at_instruction_cycle() {
    let mut m = memory();
    let mut oracle = memory();
    // 801a9b80: mtspr dec, r3; blr
    for mem in [&mut m, &mut oracle] {
        mem.write_u32(0x801a_9b80, 0x7c76_03a6).unwrap();
        mem.write_u32(0x801a_9b84, 0x4e80_0020).unwrap();
    }
    let mut c = Cpu::new();
    c.pc = 0x801a_9b80;
    c.lr = 0x8010_0003;
    c.gpr[3] = 0x1234_5678;
    c.cycles = 11; // 11 / 12 == 0, (11 + 1) / 12 == 1
    let mut expected = c.clone();
    expected.step(&mut oracle).unwrap();
    expected.step(&mut oracle).unwrap();
    assert_eq!(ppc::mtdec(&mut c, &mut m), Some(expected.pc));
    expected.finish_native_leaf(0);
    expected.pc = 0x801a_9b80;
    expected.cycles -= 2;
    check(&c, &expected, &m, &oracle);
}
