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
const PI_RAM: u32 = 0x9009_0100;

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
    for addr in [STACK, STATE, RECORD, POINTER, SDA, GPU, CP_RAM, PI_RAM] {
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
    let gx = STATE + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = if n == 0 { 0 } else { seed };
    c.gpr[1] = sp;
    c.gpr[2] = POINTER + 0x4ef8;
    c.gpr[3] = src;
    c.gpr[6] = if n == 2 { 0 } else { !seed };
    c.gpr[7] = i % 5;
    c.gpr[13] = SDA + 0x4df0;
    c.gpr[27] = src;
    c.gpr[29] = gx;
    c.gpr[30] = src;
    c.gpr[31] = src;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    let (cp, pi) = match i / 16 {
        0 | 1 => (CP, PI),
        2 => (CP_RAM + n, PI_RAM + n),
        _ => (GPU | MIRROR, CPU | MIRROR),
    };
    for addr in [sp, gx, src, GPU, CPU, CP_RAM, PI_RAM] {
        for j in (0..80).step_by(4) {
            m.write_u32(addr + j, (seed ^ j).rotate_left(j % 32))
                .unwrap();
        }
    }
    m.write_u32(POINTER, gx).unwrap();
    m.write_u32(SDA, pi).unwrap();
    m.write_u32(SDA + 4, cp).unwrap();
    for (j, key) in [CPU_SET, GPU_SET, LINK].into_iter().enumerate() {
        m.write_u8(sda(&c, key), ((i >> j) & 1) as u8).unwrap();
    }
    if n == 1 {
        m.write_u32(CPU, !seed).unwrap();
    }
    if n == 2 {
        m.write_u32(CPU + 4, !seed).unwrap();
    }
    match pc & 0xffff {
        0x2ebc | 0x30dc if i >= 32 => {
            c.gpr[27] = ((if pc & 0xffff == 0x2ebc { CPU } else { GPU }) + 4 + n) | MIRROR
        }
        0x2e8c | 0x306c if n == 0 => c.gpr[27] = 0,
        0x2f1c | 0x3200 => c.gpr[3] = seed,
        0x2f24 => {
            c.gpr[28] = BASE;
            c.gpr[29] = i;
        }
        0x315c => {
            c.gpr[3] = BASE;
            c.gpr[4] = cp;
        }
        0x346c if i >= 32 => {
            c.gpr[31] = if i >= 48 {
                sp | MIRROR
            } else {
                (CPU + 4 + n) | MIRROR
            }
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
    for r in [1, 3, 4, 13, 27, 28, 29, 30, 31] {
        c.gpr[r] = END + 0x40;
    }
    c.gpr[2] = END + 0x4ef8;
    c.gpr[13] = END + 0x4df0;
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
fn recorded_link() {
    recorded(0x801c_2d70..0x801c_2e70, 15, memory, select, differential)
}
#[test]
fn recorded_cpu() {
    recorded(0x801c_2e70..0x801c_3050, 12, memory, select, differential)
}
#[test]
fn recorded_gpu() {
    recorded(0x801c_3050..0x801c_32e0, 11, memory, select, differential)
}
#[test]
fn recorded_cursors() {
    recorded(0x801c_32e0..0x801c_3540, 12, memory, select, differential)
}
#[test]
fn recorded_init() {
    recorded(0x801c_3540..0x801c_37c0, 5, memory, select, differential)
}

#[test]
fn producer_separates_wrap_and_alignment() {
    let mut m = memory();
    let mut c = example(0x801c_32fc, 32, &mut m);
    m.write_u32(PI_RAM + 20, 0xe123_457f).unwrap();
    cursor::producer(&mut c, &mut m).unwrap();
    assert_eq!(word(&m, CPU + 24), Some(0x8123_4560));
    assert_eq!(byte(&m, CPU + 32), Some(1));
}

#[test]
fn consumer_samples_high_halves_first() {
    let mut m = memory();
    let mut c = example(0x801c_332c, 0, &mut m);
    let trace = bus(&mut m);
    cursor::consumer(&mut c, &mut m).unwrap();
    let reads: Vec<_> = trace
        .borrow()
        .iter()
        .map(|&(write, addr, width, _)| (write, addr - CP, width))
        .collect();
    assert_eq!(
        reads,
        [
            (false, 58, 2),
            (false, 56, 2),
            (false, 50, 2),
            (false, 48, 2)
        ]
    );
}

#[test]
fn linked_cursors_keep_neighboring_flags() {
    let mut m = memory();
    let mut c = example(0x801c_3368, 0, &mut m);
    m.write_u32(GPU + 20, 0x8000_0080).unwrap();
    m.write_u32(GPU + 28, 0x40).unwrap();
    m.write_u32(CPU + 24, 0x8000_00c0).unwrap();
    m.write_u32(CPU + 32, 0x0199_8899).unwrap();
    m.write_u32(GPU + 32, 0x0011_2233).unwrap();
    cursor::sync(&mut c, &mut m).unwrap();
    assert_eq!(word(&m, GPU + 32), Some(0x0111_2233));
    assert_eq!(word(&m, GPU + 24), Some(0x8000_00c0));
    assert_eq!(word(&m, CPU + 20), Some(0x8000_0080));
    assert_eq!(word(&m, CPU + 28), Some(0x40));
}

#[test]
fn mirror_cannot_redirect_control_after_first_store() {
    let mut m = memory();
    let mut c = example(0x801c_306c, 0, &mut m);
    m.write_u32(POINTER, (SDA - 4) | MIRROR).unwrap();
    let trace = bus(&mut m);
    decline(setup::disable, &mut c, &mut m);
    assert!(trace.borrow().is_empty());
}

#[test]
fn bad_low_water_mark_prevents_first_device_write() {
    let mut m = memory();
    let mut c = example(0x801c_31dc, 0, &mut m);
    c.gpr[30] = END - 16;
    let trace = bus(&mut m);
    decline(setup::limits, &mut c, &mut m);
    assert!(trace.borrow().is_empty());
}

#[test]
fn signed_count_carry_depends_on_discarded_bits() {
    let mut m = memory();
    for (value, carry) in [
        (0xffff_0000, 0),
        (0x8000_0001, guest_cpu::XER_CA),
        (0x7fff_ffff, 0),
    ] {
        let mut c = example(0x801c_315c, 32, &mut m);
        m.write_u32(RECORD + 28, value).unwrap();
        setup::pointers(&mut c, &mut m).unwrap();
        assert_eq!(c.xer & guest_cpu::XER_CA, carry);
        assert_eq!(m.read_u16(CP_RAM + 50).unwrap(), (value >> 16) as u16);
    }
}

#[test]
fn producer_copy_observes_prior_pair_through_mirror() {
    let mut m = memory();
    let mut c = example(0x801c_346c, 0, &mut m);
    c.gpr[31] = (CPU + 8) | MIRROR;
    m.write_u32(CPU, 3).unwrap();
    m.write_u32(CPU + 4, 7).unwrap();
    cursor::copy(&mut c, &mut m).unwrap();
    assert_eq!(word(&m, CPU + 36), Some(7));
    assert_eq!(word(&m, CPU + 40), Some(3));
}
