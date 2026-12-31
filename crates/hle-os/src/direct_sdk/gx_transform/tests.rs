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
const TABLE: u32 = 0x8007_1000;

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
    for j in 0..=31 {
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
    c.gpr[4] = [i, 1, seed, 0][n as usize];
    c.gpr[5] = gx;
    c.gpr[6] = gx;
    c.gpr[13] = TABLE + 0x4dec;
    c.gpr[25] = i;
    c.gpr[26] = 63 - i;
    c.gpr[27] = seed;
    c.gpr[28] = gx;
    c.gpr[29] = obj;
    c.gpr[30] = gx;
    c.gpr[31] = [6, 8, 10, seed][n as usize];
    for base in [gx, obj, sp - 64, gx + 0x500] {
        for off in (0..384).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off % 32) ^ off)
                .unwrap();
        }
    }
    m.write_u32(POINTER, gx).unwrap();
    m.write_u32(TABLE, if i < 32 { 0xcc00_0000 } else { obj })
        .unwrap();
    m.write_u32(gx + 0x5ec, i).unwrap();
    m.write_u32(gx + 0x5f0, 63 - i).unwrap();
    m.write_u32(sp + 16, 0x4330_0000).unwrap();
    m.write_u32(sp + 24, 0x4330_0000).unwrap();
    for (off, v) in [
        (0x4df8, 1.0f32),
        (0x4df4, 3.0),
        (0x4de0, 6.0),
        (0x4dd8, 0.0),
        (0x4dd0, 0.5),
        (0x4dcc, 342.0),
    ] {
        m.write_u32(c.gpr[2] - off, v.to_bits()).unwrap();
    }
    for (off, v) in [
        (0x4de8, 4503599627370496.0f64),
        (0x4df0, 4503601774854144.0),
    ] {
        m.write_u64(c.gpr[2] - off, v.to_bits()).unwrap();
    }
    let output = if i < 32 {
        DEVICE
    } else {
        (obj + 0x8000) | MIRROR
    };
    match pc & 0xffff {
        0x1a20 => c.gpr[30] = seed,
        0x1c98..=0x1d18 => {
            c.gpr[4] = if i < 32 {
                DEVICE
            } else {
                (gx + 0x8000 + 60 + n * 4) | MIRROR
            };
            c.ctr = i;
        }
        0x9204..=0x93cc => {
            c.gpr[31] = output;
            c.gpr[29] = i % 2;
            c.gpr[28] = i;
            c.gpr[27] = if i % 2 == 0 { i } else { seed };
            c.fpr[28][0] = 4503601774854144.0;
            c.fpr[30][0] = 4503599627370496.0;
        }
        0x94c8 if i >= 32 => c.gpr[30] = (obj - 0x5f8 + n) | MIRROR,
        0x95a8 => {
            c.gpr[29] = gx;
            c.gpr[31] = i % 2;
        }
        0x9840..=0x99c0 => {
            c.gpr[3] = if i < 32 {
                obj
            } else {
                (gx + 0x520 + n * 4) | MIRROR
            };
        }
        0x9a80..=0x9aac => c.gpr[5] = i % 3,
        0x9ad4 => {
            c.gpr[3] = obj;
            c.gpr[4] = output;
        }
        0x9bc0 => c.gpr[4] = output,
        0x9e34 => c.gpr[6] = i,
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
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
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
        c.gpr[r] = END + 0x1000;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[13] = END + 0x4dec;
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
fn recorded_setup() {
    recorded(0x801c_19f0..0x801c_1db0, 11, memory, select, differential)
}
#[test]
fn recorded_sphere() {
    recorded(0x801c_90a0..0x801c_9470, 30, memory, select, differential)
}
#[test]
fn recorded_lists() {
    recorded(0x801c_9470..0x801c_97f0, 21, memory, select, differential)
}
#[test]
fn recorded_matrices() {
    recorded(0x801c_97f0..0x801c_9b40, 15, memory, select, differential)
}
#[test]
fn recorded_viewport() {
    recorded(0x801c_9b40..0x801c_9e20, 10, memory, select, differential)
}
#[test]
fn recorded_metrics() {
    recorded(0x801c_9e20..0x801c_a650, 9, memory, select, differential)
}
#[test]
fn invalid_recording_flag_does_not_change_list() {
    let mut m = memory();
    let mut c = example(0x801c_94c8, 0, &mut m);
    c.gpr[30] = END;
    decline(list::record, &mut c, &mut m);
}
#[test]
fn list_record_preserves_unrelated_fields_and_final_alias() {
    let mut m = memory();
    let mut c = example(0x801c_94c8, 32, &mut m);
    c.gpr[27] = 0x1234_5600;
    c.gpr[28] = 0x100;
    let preserved = word(&m, RECORD + 12);
    assert_eq!(list::record(&mut c, &mut m), Some(0x801c_4ad0));
    assert_eq!(word(&m, RECORD), Some(0x0134_5600));
    assert_eq!(word(&m, RECORD + 4), Some(0x1234_56fc));
    assert_eq!(word(&m, RECORD + 12), preserved);
    assert_eq!(word(&m, RECORD + 20), Some(0x1234_5600));
}
#[test]
fn texture_upload_reads_every_row_before_first_store() {
    let mut m = memory();
    let mut c = example(0x801c_9ad4, 32, &mut m);
    c.gpr[4] = (RECORD + 40 + 0x8000) | MIRROR;
    m.write_u32(RECORD + 40, 7.5f32.to_bits()).unwrap();
    m.write_u32(RECORD + 44, (-2.0f32).to_bits()).unwrap();
    matrix::payload(&mut c, &mut m).unwrap();
    assert_eq!(c.fpr[0], [7.5, -2.0]);
    assert_eq!(word(&m, RECORD + 40), Some(7.5f32.to_bits()));
}
#[test]
fn integer_quantization_retries_before_matrix_header() {
    let mut m = memory();
    let mut c = example(0x801c_9940, 0, &mut m);
    let io = bus(&mut m);
    c.spr[guest_cpu::SPR_GQR0] = 4 << 16;
    decline(matrix::upload::<false>, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
#[test]
fn normal_rows_skip_translation_and_keep_paired_addresses() {
    let mut m = memory();
    let mut c = example(0x801c_99c0, 0, &mut m);
    let io = bus(&mut m);
    for j in 0..12 {
        m.write_u32(RECORD + 4 * j, (j as f32).to_bits()).unwrap();
    }
    matrix::upload::<true>(&mut c, &mut m).unwrap();
    let trace = io.borrow();
    assert_eq!(trace.len(), 11);
    for (entry, n) in trace[2..].iter().zip([0, 1, 2, 4, 5, 6, 8, 9, 10]) {
        assert_eq!(
            *entry,
            (
                true,
                FIFO + if n % 4 == 1 { 4 } else { 0 },
                4,
                (n as f32).to_bits()
            )
        );
    }
}
#[test]
fn viewport_submission_continues_after_first_three_values() {
    let mut m = memory();
    let mut c = example(0x801c_9b40, 0, &mut m);
    let io = bus(&mut m);
    for (i, value) in [10.0f32, 20.0, 80.0, 40.0, 0.0, 1.0, 5.0, 256.0]
        .into_iter()
        .enumerate()
    {
        m.write_u32(STATE + 0x544 + i as u32 * 4, value.to_bits())
            .unwrap();
    }
    assert_eq!(viewport::begin(&mut c, &mut m), Some(0x801c_9bc0));
    assert_eq!(io.borrow().len(), 5);
    viewport::end(&mut c, &mut m).unwrap();
    let trace = io.borrow();
    assert_eq!(trace.len(), 8);
    for (entry, value) in trace[2..]
        .iter()
        .zip([40.0f32, -20.0, 256.0, 392.0, 382.0, 261.0])
    {
        assert_eq!(*entry, (true, FIFO, 4, value.to_bits()));
    }
}
#[test]
fn sphere_restores_all_thirteen_paired_registers() {
    let mut m = memory();
    let mut c = example(0x801c_90a0, 0, &mut m);
    for i in 19..32 {
        c.fpr[i] = [i as f64 + 0.125, -(i as f64)];
    }
    let lanes = c.fpr;
    sphere::begin(&mut c, &mut m).unwrap();
    c.fpr[19..].fill([0.0; 2]);
    c.pc = 0x801c_93f0;
    sphere::restore(&mut c, &mut m).unwrap();
    assert_eq!(c.fpr[19..], lanes[19..]);
    assert_eq!(c.gpr[11], STACK - 208);
}
#[test]
fn late_source_fault_keeps_fifo_empty() {
    let mut m = memory();
    let mut c = example(0x801c_9940, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[3] = END - 44;
    decline(matrix::upload::<false>, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
#[test]
fn hardware_reset_has_one_halfword_write() {
    let mut m = memory();
    let mut c = example(0x801c_a640, 0, &mut m);
    let io = bus(&mut m);
    metric::clear(&mut c, &mut m).unwrap();
    assert_eq!(*io.borrow(), [(true, 0xcc00_0004, 2, 4)]);
}
