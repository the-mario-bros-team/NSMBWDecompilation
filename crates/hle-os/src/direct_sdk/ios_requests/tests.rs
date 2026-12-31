//! Differential checks with synthetic packets and a recording IPC bus.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const PACKET: u32 = 0x8004_0200;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

#[derive(Debug, PartialEq, Eq)]
enum Access {
    Read(u32),
    Write(u32, u32),
}

#[derive(Default, Clone)]
struct Bus(Rc<RefCell<Vec<Access>>>);
impl Mmio for Bus {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        assert_eq!(size, 4);
        assert!(matches!(addr, 0xcd00_0000 | 0xcd00_0004 | 0xcd00_0008));
        self.0.borrow_mut().push(Access::Read(addr));
        addr ^ 0x5a5a_a5a5
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        assert_eq!(size, 4);
        assert!(matches!(addr, 0xcd00_0000 | 0xcd00_0004 | 0xcd00_0030));
        self.0.borrow_mut().push(Access::Write(addr, value));
    }
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK - 1024,
        SLOT,
        PACKET,
        SDA - 0x6000,
        RING,
        0x803d_5840,
        0x803d_9e00,
    ] {
        m.mark_code(addr, 16384).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        8,
        9,
        16,
        20,
        34,
        255,
        65535,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
    let p = PACKET + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = slot;
    c.gpr[4] = p;
    c.gpr[5] = p;
    c.gpr[6] = slot;
    c.gpr[7] = v;
    c.gpr[8] = slot;
    c.gpr[9] = i;
    c.gpr[13] = SDA + n;
    c.gpr[26] = v;
    c.gpr[27] = p;
    c.gpr[28] = p;
    c.gpr[29] = p;
    c.gpr[30] = v;
    c.gpr[31] = slot;
    for addr in [sp, p, slot, RING, SDA + n - 0x5d18, SDA + n - 0x4ae0] {
        for off in (0..=100).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        for off in [0, 4, 8, 12, 24, 32, 40] {
            m.write_u32(addr + off, v).unwrap();
        }
    }
    m.write_u32(RING + 8, i % 16).unwrap();
    m.write_u32(sp + 8, p).unwrap();
    match pc & 65535 {
        0x02d0 => c.gpr[5] = v,
        0x030c if i >= 32 => c.gpr[6] = (slot - 1 + n) | MIRROR,
        0x03a8 | 0x03c4 | 0x04c0 | 0x43a8 | 0x4c10 | 0x4d30 => c.gpr[4] = v,
        0x04d8 if i >= 32 => c.gpr[5] = (slot - 1 + n) | MIRROR,
        0x1a0c => c.gpr[29] = 0x803d_0000,
        0x1a64 | 0x1aa8 | 0x1b3c | 0x4244 | 0x43e8 | 0x43fc | 0x45dc | 0x4644 | 0x4664 | 0x4678
        | 0x47a4 | 0x4b98 | 0x4cb8 | 0x4dec | 0x4e9c | 0x4f5c => c.gpr[3] = v,
        0x4340 => c.gpr[3] = i % 3,
        0x4350 => c.gpr[3] = i % 2,
        0x46ac => c.gpr[31] = v,
        0x4714 => c.gpr[4] = if i < 32 { v } else { seed },
        0x476c if i >= 32 => c.gpr[13] = (RING + 0x5d18 + i % 12) | MIRROR,
        0x47d0 if i >= 32 => c.gpr[13] = (sp - 32 + 0x4abc + i % 36) | MIRROR,
        0x4b64 | 0x4f24 => c.gpr[1] = seed,
        0x4bac | 0x4e00 | 0x4f70 if i >= 32 => {
            c.gpr[1] = (slot + 24) | MIRROR;
            c.gpr[29] = p;
            c.gpr[30] = SLOT;
            c.gpr[31] = slot;
        }
        0x4ccc | 0x4eb0 if i >= 32 => c.gpr[1] = (slot + 24) | MIRROR,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let actual = Bus::default();
        let reference = Bus::default();
        m.mmio = Box::new(actual.clone());
        oracle.mmio = Box::new(reference.clone());
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for j in 0..32 {
            assert_eq!(c.gpr[j], expected.gpr[j], "r{j} {pc:x} case {i}");
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
        assert_eq!(*actual.0.borrow(), *reference.0.borrow());
    }
}

#[test]
fn recorded_service() {
    recorded(0x8022_02d0..0x8022_42a0, 20, memory, select, differential)
}
#[test]
fn recorded_replies() {
    recorded(0x8022_42a0..0x8022_4620, 45, memory, select, differential)
}
#[test]
fn recorded_interrupts() {
    recorded(0x8022_4620..0x8022_4890, 30, memory, select, differential)
}
#[test]
fn recorded_files() {
    recorded(0x8022_4b50..0x8022_5010, 53, memory, select, differential)
}

#[test]
fn bad_credit_address_cannot_acknowledge_an_interrupt() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[13] = END + 0x5d18;
    decline(interrupt::ack, &mut c, &mut m);
    for index in [3, 12, u32::MAX, 1 << 30] {
        c.gpr[3] = index;
        decline(ipc::read, &mut c, &mut m);
        decline(ipc::write, &mut c, &mut m);
    }
}

#[test]
fn request_pointer_is_reloaded_after_both_stores() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = (SLOT + 24) | MIRROR;
    c.gpr[3] = SLOT;
    c.gpr[29] = SLOT - 4;
    c.gpr[31] = PACKET;
    c.gpr[30] = 0;
    m.write_u32(PACKET + 40, 17).unwrap();
    files::init::<1, true, 0x8022_4c50>(&mut c, &mut m).unwrap();
    assert_eq!(c.gpr[4], PACKET);
    assert_eq!(word(&m, PACKET + 40), Some(0));
    assert_eq!(word(&m, SLOT + 32), Some(PACKET));
}

#[test]
fn bad_final_pointer_is_retryable() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[1] = (SLOT + 24) | MIRROR;
    c.gpr[3] = SLOT;
    c.gpr[29] = SLOT - 4;
    c.gpr[31] = END - 41;
    decline(files::init::<1, true, 0x8022_4c50>, &mut c, &mut m);
    c.gpr[1] = END - 23;
    c.gpr[13] = SDA;
    decline(ipc::publish, &mut c, &mut m);
    c.gpr[8] = END - 2;
    c.gpr[5] = PACKET;
    decline(sdp::class, &mut c, &mut m);
}

#[test]
fn ring_credits_are_sampled_before_the_index_advances() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[13] = (RING + 8 + 0x5d18) | MIRROR;
    m.write_u32(RING + 8, 15).unwrap();
    assert_eq!(interrupt::advance(&mut c, &mut m), Some(READ));
    assert_eq!(word(&m, RING + 8), Some(14));
    assert_eq!(c.gpr[4], 0);
}
