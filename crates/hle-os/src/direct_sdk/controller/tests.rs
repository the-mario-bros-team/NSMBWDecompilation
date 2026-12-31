//! Differential and independent checks for channel setup and link events.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;
use guest_mem::Mmio;
use std::cell::Cell;
use std::rc::Rc;

const SP: u32 = 0x8003_0000;
const CTRL: u32 = 0x9001_0021;
const SDA: u32 = 0x8007_0000;
const DEVICE: u32 = 0x8004_0100;
const END: u32 = 0x8180_0000;

struct Bus {
    count: Rc<Cell<u32>>,
    initial: u32,
}

impl Mmio for Bus {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        assert_eq!((addr, size), (0xcd00_00c0, 4));
        let n = self.count.get();
        assert_eq!(n % 2, 0);
        self.count.set(n + 1);
        self.initial.wrapping_add(n)
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        let n = self.count.get();
        assert_eq!(n % 2, 1);
        assert_eq!(
            (addr, size, value),
            (0xcd00_00c0, 4, self.initial.wrapping_add(n - 1) | 0x100)
        );
        self.count.set(n + 1);
    }
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for start in [
        SP - 0x300,
        CTRL,
        DEVICE,
        SDA - 0x6000,
        SDA - 0x5000,
        TABLE - 0x30,
        0x8039_f340,
        0x8000_00f8,
    ] {
        m.mark_code(start, 0x1000).unwrap();
    }
    m
}

fn bus_memory() -> Mem {
    Mem::new(Box::new(Bus {
        count: Rc::new(Cell::new(0)),
        initial: 0xf0f0_0030,
    }))
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        126,
        127,
        128,
        255,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        0xff00_0001,
        seed,
    ][i as usize % 16];
    c.pc = pc;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 431));
    c.xer = seed;
    c.cr = !seed;
    c.lr = seed ^ 0x8001_0003;
    c.ctr = !seed;
    c.calls = 5;
    c.cycles = 7;
    let sp = SP + i % 4;
    let channel = i % 4;
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[13] = SDA;
    c.gpr[24] = v;
    if pc < 0x801d_f7f0 {
        c.gpr[27] = CTRL;
        if pc == 0x801d_f584 {
            c.gpr[3] = channel;
        }
        if pc == 0x801d_f7bc {
            c.gpr[26] = channel;
        }
    } else if pc < 0x801e_0000 {
        c.gpr[25..30].copy_from_slice(&[
            SDA - 0x4c04,
            SDA - 0x4c08,
            SDA - 0x4bd0,
            TABLE + 4 * channel,
            CTRL,
        ]);
        c.gpr[31] = TABLE - 0x30;
        if pc == 0x801d_f898 && i % 2 == 1 {
            c.gpr[28] = (CTRL | 0x4000_0000) + 0x8a4;
            c.gpr[27] = CTRL + 0x8a5;
        }
    } else {
        c.gpr[27] = v;
        c.gpr[28] = v;
        c.gpr[29] = CTRL;
        c.gpr[31] = v;
        match pc {
            0x801e_0834 => c.gpr[3] = DEVICE,
            0x801e_0880 => c.gpr[27] = seed & 255,
            0x801e_0890 => c.gpr[28] = channel,
            0x801e_0910 if i % 2 == 1 => c.gpr[1] = (CTRL | 0x4000_0000) + 0x8b0,
            _ => {}
        }
    }
    m.write_u32(TABLE + 4 * channel, CTRL).unwrap();
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u8(DEVICE + 0x56, v as u8).unwrap();
    for off in (0..0x290).step_by(4) {
        m.write_u32(sp + off, seed ^ (off * 379)).unwrap();
    }
    for off in (0x840..0x9a0).step_by(4) {
        m.write_u32(CTRL + off, seed ^ off).unwrap();
    }
    for off in [0x4bf8, 0x4bf4, 0x4bf0, 0x4bec, 0x5e90] {
        m.write_u32(SDA - off, v).unwrap();
    }
    for off in [0x160, 0x5ec] {
        m.write_u8(CTRL + off, (seed >> 8) as u8).unwrap();
        m.write_u8(CTRL + off + 1, v as u8).unwrap();
        m.write_u32(CTRL + off + 4, seed).unwrap();
        m.write_u32(CTRL + off + 8, if i < 16 { v.wrapping_add(1) } else { 8 })
            .unwrap();
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
    for i in 0..64 {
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
        for r in 0..32 {
            assert_eq!(c.gpr[r], expected.gpr[r], "r{r} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 1, m);
    example(pc, 1, oracle);
    c.gpr[1] = if matches!(pc, 0x801d_f570 | 0x801d_f7f0 | 0x801e_0820) {
        END - 4
    } else {
        END
    };
    c.gpr[13] = END + 0x6000;
    c.gpr[25] = END;
    c.gpr[27] = END;
    c.gpr[29] = END;
    match pc {
        0x801d_f584 => c.gpr[3] = (END - TABLE) >> 2,
        0x801d_f618 => c.gpr[27] = END - 0x992,
        0x801d_f7bc => c.gpr[26] = 0,
        0x801d_f824 => c.gpr[31] = END - 0x1048,
        0x801e_0834 => c.gpr[3] = END,
        0x801e_0880 => c.gpr[27] = END - 0x8039_f340,
        0x801e_0890 => c.gpr[28] = (END - TABLE) >> 2,
        0x801e_0910 => c.gpr[29] = CTRL,
        _ => {}
    }
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == result);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_reset() {
    recorded(0x801d_f570..0x801d_f7f0, 22, memory, select, differential);
}

#[test]
fn recorded_init() {
    recorded(0x801d_f7f0..0x801d_f810, 2, memory, select, differential);
    recorded(
        0x801d_f810..0x801d_f824,
        1,
        bus_memory,
        select,
        differential,
    );
    recorded(0x801d_f824..0x801d_fa50, 24, memory, select, differential);
}

#[test]
fn recorded_link() {
    recorded(0x801e_0820..0x801e_0ce0, 21, memory, select, differential);
}

#[test]
fn enable_reads_and_writes_only_one_fixed_device_word() {
    for initial in [0, 0x100, 0x9876_00ff, u32::MAX] {
        let count = Rc::new(Cell::new(0));
        let mut m = Mem::new(Box::new(Bus {
            initial,
            count: count.clone(),
        }));
        let mut c = Cpu::new();
        c.pc = 0x801d_f810;
        assert_eq!(init::enable(&mut c, &mut m), Some(RESTORE));
        assert_eq!(count.get(), 2);
        assert_eq!(c.gpr[0], initial | 0x100);
        assert_eq!(c.lr, 0x801d_f824);
    }
}

#[test]
fn reset_keeps_callback_and_resumes_at_the_final_halfword() {
    let mut m = memory();
    let mut c = example(0x801d_f584, 1, &mut m);
    m.write_u32(CTRL + 0x8a4, 0x8000_f000).unwrap();
    m.write_u16(CTRL + 0x902, 0x1234).unwrap();
    assert_eq!(reset::begin(&mut c, &mut m), Some(0x801d_f604));
    assert_eq!(word(&m, CTRL + 0x8a4), Some(0x8000_f000));
    assert_eq!(half(&m, CTRL + 0x902), Some(0x1234));
    c.pc = 0x801d_f604;
    assert_eq!(reset::clock(&mut c, &mut m), Some(0x801b_5fb0));
    assert_eq!(half(&m, CTRL + 0x902), Some(0));
}

#[test]
fn clear_reloads_ring_fields_after_lock() {
    let mut m = memory();
    let mut c = example(0x801d_f738, 0, &mut m);
    assert_eq!(reset::rings(&mut c, &mut m), Some(DISABLE));
    c.pc = c.lr;
    m.write_u32(CTRL + 0x164, DEVICE).unwrap();
    m.write_u32(CTRL + 0x168, 17).unwrap();
    assert_eq!(reset::flush::<0x160>(&mut c, &mut m), Some(CLEAR));
    assert_eq!(c.gpr[3..6], [DEVICE, 0, 17 * 48]);
}

#[test]
fn late_invalid_fields_decline_before_any_writes() {
    let mut m = memory();
    let mut c = example(0x801d_f898, 0, &mut m);
    c.gpr[29] = 0xcc00_0000;
    decline(init::publish::<false>, &mut c, &mut m);
    c.gpr[29] = CTRL;
    c.gpr[1] = END - 0x3c;
    decline(link::prepare, &mut c, &mut m);
    c.gpr[27] = END - 0x992;
    decline(reset::timeouts, &mut c, &mut m);
}
