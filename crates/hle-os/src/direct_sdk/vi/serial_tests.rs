//! Compare each video transfer with the CPU, including ordered GPIO events.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_mem::Mmio;
use std::{cell::RefCell, rc::Rc};

const GPIO: u32 = 0xcd80_0000;
const TABLE: u32 = 0x8038_fb60;
const STACK: u32 = 0x8001_0100;
const STATE: u32 = 0x9003_0100;
const END: u32 = 0x8180_0000;
type Trace = Rc<RefCell<Vec<(bool, u32, u32, u32)>>>;
struct Port(Trace, u32);
impl Mmio for Port {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        let v = self.1 ^ addr ^ (self.0.borrow().len() as u32).wrapping_mul(0x1723);
        self.0.borrow_mut().push((false, addr, size, v));
        v
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        self.0.borrow_mut().push((true, addr, size, value));
    }
}
fn attach(m: &mut Mem, seed: u32) -> Trace {
    let trace = Trace::default();
    m.mmio = Box::new(Port(trace.clone(), seed));
    trace
}
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for base in [STACK, STATE, TABLE, BOOT, STATE + 0x1200] {
        m.mark_code(base - 128, 512).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let special = [0, 1, u32::MAX, 0x8000_0000, 0x7fff_ffff, 2, 7, 8];
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.cr = !seed;
    c.xer = seed;
    c.cycles = 13;
    c.calls = 9;
    c.gpr = std::array::from_fn(|j| {
        if i < 16 {
            special[(i as usize + j) % 8]
        } else {
            seed.rotate_left(j as u32)
        }
    });
    let n = i % 4;
    let src = STATE + n;
    let sp = STACK + n;
    c.gpr[1] = sp;
    c.gpr[13] = src + 0x60f8;
    let pins = if i % 2 == 0 { GPIO } else { src };
    match pc {
        0x801b_e5f0 | 0x801b_e624 | 0x801b_e67c | 0x801b_e6d8 | 0x801b_ea08 | 0x801b_ea3c
        | 0x801b_ea94 | 0x801b_eaf0 | 0x801b_eb0c | 0x801b_eb68 | 0x801b_ebd0 | 0x801b_ec0c => {
            c.gpr[31] = pins
        }
        0x801b_e8e0 => c.gpr[4] = pins,
        0x801b_ec74 => c.gpr[3] = pins,
        0x801b_e9d8 => c.gpr[26] = src,
        0x801b_eee0 | 0x801b_ef50 if i >= 32 => {
            c.gpr[13] = sp + 4 + if pc == 0x801b_eee0 { 0x60e9 } else { 0x60e5 }
        }
        0x801b_fd40 | 0x801b_fdc0 | 0x801b_fe40 => {
            c.gpr[3] = if i < 32 {
                src
            } else {
                (sp.wrapping_sub(48) + i - 32) | 0x4000_0000
            }
        }
        0x801c_02f0 if i >= 32 => c.gpr[1] = (TABLE + i - 32 - 57) | 0x4000_0000,
        0x801c_0370 => {
            c.gpr[29] = if i < 32 {
                src
            } else {
                (sp + i + 12) | 0x4000_0000
            }
        }
        0x801c_04a4 if i >= 32 => c.gpr[13] = (sp + 0x4e04 + 96 + n * 4) | 0x4000_0000,
        _ => {}
    }
    for addr in [sp - 64, src, src + 0x1200, TABLE - 64] {
        for off in (0..256).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off % 32) ^ off)
                .unwrap();
        }
    }
    m.write_u32(BOOT, special[i as usize % 8]).unwrap();
    m.write_u32(src, special[i as usize % 8]).unwrap();
    m.clear_dirty();
    c
}
fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let actual = attach(m, i << 15);
        let reference = attach(oracle, i << 15);
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for r in 0..32 {
            assert_eq!(c.gpr[r], expected.gpr[r], "r{r} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(
            *actual.borrow(),
            *reference.borrow(),
            "GPIO {pc:x} case {i}"
        );
        check(&c, &expected, m, oracle);
    }
}
#[test]
fn recorded_wait() {
    recorded(0x801b_e0b0..0x801b_e510, 5, memory, select, differential)
}
#[test]
fn recorded_address() {
    recorded(0x801b_e510..0x801b_e860, 33, memory, select, differential)
}
#[test]
fn recorded_payload() {
    recorded(0x801b_e860..0x801b_eda0, 54, memory, select, differential)
}
#[test]
fn recorded_encoder() {
    recorded(0x801b_eda0..0x801b_fd40, 17, memory, select, differential)
}
#[test]
fn recorded_gamma() {
    recorded(0x801b_fd40..0x801c_0020, 5, memory, select, differential)
}
#[test]
fn recorded_setup() {
    recorded(0x801c_0020..0x801c_04d0, 36, memory, select, differential)
}

#[test]
fn elapsed_borrows_across_the_low_word() {
    let mut c = Cpu::new();
    c.pc = 0x801b_e4ac;
    c.gpr[3] = 8;
    c.gpr[4] = 1;
    c.gpr[31] = 7;
    c.gpr[30] = u32::MAX;
    assert_eq!(
        wait::elapsed::<31, 30>(&mut c, &mut memory()),
        Some(0x802d_cec4)
    );
    assert_eq!(&c.gpr[3..8], &[0, 16, 0, 486, 2]);
    assert_eq!(c.gpr[0], 0);
    assert_ne!(c.xer & XER_CA, 0);
    assert_eq!(c.lr, c.pc + 32);
}
#[test]
fn signed_threshold_and_counter_wrap() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x801b_e4cc;
    c.gpr[29] = u32::MAX;
    c.gpr[3] = u32::MAX;
    c.gpr[4] = u32::MAX - 1;
    assert_eq!(wait::check::<0, 29>(&mut c, &mut m), Some(c.pc - 36));
    assert_eq!(c.xer & XER_CA, 0);
    assert_eq!(c.gpr[5], 1);
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    assert_eq!(wait::check::<0, 29>(&mut c, &mut m), Some(c.pc + 32));
    assert_eq!(c.gpr[5], 0);
}
#[test]
fn release_resamples_the_output_after_setting_direction() {
    let mut c = Cpu::new();
    let mut m = memory();
    let log = attach(&mut m, 0);
    c.gpr[31] = GPIO;
    c.gpr[27] = 2;
    assert_eq!(i2c::next(&mut c, &mut m), Some(0x801b_e9d8));
    let trace = log.borrow();
    assert_eq!(trace.len(), 6);
    for (pair, off) in trace.chunks_exact(2).zip([0xc0, 0xc4, 0xc0]) {
        assert_eq!((pair[0].0, pair[0].1, pair[0].2), (false, GPIO + off, 4));
        assert_eq!((pair[1].0, pair[1].1, pair[1].2), (true, GPIO + off, 4));
    }
    assert_ne!(trace[4].3, trace[1].3);
    assert_eq!(trace[5].3, trace[4].3 & !0x4000);
    assert_eq!(c.gpr[27], 1);
}
#[test]
fn invalid_polarity_defers_before_gpio() {
    let mut c = Cpu::new();
    let mut m = memory();
    let log = attach(&mut m, 0);
    c.gpr[13] = END + 0x60f8;
    decline(i2c::drive::<true>, &mut c, &mut m);
    decline(i2c::drive::<false>, &mut c, &mut m);
    assert!(log.borrow().is_empty());
}
#[test]
fn redirected_pins_require_both_words() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[31] = END - 0xc4;
    decline(i2c::next, &mut c, &mut m);
    c.gpr[31] = GPIO + 4;
    decline(i2c::advance::<0x801b_e9e4>, &mut c, &mut m);
}
#[test]
fn late_fault_keeps_the_transfer_retryable() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[13] = END + 0x4e10;
    decline(i2c::initialize, &mut c, &mut m);
    c.gpr[26] = END;
    decline(i2c::fetch, &mut c, &mut m);
}
#[test]
fn captions_read_saved_link_when_aliased() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.lr = 0xf1e2_d3c4;
    c.gpr[13] = (STACK + 4 + 0x60e5) | 0x4000_0000;
    assert_eq!(
        encoder::signal::<true, false>(&mut c, &mut m),
        Some(0x801b_e860)
    );
    assert_eq!(
        m.ram(STACK - 8, 5).unwrap(),
        &[0x7a, 0x71, 0x62, 0x53, 0x44]
    );
}
#[test]
fn incomplete_request_preserves_flags_and_fields() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[13] = STATE + 0x60e5;
    c.gpr[1] = END - 52;
    decline(encoder::signal::<true, true>, &mut c, &mut m);
    c.gpr[1] = END - 42;
    decline(encoder::blank, &mut c, &mut m);
}
#[test]
fn gamma_boundary_defers_before_stack_writes() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[3] = END - 12;
    decline(curve::header, &mut c, &mut m);
    c.gpr[3] = END - 27;
    decline(curve::middle, &mut c, &mut m);
    c.gpr[3] = END - 33;
    decline(curve::tail, &mut c, &mut m);
}
#[test]
fn gamma_discards_the_low_six_bits() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[3] = STATE;
    c.gpr[0] = 0xc0;
    for (i, value) in [0x0123, 0x4567, 0x89ff].into_iter().enumerate() {
        m.write_u16(STATE + 28 + 2 * i as u32, value).unwrap();
    }
    assert_eq!(curve::tail(&mut c, &mut m), Some(0x801b_e860));
    assert_eq!(
        m.ram(STACK + 35, 7).unwrap(),
        &[0xc0, 1, 0, 0x45, 0x40, 0x89, 0xc0]
    );
}
#[test]
fn format_tail_fault_is_atomic() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[29] = END - 25;
    decline(curve::submit, &mut c, &mut m);
}
#[test]
fn setup_clears_state_before_restoring_registers() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = STACK;
    c.gpr[13] = STACK + 108 + 0x4e04;
    m.write_u32(STACK + 108, 42).unwrap();
    m.write_u32(STACK + 116, 0x1237).unwrap();
    assert_eq!(encoder::complete(&mut c, &mut m), Some(0x1234));
    assert_eq!(c.gpr[31], 0);
    assert_eq!(c.lr, 0x1237);
}
