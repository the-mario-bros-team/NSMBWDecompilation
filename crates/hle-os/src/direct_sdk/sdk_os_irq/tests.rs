//! Differential, MMIO, aliasing and fault-retry checks for `sdk_os_irq`.

use super::super::checks::{check, decline, recorded, NoIo};
use super::super::word;
use super::*;
use guest_cpu::{MSR_EE, MSR_FP_FORCE, SPR_GQR0, XER_SO};
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const BUF: u32 = 0x8004_0200;
const TABLE: u32 = 0x8005_0000;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

#[derive(Debug, PartialEq, Eq)]
enum Access {
    Read(u32, u32),
    Write(u32, u32, u32),
}

#[derive(Clone)]
struct Bus {
    seed: u32,
    log: Rc<RefCell<Vec<Access>>>,
}

impl Bus {
    fn new(seed: u32) -> Self {
        Self {
            seed,
            log: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl Mmio for Bus {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        match size {
            2 => assert_eq!(addr, 0xcc00_500a),
            4 => assert!(matches!(
                addr,
                0xcc00_3000 | 0xcc00_3004 | 0xcd00_6800 | 0xcd00_6814 | 0xcd00_6828 | 0xcd00_6c00
            )),
            _ => panic!("unexpected MMIO read size {size} at {addr:#x}"),
        }
        self.log.borrow_mut().push(Access::Read(addr, size));
        // Exercise zero, sign-bit, and arbitrary bit patterns across cases.
        if self.seed & 7 == 0 {
            0
        } else {
            self.seed ^ addr.rotate_left(7)
        }
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        match size {
            2 => assert!(matches!(addr, 0xcc00_401c | 0xcc00_500a)),
            4 => assert!(matches!(
                addr,
                0xcc00_3004 | 0xcd00_0034 | 0xcd00_6800 | 0xcd00_6814 | 0xcd00_6828 | 0xcd00_6c00
            )),
            _ => panic!("unexpected MMIO write size {size} at {addr:#x}"),
        }
        self.log.borrow_mut().push(Access::Write(addr, size, value));
    }
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        0x8000_0000,
        0x8000_3000,
        STACK - 0x400,
        SLOT,
        BUF,
        TABLE,
        SDA - 0x7000,
    ] {
        m.mark_code(addr, 0x4000).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let sp = STACK + n;
    let slot = SLOT + n;
    let buf = BUF + n;
    let table = TABLE + n;
    let sda = SDA + n;
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        8,
        10,
        12,
        15,
        17,
        28,
        201,
        203,
        256,
        257,
        0x59,
        0xcb,
        0xffff,
        0x8000_0000,
        i32::MAX as u32,
        u32::MAX,
        seed,
    ][i as usize % 24];

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = if i & 1 == 0 {
        seed | XER_SO
    } else {
        seed & !XER_SO
    };
    c.msr = seed ^ if i & 2 == 0 { MSR_EE } else { 0 } ^ if i & 4 == 0 { MSR_FP_FORCE } else { 0 };
    for g in 0..8 {
        c.spr[SPR_GQR0 + g] = seed.rotate_left(g as u32 * 3 + 1);
    }
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = slot;
    c.gpr[4] = buf;
    c.gpr[5] = buf;
    c.gpr[13] = sda;
    c.gpr[23] = table;
    c.gpr[24] = buf;
    c.gpr[26] = buf;
    c.gpr[27] = buf;
    c.gpr[28] = slot;
    c.gpr[29] = table;
    c.gpr[30] = slot;
    c.gpr[31] = buf;

    for base in [sp - 0x40, slot, buf, table, sda - 0x6160, sda - 0x4fc0] {
        for off in (0..=0x1e0).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off)).unwrap();
        }
    }
    m.write_u32(0x8000_00c4, seed.rotate_left(5)).unwrap();
    m.write_u32(0x8000_00c8, seed.rotate_right(9)).unwrap();
    m.write_u32(0x8000_30d0, !seed).unwrap();
    m.write_u32(sda - 0x4fa8, table).unwrap();
    m.write_u16(sda - 0x6158, [0, 1, 0xffff, seed as u16][i as usize % 4])
        .unwrap();
    m.write_u32(buf + 0x10, table).unwrap();
    m.write_u32(buf + 0x28, slot).unwrap();
    m.write_u32(buf + 0x2c, [0, 8, 16, 0xffff_fff8][i as usize % 4])
        .unwrap();
    m.write_u8(slot + 3, (i % 16) as u8).unwrap();

    match pc {
        0x801b_0184 => c.gpr[4] = v,
        0x801b_0204 | 0x801b_0230 | 0x801b_0238 => c.gpr[27] = v,
        0x801b_0228 | 0x801b_0df8 | 0x801b_1180 | 0x801b_1268 | 0x801b_1560 | 0x801b_15e0
        | 0x801b_1974 => c.gpr[3] = v,
        0x801b_0240 => {
            m.write_u8(slot, [0, 0x58, 0x59, 0x5a, 0xff][i as usize % 5])
                .unwrap();
        }
        0x801b_0d60 if i >= 32 => {
            // Alias `r13 - 0x6158` into the pushed stack frame via uncached mirror.
            c.gpr[13] = (sp - 16 + (i % 20) + 0x6158) | MIRROR;
        }
        0x801b_0dc0 => {
            c.gpr[0] = [0, 2, 3, 4, 5, 6, 0x10003, 0xffff, u32::MAX, seed][i as usize % 10];
        }
        0x801b_0dd0 | 0x801b_1a18..=0x801b_1a78 => c.gpr[4] = v,
        0x801b_11b0 => {
            c.gpr[3] = i % 32;
            if i >= 32 {
                c.gpr[13] = sda | MIRROR;
            }
        }
        0x801b_11e0 if i >= 32 => {
            // Alias SDA handler-table store onto the stack frame via mirror.
            c.gpr[13] = (sp - 32 + (i % 24) + 0x4fa8) | MIRROR;
        }
        0x801b_123c if i >= 32 => c.gpr[31] = buf | MIRROR,
        0x801b_12b0 => {
            c.gpr[3] = match i {
                0 => 0,
                1..=32 => 1u32 << (32 - i),
                33 => u32::MAX,
                _ => seed,
            };
        }
        0x801b_12bc..=0x801b_12f0 => c.gpr[0] = v,
        0x801b_12fc..=0x801b_1500 => {
            // Hit every single bit 0..=31 individually (including bit 0 = sign bit).
            c.gpr[4] = match i {
                0 => 0,
                1..=32 => 1u32 << (32 - i),
                33 => u32::MAX,
                _ => seed,
            };
            c.gpr[3] = seed;
        }
        0x801b_185c if i >= 32 => {
            // Alias `r30 + 0x198` onto the earlier SDA stores via mirror.
            c.gpr[30] = (sda - 0x4fb0 - 0x198 + (i % 8)) | MIRROR;
        }
        0x801b_1870 => c.gpr[31] = seed | (i & 3),
        0x801b_18c0 if i >= 32 => {
            // Alias `stwu` stack word inside the saved context struct via mirror.
            c.gpr[1] = (buf + 8 + (i % 64)) | MIRROR;
        }
        0x801b_19b4 | 0x801b_19b8 => {
            c.gpr[31] = v;
            m.write_u32(buf, if i & 1 == 0 { v } else { seed }).unwrap();
        }
        0x801b_19f0 => c.gpr[31] = if i % 3 == 0 { 0 } else { v },
        0x801b_1a84 | 0x801b_1ac0 | 0x801b_1ae4 | 0x801b_1b1c => {
            c.gpr[3] = seed;
            if i >= 32 {
                // Mirror/overlap target with relocation entry.
                c.gpr[28] = (slot + (i % 8)) | MIRROR;
            }
        }
        0x801b_1b5c | 0x801b_1bd4 => c.gpr[29] = if i % 3 == 0 { 0 } else { v },
        0x801b_1b9c => {
            m.write_u32(table, if i & 1 == 0 { seed & !1 } else { seed | 1 })
                .unwrap();
        }
        0x801b_1bc4 | 0x801b_1bc8 => {
            let b = [0, 0xca, 0xcb, 0xcc, 0xff][i as usize % 5];
            m.write_u8(slot + 2, b).unwrap();
            m.write_u8(slot + 10, b).unwrap();
        }
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0u32..64 {
        let seed = i.wrapping_mul(0x9e37_79b9);
        let actual = Bus::new(seed);
        let reference = Bus::new(seed);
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
        check(&c, &expected, m, oracle);
        assert_eq!(*actual.log.borrow(), *reference.log.borrow());
    }
}

#[test]
fn recorded_os_irq() {
    recorded(0x801b_0170..0x801b_1c30, 142, memory, select, differential)
}

#[test]
fn bad_ram_declines_without_side_effects_or_mmio() {
    let mut m = memory();
    let mut c = Cpu::new();

    // Font prologue: bad encoding address must prevent stack push.
    c.gpr[1] = STACK;
    c.gpr[13] = END + 0x6158;
    decline(font::load_encoding, &mut c, &mut m);

    // __OSInterruptInit: bad SDA prevents stack push; bad r31 prevents MMIO writes.
    c.gpr[1] = STACK;
    c.gpr[13] = END + 0x4fa8;
    decline(control::init_enter, &mut c, &mut m);
    c.gpr[31] = END - 0xc6;
    decline(control::init_hw, &mut c, &mut m);
    decline(control::init_masks, &mut c, &mut m);

    // __OSSetInterruptHandler: bad slot declines cleanly.
    c.gpr[13] = SDA;
    m.write_u32(SDA - 0x4fa8, END - 4).unwrap();
    c.gpr[3] = 1;
    decline(control::set_handler, &mut c, &mut m);

    // __OSDispatchInterrupt entry: bad stack prevents PI MMIO reads.
    c.gpr[1] = END + 16;
    decline(dispatch::enter, &mut c, &mut m);

    // record_time: bad later address prevents earlier SDA stores.
    c.gpr[13] = SDA;
    c.gpr[30] = END - 0x198;
    decline(dispatch::record_time, &mut c, &mut m);

    // ExternalInterruptHandler: bad stack prevents saving context GPRs/GQRs.
    c.gpr[4] = BUF;
    c.gpr[1] = END + 8;
    decline(dispatch::external_handler, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[4] = END - 0x1c0;
    decline(dispatch::external_handler, &mut c, &mut m);

    // Relocate: bad target declines after loading addend without mutating r0/r3/r4.
    c.gpr[30] = SLOT;
    c.gpr[28] = END - 2;
    decline(relocate::apply_addr32, &mut c, &mut m);
    decline(relocate::apply_rel24, &mut c, &mut m);
    c.gpr[28] = END - 1;
    decline(relocate::apply_addr16_lo, &mut c, &mut m);
    decline(relocate::apply_addr16_ha, &mut c, &mut m);

    // mask_leave: bad stack leaves r3 untouched.
    c.gpr[1] = END - 16;
    c.gpr[29] = 0x1234_5678;
    decline(mask::mask_leave, &mut c, &mut m);
}

#[test]
fn mirrored_store_then_load_matches_exact_order() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = 0x1122_3344;
    c.gpr[4] = 0x5566_7788;
    c.gpr[13] = SDA;
    // Point r30 + 0x198 at the uncached mirror of `r13 - 0x4fb0`, written by `stw r3`.
    c.gpr[30] = (SDA - 0x4fb0 - 0x198) | MIRROR;
    assert_eq!(dispatch::record_time(&mut c, &mut m), Some(0x801b_4b70));
    assert_eq!(c.gpr[0], 0x1122_3344);
    assert_eq!(word(&m, SDA - 0x4fb8), Some(0x1122_3344));
    assert_eq!(c.lr, 0x801b_1870);
    assert_eq!(c.calls, 1);
}
