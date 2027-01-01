//! Differential checks across all 172 EXI/SI/DB blocks with a recording MMIO
//! bus, plus standalone fault-retry, mirror-aliasing and edge-case tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_1000;
const NODE: u32 = 0x8004_0200;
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
            1 => 0x8000_0000,
            2 => 0xc000_0000,
            3 => 0x1800_0000,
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
        (0x8033_f000, 0x2000),
        (0x8038_f000, 0x2000),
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
        11,
        12,
        31,
        32,
        127,
        128,
        129,
        0x80,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0080,
        0xffff_fffc,
        u32::MAX,
        seed,
    ];
    let v = vals[i as usize % vals.len()];
    let v2 = vals[(i as usize + 5) % vals.len()];
    let sp = STACK + n;
    let node = NODE + n;
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = [0, 1, 2, 3, u32::MAX, seed][i as usize % 6];
    c.cr = match i % 4 {
        0 => 0,
        1 => 0xffff_ffff,
        2 => 1 << 29 | 1 << 25,
        _ => !seed,
    };
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = v;
    c.gpr[4] = v2;
    c.gpr[5] = node;
    c.gpr[6] = v;
    c.gpr[7] = i % 32;
    c.gpr[8] = 0x8034_0000;
    c.gpr[13] = sda;
    c.gpr[17] = 0x8034_0000;
    c.gpr[21] = i % 4;
    c.gpr[22] = i % 4;
    c.gpr[24] = if i & 1 == 0 { 0 } else { seed | 3 };
    c.gpr[25] = i % 4;
    c.gpr[26] = i % 4;
    c.gpr[27] = i % 4;
    c.gpr[28] = i % 4;
    c.gpr[29] = node;
    c.gpr[30] = node;
    c.gpr[31] = node;

    for base in [
        sp - 0x80,
        node - 0x40,
        sda - 0x6140,
        sda - 0x5060,
        sda - 0x4f00,
        0x8033_ff80,
        0x8038_f700,
    ] {
        for off in (0..0x280).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off)).unwrap();
        }
    }

    // Common zero/nonzero/sentinel slots for branch coverage.
    m.write_u32(
        0x8000_00f8,
        [0, 1, 243_000_000, 162_000_000, u32::MAX, seed][i as usize % 6],
    )
    .unwrap();
    m.write_u32(node, [0, u32::MAX, v, 0x80][i as usize % 4])
        .unwrap();
    m.write_u32(node + 0xc, [0, 4, 8, 0x10, 0x1e, v][i as usize % 6])
        .unwrap();
    m.write_u32(
        node + 0x24,
        [0, 1, u32::MAX, i32::MIN as u32][i as usize % 4],
    )
    .unwrap();
    m.write_u32(sda - 0x5048, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(sda - 0x4ef8, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(sda - 0x4edc, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(sda - 0x4ec8, node).unwrap();
    m.write_u32(SI_CTRL, [u32::MAX, 0, 1, 2, 3][i as usize % 5])
        .unwrap();
    m.write_u32(SI_CTRL + 4, v).unwrap();
    m.write_u32(SI_CTRL + 8, [0, 1, 2, 3, 4, 8, 9, v][i as usize % 8])
        .unwrap();
    m.write_u32(SI_CTRL + 12, node).unwrap();
    for ch in 0..4u32 {
        m.write_u32(
            SI_TYPE + ch * 4,
            [0, 8, 0x80, 0x88, v][((i + ch) as usize) % 5],
        )
        .unwrap();
        m.write_u32(
            SI_PACKET + ch * 32,
            [u32::MAX, 0, 1, 2][((i + ch) as usize) % 4],
        )
        .unwrap();
    }

    match pc {
        0x801b_9740 => {
            c.gpr[28] = i % 3;
        }
        0x801b_97a0 => {
            c.gpr[28] = v;
        }
        0x801b_97a8 => {
            c.gpr[30] = v;
        }
        0x801b_9bd0 | 0x801b_9be0 => {
            c.gpr[3] = if i < 48 { 0xcd00_0000 } else { node };
        }
        0x801b_a800 if i >= 48 => {
            // Stack frame overlaps SI_CTRL via uncached mirror.
            c.gpr[1] = (SI_CTRL + 4 * (i % 8)) | MIRROR;
        }
        0x801b_a844 => {
            let chan = i % 4;
            let base = if i >= 48 {
                // Make base + 12 alias slot + 4 via mirror.
                (0x8038_f850 + chan * 8 + 4 - 12) | MIRROR
            } else {
                SI_CTRL
            };
            c.gpr[30] = base.wrapping_add(112);
            m.write_u32(base, chan).unwrap();
            m.write_u32(base + 8, [0, 1, 4, 12, v][i as usize % 5])
                .unwrap();
        }
        0x801b_a938 => {
            c.gpr[7] = if i < 48 { i % 32 } else { 0 };
        }
        0x801b_aa50 => {
            c.gpr[31] = v;
        }
        0x801b_aa70 => {
            c.gpr[4] = i % 4;
        }
        0x801b_aa90 => {
            c.gpr[31] = v;
        }
        0x801b_aac8 if i >= 48 => {
            c.gpr[1] = (SI_CTRL - 0x14 - 4 * (i % 3)) | MIRROR;
        }
        0x801b_ab48 => {
            c.gpr[22] =
                [0, 1, 2, 3, u32::MAX, 0xffff_fffc, 0x7fff_ffff, 0x8000_0000][i as usize % 8];
            c.gpr[27] = SI_PACKET;
            if i >= 48 {
                let chan = (c.gpr[22].wrapping_add(1) as i32 % 4) as u32;
                let pkt = SI_PACKET.wrapping_add(chan.wrapping_shl(5));
                c.gpr[17] = (pkt.wrapping_sub(0x10).wrapping_add(112)) | MIRROR;
            }
        }
        0x801b_ab68 => {
            c.gpr[17] = SI_PACKET;
            c.gpr[28] =
                [0, 1, 2, 3, u32::MAX, 0xffff_fffc, 0x7fff_ffff, 0x8000_0000][i as usize % 8];
        }
        0x801b_acdc => {
            c.gpr[21] = [0, 0x0800_0000, 0x1000_0000, 0x1800_0000, u32::MAX, seed][i as usize % 6];
        }
        0x801b_aef0 if i >= 48 => {
            c.gpr[13] = (sp - 16 + 0x4edc + (i % 2) * 20) | MIRROR;
        }
        0x801b_af98 if i >= 48 => {
            c.gpr[13] = (sp + 0x14 + 0x4edc) | MIRROR;
        }
        0x801b_affc => {
            c.gpr[29] = v;
        }
        0x801b_b0b4 => {
            c.gpr[4] = v;
            c.gpr[5] = v2;
        }
        0x801b_b0d8 => {
            c.gpr[7] = node;
            c.gpr[6] = if i < 48 {
                SI_BASE + (i % 32) * 4
            } else {
                node + 0x80
            };
        }
        0x801b_b0ec => {
            c.gpr[29] = v;
            c.gpr[30] = v2;
            c.gpr[31] = [0, 1, u32::MAX, 0x8000_0000, seed][i as usize % 5];
        }
        0x801b_b2d0 => {
            c.gpr[27] = if i % 3 == 0 { 0 } else { v };
            c.gpr[28] = if i % 2 == 0 { 0 } else { v2 };
        }
        0x801b_b2e8 => {
            c.gpr[31] = SI_PACKET;
            c.gpr[21] = i % 4;
            c.gpr[27] = v;
            c.gpr[28] = v2;
        }
        0x801b_b3d4 => {
            c.gpr[3] = i % 4;
            c.gpr[4] = v;
        }
        0x801b_b404 => {
            c.gpr[30] = SI_PACKET;
            c.gpr[31] = SI_TYPE;
            c.gpr[26] = i % 4;
            c.gpr[29] = (i % 4) * 4;
            c.gpr[27] = v;
            if i >= 48 {
                let slot = SI_PACKET + 160 + (c.gpr[26] << 3);
                c.gpr[13] = (slot + 4 + 0x4ed4) | MIRROR;
            }
        }
        0x801b_b468 => {
            c.gpr[30] = SI_PACKET;
            c.gpr[31] = SI_TYPE;
            c.gpr[26] = i % 4;
            c.gpr[29] = (i % 4) * 4;
            let cb_slot = SI_PACKET + 480 + (c.gpr[26] << 4);
            m.write_u32(cb_slot, if i & 1 == 0 { 0 } else { v })
                .unwrap();
        }
        0x801b_b6c8 => {
            c.gpr[27] = [0, 1, 2, 3, 7, 31, 32, 63][i as usize % 8];
        }
        0x801b_b724 | 0x801b_b77c => {
            c.gpr[5] = v;
            c.gpr[7] = [0, 1, u32::MAX, 0x7fff_ffff, 0x8000_0000, seed][i as usize % 6];
            c.gpr[8] = v2;
        }
        0x801b_b764 => {
            c.gpr[28] = v;
        }
        0x801b_b7bc if i >= 48 => {
            c.gpr[31] = (0x8000_00f8 - 4 * (i % 2)) | MIRROR;
        }
        0x801b_b8c8 => {
            c.gpr[5] = 0x8033_ffb8;
            c.gpr[29] = i % 12;
        }
        0x801b_b9c0 => {
            c.gpr[3] = [0, 1, 15, 31, 32, 63, 64, seed][i as usize % 8];
        }
        _ => {}
    }

    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64u32 {
        let bus_seed = match i % 6 {
            0 => 0,
            1 => u32::MAX,
            2 => 1,
            3 => 2,
            4 => 3,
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
fn recorded_sdk_si() {
    recorded(0x801b_96f0..0x801f_0000, 172, memory, select, differential);
}

#[test]
fn decline_unmapped_and_mmio_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = NODE;
    c.gpr[13] = SDA;

    // EXI deselect: bad RAM or out-of-range EXI channel declines without touching MMIO.
    c.gpr[31] = END;
    c.gpr[28] = 0;
    decline(exi::deselect_mmio, &mut c, &mut m);
    c.gpr[31] = NODE;
    c.gpr[28] = 4; // 0xcd00_6850 is outside EXI window
    decline(exi::deselect_mmio, &mut c, &mut m);

    // EXI init entry / poll / lock / unlock / pop.
    c.gpr[1] = END - 4;
    decline(exi::init_entry, &mut c, &mut m);
    decline(exi::channel_entry, &mut c, &mut m);
    decline(ret_one_pop::<32, 28>, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[3] = END;
    decline(exi::init_poll_chan::<0x6820>, &mut c, &mut m);
    decline(exi::init_poll_chan::<0x6834>, &mut c, &mut m);
    c.gpr[30] = END - 0x18;
    decline(exi::lock_acquire, &mut c, &mut m);
    c.gpr[31] = END;
    decline(exi::unlock_clear::<28, 31>, &mut c, &mut m);
    c.gpr[1] = END - 8;
    decline(exi::get_id_send_cmd, &mut c, &mut m);

    // SI completion & IRQ handler: bad RAM must never touch SI MMIO (NoIo panics).
    c.gpr[1] = END - 4;
    decline(si_irq::complete_entry, &mut c, &mut m);
    decline(si_irq::complete_return, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[30] = END + 112;
    decline(si_irq::complete_store_time, &mut c, &mut m);
    c.gpr[7] = 0x100; // 0xcd00_6880 outside SI window
    decline(si_irq::complete_load_tail, &mut c, &mut m);
    c.gpr[5] = END;
    decline(si_irq::complete_tail_step, &mut c, &mut m);
    c.gpr[17] = SI_CTRL + 112;
    c.gpr[27] = END;
    c.gpr[22] = 0;
    decline(si_irq::handler_scan_init, &mut c, &mut m);
    c.gpr[29] = END - 20;
    decline(si_irq::handler_start_next, &mut c, &mut m);
    c.gpr[22] = 0x0100_0000; // unmapped type_addr -> must decline before SI MMIO
    decline(si_irq::handler_clear_status, &mut c, &mut m);
    c.gpr[13] = END + 0x4edc;
    decline(si_irq::init_entry, &mut c, &mut m);
    decline(si_irq::init_finish, &mut c, &mut m);

    // SI transfer, poll XY, type callback: late fault must not mutate RAM or MMIO.
    c.gpr[8] = END + 112;
    decline(si_transfer::raw_prepare, &mut c, &mut m);
    c.gpr[7] = END;
    c.gpr[6] = SI_BASE;
    decline(si_transfer::raw_copy_step, &mut c, &mut m);
    c.gpr[7] = NODE;
    c.gpr[6] = END;
    decline(si_transfer::raw_copy_step, &mut c, &mut m);
    c.gpr[1] = END - 4;
    decline(si_transfer::set_xy_entry, &mut c, &mut m);
    decline(si_transfer::set_xy_return, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[29] = END - 28;
    decline(si_transfer::transfer_queue_packet, &mut c, &mut m);
    c.gpr[30] = SI_PACKET;
    c.gpr[31] = SI_TYPE;
    c.gpr[26] = 0;
    c.gpr[29] = 0;
    c.gpr[13] = END + 0x4ed4;
    decline(si_transfer::type_cb_record, &mut c, &mut m);
    c.gpr[30] = END;
    decline(si_transfer::type_cb_loop_init, &mut c, &mut m);

    // SI poll, sampling rate (must not touch VI MMIO on bad table entry) and DB.
    c.gpr[31] = END - 4;
    decline(si_poll::get_type_start_xfer, &mut c, &mut m);
    c.gpr[5] = END;
    c.gpr[29] = 0;
    decline(si_poll::set_rate_apply_xy, &mut c, &mut m);
    c.gpr[13] = SDA;
    m.write_u32(SDA - 0x4ec8, END).unwrap();
    decline(si_poll::db_check_flag, &mut c, &mut m);
    c.gpr[1] = END + 112;
    decline(si_poll::db_printf_entry, &mut c, &mut m);
    c.gpr[1] = END - 32;
    decline(si_poll::db_printf_finish, &mut c, &mut m);
}

#[test]
fn aliasing_and_edge_semantics() {
    let mut m = memory();

    // `complete_load_tail` preserves CR and branches on incoming CR0[EQ].
    let bus = Bus::new(0x1234_5678);
    m.mmio = Box::new(bus);
    let mut c = Cpu::new();
    c.pc = 0x801b_a938;
    c.gpr[7] = 2;
    c.cr = 0x2000_0000; // CR0[EQ] = 1
    assert_eq!(
        si_irq::complete_load_tail(&mut c, &mut m),
        Some(0x801b_aa40)
    );
    assert_eq!(c.cr, 0x2000_0000);
    c.cr = 0x8000_0000; // CR0[EQ] = 0
    assert_eq!(
        si_irq::complete_load_tail(&mut c, &mut m),
        Some(0x801b_a950)
    );
    assert_eq!(c.cr, 0x8000_0000);

    // `raw_start_csr` sets XER[CA] when in_len == 128 and clears it otherwise.
    let mut c = Cpu::new();
    c.pc = 0x801b_b0ec;
    c.gpr[29] = 128;
    c.gpr[30] = 128;
    c.gpr[31] = 0x801b_b3c0;
    c.xer = 0;
    assert_eq!(
        si_transfer::raw_start_csr(&mut c, &mut m),
        Some(RESTORE_IRQ)
    );
    assert_ne!(c.xer & XER_CA, 0);
    c.gpr[30] = 64;
    assert_eq!(
        si_transfer::raw_start_csr(&mut c, &mut m),
        Some(RESTORE_IRQ)
    );
    assert_eq!(c.xer & XER_CA, 0);

    // `db_printf_entry` branches on CR1[EQ] (CR bit 6).
    let mut c = Cpu::new();
    c.pc = 0x801b_b9e0;
    c.gpr[1] = STACK;
    c.cr = 0; // bit 6 == 0 -> branch taken
    assert_eq!(si_poll::db_printf_entry(&mut c, &mut m), Some(0x801b_ba08));
    c.gpr[1] = STACK;
    c.cr = 1 << 25; // bit 6 == 1 -> fallthrough
    assert_eq!(si_poll::db_printf_entry(&mut c, &mut m), Some(0x801b_b9e8));

    // `complete_store_time` reloads buf_addr after writing slot + 4 across mirror.
    let mut c = Cpu::new();
    c.pc = 0x801b_a844;
    let base = 0x8038_f850u32 + 4 - 12; // base + 12 == slot + 4 for chan 0
    m.write_u32(base, 0).unwrap();
    m.write_u32(base + 8, 8).unwrap();
    m.write_u32(base + 12, 0x1111_1111).unwrap();
    c.gpr[30] = (base + 112) | MIRROR;
    c.gpr[3] = 0xaaaa_bbbb;
    c.gpr[4] = 0xcccc_dddd;
    assert_eq!(
        si_irq::complete_store_time(&mut c, &mut m),
        Some(0x801b_a878)
    );
    assert_eq!(c.gpr[5], 0xcccc_dddd);
}
