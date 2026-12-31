//! Compare registers, watched RAM and every bus event with single steps.
//! The local E1 recording supplies the optional code, never task data.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;
use guest_mem::Mmio;
use std::{cell::RefCell, rc::Rc};

const STACK: u32 = 0x8003_0400;
const GLOBALS: u32 = 0x8005_0000;
const TASK: u32 = 0x9001_0040;
const END: u32 = 0x8180_0000;
const MIRROR: u32 = 0x4000_0000;

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Read(u32, u16),
    Write(u32, u16),
}

type Trace = Rc<RefCell<Vec<Event>>>;

struct Bus {
    value: u16,
    events: Trace,
}

impl Mmio for Bus {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        assert_eq!(size, 2);
        assert!(matches!(addr, OUTBOX | INBOX | CONTROL) || addr == INBOX + 2);
        let value = self.value;
        self.events.borrow_mut().push(Event::Read(addr, value));
        self.value = value.wrapping_add(0x8123);
        value.into()
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        assert_eq!(size, 2);
        assert!(matches!(addr, OUTBOX | CONTROL) || addr == OUTBOX + 2);
        self.events
            .borrow_mut()
            .push(Event::Write(addr, value.try_into().unwrap()));
    }
}

fn bus(m: &mut Mem, value: u16) -> Trace {
    let events = Trace::default();
    m.mmio = Box::new(Bus {
        value,
        events: events.clone(),
    });
    events
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 0x300, GLOBALS, TASK] {
        m.mark_code(addr, 0x1000).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i & 3;
    let v = [
        0,
        1,
        2,
        3,
        4,
        0x7fff,
        0x8000,
        0xffff,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        0x1234_5678,
        0xdcd1_0000,
        0xdcd1_0002,
        0xdcd1_0004,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let state = GLOBALS + n;
    let task = TASK + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 11;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = task;
    c.gpr[12] = v;
    c.gpr[13] = state + LATCH;
    c.gpr[30] = task;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    for addr in [sp, sp + 0x2d0, state, task] {
        for j in (0..96).step_by(4) {
            m.write_u32(addr + j, seed.rotate_left(j % 31) ^ j).unwrap();
        }
    }
    m.write_u32(state, v).unwrap();
    m.write_u32(state + 8, v).unwrap();
    m.write_u32(state + 24, if i & 1 == 0 { task } else { 0 })
        .unwrap();
    m.write_u32(state + 28, task).unwrap();
    m.write_u32(task + 8, v).unwrap();
    m.write_u32(task + 20, seed).unwrap();
    for offset in [40, 44, 52, 56] {
        m.write_u32(task + offset, v).unwrap();
    }
    match pc {
        0x801d_5778 => c.gpr[13] = state + 0x6028,
        0x801d_5a30 if i >= 32 => c.gpr[4] = (task | MIRROR) + 40 + n,
        0x801d_610c => {
            c.gpr[3] = if i >= 32 {
                (state | MIRROR) + 28 - 56 + n
            } else {
                task
            }
        }
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
    for i in 0..64 {
        let mut c = example(pc, i, m);
        let mut expected = example(pc, i, oracle);
        let value = c.gpr[0] as u16;
        let actual = bus(m, value);
        let reference = bus(oracle, value);
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        assert_eq!(*actual.borrow(), *reference.borrow(), "bus {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for reg in 0..32 {
            assert_eq!(c.gpr[reg], expected.gpr[reg], "r{reg} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    let actual = bus(m, 0x3579);
    let reference = bus(oracle, 0x3579);
    for r in [1, 3, 4, 30] {
        c.gpr[r] = END + 0x400;
    }
    c.gpr[13] = END + 0x6028;
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(actual.borrow().is_empty());
    assert!(step(&mut c, m) == result);
    assert_eq!(*actual.borrow(), *reference.borrow());
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_mail() {
    recorded(0x801d_56e0..0x801d_5740, 4, memory, select, differential);
}
#[test]
fn recorded_initialization() {
    recorded(0x801d_5740..0x801d_5810, 8, memory, select, differential);
}
#[test]
fn recorded_add() {
    recorded(0x801d_5810..0x801d_5940, 6, memory, select, differential);
}
#[test]
fn recorded_logging() {
    recorded(0x801d_5940..0x801d_5990, 2, memory, select, differential);
}
#[test]
fn recorded_interrupt() {
    recorded(0x801d_5990..0x801d_5dc0, 23, memory, select, differential);
}
#[test]
fn recorded_boot() {
    recorded(0x801d_5f70..0x801d_6100, 29, memory, select, differential);
}
#[test]
fn recorded_insert() {
    recorded(0x801d_6100..0x801d_61a0, 2, memory, select, differential);
}

#[test]
fn poll_does_not_consume_mail_and_returns_to_dispatcher() {
    let mut m = memory();
    let mut c = example(0x801d_56f0, 0, &mut m);
    let events = bus(&mut m, 0);
    c.lr = 0x801d_59d0;
    assert_eq!(check_mail::<INBOX>(&mut c, &mut m), Some(c.lr));
    c.pc = c.lr;
    assert_eq!(poll::<true>(&mut c, &mut m), Some(0x801d_59cc));
    assert_eq!(check_mail::<INBOX>(&mut c, &mut m), Some(c.lr));
    assert_eq!(poll::<true>(&mut c, &mut m), Some(0x801d_59d8));
    assert_eq!(
        *events.borrow(),
        [Event::Read(INBOX, 0), Event::Read(INBOX, 0x8123)]
    );
}

#[test]
fn mailbox_transfer_uses_high_then_low_once_per_message() {
    let mut m = memory();
    let mut c = example(0x801d_5700, 0, &mut m);
    let events = bus(&mut m, 0x8123);
    assert_eq!(receive(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(c.gpr[3], 0x8123_0246);
    assert_eq!(send(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(
        *events.borrow(),
        [
            Event::Read(INBOX, 0x8123),
            Event::Read(INBOX + 2, 0x0246),
            Event::Write(OUTBOX, 0x8123),
            Event::Write(OUTBOX + 2, 0x0246)
        ]
    );
}

#[test]
fn startup_masks_the_second_control_read_independently() {
    let mut m = memory();
    let mut c = example(0x801d_57a0, 0, &mut m);
    let events = bus(&mut m, 0xffff);
    assert_eq!(initialize(&mut c, &mut m), Some(0x801b_1180));
    assert_eq!(
        *events.borrow(),
        [
            Event::Read(CONTROL, 0xffff),
            Event::Write(CONTROL, 0xff57),
            Event::Read(CONTROL, 0x8122),
            Event::Write(CONTROL, 0x8102)
        ]
    );
    assert_eq!(word(&m, GLOBALS), Some(1));
    for offset in [16, 20, 24, 28] {
        assert_eq!(word(&m, GLOBALS + offset), Some(0));
    }
}

#[test]
fn bad_latch_or_interrupt_frame_never_touches_the_device() {
    let mut m = memory();
    let mut c = example(0x801d_57a0, 0, &mut m);
    let events = bus(&mut m, 0x1234);
    c.gpr[13] = END - 31 + LATCH;
    decline(initialize, &mut c, &mut m);
    c.pc = 0x801d_5990;
    c.gpr[1] = END - 4;
    decline(interrupt::begin, &mut c, &mut m);
    assert!(events.borrow().is_empty());
}

#[test]
fn boot_reads_the_task_again_after_each_poll() {
    let mut m = memory();
    let mut c = example(0x801d_5fbc, 0, &mut m);
    m.write_u32(TASK + 12, 0x1234_5678).unwrap();
    assert_eq!(task::load::<12>(&mut c, &mut m), Some(SEND));
    assert_eq!(c.gpr[3], 0x1234_5678);
    c.pc = 0x801d_5fc8;
    c.gpr[3] = 1;
    assert_eq!(poll::<false>(&mut c, &mut m), Some(0x801d_5fc4));
    m.write_u32(TASK + 20, 0x7777_1234).unwrap();
    c.gpr[3] = 0;
    assert_eq!(poll::<false>(&mut c, &mut m), Some(0x801d_5fd0));
    c.pc = 0x801d_5fe8;
    assert_eq!(task::address(&mut c, &mut m), Some(SEND));
    assert_eq!((c.gpr[0], c.gpr[3]), (0x7777_1234, 0x1234));
}

#[test]
fn interrupt_reloads_an_overlapping_callback_but_declines_pointer_redirects() {
    let mut m = memory();
    let mut c = example(0x801d_5a30, 0, &mut m);
    c.gpr[4] = (GLOBALS | MIRROR) + 28;
    decline(interrupt::callback::<true>, &mut c, &mut m);
    assert_eq!(word(&m, GLOBALS + 28), Some(TASK));
    c.gpr[4] = (TASK | MIRROR) + 40;
    assert_eq!(
        interrupt::callback::<true>(&mut c, &mut m),
        Some(0x801d_5a48)
    );
    assert_eq!((c.gpr[3], c.gpr[12]), (TASK, 1));
}

#[test]
fn failed_first_task_publication_preserves_queue() {
    let mut m = memory();
    let mut c = example(0x801d_610c, 0, &mut m);
    c.gpr[3] = END - 63;
    decline(task::publish, &mut c, &mut m);
    c.gpr[3] = TASK;
    assert_eq!(task::publish(&mut c, &mut m), Some(c.lr & !3));
    for offset in [20, 24, 28] {
        assert_eq!(word(&m, GLOBALS + offset), Some(TASK));
    }
    for offset in [56, 60] {
        assert_eq!(word(&m, TASK + offset), Some(0));
    }
}
