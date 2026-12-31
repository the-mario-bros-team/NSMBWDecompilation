//! Compare RAM, flags and ordered register transactions against single steps.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;
use guest_mem::Mmio;
use std::{cell::RefCell, rc::Rc};

const STACK: u32 = 0x8002_0800;
const STATE: u32 = 0x9003_0100;
const RECORD: u32 = 0x8004_0100;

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
    for addr in [STACK, STATE, RECORD, SCAN, BOOT, 0x8034_0300] {
        m.mark_code(addr - 128, 2048).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let sp = STACK + n;

    let src = RECORD + n;
    let base = STATE + n;

    let dst = if i >= 32 {
        (src + 4) | MIRROR
    } else {
        DISPLAY + 52
    };
    c.pc = pc;
    c.cycles = 9;
    c.calls = 7;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = i;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[1] = sp;
    c.gpr[3] = src;
    c.gpr[4] = dst;
    c.gpr[5] = dst + 4;
    c.gpr[6] = dst + 8;
    c.gpr[7] = dst + 12;
    c.gpr[13] = base + 0x4ec0;
    c.gpr[28] = VALUES;
    c.gpr[29] = SCAN;
    c.gpr[30] = src;
    c.gpr[31] = DISPLAY;
    for addr in [sp, src, base, SCAN, 0x8034_0578] {
        for off in (0..384).step_by(4) {
            let value = match i % 8 {
                0 => 0,
                1 => 1,
                2 => u32::MAX,
                3 => 2,
                _ => seed.rotate_left(off % 32) ^ off,
            };
            m.write_u32(addr + off, value).unwrap();
        }
    }
    m.write_u32(BOOT, seed).unwrap();
    m.write_u32(DISPLAY + 84, src).unwrap();
    match pc & 0xffff {
        0xcd50 if i >= 32 => c.gpr[3] = (sp - 16) | MIRROR,
        0xceac if i >= 32 => {
            c.gpr[5] = dst;
            c.gpr[6] = dst + 1;
            c.gpr[7] = dst + 3;
        }
        0xcf2c => c.gpr[8] = if i < 32 { VALUES } else { (src - 20) | MIRROR },
        0xd06c | 0xd670 | 0xd710 | 0xd870 => {
            c.gpr[4] = seed;
            c.gpr[5] = if n == 0 { 0 } else { seed };
            c.gpr[7] = i;
        }
        0xd19c => {
            c.gpr[4] = seed;
            c.gpr[11] = [0, 1, 2, u32::MAX][n as usize];
        }
        0xd22c | 0xd258 => {
            c.gpr[8] = if i < 32 { VALUES } else { (sp - 4) | MIRROR };
            c.gpr[10] = 0x8039_0000;
        }
        0xd400 if i >= 32 => c.gpr[30] = (DISPLAY + n) | MIRROR,
        0xd49c => {
            c.gpr[30] = DISPLAY + 0x520;
            c.gpr[31] = if i < 32 { DISPLAY } else { (src - 82) | MIRROR };
        }
        0xd4cc => c.gpr[4] = seed,
        0xd510 | 0xd590 => {
            c.gpr[4] = DISPLAY;
            c.gpr[11] = [0, 1, 2, u32::MAX][n as usize];
        }
        0xd798..=0xd818 if i >= 32 => {
            c.gpr[30] = VALUES | MIRROR;
            c.gpr[3] = VALUES;
            c.gpr[31] = DISPLAY;
        }
        0xd8f8 if i >= 32 => c.gpr[30] = (sp + 8) | MIRROR,
        0xdd38 => c.gpr[3] = 1 << (i & 31),
        0xdd40 => c.gpr[0] = i,
        0xde6c if i >= 32 => m.write_u32(DISPLAY + 84, (sp + 8) | MIRROR).unwrap(),
        0xe030 => c.gpr[31] = i % 9,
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
    for r in [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 26, 27, 28, 29, 30, 31] {
        c.gpr[r] = END + 0x1000;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[13] = END + 0x7000;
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
fn recorded_frame() {
    recorded(0x801b_ccf0..0x801b_d000, 13, memory, select, differential)
}
#[test]
fn recorded_fields() {
    recorded(0x801b_d000..0x801b_d280, 10, memory, select, differential)
}
#[test]
fn recorded_config() {
    recorded(0x801b_d280..0x801b_d5e0, 22, memory, select, differential)
}
#[test]
fn recorded_timing() {
    recorded(0x801b_d5e0..0x801b_d798, 6, memory, select, differential)
}
#[test]
fn recorded_burst() {
    recorded(0x801b_d798..0x801b_dcb0, 7, memory, select, differential)
}
#[test]
fn recorded_flush() {
    recorded(0x801b_dcb0..0x801b_ddd0, 11, memory, select, differential)
}
#[test]
fn recorded_status() {
    recorded(0x801b_ddd0..0x801b_e0b0, 17, memory, select, differential)
}
#[test]
fn flush_clears_source_without_clearing_shadow() {
    let mut m = memory();
    let mut c = example(0x801b_dcd0, 0, &mut m);
    write(&c, &mut m, 0x4e78, 8);
    write(&c, &mut m, 0x4e74, 1);
    write(&c, &mut m, 0x4e88, 1);
    write(&c, &mut m, 0x4e84, 0x8000_0000);
    flush::merge(&mut c, &mut m).unwrap();
    c.gpr[3] = 1;
    c.gpr[4] = 0x8000_0000;
    assert_eq!(flush::pending::<true>(&mut c, &mut m), Some(0x801b_dd8c));
    let src = upload::Pending::read(&c, &m).unwrap();
    let dst = upload::Shadow::read(&c, &m).unwrap();
    assert_eq!((src.high, src.low), (0, 0));
    assert_eq!((dst.high, dst.low), (9, 0x8000_0001));
}
#[test]
fn flush_first_low_bit_stays_at_index_32() {
    let mut m = memory();
    let mut c = example(0x801b_dd38, 0, &mut m);
    c.gpr[3] = 0x8000_0000;
    m.write_u16(VALUES + 64, 0x1234).unwrap();
    assert_eq!(flush::submit::<true>(&mut c, &mut m), Some(0x802d_d1ec));
    assert_eq!(c.lr, 0x801b_dd5c);
    assert_eq!(c.gpr[5], 31);
    assert_eq!(half(&m, SCAN + 64), Some(0x1234));
}
#[test]
fn aliased_address_is_shifted_twice() {
    let mut m = memory();
    let mut c = example(0x801b_ceac, 0, &mut m);
    c.gpr[5] = c.gpr[4] | MIRROR;
    m.write_u32(c.gpr[4], 0x7654_3210).unwrap();
    frame::upper(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[11], 0x7654_3210 >> 10);
}
#[test]
fn bad_last_address_defers_before_first_shift() {
    let mut m = memory();
    let mut c = example(0x801b_ceac, 0, &mut m);
    c.gpr[7] = END - 3;
    decline(frame::upper, &mut c, &mut m);
}
#[test]
fn base_uses_aligned_pan_and_byte_stride() {
    let mut m = memory();
    let mut c = example(0x801b_cd50, 0, &mut m);
    m.write_u8(RECORD + 44, 20).unwrap();
    m.write_u16(RECORD + 14, 3).unwrap();
    m.write_u16(RECORD + 22, 31).unwrap();
    m.write_u32(RECORD + 48, 0x8000_4000).unwrap();
    frame::base(&mut c, &mut m).unwrap();
    assert_eq!(word(&m, DISPLAY + 52), Some(0x8000_4000 + 640 * 3 + 32));
}
#[test]
fn timing_reads_after_the_outgoing_argument_store() {
    let mut m = memory();
    let mut c = example(0x801b_d8f8, 32, &mut m);
    m.write_u32(DISPLAY + 64, 0x1200_3456).unwrap();
    vertical::configure(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[5], 0x12);
    assert_eq!(c.gpr[6], 0x3456);
}
#[test]
fn missing_timing_defers_before_black_state() {
    let mut m = memory();
    let mut c = example(0x801b_de6c, 0, &mut m);
    m.write_u32(DISPLAY + 84, END - 10).unwrap();
    decline(vertical::set_black, &mut c, &mut m);
}
#[test]
fn display_configuration_captures_aliased_width() {
    let mut m = memory();
    let mut c = example(0x801b_d400, 32, &mut m);
    m.write_u16(DISPLAY + 4, 512).unwrap();
    m.write_u16(DISPLAY + 14, 640).unwrap();
    configure::record(&mut c, &mut m).unwrap();
    assert_eq!(half(&m, DISPLAY + 4), Some(640));
    assert_eq!(half(&m, DISPLAY + 18), Some(512));
}
#[test]
fn negative_trim_preserves_both_copies_of_the_line_count() {
    let mut m = memory();
    let mut c = example(0x801b_d510, 0, &mut m);
    c.gpr[10] = (-12i32) as u32;
    c.gpr[11] = 2;
    c.gpr[12] = 0;
    configure::trim(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[9] as i32, -12);
    assert_eq!(c.gpr[10] as i32, -12);
    assert_eq!(c.gpr[5] as i32, -6);
}
#[test]
fn status_reads_one_device_halfword() {
    let mut m = memory();
    let mut c = example(0x801b_e084, 0, &mut m);
    let io = bus(&mut m);
    frame::status(&mut c, &mut m).unwrap();
    let reads = io.borrow();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].1, VI + 0x6e);
    assert_eq!(reads[0].2, 2);
}
