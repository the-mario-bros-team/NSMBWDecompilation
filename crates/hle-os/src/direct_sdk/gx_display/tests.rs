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
const TABLE: u32 = 0x8034_11d8;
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
    let object = RECORD + n;
    c.pc = pc;
    c.msr = if n % 2 == 0 {
        guest_cpu::MSR_FP
    } else {
        guest_cpu::MSR_FP_FORCE
    };
    c.cycles = 7;
    c.calls = 11;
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
        89.5,
        90.0,
        90.5,
        1.23456789012345,
    ];
    c.fpr[1][0] = values[i as usize % values.len()];
    c.fpr[2][0] = values[(i as usize + 5) % values.len()];
    c.fpscr = seed;
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;
    c.gpr[3] = if i < 16 { i } else { seed };
    c.gpr[4] = if i < 16 { i } else { !seed };
    c.gpr[5] = i;
    c.gpr[8] = i;
    c.gpr[9] = i % 5;
    c.gpr[11] = i;
    c.gpr[28] = i;
    c.gpr[29] = seed;
    c.gpr[30] = object;
    c.gpr[31] = i % 9;
    c.ctr = !seed;
    c.xer = seed;
    c.cr = !seed;
    c.lr = seed ^ 0x8010_0003;
    for base in [gx, object, sp, TABLE] {
        for off in (0..256).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off % 32) ^ off)
                .unwrap();
        }
    }
    for off in [
        0x220, 0x228, 0x22c, 0x230, 0x234, 0x238, CONTROL, 0x24c, 0x254, DIRTY,
    ] {
        m.write_u32(gx + off, seed ^ off).unwrap();
    }
    m.write_u32(POINTER, gx).unwrap();
    for (offset, value) in [
        (0x4ed0, 256.0f32),
        (0x4ec0, 0.0),
        (0x4ebc, 90.0),
        (0x4eb8, std::f32::consts::PI),
        (0x4eb4, 180.0),
        (0x4ea8, 1.0),
    ] {
        m.write_u32(c.gpr[2] - offset, value.to_bits()).unwrap();
    }
    m.write_u64(c.gpr[2] - 0x4ec8, 0x4330_0000_0000_0000)
        .unwrap();
    match pc & 0xffff {
        0x5b30 | 0x5df0 if i >= 48 => c.gpr[2] = (sp - 16 + 0x4ed0) | MIRROR,
        0x5bc0 if i >= 48 => c.gpr[2] = (sp - 112 + 0x4ec8) | MIRROR,
        0x5b50 | 0x5c40 | 0x5e08 => c.gpr[3] = [0, 1, 128, 129, 255, 256, 257, 511][i as usize % 8],
        0x5ec0 | 0x6430 | 0x6450 | 0x6460 | 0x6470 | 0x66b8 | 0x66e0 | 0x6710 => c.gpr[3] = object,
        0x60a4 => c.gpr[6] = object,
        0x6240 | 0x624c => {
            c.gpr[8] = if i < 32 {
                DEVICE
            } else {
                (gx + 0x8000 + 0x228) | MIRROR
            };
            c.gpr[11] = gx;
        }
        0x626c => {
            c.gpr[5] = gx;
            c.gpr[10] = gx + 0x22c;
        }
        0x65dc if i >= 32 => c.gpr[30] = (sp - 8) | MIRROR,
        0x6870 => {
            c.gpr[3] = object;
            c.gpr[4] = gx;
        }
        0x6994 | 0x69a0 | 0x6a74 | 0x6a80 => c.gpr[4] = object,
        0x6b10 if i >= 60 => c.gpr[11] = (DIRTY - 0xb8) / 4,
        0x6b64 | 0x6b80 => c.gpr[5] = gx,
        0x6c90 => {
            c.gpr[10] = i;
            c.gpr[0] = 63 - i;
        }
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
    for r in [1, 3, 4, 5, 6, 8, 9, 10, 11, 28, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[8] = END + 0x8000;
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
fn recorded_copy_state() {
    recorded(0x801c_5920..0x801c_5b30, 4, memory, select, differential)
}
#[test]
fn recorded_scale() {
    recorded(0x801c_5b30..0x801c_5ec0, 16, memory, select, differential)
}
#[test]
fn recorded_commands() {
    recorded(0x801c_5ec0..0x801c_6430, 14, memory, select, differential)
}
#[test]
fn recorded_lights() {
    recorded(0x801c_6430..0x801c_6900, 23, memory, select, differential)
}
#[test]
fn recorded_channels() {
    recorded(0x801c_6900..0x801c_6ba0, 24, memory, select, differential)
}
#[test]
fn recorded_tiles() {
    recorded(0x801c_6ba0..0x801c_6d90, 10, memory, select, differential)
}

#[test]
fn scale_frame_keeps_integers_below_the_double_and_pair_slots() {
    let mut m = memory();
    let mut c = example(0x801c_5bc0, 3, &mut m);
    c.gpr[3] = 480;
    c.gpr[4] = 240;
    c.gpr[28..32].copy_from_slice(&[11, 22, 33, 44]);
    let saved = c.fpr;
    let lr = c.lr;
    let top = c.gpr[1];
    scale::begin(&mut c, &mut m).unwrap();
    assert_eq!(c.fpr[28], [0.5; 2]);
    assert_eq!(word(&m, c.gpr[1] + 32), Some(11));
    assert_eq!(word(&m, c.gpr[1] + 44), Some(44));
    c.gpr[28..32].fill(0);
    c.fpr[28..32].fill([0.0; 2]);
    c.fpr[29][0] = 0.75;
    assert_eq!(scale::restore(&mut c, &mut m), Some(lr & !3));
    assert_eq!(c.gpr[1], top);
    assert_eq!(c.gpr[28..32], [11, 22, 33, 44]);
    assert_eq!(c.fpr[1][0], 0.75);
    for i in 28..=31 {
        assert_eq!(c.fpr[i][0].to_bits(), saved[i][0].to_bits());
        assert_eq!(
            c.fpr[i][1],
            single(fp::double_to_single(saved[i][1].to_bits()))[1]
        );
    }
}

#[test]
fn incompatible_quantization_retries_without_touching_frame() {
    let mut m = memory();
    let mut c = example(0x801c_5bc0, 0, &mut m);
    c.spr[guest_cpu::SPR_GQR0] = 4;
    decline(scale::begin, &mut c, &mut m);
    c.spr[guest_cpu::SPR_GQR0] = 4 << 16;
    decline(scale::restore, &mut c, &mut m);
}

#[test]
fn unavailable_fpu_leaves_light_and_scale_untouched() {
    let mut m = memory();
    let mut c = example(0x801c_6470, 2, &mut m);
    c.msr = 0;
    decline(light::spot, &mut c, &mut m);
    decline(light::direction, &mut c, &mut m);
    decline(scale::unit::<true>, &mut c, &mut m);
}

#[test]
fn light_range_combines_condition_bits_only_in_cr() {
    let mut m = memory();
    let mut c = example(0x801c_6620, 0, &mut m);
    c.fpr[2][0] = -1.0;
    light::brightness::<false>(&mut c, &mut m).unwrap();
    assert_eq!(c.cr >> 28, 10);
    assert_eq!((c.fpscr >> 12) & 15, 8);
    c.fpr[2][0] = f64::NAN;
    light::brightness::<true>(&mut c, &mut m).unwrap();
    assert_eq!(c.cr >> 28, 1);
    assert_eq!((c.fpscr >> 12) & 15, 1);
}

#[test]
fn invalid_control_prevents_partial_display_commands() {
    let mut m = memory();
    let mut c = example(0x801c_61c0, 0, &mut m);
    let log = bus(&mut m);
    m.write_u32(POINTER, END - CONTROL).unwrap();
    decline(copy::submit, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn copy_command_continues_with_the_live_control_word() {
    let mut m = memory();
    let mut c = example(0x801c_61c0, 0, &mut m);
    let log = bus(&mut m);
    c.pc = copy::submit(&mut c, &mut m).unwrap();
    assert_eq!(c.pc, 0x801c_6240);
    assert_eq!(log.borrow().len(), 11);
    assert_eq!(log.borrow().last(), Some(&(true, FIFO, 1, 97)));
    m.write_u32(STATE + CONTROL, 0x5200_8000).unwrap();
    assert_eq!(copy::control(&mut c, &mut m), Some(0x801c_6264));
    assert_eq!(log.borrow().last(), Some(&(true, FIFO, 4, 0x5200_8000)));
}

#[test]
fn late_vector_fault_does_not_write_a_prefix() {
    let mut m = memory();
    let mut c = example(0x801c_6430, 0, &mut m);
    c.gpr[3] = END - 36;
    decline(light::write::<16, 6>, &mut c, &mut m);
}

#[test]
fn channel_mask_uses_post_store_value_when_slots_overlap() {
    let mut m = memory();
    let mut c = example(0x801c_6b10, 60, &mut m);
    c.gpr[10] = 0x8000_0000;
    channel::control(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[4], c.gpr[10]);
    assert_eq!(word(&m, STATE + DIRTY), Some(c.gpr[0]));
}

#[test]
fn texture_tiles_round_both_axes_up() {
    let mut m = memory();
    let mut c = example(0x801c_6c90, 0, &mut m);
    c.gpr[3] = 9;
    c.gpr[4] = 9;
    c.gpr[10] = 3;
    c.gpr[0] = 2;
    c.gpr[11] = 32;
    texture::size(&mut c, &mut m).unwrap();
    assert_eq!((c.gpr[5], c.gpr[0], c.gpr[3]), (2, 3, 192));
}
