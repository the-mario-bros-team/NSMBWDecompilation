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
    for addr in [STACK, STATE, RECORD, POINTER, TABLE] {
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
    for j in 0..=4 {
        c.fpr[j][0] = values[(j + i as usize) % values.len()];
    }
    c.fpscr = seed;
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;

    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.xer = seed;
    c.cr = !seed;
    c.gpr[3] = i;
    c.gpr[4] = [i, seed, 17, 22][n as usize];
    c.gpr[5] = [i, 0xff, 0x100 | i, seed][n as usize];
    c.gpr[6] = i;
    c.gpr[9] = gx;
    c.gpr[10] = gx;
    for base in [gx, obj, sp - 64, TABLE] {
        for off in (0..512).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off % 32) ^ off)
                .unwrap();
        }
    }
    for off in [0x200, 0x220, 0x224, 0x228, 0x22c, 0x254, 0x5e8, DIRTY] {
        m.write_u32(gx + off, seed ^ off).unwrap();
    }
    m.write_u32(POINTER, gx).unwrap();
    for (off, v) in [
        (0x4e48, 0.0f32),
        (0x4e40, 0.5),
        (0x4e30, 2.0),
        (0x4e20, 65536.0),
    ] {
        m.write_u32(c.gpr[2] - off, v.to_bits()).unwrap();
    }
    for (off, v) in [
        (0x4e38, 1.0f64),
        (0x4e28, 0.5),
        (0x4e18, 4503601774854144.0),
    ] {
        m.write_u64(c.gpr[2] - off, v.to_bits()).unwrap();
    }
    let output = if i < 32 {
        DEVICE
    } else {
        (sp + 0x8000 + 32) | MIRROR
    };
    match pc & 0xffff {
        0x828c => {
            c.gpr[8] = obj;
            c.gpr[9] = if i < 32 {
                obj + 4
            } else {
                (gx + 0x180 + i * 4) | MIRROR
            };
        }
        0x8430 | 0x8500 => c.gpr[4] = obj,
        0x8574..=0x8590 | 0x85c4..=0x85e0 => {
            c.gpr[3] = gx;
            c.gpr[5] = gx;
        }
        0x8640 if i >= 32 => {
            m.write_u32(POINTER, sp - 12 - 0x200 - (i << 3)).unwrap();
        }
        0x8790 => {
            c.gpr[4] = if n == 3 { u32::MAX } else { i };
        }
        0x8808..=0x88bc => {
            c.gpr[7] = gx;
            c.gpr[9] = seed;
            if n == 1 && !matches!(pc & 0xffff, 0x8828 | 0x8884) {
                c.gpr[6] = 255;
            }
        }
        0x8a64 => c.gpr[29] = if i < 32 { obj } else { (sp + 8) | MIRROR },
        0x8ae4 => c.gpr[4] = output,
        0x8f10 | 0x8f44 => {
            c.gpr[6] = gx;
            c.gpr[7] = [0x220, 0x254, DIRTY, 0x228][n as usize];
        }
        0x9074 => c.gpr[31] = output,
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
        assert_eq!(c.fpscr, expected.fpscr, "fpscr {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "link {pc:x} case {i}");
        assert_eq!(c.calls, expected.calls, "calls {pc:x} case {i}");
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
        assert_eq!(c.gpr, expected.gpr, "fault probe registers {pc:x}");
        for reg in 0..32 {
            assert_eq!(
                c.fpr[reg].map(f64::to_bits),
                expected.fpr[reg].map(f64::to_bits),
                "fault probe f{reg} {pc:x}"
            );
        }
        assert_eq!(c.cr, expected.cr, "fault probe cr {pc:x}");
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
fn recorded_combiners() {
    recorded(0x801c_81f0..0x801c_8430, 13, memory, select, differential)
}
#[test]
fn recorded_colors() {
    recorded(0x801c_8430..0x801c_8790, 19, memory, select, differential)
}
#[test]
fn recorded_routes() {
    recorded(0x801c_8790..0x801c_8920, 20, memory, select, differential)
}
#[test]
fn recorded_fog() {
    recorded(0x801c_8920..0x801c_8dc0, 16, memory, select, differential)
}
#[test]
fn recorded_pixels() {
    recorded(0x801c_8dc0..0x801c_90a0, 15, memory, select, differential)
}

#[test]
fn alpha_table_sees_color_store() {
    let mut m = memory();
    let mut c = example(0x801c_828c, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[9] = (STATE + 0x180) | MIRROR;
    m.write_u32(RECORD, 0x1234_5678).unwrap();
    m.write_u32(STATE + 0x180, 0xaa00_0000).unwrap();
    m.write_u32(STATE + 0x1c0, 0xbb00_000c).unwrap();
    assert_eq!(blend::apply(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(c.gpr[3], 0xaa34_5678);
    assert_eq!(c.gpr[8], 0xbb34_567c);
    assert_eq!(io.borrow().len(), 4);
}
#[test]
fn color_repeats_the_second_register_three_times() {
    let mut m = memory();
    let mut c = example(0x801c_8430, 0, &mut m);
    let io = bus(&mut m);
    m.write_u32(RECORD, 0x1234_5678).unwrap();
    color::set::<false>(&mut c, &mut m).unwrap();
    let trace = io.borrow();
    assert_eq!(trace.len(), 8);
    assert_eq!(trace[1].3, 0xe007_8012);
    for i in [3, 5, 7] {
        assert_eq!(trace[i].3, 0xe103_4056);
    }
}
#[test]
fn redirected_marker_declines_before_packet() {
    let mut m = memory();
    let mut c = example(0x801c_88b4, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[7] = (POINTER - 0x150) | MIRROR;
    c.gpr[8] = END;
    decline(order::publish::<1>, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
#[test]
fn fog_frame_restores_high_lane_from_single() {
    let mut m = memory();
    let mut c = example(0x801c_8920, 0, &mut m);
    let _io = bus(&mut m);
    let old = c.gpr;
    let link = c.lr;
    c.fpr[31] = [1.234567891, 2.375];
    fog::begin(&mut c, &mut m).unwrap();
    c.gpr[4] = DEVICE;
    c.gpr[5] = 97;
    c.fpr[31] = [0.0; 2];
    assert_eq!(fog::finish_frame(&mut c, &mut m), Some(link & !3));
    assert_eq!(c.fpr[31], [1.234567891, 2.375]);
    assert_eq!(c.gpr[1], STACK);
    assert_eq!(&c.gpr[28..], &old[28..]);
}
#[test]
fn unavailable_fpu_keeps_the_frame_intact() {
    let mut m = memory();
    let mut c = example(0x801c_8920, 0, &mut m);
    c.msr = 0;
    decline(fog::begin, &mut c, &mut m);
}
#[test]
fn pixel_table_reload_sees_dirty_flags() {
    let mut m = memory();
    let mut c = example(0x801c_8f10, 0, &mut m);
    let _io = bus(&mut m);
    c.gpr[7] = DIRTY;
    m.write_u32(STATE + DIRTY, 0).unwrap();
    assert_eq!(pixel::apply::<true>(&mut c, &mut m), Some(0x801c_8f50));
    assert_eq!(c.gpr[0], 4);
}
#[test]
fn invalid_final_lookup_does_not_send_format() {
    let mut m = memory();
    let mut c = example(0x801c_8f10, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[6] = END;
    c.gpr[7] = 0;
    decline(pixel::apply::<true>, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
