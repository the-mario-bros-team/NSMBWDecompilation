//! Differential checks across all 148 OS link, message queue, memory
//! protection, mutex, shutdown and SRAM blocks, plus standalone fault-retry
//! and mirror-aliasing tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP_FORCE, SPR_SRR0, SPR_SRR1};
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_1000;
const NODE: u32 = 0x8004_0200;
const OTHER: u32 = 0x8004_1200;
const ARRAY: u32 = 0x8004_2000;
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
        let step = self.log.borrow().len() as u32;
        self.log.borrow_mut().push(Access::Read(addr, size));
        let v = match self.seed {
            0 => 0,
            u32::MAX => u32::MAX,
            s => s.wrapping_add(step.wrapping_mul(0x0101_0521)) ^ addr,
        };
        match size {
            1 => v & 0xff,
            2 => v & 0xffff,
            _ => v,
        }
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        self.log.borrow_mut().push(Access::Write(addr, size, value));
    }
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for (addr, len) in [
        (0x8000_3000, 0x1000),
        (STACK - 0x1000, 0x4000),
        (0x8004_0000, 0x4000),
        (SDA - 0x6000, 0x7000),
        (0x8038_e000, 0x1000),
    ] {
        m.mark_code(addr, len).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let vals = [
        0,
        1,
        2,
        3,
        4,
        8,
        0x5000,
        0x00c0,
        0x50c0,
        0x000b_a2cf,
        0x0180_0000,
        0x0400_0000,
        0x7fff_ffff,
        0x8000_0000,
        0x9340_0000,
        u32::MAX,
    ];
    let v = vals[i as usize % vals.len()];
    let sp = STACK + n;
    let node = NODE + n;
    let other = OTHER + n;
    let arr = ARRAY + n;
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = [0, 1, 2, 3, u32::MAX, seed][i as usize % 6];
    c.cr = !seed;
    c.xer = seed;
    c.msr = seed | if i & 1 != 0 { MSR_FP_FORCE } else { 0 };
    c.spr[SPR_SRR0] = seed;
    c.spr[SPR_SRR1] = seed.rotate_right(7);
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = node;
    c.gpr[4] = other;
    c.gpr[5] = other;
    c.gpr[6] = v;
    c.gpr[7] = other;
    c.gpr[13] = sda;
    c.gpr[27] = node;
    c.gpr[28] = node;
    c.gpr[29] = node;
    c.gpr[30] = node;
    c.gpr[31] = node;

    for addr in [
        sp,
        node,
        other,
        arr,
        sda - 0x5000,
        0x8000_30c0,
        0x8038_e500,
        0x8038_e8c0,
    ] {
        for off in (0..0x320).step_by(4) {
            if addr + off < 0x8038_f000 && m.ram(addr + off, 4).is_some() {
                m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
            }
        }
    }

    // Valid module/queue/mutex/sram pointers and branch-covering values.
    m.write_u32(0x8000_30c8, if i & 1 == 0 { 0 } else { node })
        .unwrap();
    m.write_u32(0x8000_30cc, if i & 2 == 0 { 0 } else { other })
        .unwrap();
    m.write_u32(0x8000_30d0, if i & 1 == 0 { 0 } else { 0x100 })
        .unwrap();
    m.write_u32(0x8000_3100, v).unwrap();
    m.write_u32(0x8000_3104, vals[(i as usize + 3) % vals.len()])
        .unwrap();
    m.write_u32(0x8000_311c, v).unwrap();
    m.write_u32(0x8000_3120, vals[(i as usize + 5) % vals.len()])
        .unwrap();
    m.write_u32(0x8038_e520, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(0x8038_e8e0 + 0x48, if i & 1 == 0 { 0 } else { 1 })
        .unwrap();

    // Message queue and module fields at `node`.
    m.write_u32(node + 0x00, v).unwrap();
    m.write_u32(node + 0x04, if i & 1 == 0 { 0 } else { other })
        .unwrap();
    m.write_u32(node + 0x08, if i & 1 == 0 { 0 } else { other })
        .unwrap();
    m.write_u32(node + 0x0c, v).unwrap();
    m.write_u32(node + 0x10, arr).unwrap();
    m.write_u32(
        node + 0x14,
        [0, 1, 2, 4, 8, -1i32 as u32, i32::MIN as u32, 16][i as usize % 8],
    )
    .unwrap();
    m.write_u32(
        node + 0x18,
        [0, 1, 2, 3, -1i32 as u32, i32::MIN as u32][i as usize % 6],
    )
    .unwrap();
    m.write_u32(node + 0x1c, [0, 1, 2, 3, 4, 8][i as usize % 6])
        .unwrap();
    m.write_u32(node + 0x28, arr).unwrap();
    m.write_u32(node + 0x2c, [0, 8, 16, 32][i as usize % 4])
        .unwrap();
    m.write_u8(node + 0x30, (i % 4) as u8).unwrap();
    m.write_u8(node + 0x31, (i % 4) as u8).unwrap();
    m.write_u8(node + 0x32, (i % 4) as u8).unwrap();
    m.write_u32(node + 0x40, [0, 1, 4, 32][i as usize % 4])
        .unwrap();
    m.write_u32(node + 0x44, [0, 1, 4, 32][i as usize % 4])
        .unwrap();
    m.write_u32(node + 0x48, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(node + 0x2d0, v).unwrap();
    m.write_u32(node + 0x2d4, vals[(i as usize + 1) % vals.len()])
        .unwrap();
    m.write_u32(node + 0x2f8, if i & 1 == 0 { 0 } else { other })
        .unwrap();
    m.write_u32(other + 0x00, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(other + 0x04, v).unwrap();
    m.write_u32(other + 0x0c, if i & 1 == 0 { 0 } else { arr })
        .unwrap();
    m.write_u32(sda - 0x4fa0, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(sda - 0x4f88, if i & 1 == 0 { 0 } else { other })
        .unwrap();
    m.write_u32(sda - 0x4f84, if i & 1 == 0 { 0 } else { other })
        .unwrap();

    // Per-block targeting for edge cases, aliasing and branch coverage.
    match pc {
        0x801b_1c30 if i >= 48 => {
            c.gpr[3] = (sp - 0x1c - (i % 4) * 4) | MIRROR;
        }
        0x801b_1c80 | 0x801b_1c9c => {
            c.gpr[3] = v;
            c.gpr[4] = v;
            c.gpr[5] = [0, 1, 2, 4, 8, 32, 0x8000_0000, u32::MAX][i as usize % 8];
        }
        0x801b_1cc4 => {
            c.gpr[5] = 0x8000_0000;
        }
        0x801b_1cd0 if i >= 48 => {
            c.gpr[3] = (0x8000_30cc - 0x10) | MIRROR;
        }
        0x801b_1d30 => {
            c.gpr[5] = (i % 8) * 8;
        }
        0x801b_1d5c => {
            c.gpr[7] = if i >= 48 {
                (node + 0xc) | MIRROR
            } else {
                other
            };
        }
        0x801b_1d80 if i >= 48 => {
            c.gpr[5] = (node + 0x24) | MIRROR;
        }
        0x801b_1db0 | 0x801b_1dd8 | 0x801b_1e00 => {
            c.gpr[0] = (i % 8) | (seed & 0xffff_ff00);
        }
        0x801b_1e5c => {
            c.gpr[28] = if i & 1 == 0 { node } else { other };
        }
        0x801b_1e7c | 0x801b_2428 | 0x801b_24f8 | 0x801b_2524 | 0x801b_31b0 | 0x801b_32f4
        | 0x801b_3e64 | 0x801b_3e84 => {
            c.gpr[3] = v;
            c.gpr[5] = v;
            c.gpr[28] = v;
            c.gpr[30] = v;
            c.gpr[31] = v;
        }
        0x801b_1e84 => {
            m.write_u32(node + 0x2c, [0, 1, 8, 16, 24, 64][i as usize % 6])
                .unwrap();
        }
        0x801b_23c0 if i >= 48 => {
            c.gpr[29] = (sp + 4) | MIRROR;
        }
        0x801b_2458 => {
            // Test normal circular wrap, negative, divide-by-zero, i32::MIN/-1, and mirror alias.
            let cap = [1, 4, 8, 16, 0, -1i32 as u32, 3, 7][i as usize % 8];
            let first = if cap == -1i32 as u32 {
                i32::MIN as u32
            } else {
                i % 8
            };
            m.write_u32(node + 0x18, first).unwrap();
            c.gpr[4] = if cap == -1i32 as u32 { 0 } else { i % 4 };
            c.gpr[6] = cap;
            if cap == 0 {
                m.write_u32(node + 0x18, 0).unwrap();
                c.gpr[4] = (i % 4) & 3;
            } else if i >= 48 {
                m.write_u32(node + 0x10, (node + 0x1c) | MIRROR).unwrap();
                m.write_u32(node + 0x18, 0).unwrap();
                c.gpr[4] = 0;
                c.gpr[6] = 4;
            }
        }
        0x801b_252c => {
            let cap = [1, 4, 8, 16, 0, -1i32 as u32, 3, 7][i as usize % 8];
            let first = i % 8;
            m.write_u32(node + 0x14, cap).unwrap();
            m.write_u32(node + 0x18, first).unwrap();
            if i >= 48 {
                c.gpr[28] = (node + 0x18) | MIRROR;
                let next = if cap == -1i32 as u32 { 0x7fff_ffff } else { 2 };
                m.write_u32(arr + (first << 2), next).unwrap();
            }
        }
        0x801b_2bc0 | 0x801b_2c30 | 0x801b_2c60 | 0x801b_2cdc | 0x801b_3f88 | 0x801b_3f94
        | 0x801b_4020 => {
            c.gpr[3] = v;
            c.gpr[30] = v;
            c.gpr[31] = v;
        }
        0x801b_2d50 if i >= 48 => {
            c.gpr[13] = (sp - 16 + 0x4fa0 + (i % 5) * 4) | MIRROR;
        }
        0x801b_2e38 if i >= 48 => {
            c.gpr[31] = (sp + 4) | MIRROR;
        }
        0x801b_30b4 if i >= 48 => {
            c.gpr[3] = (node + 0xc - 0x2f8) | MIRROR;
        }
        0x801b_3178 => {
            m.write_u32(node + 8, if i & 1 == 0 { node } else { other })
                .unwrap();
        }
        0x801b_31c4 if i >= 48 => {
            c.gpr[3] = (node + 8 - 0x2d0) | MIRROR;
        }
        0x801b_3330 if i >= 48 => {
            c.gpr[5] = (node - 4) | MIRROR;
        }
        0x801b_3ec0 | 0x801b_3ed0 | 0x801b_3ef4 | 0x801b_3f08 | 0x801b_3f1c | 0x801b_3f30 => {
            c.gpr[3] = if i & 1 == 0 { 0 } else { v };
            c.gpr[30] = if i & 2 == 0 { 0 } else { v };
        }
        0x801b_3fc8 => {
            let h = m.read_u16(other + 0x3c).unwrap() as u32;
            c.gpr[30] = if i & 1 == 0 {
                h | (seed & 0xffff_0000)
            } else {
                v
            };
        }
        _ => {}
    }

    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64u32 {
        let bus_seed = match i % 4 {
            0 => 0,
            1 => u32::MAX,
            _ => i.wrapping_mul(0x9e37_79b9),
        };
        let actual = Bus::new(bus_seed);
        let reference = Bus::new(bus_seed);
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
        assert_eq!(
            *actual.log.borrow(),
            *reference.log.borrow(),
            "mmio {pc:x} case {i}"
        );
    }
}

#[test]
fn recorded_os_link() {
    recorded(0x801b_1c30..0x801b_4310, 148, memory, select, differential);
}

#[test]
fn decline_unmapped_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = NODE;
    c.gpr[4] = OTHER;
    c.gpr[5] = OTHER;
    c.gpr[6] = 4;
    c.gpr[7] = OTHER;
    c.gpr[13] = SDA;
    c.gpr[28] = NODE;
    c.gpr[29] = NODE;
    c.gpr[30] = NODE;
    c.gpr[31] = NODE;

    // Link entry: valid stack with unmapped module header must not push stack.
    c.gpr[3] = END - 0x20;
    decline(link::enter_link, &mut c, &mut m);
    c.gpr[3] = NODE;

    // reloc_header: late field crossing END must not mutate 0x8000_30cc or module.
    c.gpr[3] = END - 0x28;
    decline(link::reloc_header, &mut c, &mut m);
    c.gpr[3] = NODE;

    // section_next: unmapped r7 must not write r3+0x33.
    c.gpr[7] = END;
    decline(link::section_next::<true, true>, &mut c, &mut m);
    c.gpr[7] = OTHER;

    // Message queue init_finish / send_enqueue / recv_dequeue: late fault has zero side effects.
    c.gpr[1] = END - 4;
    decline(message::init_finish, &mut c, &mut m);
    c.gpr[1] = STACK;
    m.write_u32(NODE + 0x10, END).unwrap();
    m.write_u32(NODE + 0x18, 0).unwrap();
    decline(message::send_enqueue, &mut c, &mut m);
    m.write_u32(NODE + 0x10, ARRAY).unwrap();
    c.gpr[28] = END;
    decline(message::recv_dequeue, &mut c, &mut m);
    c.gpr[28] = NODE;

    // mem_prot_enter: valid stack with unmapped flag must not push stack.
    c.gpr[13] = END + 0x4fa0;
    decline(memory_mutex::mem_prot_enter, &mut c, &mut m);
    c.gpr[13] = SDA;

    // Mutex claim / link / cond clear: late fault leaves earlier words untouched.
    c.gpr[3] = END - 0x2f8;
    decline(memory_mutex::trylock_claim, &mut c, &mut m);
    decline(memory_mutex::trylock_link_tail, &mut c, &mut m);
    c.gpr[3] = END - 0x2d4;
    decline(memory_mutex::wait_cond_clear_owner, &mut c, &mut m);
    c.gpr[3] = NODE;

    // Shutdown insert/append and SRAM unlock: late fault leaves RAM and registers intact.
    c.gpr[5] = END - 0xc;
    decline(reset_sram::shutdown_insert_before, &mut c, &mut m);
    c.gpr[5] = OTHER;
    c.gpr[1] = END - 4;
    decline(reset_sram::unlock_return, &mut c, &mut m);
}

#[test]
fn special_semantics_and_mirror_aliasing() {
    let mut m = memory();

    // RealMode clears IR/DR in SRR1/r3/MSR, masks SRR0 high 2 bits, and hides MSR_FP_FORCE.
    let mut c = Cpu::new();
    c.gpr[3] = 0x801b_2743;
    c.msr = MSR_FP_FORCE | 0x0000_b032;
    assert_eq!(memory_mutex::real_mode(&mut c, &mut m), Some(0x001b_2740));
    assert_eq!(c.spr[SPR_SRR0], 0x001b_2743);
    assert_eq!(c.spr[SPR_SRR1], 0x0000_b002);
    assert_eq!(c.gpr[3], 0x0000_b002);
    assert_eq!(c.msr, MSR_FP_FORCE | 0x0000_b002);

    // mem_prot_enter reads flag BEFORE saving r31/r30 when aliased via mirror.
    let mut c = Cpu::new();
    c.pc = 0x801b_2d50;
    c.gpr[1] = STACK;
    c.gpr[31] = 0xdead_beef;
    c.gpr[13] = ((STACK - 4) + 0x4fa0) | MIRROR;
    m.write_u32(STACK - 4, 0).unwrap();
    assert_eq!(
        memory_mutex::mem_prot_enter(&mut c, &mut m),
        Some(0x801b_2d70)
    );
    assert_eq!(c.gpr[0], 0);
    assert_eq!(word(&m, STACK - 4), Some(0xdead_beef));

    // divw edge case: i32::MIN / -1 wraps safely without panicking.
    assert_eq!(divw(i32::MIN as u32, u32::MAX), u32::MAX);
    assert_eq!(divw(0x8000_0001, 0), u32::MAX);
    assert_eq!(divw(5, 0), 0);
}
