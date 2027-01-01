//! Differential checks across all 155 play-record, CRC32 and EXI blocks with a
//! recording MMIO bus, plus standalone fault-retry and aliasing tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_1000;
const NODE: u32 = 0x8004_0200;
const CTX: u32 = 0x9001_0200;
const SDA: u32 = 0x8008_0000;
const CRC_TABLE: u32 = 0x802f_6a90;
const JUMP_TABLE: u32 = 0x8033_fcf4;
const ECB: u32 = 0x8038_f710;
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
        (0x8000_0000, 0x4000),
        (STACK - 0x1000, 0x4000),
        (0x8004_0000, 0x4000),
        (SDA - 0x7000, 0x8000),
        (0x802f_6000, 0x1000),
        (0x8033_f000, 0x1000),
        (0x8038_f000, 0x1000),
        (0x9001_0000, 0x4000),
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
        6,
        7,
        8,
        9,
        0x10,
        0xff,
        0x800,
        0x1000,
        (-6i32) as u32,
        (-10i32) as u32,
        (-1017i32) as u32,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
        u32::MAX,
        seed,
    ];
    let v = vals[i as usize % vals.len()];
    let sp = STACK + n;
    let node = NODE + n;
    let ctx = CTX + n;
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = [0, 1, 2, 3, 8, u32::MAX, seed][i as usize % 7];
    c.cr = !seed ^ if i & 1 != 0 { 1 << 26 } else { 0 };
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = node;
    c.gpr[5] = node;
    c.gpr[6] = node;
    c.gpr[7] = CRC_TABLE;
    c.gpr[8] = seed;
    c.gpr[9] = seed.rotate_right(5);
    c.gpr[13] = sda;
    c.gpr[25] = v;
    c.gpr[26] = i % 3;
    c.gpr[27] = node;
    c.gpr[28] = v;
    c.gpr[29] = node;
    c.gpr[30] = v;
    c.gpr[31] = node;

    for addr in [sp, node, ctx - 0x20, sda - 0x6180, sda - 0x5080, ECB] {
        for off in (0..0x180).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
    }
    for k in 0..16u32 {
        m.write_u32(CRC_TABLE + k * 4, seed.wrapping_add(k * 0x1111_1111))
            .unwrap();
    }
    for k in 0..8u32 {
        m.write_u32(JUMP_TABLE + k * 4, 0x801b_6dd0 + k * 4 + (i & 3))
            .unwrap();
    }

    m.write_u32(sp, ctx).unwrap();
    m.write_u32(sp + 0x20, v).unwrap();
    m.write_u8(sp + 9, [0, 3, 4, 5, 9, 10, 0xff][i as usize % 7])
        .unwrap();
    m.write_u32(ctx + 4, seed | 3).unwrap();
    m.write_u32(node, v).unwrap();
    m.write_u32(node + 0xc, v).unwrap();
    m.write_u32(node + 0x10, v).unwrap();
    m.write_u32(node + 0x14, node).unwrap();
    m.write_u32(node + 0x18, v).unwrap();
    m.write_u32(node + 0x80, v).unwrap();
    m.write_u32(node + 0x98, v).unwrap();
    m.write_u32(sda - 0x4f38, v).unwrap();
    m.write_u32(sda - 0x4f30, v).unwrap();
    m.write_u32(sda - 0x5048, v).unwrap();
    m.write_u32(sda - 0x6140, v).unwrap();
    m.write_u32(sda - 0x6138, v).unwrap();
    m.write_u32(0x8000_00f8, vals[(i as usize + 4) % vals.len()])
        .unwrap();

    match pc {
        0x801b_6d60 if i >= 32 => {
            c.gpr[13] = ((sp - 32 + (i % 8) * 4) + 0x4f38) | MIRROR;
        }
        0x801b_6db8 => {
            c.gpr[0] = i % 8;
        }
        0x801b_71f4 if i >= 32 => {
            c.gpr[13] = ((sp + 0x14 + (i % 5) * 4) + 0x4f2c) | MIRROR;
        }
        0x801b_7790 => {
            c.gpr[13] = [0x6138, 0, sda, 0x8000_6138][i as usize % 4];
        }
        0x801b_77dc | 0x801b_7920 | 0x801b_7b60 => {
            c.gpr[31] = v;
        }
        0x801b_82f0 | 0x801b_84c0 => {
            c.gpr[1] = STACK + (i % 32);
            c.gpr[3] = NODE + (i % 32);
        }
        0x801b_834c | 0x801b_839c => {
            c.gpr[28] = node;
        }
        0x801b_83b0 => {
            c.gpr[28] = NODE;
            c.gpr[4] = (i % 8) * 8;
            m.write_u32(NODE + c.gpr[4] + 0x98, v).unwrap();
        }
        0x801b_8430 if i >= 32 => {
            c.gpr[31] = node | MIRROR;
        }
        0x801b_8620 | 0x801b_8634 | 0x801b_8708 => {
            c.gpr[4] = v;
        }
        0x801b_8640 => {
            c.gpr[3] = node;
            c.gpr[7] = if i & 1 == 0 { CRC_TABLE } else { NODE + 0x100 };
        }
        0x801b_86c0 => {
            c.gpr[7] = if i & 1 == 0 { CRC_TABLE } else { NODE + 0x100 };
        }
        0x801b_8bc4 => {
            c.gpr[29] = v;
        }
        0x801b_8cf4 => {
            c.gpr[4] = vals[(i as usize + 2) % vals.len()];
            c.gpr[28] = v;
        }
        0x801b_8d08 => {
            c.gpr[4] = i % 10;
            c.gpr[6] = node;
        }
        0x801b_8d28 | 0x801b_8d38 | 0x801b_8ef4 => {
            c.gpr[26] = i % 3;
            c.gpr[29] = v;
        }
        0x801b_8f90 => {
            c.gpr[3] = if i < 48 {
                0xcd00_0000 + (i % 3) * 20
            } else {
                node.wrapping_sub(0x680c)
            };
        }
        0x801b_8fd4 => {
            c.gpr[30] = if i < 48 {
                (i % 3) * 20
            } else {
                node.wrapping_sub(0xcd00_6810)
            };
        }
        0x801b_8fec | 0x801b_90d4 => {
            c.gpr[5] = v;
        }
        0x801b_90e4 => {
            c.gpr[3] = i % 10;
            c.gpr[4] = node;
        }
        0x801b_92a8 | 0x801b_9368 => {
            c.gpr[28] = i % 3;
        }
        0x801b_92c8 | 0x801b_92f8 => {
            c.gpr[5] = v;
        }
        0x801b_9604 => {
            c.gpr[27] = v;
        }
        0x801b_9658 => {
            c.gpr[27] = i % 3;
            c.gpr[28] = i % 64;
            c.gpr[29] = v;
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
fn recorded_sdk_exi() {
    recorded(0x801b_6d60..0x801b_96f0, 155, memory, select, differential);
}

#[test]
fn decline_unmapped_and_mmio_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[13] = SDA;
    c.gpr[26] = 0;
    c.gpr[27] = 0;
    c.gpr[28] = 0;
    c.gpr[29] = NODE;
    c.gpr[31] = NODE;

    // Play-record late SDA/stack faults must not leave partial writes.
    c.gpr[13] = END + 0x4f2c;
    decline(play_record::callback_entry, &mut c, &mut m);
    decline(play_record::store_status_pop, &mut c, &mut m);
    decline(play_record::start_reset_call, &mut c, &mut m);
    c.gpr[13] = END + 0x6140;
    decline(play_record::mark_error, &mut c, &mut m);
    c.gpr[13] = END + 0x4f30;
    decline(play_record::step_state, &mut c, &mut m);
    c.gpr[13] = SDA;
    c.gpr[1] = END - 4;
    decline(play_record::shutdown_init_entry, &mut c, &mut m);

    // Aligned-stack prologues/epilogues and dual-store decline cleanly.
    c.gpr[1] = END;
    decline(crc_misc::scan_entry, &mut c, &mut m);
    decline(crc_misc::config_entry, &mut c, &mut m);
    decline(crc_misc::aligned_pop::<28>, &mut c, &mut m);
    decline(crc_misc::aligned_pop::<31>, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[13] = END + 0x4efc;
    decline(crc_misc::config_entry, &mut c, &mut m);
    c.gpr[13] = SDA;
    c.gpr[29] = NODE;
    c.gpr[31] = END;
    decline(crc_misc::scan_store_none, &mut c, &mut m);

    // CRC32 table / source faults decline without mutating registers.
    c.gpr[3] = END;
    c.gpr[7] = CRC_TABLE;
    decline(crc_misc::crc32_body_lo, &mut c, &mut m);
    c.gpr[3] = NODE;
    c.gpr[7] = END;
    decline(crc_misc::crc32_body_lo, &mut c, &mut m);
    decline(crc_misc::crc32_body_hi, &mut c, &mut m);

    // EXI pack/unpack faults must not modify XER[CA] or counters.
    c.gpr[6] = END;
    decline(exi_xfer::imm_pack_step, &mut c, &mut m);
    c.gpr[4] = END;
    decline(exi_sync::sync_unpack_step, &mut c, &mut m);

    // Out-of-range EXI channel or bad ECB RAM must decline BEFORE touching MMIO (NoIo panics).
    c.gpr[31] = NODE;
    c.gpr[26] = 3;
    decline(exi_xfer::imm_start::<true>, &mut c, &mut m);
    decline(exi_xfer::imm_start::<false>, &mut c, &mut m);
    decline(exi_xfer::dma_start, &mut c, &mut m);
    c.gpr[26] = 0;
    c.gpr[31] = END - 0xc;
    decline(exi_xfer::imm_start::<true>, &mut c, &mut m);
    decline(exi_xfer::imm_start::<false>, &mut c, &mut m);
    decline(exi_xfer::dma_start, &mut c, &mut m);

    c.gpr[3] = 0xcd00_0000 + 60;
    decline(exi_sync::sync_poll_cr, &mut c, &mut m);
    c.gpr[3] = END;
    decline(exi_sync::sync_poll_cr, &mut c, &mut m);

    c.gpr[31] = NODE;
    c.gpr[30] = 60;
    decline(exi_sync::sync_read_data, &mut c, &mut m);
    c.gpr[30] = 0;
    c.gpr[31] = END;
    decline(exi_sync::sync_read_data, &mut c, &mut m);

    c.gpr[31] = NODE;
    c.gpr[28] = 3;
    decline(exi_sync::probe_read_cpr, &mut c, &mut m);
    c.gpr[28] = 0;
    c.gpr[31] = END;
    decline(exi_sync::probe_read_cpr, &mut c, &mut m);

    c.gpr[31] = NODE;
    c.gpr[27] = 3;
    decline(exi_sync::select_apply, &mut c, &mut m);
    c.gpr[27] = 0;
    c.gpr[31] = END;
    decline(exi_sync::select_apply, &mut c, &mut m);

    c.gpr[31] = NODE;
    c.gpr[28] = 0x0080_0000;
    decline(exi_sync::probe_clear_id, &mut c, &mut m);
}

#[test]
fn mirror_aliasing_and_exi_semantics() {
    let mut m = memory();

    // PlayRecordCallback reloads flag after pushing r31 onto a mirrored stack slot.
    let mut c = Cpu::new();
    c.pc = 0x801b_6d60;
    c.gpr[1] = STACK;
    c.gpr[31] = 0xdead_beef;
    c.gpr[13] = ((STACK - 4) + 0x4f38) | MIRROR;
    m.write_u32(STACK - 4, 0).unwrap();
    assert_eq!(
        play_record::callback_entry(&mut c, &mut m),
        Some(0x801b_6d94)
    );
    assert_eq!(c.gpr[0], 0xdead_beef);

    // store_status_pop writes r30 to a mirrored stack slot before restoring r29.
    let mut c = Cpu::new();
    c.pc = 0x801b_71f4;
    c.gpr[1] = STACK;
    c.gpr[30] = 0x1234_5678;
    c.gpr[13] = ((STACK + 0x14) + 0x4f2c) | MIRROR;
    m.write_u32(STACK + 0x24, 0x8010_0003).unwrap();
    m.write_u32(STACK + 0x14, 0).unwrap();
    assert_eq!(
        play_record::store_status_pop(&mut c, &mut m),
        Some(0x8010_0000)
    );
    assert_eq!(c.gpr[29], 0x1234_5678);

    // srawi r0, r0, 31 leaves XER[CA] clear for 0x8000_0000 (r29 = 0x8000_0001) and sets it for -1 (r29 = 0).
    let bus = Bus::new(0);
    m.mmio = Box::new(bus);
    let mut c = Cpu::new();
    c.pc = 0x801b_8d38;
    c.gpr[26] = 0;
    c.gpr[28] = 4;
    c.gpr[29] = 0x8000_0001;
    c.gpr[31] = NODE;
    c.xer = XER_CA;
    assert_eq!(
        exi_xfer::imm_start::<false>(&mut c, &mut m),
        Some(0x801b_1180)
    );
    assert_eq!(c.xer & XER_CA, 0);
    c.gpr[29] = 0;
    assert_eq!(
        exi_xfer::imm_start::<false>(&mut c, &mut m),
        Some(0x801b_1180)
    );
    assert_eq!(c.xer & XER_CA, XER_CA);

    // slw/srw with shift count >= 32 yields 0.
    assert_eq!(slw(0xff, 32), 0);
    assert_eq!(slw(0xff, 56), 0);
    assert_eq!(srw(0xffff_ffff, 32), 0);
    assert_eq!(srw(0xffff_ffff, 56), 0);

    // crxor 6, 6, 6 clears only CR bit 6 (bit 25 in u32).
    let mut c = Cpu::new();
    c.pc = 0x801b_76d8;
    c.cr = u32::MAX;
    c.gpr[3] = 0x42;
    c.gpr[31] = 0x8033_fd38;
    assert_eq!(
        play_record::report_arg::<52>(&mut c, &mut m),
        Some(0x801b_76e4)
    );
    assert_eq!(c.cr, !(1 << 25));
    assert_eq!(c.gpr[4], 0x42);
    assert_eq!(c.gpr[3], 0x8033_fd38 + 52);
}
