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
    let dev = if i < 32 {
        DEVICE
    } else {
        (src - 0x2000) | MIRROR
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
    c.gpr[4] = i;
    c.gpr[5] = i;
    c.gpr[13] = base + 0x4ec0;
    c.gpr[26] = src;
    c.gpr[27] = dev;
    c.gpr[29] = i;
    c.gpr[30] = src;
    for addr in [sp, src, base, SCAN, 0x8034_0254, (base + 0x4ec0) - 0x6118] {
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
    match pc & 0xffff {
        0xbc04 => c.gpr[5] = dev,
        0xbc20 => c.gpr[4] = dev,
        0xbe2c => c.gpr[0] = 1u32 << (i & 31),
        0xbe34 => c.gpr[4] = i,
        0xbf08 | 0xcc1c => c.gpr[5] = i % 9,
        0xc150 | 0xc15c | 0xc358 if i >= 32 => {
            c.gpr[30] = (sda(&c, 0x4ea4) - 0x148) | MIRROR;
        }
        0xc3e0 if i >= 32 => c.gpr[13] = ((sp - 4) | MIRROR) + CALLBACK,
        0xc488 => c.gpr[3] = i % 35,
        0xc648 => {
            c.gpr[5] = dev;
            c.gpr[30] = i;
            c.gpr[31] = i % 4;
        }
        0xc6c8..=0xc75c => c.gpr[4] = dev,
        0xc868..=0xc974 => c.gpr[30] = dev,
        0xc9f8 => {
            c.gpr[30] = DISPLAY + 0x520;
            c.gpr[31] = if i < 32 { DISPLAY } else { (src - 4) | MIRROR };
        }
        0xcb2c => {
            c.gpr[4] = if i < 32 { DISPLAY } else { (src - 22) | MIRROR };
            c.gpr[5] = [0, 1, 2, u32::MAX][n as usize];
        }
        0xcbac => c.gpr[4] = DISPLAY,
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
fn recorded_interrupt() {
    recorded(0x801b_bbd0..0x801b_be00, 16, memory, select, differential)
}
#[test]
fn recorded_upload() {
    recorded(0x801b_be00..0x801b_becc, 9, memory, select, differential)
}
#[test]
fn recorded_mode() {
    recorded(0x801b_becc..0x801b_c114, 23, memory, select, differential)
}
#[test]
fn recorded_poll() {
    recorded(0x801b_c114..0x801b_c3e0, 35, memory, select, differential)
}
#[test]
fn recorded_callback() {
    recorded(0x801b_c3e0..0x801b_c430, 3, memory, select, differential)
}
#[test]
fn recorded_timing() {
    recorded(0x801b_c430..0x801b_c7a0, 13, memory, select, differential)
}
#[test]
fn recorded_init() {
    recorded(0x801b_c7a0..0x801b_c9f8, 14, memory, select, differential)
}
#[test]
fn recorded_window() {
    recorded(0x801b_c9f8..0x801b_cbc4, 5, memory, select, differential)
}
#[test]
fn recorded_install() {
    recorded(0x801b_cbc4..0x801b_ccf0, 12, memory, select, differential)
}
#[test]
fn acknowledge_precedes_the_next_status_read() {
    let mut m = memory();
    let mut c = example(0x801b_bc04, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[3] = 0x9123;
    c.gpr[6] = 0;
    retrace::sample::<1, true>(&mut c, &mut m).unwrap();
    let trace = io.borrow();
    assert_eq!(trace.len(), 2);
    assert_eq!(trace[0], (true, VI + 0x30, 2, 0x1123));
    assert!(!trace[1].0);
    assert_eq!(trace[1].1, VI + 0x34);
    assert_eq!(c.gpr[6], 1);
}
#[test]
fn invalid_ack_does_not_sample_next_status() {
    let mut m = memory();
    let mut c = example(0x801b_bc04, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[5] = END;
    decline(retrace::sample::<1, true>, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
#[test]
fn upload_clears_one_bit_across_the_word_boundary() {
    let mut m = memory();
    let mut c = example(0x801b_be54, 0, &mut m);
    write(&c, &mut m, 0x4e78, 1);
    write(&c, &mut m, 0x4e74, 0x8000_0000);
    c.gpr[3] = 1;
    c.gpr[4] = 0;
    assert_eq!(upload::pending::<true>(&mut c, &mut m), Some(0x801b_be10));
    assert_eq!(get(&c, &m, 0x4e78), Some(0));
    assert_eq!(get(&c, &m, 0x4e74), Some(0x8000_0000));
    c.gpr[3] = 0;
    c.gpr[4] = 0x8000_0000;
    assert_eq!(upload::pending::<true>(&mut c, &mut m), Some(0x801b_be84));
}
#[test]
fn last_shadow_halfword_preserves_the_shift_call() {
    let mut m = memory();
    let mut c = example(0x801b_be2c, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[0] = 1;
    m.write_u16(RECORD + 126, 0x7123).unwrap();
    assert_eq!(upload::submit::<true>(&mut c, &mut m), Some(0x802d_d1ec));
    assert_eq!(c.gpr[5], 0);
    assert_eq!(c.lr, 0x801b_be54);
    assert_eq!(*io.borrow(), [(true, VI + 126, 2, 0x7123)]);
}
#[test]
fn frame_counter_wraps_before_context_switch() {
    let mut m = memory();
    let mut c = example(0x801b_bcf8, 0, &mut m);
    write(&c, &mut m, COUNT, u32::MAX);
    assert_eq!(retrace::tick(&mut c, &mut m), Some(0x801a_cf80));
    assert_eq!(get(&c, &m, COUNT), Some(0));
    assert_eq!(c.gpr[4], u32::MAX);
}
#[test]
fn callback_slot_observes_an_aliased_stack_save() {
    let mut m = memory();
    let mut c = example(0x801b_c3e0, 32, &mut m);
    let saved = c.gpr[31];
    retrace::save(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[31], saved);
    assert_eq!(c.gpr[30], RECORD);
}
#[test]
fn late_history_fault_leaves_all_pending_flags_intact() {
    let mut m = memory();
    let mut c = example(0x801b_c358, 0, &mut m);
    c.gpr[30] = END - 0x148 - 36;
    decline(polling::commit, &mut c, &mut m);
}
#[test]
fn timing_wait_retains_the_last_poll() {
    let mut m = memory();
    let mut c = example(0x801b_c5e0, 0, &mut m);
    m.write_u32(STACK + 8, 998).unwrap();
    assert_eq!(timing::settle::<true>(&mut c, &mut m), Some(0x801b_c5e0));
    assert_eq!(timing::settle::<true>(&mut c, &mut m), Some(0x801b_c5f8));
    assert_eq!(c.gpr[4], 999);
    assert_eq!(word(&m, STACK + 8), Some(1000));
}
#[test]
fn incomplete_timing_record_defers_before_reset() {
    let mut m = memory();
    let mut c = example(0x801b_c5f8, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[3] = END - 33;
    decline(timing::horizontal, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
#[test]
fn initialization_rejects_missing_callback_slots_before_mmio() {
    let mut m = memory();
    let mut c = example(0x801b_cbc4, 0, &mut m);
    let io = bus(&mut m);
    c.gpr[13] = END + CALLBACK;
    decline(init::install, &mut c, &mut m);
    assert!(io.borrow().is_empty());
}
