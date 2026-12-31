//! Compare RAM, flags and ordered register transactions against single steps.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;
use guest_mem::Mmio;
use std::{cell::RefCell, rc::Rc};

const STACK: u32 = 0x8002_0800;
const STATE: u32 = 0x9003_0100;
const RECORD: u32 = 0x8004_0100;
const POINTER: u32 = 0x8006_2000;
const TABLE: u32 = 0x8034_13c0;
const IDS: u32 = 0x9007_0100;
const CACHE: u32 = 0x8008_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

type Trace = Rc<RefCell<Vec<(bool, u32, u32, u32)>>>;
struct Port(Trace);
impl Mmio for Port {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        let v = addr.wrapping_mul(0x9e37_79b9) ^ (self.0.borrow().len() as u32);
        self.0.borrow_mut().push((false, addr, size, v));
        v
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        self.0.borrow_mut().push((true, addr, size, value));
    }
}
fn bus(m: &mut Mem) -> Trace {
    let trace = Trace::default();
    m.mmio = Box::new(Port(trace.clone()));
    trace
}
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, STATE, RECORD, POINTER, TABLE, IDS, CACHE] {
        m.mark_code(addr - 128, 2048).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let sp = STACK + n;
    let gx = STATE + n;
    let obj = RECORD + n;
    let region = CACHE + n;
    c.pc = pc;
    c.msr = if n % 2 == 0 {
        guest_cpu::MSR_FP
    } else {
        guest_cpu::MSR_FP_FORCE
    };
    c.cycles = 9;
    c.calls = 7;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.fpr = std::array::from_fn(|j| [j as f64 - 2.5, i as f64 + j as f64 / 17.0]);
    let values = [
        0.0,
        -0.0,
        -1.0,
        1.0,
        0.5,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        1.0e-39,
        1.23456789012345,
        0.99999998,
        -2.2,
        11.25,
    ];
    for j in 0..=3 {
        c.fpr[j][0] = values[(j + i as usize) % values.len()];
    }
    c.fpscr = seed;
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;
    c.gpr[3] = obj;
    c.gpr[4] = i;
    c.gpr[5] = i;
    c.gpr[6] = i;
    c.gpr[7] = 63 - i;
    c.gpr[8] = i % 5;
    c.gpr[9] = gx;
    c.gpr[11] = gx;
    c.gpr[13] = IDS + 0x60c0;
    c.gpr[23] = 1;
    c.gpr[24] = i;
    c.gpr[26] = if n == 0 { 0 } else { seed };
    c.gpr[27] = i;
    c.gpr[28] = gx;
    c.gpr[29] = gx;
    c.gpr[30] = obj;
    c.gpr[31] = obj;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.xer = seed;
    c.cr = !seed;
    for base in [gx, obj, sp, TABLE, region, IDS] {
        for off in (0..256).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off % 32) ^ off)
                .unwrap();
        }
    }
    for off in [
        0x108, 0x128, 0x178, 0x17c, 0x254, 0x518, 0x51c, 0x564, 0x584, 0x5a4, 0x5e4, 0x5e8, DIRTY,
    ] {
        m.write_u32(gx + off, seed ^ off).unwrap();
    }
    m.write_u32(POINTER, gx).unwrap();
    for (offset, value) in [
        (0x4e78, -4.0f32),
        (0x4e70, 4.0),
        (0x4e6c, 32.0),
        (0x4e68, 0.0),
        (0x4e64, 10.0),
        (0x4e88, 16.0),
        (0x4e50, 1024.0),
    ] {
        m.write_u32(c.gpr[2] - offset, value.to_bits()).unwrap();
    }
    match pc & 0xffff {
        0x701c if i >= 32 => {
            c.gpr[13] = (obj + 0x6088) | MIRROR;
            c.gpr[4] = n;
        }
        0x70c8 if i >= 32 => c.gpr[3] = (sp + 4) | MIRROR,
        0x7350 => {
            c.gpr[4] = region;
            if i >= 32 {
                c.gpr[3] = (sp - 8) | MIRROR;
            }
        }
        0x73d0 => {
            c.gpr[4] = if i >= 48 { (obj + 4) | MIRROR } else { region };
            c.gpr[29] = if i >= 32 {
                (obj + 0x8000 + 12) | MIRROR
            } else {
                DEVICE
            };
        }
        0x7464 => c.gpr[31] = i,
        0x74c0 if i >= 48 => c.gpr[2] = (sp - 16 + 0x4ef8) | MIRROR,
        0x7750 | 0x77d0 | 0x7840 => {
            c.gpr[3] = i;
            c.gpr[4] = 63 - i;
            if i == 63 {
                c.gpr[3] = 0;
                c.gpr[4] = (0x584 - 0x108) / 4;
            }
        }
        0x78c0 => c.gpr[5] = DEVICE,
        0x79d0 => c.gpr[3] = i * 4,
        0x7ae0 | 0x7b60 => c.gpr[3] = if i >= 32 { DEVICE } else { region + 0x8000 },
        0x7e3c => {
            c.gpr[4] = obj;
            for j in 0..6 {
                m.write_u32(
                    obj + 4 * j,
                    (values[(i + j) as usize % values.len()] as f32).to_bits(),
                )
                .unwrap();
            }
        }
        0x7ebc => {
            c.gpr[7] = if i >= 32 {
                (sp + 0x8000 + 28) | MIRROR
            } else {
                DEVICE
            }
        }
        0x7f40..=0x8000 => c.gpr[3] = i,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
    let actual = bus(m);
    let reference = bus(oracle);
    for i in 0..64 {
        actual.borrow_mut().clear();
        reference.borrow_mut().clear();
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
            assert_eq!(
                c.fpr[reg].map(f64::to_bits),
                expected.fpr[reg].map(f64::to_bits),
                "f{reg} {pc:x} case {i}"
            );
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(*actual.borrow(), *reference.borrow(), "writes {pc:x}");
        check(&c, &expected, m, oracle);
    }
    actual.borrow_mut().clear();
    reference.borrow_mut().clear();
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    for r in [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 28, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[13] = END + 0x60c0;
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        // Some blocks still write fixed RAM even with invalid arguments.
        assert_eq!(run(&mut c, m), Some(expected.pc), "fixed RAM {pc:x}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert_eq!(*actual.borrow(), *reference.borrow(), "writes {pc:x}");
        check(&c, &expected, m, oracle);
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(actual.borrow().is_empty());
    assert!(step(&mut c, m) == result);
    assert_eq!(*actual.borrow(), *reference.borrow(), "writes {pc:x}");
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_objects() {
    recorded(0x801c_6d90..0x801c_6ff0, 9, memory, select, differential)
}
#[test]
fn recorded_filters() {
    recorded(0x801c_6ff0..0x801c_7350, 9, memory, select, differential)
}
#[test]
fn recorded_uploads() {
    recorded(0x801c_7350..0x801c_75f0, 6, memory, select, differential)
}
#[test]
fn recorded_regions() {
    recorded(0x801c_75f0..0x801c_7750, 18, memory, select, differential)
}
#[test]
fn recorded_coords() {
    recorded(0x801c_7750..0x801c_7a40, 18, memory, select, differential)
}
#[test]
fn recorded_banks() {
    recorded(0x801c_7a40..0x801c_7d90, 5, memory, select, differential)
}
#[test]
fn recorded_indirect() {
    recorded(0x801c_7d90..0x801c_81f0, 16, memory, select, differential)
}

#[test]
fn preloaded_texture_continues_the_open_command() {
    let mut m = memory();
    let mut c = example(0x801c_7350, 0, &mut m);
    let log = bus(&mut m);
    for i in 0..6 {
        m.write_u8(IDS + i * 8, 0x80 + i as u8).unwrap();
    }
    c.pc = load::begin(&mut c, &mut m).unwrap();
    assert_eq!(c.pc, 0x801c_73d0);
    assert_eq!(*log.borrow(), [(true, FIFO, 1, 97)]);
    load::publish(&mut c, &mut m).unwrap();
    let events = log.borrow();
    assert_eq!(events.len(), 12);
    for (i, addr) in [
        RECORD,
        RECORD + 4,
        RECORD + 8,
        CACHE,
        CACHE + 4,
        RECORD + 12,
    ]
    .into_iter()
    .enumerate()
    {
        let value = word(&m, addr).unwrap();
        assert_eq!(value >> 24, 0x80 + i as u32);
        assert_eq!(events[i * 2], (true, FIFO, 1, 97));
        assert_eq!(events[i * 2 + 1], (true, FIFO, 4, value));
    }
}

#[test]
fn invalid_region_defers_before_header_and_stack_saves() {
    let mut m = memory();
    let mut c = example(0x801c_7350, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[4] = END - 3;
    decline(load::begin, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn filter_reads_back_the_first_store_through_an_alias() {
    let mut m = memory();
    let mut c = example(0x801c_701c, 35, &mut m);
    c.gpr[5] = 1;
    m.write_u32(c.gpr[3], 0).unwrap();
    lod::bias(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[4], 16);
}

#[test]
fn lod_truncation_follows_single_rounding() {
    let mut m = memory();
    let mut c = example(0x801c_7090, 0, &mut m);
    c.fpr[1][0] = 0.99999998;
    lod::minimum(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[4], 16);
    assert_eq!(c.fpr[1][1], 16.0);
}

#[test]
fn disabled_fp_retries_before_spills() {
    let mut m = memory();
    let mut c = example(0x801c_7e3c, 0, &mut m);
    c.msr = 0;
    decline(indirect::convert, &mut c, &mut m);
    decline(lod::begin, &mut c, &mut m);
}

#[test]
fn matrix_columns_keep_separate_exponent_bits() {
    let mut m = memory();
    let mut c = example(0x801c_7e3c, 0, &mut m);
    let log = bus(&mut m);
    for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].into_iter().enumerate() {
        m.write_u32(RECORD + 4 * i as u32, (v / 1024.0).to_bits())
            .unwrap();
    }
    c.gpr[5] = 0b11_10_01 - 17;
    c.gpr[6] = 0;
    indirect::convert(&mut c, &mut m).unwrap();
    c.pc = 0x801c_7ebc;
    indirect::publish(&mut c, &mut m).unwrap();
    let events = log.borrow();
    assert_eq!(events.len(), 6);
    for i in 0..3 {
        let k = i as u32 + 1;
        let packed = ((5 + k) << 24) | (k << 22) | ((3 + k) << 11) | k;
        assert_eq!(events[2 * i], (true, FIFO, 1, 97));
        assert_eq!(events[2 * i + 1], (true, FIFO, 4, packed));
    }
}

#[test]
fn matrix_pointer_overlapping_spill_area_defers_before_io() {
    let mut m = memory();
    let mut c = example(0x801c_7ebc, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[2] = (STACK + 36 + 0x4ef8) | MIRROR;
    decline(indirect::publish, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn last_scale_rejects_invalid_redirect_before_io() {
    let mut m = memory();
    let mut c = example(0x801c_8000, 0, &mut m);
    let log = bus(&mut m);
    m.write_u32(POINTER, POINTER - 0x17c).unwrap();
    decline(indirect::scale::<3>, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn cache_setup_preserves_the_callers_link_register() {
    let mut m = memory();
    let mut c = example(0x801c_7a40, 2, &mut m);
    let log = bus(&mut m);
    let saved = (c.gpr[1], c.gpr[30], c.gpr[31], c.lr);
    c.gpr[3] = 2;
    assert_eq!(cache::frame(&mut c, &mut m), Some(0x801c_7a60));
    cache::first(&mut c, &mut m).unwrap();
    cache::middle(&mut c, &mut m).unwrap();
    cache::last(&mut c, &mut m).unwrap();
    cache::restore(&mut c, &mut m).unwrap();
    assert_eq!((c.gpr[1], c.gpr[30], c.gpr[31], c.lr), saved);
    let events = log.borrow();
    assert_eq!(events.len(), 32);
    assert_eq!(events[31], (true, FIFO, 4, 0xb30d_dc00));
}
