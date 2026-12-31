//! Differential checks across all 154 OS core blocks with a recording MMIO bus
//! and standalone fault-retry / aliasing tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, SPR_GQR0, SPR_HID2, SPR_SRR0, SPR_SRR1};
use guest_mem::Mmio;
use std::cell::RefCell;
use std::rc::Rc;

const STACK: u32 = 0x8002_1000;
const NODE: u32 = 0x8004_0200;
const CTX: u32 = 0x9001_0200;
const SDA: u32 = 0x8008_0000;
const LC: u32 = 0xe000_0000;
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
        (0x8038_e500, 0x4_0100),
        (0x9001_0000, 0x4000),
        (LC, 0x4000),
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
        16,
        31,
        32,
        2194,
        0x4000,
        0x8000,
        0xffff,
        0x7fff_ffff,
        0x8000_0000,
        0x801a_b990,
        0xffff_ffe0,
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
    c.ctr = [0, 1, 2, 3, u32::MAX, seed][i as usize % 6];
    c.cr = !seed;
    c.xer = seed;
    c.msr = seed | if i & 1 != 0 { MSR_FP_FORCE } else { 0 };
    c.spr[SPR_HID2] = seed;
    c.spr[SPR_SRR0] = seed;
    c.spr[SPR_SRR1] = seed.rotate_right(7);
    for g in 0..8 {
        c.spr[SPR_GQR0 + g] = seed.wrapping_add(g as u32 * 0x1111_1111);
    }
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = node;
    c.gpr[4] = node;
    c.gpr[5] = v;
    c.gpr[6] = node;
    c.gpr[7] = v;
    c.gpr[8] = ctx + 0x40;
    c.gpr[13] = sda;
    c.gpr[26] = node;
    c.gpr[27] = v;
    c.gpr[28] = vals[(i as usize + 3) % vals.len()];
    c.gpr[29] = node;
    c.gpr[30] = node;
    c.gpr[31] = node;

    for addr in [sp, node, ctx, sda - 0x6180, sda - 0x5050, sda - 0x5000] {
        for off in (0..0x320).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
    }
    // Common zero/nonzero slots for branch coverage.
    m.write_u32(sp, ctx).unwrap();
    m.write_u32(ctx + 4, seed | 3).unwrap();
    m.write_u32(node, v).unwrap();
    m.write_u32(node + 0x10, v).unwrap();
    m.write_u32(node + 0x14, v).unwrap();
    m.write_u32(node + 0x2fc, if i & 1 == 0 { 0 } else { ctx })
        .unwrap();
    m.write_u32(sda - 0x5048, v).unwrap();
    m.write_u16(sda - 0x6158, v as u16).unwrap();
    m.write_u32(0x8000_00cc, v).unwrap();
    m.write_u32(0x8000_00d8, if i & 1 == 0 { node } else { v })
        .unwrap();
    m.write_u32(0x8000_00dc, if i & 1 == 0 { 0 } else { node })
        .unwrap();
    m.write_u32(
        0x8000_00f8,
        [0, 1, 243_000_000, 162_000_000, u32::MAX, seed][i as usize % 6],
    )
    .unwrap();
    m.write_u32(0x8000_30f0, v).unwrap();
    m.write_u8(0x8000_3184, i as u8).unwrap();

    match pc {
        0x801a_b294 | 0x801a_c9b0 | 0x801a_c9cc | 0x801a_c9e8 | 0x801a_d84c => {
            c.gpr[3] = v;
        }
        0x801a_b364 => {
            c.gpr[3] = vals[(i as usize + 5) % vals.len()];
            c.gpr[4] = vals[(i as usize + 7) % vals.len()];
        }
        0x801a_b990 if i >= 32 => {
            c.gpr[1] = (node + 8) | MIRROR;
        }
        0x801a_bfc0 | 0x801a_c050 | 0x801a_c09c | 0x801a_c0ec => {
            c.gpr[29] = 0x8000_0000;
            c.gpr[30] = if i % 8 == 0 { 0 } else { 0x431b_de83 };
            c.gpr[3] = c.gpr[28].wrapping_add(v);
            c.gpr[31] = seed;
        }
        0x801a_c13c => {
            c.gpr[31] = 0x8000_0000;
            c.gpr[30] = if i % 8 == 0 { 0 } else { 0x431b_de83 };
            c.gpr[29] = seed;
            c.gpr[3] = seed.wrapping_add(v);
        }
        0x801a_bfe4 => {
            c.gpr[31] = v;
        }
        0x801a_c180 if i >= 32 => {
            c.gpr[13] = (sp - 16 + 0x5048 + (i % 5) * 4) | MIRROR;
        }
        0x801a_c248 | 0x801a_c298 => {
            c.gpr[4] = if i < 48 { 0xcc00_0000 } else { node };
        }
        0x801a_c268 => {
            c.gpr[31] = seed;
            c.gpr[3] =
                seed.wrapping_add([0, 2193, 2194, 2195, u32::MAX, 0x8000_0000][i as usize % 6]);
        }
        0x801a_c2b8 => {
            c.gpr[3] = if i < 48 { 0xcc00_0000 } else { node };
        }
        0x801a_c4d0 | 0x801a_c500 | 0x801a_c530 | 0x801a_c560 | 0x801a_c4d8 | 0x801a_c508
        | 0x801a_c538 | 0x801a_c568 => {
            c.gpr[3] = if i & 1 == 0 { node } else { ctx };
            c.gpr[4] = v;
        }
        0x801a_c54c => {
            c.gpr[3] = if i & 1 == 0 { node } else { LC + (i % 16) * 32 };
        }
        0x801a_c65c => {
            c.gpr[6] = if i & 1 == 0 { 0 } else { 0x40 };
            c.gpr[3] = LC + (i % 16) * 32;
        }
        0x801a_c710 => {
            let main = if i & 1 == 0 { 0x8004_0000 } else { 0x9001_0000 };
            c.gpr[3] = LC + (i % 8) * 32;
            c.gpr[4] = main + (i % 8) * 32;
            c.gpr[5] = [0, 1, 2, 3, 4, 7, 16, 127][i as usize % 8];
        }
        0x801a_c740 => {
            let main = if i & 1 == 0 { 0x8004_0000 } else { 0x9001_0000 };
            c.gpr[3] = main + (i % 8) * 32;
            c.gpr[4] = LC + (i % 8) * 32 + if i >= 48 { 0x10 } else { 0 };
            c.gpr[5] = [0, 1, 2, 3, 4, 7, 16, 127][i as usize % 8];
        }
        0x801a_cf20 => {
            c.gpr[4] = if i >= 32 {
                (sp + 12) | MIRROR
            } else {
                ctx + 0x40
            };
        }
        0x801a_cf50 => {
            c.gpr[8] = if i >= 32 {
                (sp + 12) | MIRROR
            } else {
                ctx + 0x40
            };
        }
        0x801a_d300 => {
            c.gpr[5] = v;
        }
        0x801a_d638 => {
            c.gpr[29] = [0, 1, 15, 16, 17, 0x1_0010, 0xffff, seed][i as usize % 8];
        }
        0x801a_d844 => {
            c.gpr[6] = v;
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
fn recorded_os_core() {
    recorded(0x801a_b260..0x801b_0170, 154, memory, select, differential);
}

#[test]
fn decline_unmapped_and_mmio_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = NODE;
    c.gpr[4] = NODE;
    c.gpr[13] = SDA;

    // Decrementer handler: late stack fault must not write context RAM.
    c.gpr[1] = END + 8;
    decline(alarm::dec_exception_handler, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[4] = END - 0x1a8;
    decline(alarm::dec_exception_handler, &mut c, &mut m);

    // PLL init and font encode: bad RAM must not touch MMIO (NoIo panics on access).
    c.gpr[1] = END - 4;
    decline(audio_pll::pll_entry, &mut c, &mut m);
    c.gpr[1] = STACK;
    c.gpr[13] = END + 0x5048;
    decline(audio_pll::init_audio_entry, &mut c, &mut m);
    c.gpr[13] = END + 0x6158;
    decline(error_font::font_encode_vi, &mut c, &mut m);

    // DSP poll loops decline on unmapped bases.
    c.gpr[4] = END;
    decline(audio_pll::dsp_dma_poll, &mut c, &mut m);
    c.gpr[3] = END;
    decline(audio_pll::dsp_halt_poll, &mut c, &mut m);

    // Cache zeroing and locked-cache DMA decline on unmapped/overflow/MMIO.
    for addr in [END, 0xcc00_0000] {
        c.gpr[3] = addr;
        decline(cache::range_setup::<true>, &mut c, &mut m);
        decline(cache::range_step::<true>, &mut c, &mut m);
        c.gpr[6] = 0;
        decline(cache::lc_zero_step, &mut c, &mut m);
    }
    c.gpr[3] = LC + 0x3800;
    c.gpr[4] = NODE;
    c.gpr[5] = 0; // 128 lines = 4096 bytes overflows LC end 0xe000_4000
    decline(cache::lc_blocks::<true>, &mut c, &mut m);
    c.gpr[3] = NODE;
    c.gpr[4] = LC + 0x3800;
    decline(cache::lc_blocks::<false>, &mut c, &mut m);

    // Fiber switch: valid new_sp with bad old_sp + 4 declines before writing new_sp.
    c.gpr[1] = END - 4;
    c.gpr[4] = CTX + 0x40;
    c.gpr[8] = CTX + 0x40;
    decline(context_misc::switch_fiber::<3, 4, 5>, &mut c, &mut m);
    decline(context_misc::switch_fiber::<7, 8, 9>, &mut c, &mut m);

    // FPU exception RFI and FP error loop decline when final field crosses END.
    c.gpr[4] = END - 0x1a0;
    decline(context_misc::fpu_exc_rfi, &mut c, &mut m);
    c.gpr[6] = END - 0x2f8;
    decline(error_font::clear_fp_exc_step, &mut c, &mut m);
}

#[test]
fn mirror_aliasing_and_special_semantics() {
    let mut m = memory();

    // __OSInitAudioSystem reloads the flag after pushing r31 onto a mirrored slot.
    let mut c = Cpu::new();
    c.pc = 0x801a_c180;
    c.gpr[1] = STACK;
    c.gpr[31] = 0x1234_5678;
    c.gpr[13] = ((STACK - 4) + 0x5048) | MIRROR;
    m.write_u32(STACK - 4, 0).unwrap();
    assert_eq!(
        audio_pll::init_audio_entry(&mut c, &mut m),
        Some(0x801a_c1a4)
    );
    assert_eq!(c.gpr[0], 0x1234_5678);

    // Locked-cache DMA with 0 count transfers 128 lines (4096 bytes) and clears DMAL T-bit.
    let mut c = Cpu::new();
    c.lr = 0x8010_0003;
    c.gpr[3] = LC;
    c.gpr[4] = 0x8004_0000;
    c.gpr[5] = 0;
    for k in 0..1024u32 {
        m.write_u32(0x8004_0000 + k * 4, k ^ 0xa5a5_5a5a).unwrap();
    }
    assert_eq!(cache::lc_blocks::<true>(&mut c, &mut m), Some(0x8010_0000));
    assert_eq!(word(&m, LC + 4092), Some(1023 ^ 0xa5a5_5a5a));
    assert_eq!(c.spr[923] & 2, 0);
    assert_eq!(c.gpr[6] & 2, 2);

    // mfmsr/mtmsr hides MSR_FP_FORCE.
    let mut c = Cpu::new();
    c.msr = MSR_FP_FORCE | 1;
    assert_eq!(
        cache::lc_enable_flush_start(&mut c, &mut m),
        Some(0x801a_c5e8)
    );
    assert_eq!(c.msr, 0x1001);
    c.msr = MSR_FP_FORCE | 1;
    c.pc = 0x801a_d2d0;
    assert_eq!(
        context_misc::fpu_exc_enable_fp(&mut c, &mut m),
        Some(0x801a_d2e0)
    );
    assert_eq!(c.msr, MSR_FP | 1);

    // divwu divide-by-zero yields 0 without panicking.
    let mut c = Cpu::new();
    c.pc = 0x801a_bfc0;
    c.gpr[29] = 0x8000_0000;
    c.gpr[30] = 0;
    c.gpr[28] = 10;
    c.gpr[3] = 50;
    m.write_u32(0x8000_00f8, 0).unwrap();
    assert_eq!(
        audio_pll::delay_wait::<28, 29, 0x64>(&mut c, &mut m),
        Some(0x801a_bfbc)
    );
    assert_eq!(c.gpr[0], 0);
}
