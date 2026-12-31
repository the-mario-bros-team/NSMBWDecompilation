//! Synthetic GX state, ordered FIFO writes and optional recorded E1 blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;
use guest_mem::Mmio;
use std::{cell::RefCell, rc::Rc};

const STACK: u32 = 0x8002_0800;
const STATE: u32 = 0x9003_0100;
const TABLE: u32 = 0x8004_0100;
const OUTPUT: u32 = 0x9005_0100;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;
const POINTER: u32 = 0x8006_2000;

type Trace = Rc<RefCell<Vec<(u32, u32)>>>;
struct Port(Trace);
impl Mmio for Port {
    fn read(&mut self, _: u32, _: u32) -> u32 {
        panic!("unexpected device read")
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        assert_eq!(addr, FIFO);
        assert!(matches!(size, 1 | 4));
        self.0.borrow_mut().push((size, value));
    }
}

fn bus(m: &mut Mem) -> Trace {
    let events = Trace::default();
    m.mmio = Box::new(Port(events.clone()));
    events
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK, STATE, TABLE, OUTPUT, POINTER] {
        m.mark_code(addr - 128, 2048).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        7,
        8,
        9,
        20,
        24,
        25,
        26,
        31,
        32,
        63,
        64,
        255,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 20];
    let sp = STACK + n;
    let base = STATE + n;
    let list = TABLE + n;
    let out = OUTPUT + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;
    c.gpr[3] = base;
    c.gpr[4] = list;
    c.gpr[5] = base;
    c.gpr[6] = seed;
    c.gpr[7] = !seed;
    c.gpr[8] = base;
    c.gpr[9] = v;
    c.gpr[10] = seed;
    c.gpr[29] = out;
    c.gpr[30] = v;
    c.gpr[31] = i * 8;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, base, list, out] {
        for j in (0..112).step_by(4) {
            m.write_u32(addr + j, seed ^ j).unwrap();
        }
    }
    m.write_u32(POINTER, base).unwrap();
    m.write_u32(base + 0x520, seed).unwrap();
    m.write_u8(base + NORMAL, v as u8).unwrap();
    m.write_u8(base + NBT, n as u8).unwrap();
    m.write_u8(base + FORMATS, seed as u8).unwrap();
    m.write_u32(base + DIRTY, !seed).unwrap();
    for offset in [0, 8, 16] {
        m.write_u32(list + offset, v).unwrap();
    }
    match pc & 0xffff {
        0x37c0 | 0x3e20 | 0x4780 | 0x478c => c.gpr[3] = v,
        0x37c8 | 0x3e28 => c.gpr[3] = i % 26,
        0x3894 | 0x38a8 | 0x38b0 | 0x3938 => c.gpr[4] = v,
        0x39e4 | 0x3a08 | 0x3a14 => c.gpr[4] = base,
        0x3a48 | 0x3be8 | 0x3bec => c.gpr[3] = list,
        0x3a58 => {
            c.gpr[4] = 0x8034_0000;
            c.gpr[6] = i % 26;
        }
        0x3bdc if i >= 32 => c.gpr[3] = (base | MIRROR) + 16,
        0x3cf0 if i >= 32 => c.gpr[1] = (POINTER | MIRROR) + 16,
        0x4028 | 0x4044 => c.gpr[30] = i % 22,
        0x40b0 | 0x44a0 => {
            c.gpr[3] = i;
            c.gpr[4] = v;
        }
        0x40c8 | 0x44b8 => c.gpr[0] = i % 17,
        0x40e0..=0x4220 => {
            c.gpr[3] = i;
            c.gpr[5] = v;
            if pc & 0xffff == 0x420c && i >= 32 {
                c.gpr[8] = (POINTER | MIRROR) - VAT_C;
                m.write_u32(POINTER, STATE).unwrap();
                c.gpr[5] = 0;
                c.gpr[6] = 2;
                c.gpr[7] = 18;
            }
        }
        0x4284 => {
            c.gpr[5] = 0x8034_0000;
            c.gpr[0] = i % 17;
        }
        0x43c4 if i >= 32 => c.gpr[4] = (base | MIRROR) + VAT_C - 16,
        0x43e8 => c.gpr[3] = v,
        0x4440 => {
            c.gpr[5] = if i < 32 {
                FIFO + 0x8000
            } else {
                (base | MIRROR) + VAT_B + 0x8000
            };
            c.gpr[7] = base;
            c.gpr[10] = v;
        }
        0x44d0..=0x46bc => {
            c.gpr[5] = if i >= 32 {
                (base | MIRROR) + [VAT_A, VAT_B, VAT_C, 0][n as usize]
            } else {
                out
            };
            c.gpr[6] = if i >= 48 {
                (base | MIRROR) + VAT_C
            } else {
                out + 4
            };
            c.gpr[7] = out + 8;
        }
        0x4724 | 0x4740 | 0x4750 => {
            c.gpr[30] = out;
            c.gpr[31] = v;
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
    for r in [1, 3, 4, 5, 6, 7, 8, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[2] = END + 0x4ef8;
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
fn recorded_single() {
    recorded(0x801c_37c0..0x801c_3a30, 11, memory, select, differential);
}
#[test]
fn recorded_list() {
    recorded(0x801c_3a30..0x801c_3c40, 32, memory, select, differential);
}
#[test]
fn recorded_descriptor_commands() {
    recorded(0x801c_3c40..0x801c_3e20, 4, memory, select, differential);
}
#[test]
fn recorded_get_descriptors() {
    recorded(0x801c_3e20..0x801c_40b0, 33, memory, select, differential);
}
#[test]
fn recorded_format() {
    recorded(0x801c_40b0..0x801c_4250, 16, memory, select, differential);
}
#[test]
fn recorded_format_list() {
    recorded(0x801c_4250..0x801c_4420, 19, memory, select, differential);
}
#[test]
fn recorded_format_commands() {
    recorded(0x801c_4420..0x801c_44a0, 5, memory, select, differential);
}
#[test]
fn recorded_get_formats() {
    recorded(0x801c_44a0..0x801c_4780, 21, memory, select, differential);
}
#[test]
fn recorded_arrays() {
    recorded(0x801c_4780..0x801c_47d0, 3, memory, select, differential);
}

#[test]
fn split_fraction_preserves_high_bit_in_b() {
    let mut m = memory();
    let mut c = example(0x801c_41bc, 0, &mut m);
    c.gpr[5] = 1;
    c.gpr[6] = 3;
    c.gpr[7] = 14;
    m.write_u32(STATE + VAT_B, 0x8000_0005).unwrap();
    m.write_u32(STATE + VAT_C, 0x0000_0200).unwrap();
    assert_eq!(
        format::write::<VAT_B, 27, false>(&mut c, &mut m),
        Some(0x801c_4220)
    );
    assert_eq!(word(&m, STATE + VAT_B), Some(0xb800_0005));
    assert_eq!(word(&m, STATE + VAT_C), Some(0x20e));
}

#[test]
fn split_word_fault_does_not_change_b() {
    let mut m = memory();
    let mut c = example(0x801c_4374, 0, &mut m);
    c.gpr[8] = END - VAT_C;
    decline(format::write::<VAT_B, 27, true>, &mut c, &mut m);
}

#[test]
fn getter_reloads_mirrored_format_after_each_output() {
    let mut m = memory();
    let mut c = example(0x801c_44d0, 0, &mut m);
    let source = STATE + VAT_A;
    m.write_u32(source, 0x1ff).unwrap();
    c.gpr[5] = source | MIRROR;
    assert_eq!(format::read::<VAT_A, 0>(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(word(&m, source), Some(1));
    assert_eq!(word(&m, OUTPUT + 4), Some(0));
    assert_eq!(byte(&m, OUTPUT + 8), Some(0));
}

#[test]
fn dirty_mask_uses_six_bit_shift_count() {
    let mut m = memory();
    for (index, mask) in [(0, 1), (7, 128), (8, 0), (32, 0), (63, 0), (64, 1)] {
        let mut c = example(0x801c_4220, 0, &mut m);
        c.gpr[3] = index;
        m.write_u32(STATE + DIRTY, 0).unwrap();
        m.write_u8(STATE + FORMATS, 2).unwrap();
        assert_eq!(format::dirty(&mut c, &mut m), Some(c.lr & !3));
        assert_eq!(byte(&m, STATE + FORMATS), Some(2 | mask));
        assert_eq!(word(&m, STATE + DIRTY), Some(16));
    }
}

#[test]
fn invalid_redirect_leaves_format_and_dirty_mask_untouched() {
    let mut m = memory();
    let mut c = example(0x801c_420c, 0, &mut m);
    c.gpr[8] = (POINTER | MIRROR) - VAT_C;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 0x1f;
    decline(format::write::<VAT_C, 23, false>, &mut c, &mut m);
    assert_eq!(word(&m, POINTER), Some(STATE));
}

#[test]
fn descriptor_fifo_preserves_register_order_and_widths() {
    let mut m = memory();
    let mut c = example(0x801c_3c40, 0, &mut m);
    let events = bus(&mut m);
    m.write_u32(STATE + LOW, 51).unwrap();
    m.write_u32(STATE + HIGH, 75).unwrap();
    assert_eq!(fifo::descriptor(&mut c, &mut m), Some(0x801c_3c88));
    assert_eq!(
        &*events.borrow(),
        &[(1, 8), (1, 80), (4, 51), (1, 8), (1, 96), (4, 75)]
    );
}

#[test]
fn late_fault_emits_no_partial_graphics_command() {
    let mut m = memory();
    let mut c = example(0x801c_4440, 0, &mut m);
    let events = bus(&mut m);
    c.gpr[7] = END - VAT_C;
    decline(fifo::write, &mut c, &mut m);
    c.pc = 0x801c_448c;
    c.gpr[8] = END - FORMATS;
    decline(fifo::finish, &mut c, &mut m);
    c.pc = 0x801c_3c40;
    m.write_u32(POINTER, END - NBT).unwrap();
    decline(fifo::descriptor, &mut c, &mut m);
    assert!(events.borrow().is_empty());
}

#[test]
fn descriptor_list_uses_post_store_terminator() {
    let mut m = memory();
    let mut c = example(0x801c_3bdc, 0, &mut m);
    c.gpr[3] = (STATE | MIRROR) + HIGH - 8;
    c.gpr[0] = 0;
    m.write_u32(STATE + HIGH, 0xc0ff).unwrap();
    assert_eq!(
        descriptor::write::<HIGH, 14, 3>(&mut c, &mut m),
        Some(0x801c_3bf8)
    );
    assert_eq!(c.gpr[0], 255);
}
