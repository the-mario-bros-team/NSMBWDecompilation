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
const TABLE: u32 = 0x8034_1054;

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
    for addr in [STACK, STATE, RECORD, POINTER, SDA, TABLE] {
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
    let record = RECORD + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;
    c.gpr[3] = if i < 16 { i } else { seed };
    c.gpr[4] = if i < 16 { i } else { !seed };
    c.gpr[5] = i;
    c.gpr[9] = gx;
    c.gpr[13] = SDA + 0x4de8;
    c.gpr[29] = record;
    c.gpr[30] = seed;
    c.gpr[31] = gx;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, gx, record, TABLE] {
        for j in (0..272).step_by(4) {
            m.write_u32(addr + j, seed.rotate_left(j % 32) ^ j).unwrap();
        }
    }
    for off in [0x108, MODE, DIRTY] {
        m.write_u32(gx + off, seed).unwrap();
    }
    m.write_u32(POINTER, gx).unwrap();
    m.write_u32(SDA, if i < 32 { 0xcc00_1000 } else { record })
        .unwrap();
    m.write_u8(sda_flag(&c), n as u8).unwrap();
    m.write_u32(SDA + 0x4c, seed).unwrap();
    match pc & 0xffff {
        0x4914 | 0x5820 => {
            c.gpr[3] = match i {
                60 => 0x14d,
                61 => u32::MAX,
                62 => 0x4000_0002,
                _ => i,
            }
        }
        0x5468 | 0x54e4 => {
            let offset = if pc & 0xffff == 0x5468 { 0xb8 } else { 0xe8 };
            c.gpr[3] = if i < 32 {
                DEVICE
            } else {
                (gx + offset + 0x8000) | MIRROR
            };
            if offset == 0xb8 {
                c.gpr[5] = gx;
            } else {
                c.gpr[7] = gx;
            }
        }
        0x5548 | 0x5550 if i >= 32 => c.gpr[31] = ((sp + 8) - DIRTY) | MIRROR,
        0x52c4 if i >= 32 => m.write_u32(SDA, (sp + 10) | MIRROR).unwrap(),
        0x4ad0 if i >= 32 => c.gpr[2] = (sp - 16 + 0x4ef8) | MIRROR,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn sda_flag(c: &Cpu) -> u32 {
    c.gpr[13] - 0x4da0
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
    for r in [1, 3, 4, 5, 7, 9, 13, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[13] = END + 0x4df0;
    c.gpr[3] = END + 0x8000;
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
fn recorded_texture() {
    recorded(0x801c_47d0..0x801c_4ad0, 32, memory, select, differential)
}
#[test]
fn recorded_flush() {
    recorded(0x801c_4ad0..0x801c_4ea0, 7, memory, select, differential)
}
#[test]
fn recorded_pixel() {
    recorded(0x801c_4ea0..0x801c_52f0, 29, memory, select, differential)
}
#[test]
fn recorded_dirty() {
    recorded(0x801c_52f0..0x801c_5570, 36, memory, select, differential)
}
#[test]
fn recorded_draw() {
    recorded(0x801c_5570..0x801c_5920, 9, memory, select, differential)
}

#[test]
fn texture_mask_uses_six_bit_shift_count() {
    let mut m = memory();
    for (index, bit) in [
        (0, 0x10000),
        (15, 0x8000_0000),
        (16, 0),
        (32, 0),
        (63, 0),
        (64, 0x10000),
    ] {
        let mut c = example(0x801c_4914, 0, &mut m);
        c.gpr[3] = index;
        texture::store_coord(&mut c, &mut m).unwrap();
        assert_eq!(word(&m, STATE + DIRTY), Some(bit));
    }
}

#[test]
fn matrix_update_preserves_adjacent_six_bit_fields() {
    let mut m = memory();
    let mut c = example(0x801c_49f8, 0, &mut m);
    m.write_u32(STATE + 0x84, u32::MAX).unwrap();
    c.gpr[6] = 0x40;
    texture::matrix::<7>(&mut c, &mut m).unwrap();
    assert_eq!(word(&m, STATE + 0x84), Some(0xff03_ffff));
    assert_eq!(word(&m, STATE + DIRTY), Some(0x0400_0000));
}

#[test]
fn coordinate_checks_post_word_before_first_command() {
    let mut m = memory();
    let mut c = example(0x801c_54e4, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[7] = END - 0xe8;
    decline(dirty::coordinate, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn channel_reloads_word_after_mirrored_header() {
    let mut m = memory();
    let mut c = example(0x801c_5468, 32, &mut m);
    c.gpr[6] = 0x100e;
    dirty::channel::<true>(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[0], 0x100e);
    assert_eq!(word(&m, STATE + 0xb8), Some(0x100e));
}

#[test]
fn invalid_graphics_state_does_not_signal_draw_completion() {
    let mut m = memory();
    let mut c = example(0x801c_4ebc, 0, &mut m);
    let log = bus(&mut m);
    m.write_u32(POINTER, END - DIRTY).unwrap();
    decline(pixel::signal, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn frame_overlapping_pointer_retries_without_interrupt_ack() {
    let mut m = memory();
    let mut c = example(0x801c_5200, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[1] = (SDA + 4) | MIRROR;
    decline(pixel::interrupt, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}

#[test]
fn blend_keeps_channel_enables_and_emits_only_halfword() {
    let mut m = memory();
    let mut c = example(0x801c_5010, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[0] = 1;
    c.gpr[3..7].copy_from_slice(&[3, 4, 5, 6]);
    c.gpr[9] = 0xabcd_ffff;
    pixel::commit(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[9], 0x41cd_6cbd);
    assert_eq!(*log.borrow(), [(true, 0xcc00_1002, 2, 0x6cbd)]);
}

#[test]
fn primitive_emits_opcode_then_big_endian_count() {
    let mut m = memory();
    let mut c = example(0x801c_568c, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[28..31].copy_from_slice(&[0x90, 3, 0x1234]);
    draw::emit(&mut c, &mut m).unwrap();
    assert_eq!(
        *log.borrow(),
        [(true, FIFO, 1, 0x93), (true, FIFO, 2, 0x1234)]
    );
}

#[test]
fn coplanar_sends_mask_before_mode() {
    let mut m = memory();
    let mut c = example(0x801c_58b0, 0, &mut m);
    let log = bus(&mut m);
    c.gpr[3] = 1;
    draw::planar(&mut c, &mut m).unwrap();
    assert_eq!(
        *log.borrow(),
        [
            (true, FIFO, 1, 97),
            (true, FIFO, 4, 0xfe08_0000),
            (true, FIFO, 1, 97),
            (true, FIFO, 4, 0x80000)
        ]
    );
}
