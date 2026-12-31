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
const SDA: u32 = 0x8007_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
const CP_RAM: u32 = 0x9008_0100;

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
    for addr in [STACK, STATE, RECORD, POINTER, SDA, CP_RAM, 0x8034_0d50] {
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
    let mode = RECORD + n;
    c.pc = pc;
    c.msr = guest_cpu::MSR_FP;
    c.cycles = 13;
    c.calls = 4;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.fpr = std::array::from_fn(|j| [seed as f64, j as f64 + 1.5]);
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;
    c.gpr[3] = gx;
    c.gpr[7] = n * 4;
    c.gpr[9] = if i % 2 == 0 { gx | MIRROR } else { mode };
    c.gpr[13] = SDA + 0x4df0;
    c.gpr[26] = if i == 63 { u32::MAX } else { i };
    c.gpr[27] = mode;
    c.gpr[28] = mode;
    c.gpr[29] = gx;
    c.gpr[30] = gx;
    c.gpr[31] = gx;
    c.ctr = i % 3;
    c.xer = !seed;
    c.cr = seed;
    c.lr = seed ^ 0x8010_0003;
    for base in [gx, mode, sp, POINTER, 0x8034_0d50] {
        for offset in (0..204).step_by(4) {
            m.write_u32(base + offset, seed ^ offset).unwrap();
        }
    }
    for offset in [
        0x150, 0x180, 0x1c0, 0x200, 0x220, 0x224, 0x228, 0x22c, 0x24c, 0x5f4,
    ] {
        m.write_u32(gx + offset, seed.rotate_left(offset % 32))
            .unwrap();
    }
    m.write_u32(POINTER, gx).unwrap();
    m.write_u32(SDA + 4, if n == 0 { 0xcc00_0000 } else { CP_RAM + n })
        .unwrap();
    m.write_u32(SDA + 36, if i % 2 == 0 { 0 } else { seed })
        .unwrap();
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u64(POINTER + 32, 0x4330_0000_0000_0000).unwrap();
    m.write_u32(sp + 112, 0x4330_0000).unwrap();
    m.write_u32(sp + 120, 0x4330_0000).unwrap();
    match pc & 0xffff {
        0x20fc if i % 2 == 0 => c.gpr[29] = FIFO + 0x8000,
        0x22f8 | 0x2304 => c.gpr[3] = n,
        0x2470 | 0x248c | 0x28f4 | 0x296c => c.gpr[31] = if i == 63 { u32::MAX } else { i },
        0x2ce0 if i >= 32 => c.gpr[3] = sp.wrapping_sub(32) | MIRROR,
        0x22d4 if i >= 32 => c.gpr[2] = (sp + 112 + 0x4eec) | MIRROR,
        0x29c0 if i >= 32 => c.gpr[2] = (sp + 8 + 0x4ef0) | MIRROR,
        0x25a8 | 0x2aa0 if i >= 32 => c.gpr[2] = (sp + 112 + 0x4ed8) | MIRROR,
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
    for r in [1, 3, 4, 9, 13, 27, 28, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[13] = END + 0x60d8;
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
fn recorded_start() {
    recorded(0x801c_1db0..0x801c_22c0, 39, memory, select, differential)
}
#[test]
fn recorded_defaults() {
    recorded(0x801c_22c0..0x801c_2ce0, 129, memory, select, differential)
}
#[test]
fn recorded_bounds() {
    recorded(0x801c_2ce0..0x801c_2d70, 3, memory, select, differential)
}

#[test]
fn clock_leaves_last_three_tagged_words_in_registers() {
    let mut m = memory();
    let mut c = example(0x801c_206c, 0, &mut m);
    c.gpr[4..8].copy_from_slice(&[1, 2, 3, 4]);
    stages::clock(&mut c, &mut m).unwrap();
    for (reg, offset, tag) in [(8, 0x224, 4), (7, 0x228, 3), (6, 0x22c, 2)] {
        assert_eq!(c.gpr[reg] >> 24, tag);
        assert_eq!(word(&m, STATE + offset), Some(c.gpr[reg]));
    }
}

#[test]
fn viewport_retains_upper_lanes_during_scalar_moves() {
    let mut m = memory();
    let mut c = example(0x801c_25a8, 0, &mut m);
    let upper = [c.fpr[2][1], c.fpr[5][1]];
    m.write_u16(RECORD + 4, 640).unwrap();
    m.write_u16(RECORD + 8, 480).unwrap();
    m.write_u32(POINTER + 8, 0).unwrap();
    m.write_u32(POINTER + 20, 1.0f32.to_bits()).unwrap();
    display::viewport(&mut c, &mut m).unwrap();
    assert_eq!(c.fpr[3], [640.0; 2]);
    assert_eq!(c.fpr[4], [480.0; 2]);
    assert_eq!(c.fpr[2], [0.0, upper[0]]);
    assert_eq!(c.fpr[5], [0.0, upper[1]]);
    assert_eq!(c.fpr[6], [1.0; 2]);
}

#[test]
fn fifo_watermarks_round_down_and_preserve_wrap() {
    let bounds = BufferBounds::new(0xffff_8000, 0x803f);
    assert_eq!(bounds.end, 0x3b);
    assert_eq!(bounds.high, 0x403f);
    assert_eq!(bounds.low, 0x4000);
}

#[test]
fn invalid_stage_pair_leaves_both_channels_unchanged() {
    let mut m = memory();
    let mut c = example(0x801c_1f04, 0, &mut m);
    c.gpr[3] = END - 0x200;
    decline(stages::pair, &mut c, &mut m);
}

#[test]
fn invalid_control_word_prevents_device_access() {
    let mut m = memory();
    let mut c = example(0x801c_2210, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[31] = END - 0x5f4;
    decline(cache::flush, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn flush_uses_halfword_control_then_ordered_fifo_writes() {
    let mut m = memory();
    let mut c = example(0x801c_2210, 0, &mut m);
    let log = bus(&mut m);
    m.write_u32(STATE + 0x5f4, 0xfabc_ffff).unwrap();
    cache::flush(&mut c, &mut m).unwrap();
    let events = log.borrow();
    assert_eq!(events[0], (true, 0xcc00_0006, 2, 0));
    let expected = [
        (1, 8),
        (1, 32),
        (4, 0xfabc_ff0f),
        (1, 16),
        (4, 0x1006),
        (4, 0),
        (1, 97),
        (4, 0x2300_0000),
        (1, 97),
        (4, 0x2400_0000),
        (1, 97),
        (4, 0x6700_0000),
    ];
    assert_eq!(events.len(), expected.len() + 1);
    for (event, (width, value)) in events[1..].iter().zip(expected) {
        assert_eq!(*event, (true, FIFO, width, value));
    }
}

#[test]
fn fog_load_observes_the_color_slot_through_a_mirror() {
    let mut m = memory();
    let mut c = example(0x801c_29c0, 32, &mut m);
    c.gpr[30] = 1;
    display::fog(&mut c, &mut m).unwrap();
    assert_eq!(c.fpr[1], single(1));
    assert_eq!(c.gpr[4], STACK + 8);
}

#[test]
fn attribute_loop_sets_equal_on_last_valid_attribute() {
    let mut m = memory();
    let mut c = example(0x801c_2470, 23, &mut m);
    assert_eq!(
        display::next::<25, 0x801c_2460>(&mut c, &mut m),
        Some(0x801c_2460)
    );
    assert_eq!((c.cr >> 28) & 14, 2);
    assert_eq!(
        display::next::<25, 0x801c_2460>(&mut c, &mut m),
        Some(0x801c_247c)
    );
}
