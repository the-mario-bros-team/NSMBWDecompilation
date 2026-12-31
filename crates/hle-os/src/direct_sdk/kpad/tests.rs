//! Standalone record tests plus comparisons with the CPU on local E1 profiles.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{Stop, SPR_GQR0};

const CHANNEL: u32 = 0x9001_0001;
const STACK: u32 = 0x8003_0100;
const CONSTS: u32 = 0x8004_0000;
const GLOBALS: u32 = 0x8005_0000;
const REPORT: u32 = 0x8006_0000;
const OUT: u32 = 0x8007_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        CHANNEL,
        STACK - 0x100,
        CONSTS,
        GLOBALS,
        GLOBALS + 0x1200,
        REPORT,
        OUT,
        TABLE,
        0x8034_5770,
    ] {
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
        15,
        16,
        17,
        0x55,
        255,
        256,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        u32::MAX - 1,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let packet = REPORT + n;
    let out = OUT + n;
    c.pc = pc;
    c.calls = 7;
    c.cycles = 33;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 31));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = CONSTS + 0x4d38;
    c.gpr[3] = v;
    c.gpr[4] = n;
    c.gpr[5] = v;
    c.gpr[13] = GLOBALS + 0x5e60;
    c.gpr[14] = out;
    c.gpr[15] = v;
    c.gpr[16] = v;
    c.gpr[17] = v;
    c.gpr[19] = CHANNEL;
    c.gpr[20] = GLOBALS;
    c.gpr[23] = GLOBALS + 0x1610;
    c.gpr[24] = GLOBALS + 0x1630;
    c.gpr[25] = packet;
    c.gpr[26] = out;
    c.gpr[27] = v;
    c.gpr[29] = CHANNEL;
    c.gpr[30] = CHANNEL;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cr = seed;
    c.xer = !seed;
    c.fpscr = seed;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.spr[SPR_GQR0] = (n << 16) | ((i >> 2) & 3);
    c.fpr = std::array::from_fn(|j| [f64::from(seed as i32) / (1 + j) as f64, -0.5 - j as f64]);
    let bits = [
        0,
        1,
        0x8000_0000,
        0x3f80_0000,
        0x7f80_0000,
        0xff80_0000,
        0x7fc1_2345,
        seed,
    ][(i >> 3) as usize];
    c.fpr[1][0] = f64::from_bits(fp::single_to_double(bits));
    for addr in [
        sp - 0xb0,
        CONSTS,
        GLOBALS,
        GLOBALS + 0x12c0,
        packet,
        out,
        CHANNEL + 0x800,
        CHANNEL + 0x4a0,
    ] {
        for j in (0..0x200).step_by(4) {
            m.write_u32(addr + j, seed.rotate_left(j % 31) ^ j).unwrap();
        }
    }
    m.write_u32(CONSTS + 12, bits).unwrap();
    m.write_u32(CONSTS + 20, seed).unwrap();
    m.write_u32(CHANNEL + 0xe4, bits).unwrap();
    m.write_u32(CHANNEL + 0xe8, seed).unwrap();
    m.write_u32(CHANNEL + 0x4bc, out).unwrap();
    m.write_u32(CHANNEL + 0x4c0, v).unwrap();
    m.write_u8(CHANNEL + 0x13a, v as u8).unwrap();
    m.write_u8(CHANNEL + 0x13b, n as u8).unwrap();
    m.write_u32(CHANNEL + 0x570, v).unwrap();
    m.write_u32(sp + 8, if i & 1 == 0 { v } else { seed })
        .unwrap();
    m.write_u32(TABLE + 4 * n, CHANNEL).unwrap();
    m.write_u32(CHANNEL + 0x840, v).unwrap();
    m.write_u32(CHANNEL + 0x8dc, v).unwrap();
    m.write_u32(CHANNEL + 0x89c, v).unwrap();
    m.write_u8(CHANNEL + 0x8c1, v as u8).unwrap();
    m.write_u8(CHANNEL + 0x8c8, n as u8).unwrap();
    m.write_u8(packet + 6, v as u8).unwrap();
    m.write_u8(0x8034_5770 + 2 * n, v as u8).unwrap();
    match pc {
        0x801e_6d24 => c.gpr[3] = n | 0xffff_0000,
        0x801e_6d70 if i >= 32 => c.gpr[25] = (CHANNEL | 0x4000_0000) + 0x835 + i - 32,
        0x801e_6f90 | 0x801e_6f98 => {
            c.gpr[31] = TABLE;
            c.gpr[30] = 4 * n;
        }
        0x801e_6fc0 if i >= 32 => c.gpr[26] = (CHANNEL | 0x4000_0000) + 0x8c1 - n,
        0x801e_daf0..=0x801e_df24 => {
            c.gpr[25] = 1;
            c.gpr[26] = seed;
            c.gpr[30] = v;
            if pc == 0x801e_de3c {
                c.gpr[16] = CHANNEL;
            }
            if pc == 0x801e_ddb8 && i >= 32 {
                m.write_u32(CHANNEL + 0x4bc, (CHANNEL | 0x4000_0000) + 0x4c0 - 41)
                    .unwrap();
            }
            if pc == 0x801e_dc38 && i >= 32 {
                c.gpr[13] = (CHANNEL | 0x4000_0000) + 0xd0 + 0x5e5c - n;
            }
            if pc == 0x801e_ded4 && i >= 32 {
                c.gpr[14] = (GLOBALS | 0x4000_0000) - 44;
            }
        }
        0x801e_e240..=0x801e_e988 => {
            c.gpr[29] = out;
            if pc == 0x801e_e5d4 {
                c.gpr[27] = n;
            }
            if pc == 0x801e_e66c {
                c.gpr[27] = packet;
            }
            if pc == 0x801e_e2ec && i >= 32 {
                c.gpr[29] = (CHANNEL | 0x4000_0000) + 0x4c0 - 54 + n;
            }
            if pc == 0x801e_e30c && i >= 32 {
                c.gpr[1] = (CHANNEL | 0x4000_0000) + 0x13b - 8 - n;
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
            assert_eq!(
                c.fpr[r].map(f64::to_bits),
                expected.fpr[r].map(f64::to_bits),
                "f{r} {pc:x} case {i}"
            );
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    if (0..len).any(|i| guest_cpu::is_fp(word(m, pc + 4 * i as u32).unwrap())) {
        c.msr = 0;
        decline(run, &mut c, m);
        c.msr = MSR_FP;
    }
    c.gpr[1] = END;
    c.gpr[2] = END + 0x4d38;
    c.gpr[13] = END + 0x5e60;
    for reg in [14, 16, 19, 20, 23, 24, 25, 26, 27, 29, 30, 31] {
        c.gpr[reg] = END;
    }
    if pc == 0x801e_6d24 {
        m.write_u32(TABLE, END).unwrap();
        oracle.write_u32(TABLE, END).unwrap();
        // The table write belongs to fixture setup on both sides.
        m.clear_dirty();
        oracle.clear_dirty();
    }
    if pc == 0x801e_e5d4 {
        c.gpr[27] = (END - 0x8034_5770) / 2;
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
fn recorded_status() {
    recorded(0x801e_6d10..0x801e_7050, 22, memory, select, differential);
}
#[test]
fn recorded_init() {
    recorded(0x801e_daf0..0x801e_df40, 31, memory, select, differential);
}
#[test]
fn recorded_samples() {
    recorded(0x801e_e230..0x801e_e9a0, 27, memory, select, differential);
}

#[test]
fn changed_capacity_after_receive_controls_publication() {
    let mut m = memory();
    let mut c = example(0x801e_e298, 0, &mut m);
    m.write_u32(CHANNEL + 0x4c0, 4).unwrap();
    m.write_u8(CHANNEL + 0x13a, 17).unwrap();
    assert_eq!(sample::head(&mut c, &mut m), Some(0x801e_e2b0));
    c.pc = 0x801e_e2b0;
    assert_eq!(sample::index::<false>(&mut c, &mut m), Some(0x801e_e2b8));
    c.pc = 0x801e_e2b8;
    assert_eq!(sample::external(&mut c, &mut m), Some(0x801e_e2d8));
    assert_eq!(c.gpr[29], OUT + 56);
    c.pc = 0x801e_e2d8;
    assert_eq!(sample::receive::<false>(&mut c, &mut m), Some(0x801e_18d0));
    c.pc = c.lr;
    assert_eq!(sample::format(&mut c, &mut m), Some(0x801e_1150));
    c.pc = c.lr;
    m.write_u32(CHANNEL + 0x4c0, 0).unwrap();
    m.write_u8(CHANNEL + 0x13b, 16).unwrap();
    c.gpr[3] = 0x1234;
    assert_eq!(sample::publish(&mut c, &mut m), Some(0x801e_e314));
    assert_eq!(byte(&m, OUT + 56 + 54), Some(0x34));
    assert_eq!(byte(&m, CHANNEL + 0x13a), Some(18));
    assert_eq!(byte(&m, CHANNEL + 0x13b), Some(16));
    assert_eq!(c.gpr[0], 16);
}

#[test]
fn full_inline_ring_wraps_to_first_slot() {
    let mut m = memory();
    let mut c = example(0x801e_e298, 0, &mut m);
    m.write_u8(CHANNEL + 0x13a, 16).unwrap();
    assert_eq!(sample::head(&mut c, &mut m), Some(0x801e_e2ac));
    c.pc = 0x801e_e2ac;
    assert_eq!(sample::index::<true>(&mut c, &mut m), Some(0x801e_e2cc));
    c.pc = 0x801e_e2cc;
    assert_eq!(sample::receive::<true>(&mut c, &mut m), Some(0x801e_18d0));
    assert_eq!(c.gpr[4], CHANNEL + 0x13c);
}

#[test]
fn mirrored_packet_reloads_flags_after_each_store() {
    let mut m = memory();
    let mut c = example(0x801e_6d70, 0, &mut m);
    c.gpr[25] = (CHANNEL | 0x4000_0000) + 0x83d;
    m.write_u8(CHANNEL + 0x840, 0xff).unwrap();
    assert_eq!(report::decode(&mut c, &mut m), Some(0x801e_6de8));
    assert_eq!(word(&m, CHANNEL + 0x840), Some(1));
    assert_eq!(word(&m, CHANNEL + 0x844), Some(0));
    assert_eq!(byte(&m, CHANNEL + 0x84d), Some(0));
}

#[test]
fn snapshot_declines_a_redirect_through_a_ram_mirror() {
    let mut m = memory();
    let mut c = example(0x801e_6f90, 0, &mut m);
    c.gpr[29] = (TABLE | 0x4000_0000) - 0x850;
    decline(report::snapshot::<true>, &mut c, &mut m);
    assert_eq!(word(&m, TABLE), Some(CHANNEL));
}

#[test]
fn inaccessible_tail_and_device_records_leave_no_partial_writes() {
    let mut m = memory();
    let mut c = example(0x801e_dbec, 0, &mut m);
    c.gpr[24] = END - 31;
    decline(init::filters, &mut c, &mut m);
    c.pc = 0x801e_e2ec;
    c.gpr[29] = OUT;
    c.gpr[30] = END - 0x4c3;
    decline(sample::publish, &mut c, &mut m);
    c.pc = 0x801e_6d70;
    c.gpr[29] = 0xcc00_0000;
    decline(report::decode, &mut c, &mut m);
}

#[test]
fn quantized_frames_decline_before_saving_the_stack() {
    let mut m = memory();
    let mut c = example(0x801e_daf0, 0, &mut m);
    c.spr[SPR_GQR0] = 4;
    decline(init::frame, &mut c, &mut m);
    c.pc = 0x801e_e240;
    decline(sample::frame, &mut c, &mut m);
    c.spr[SPR_GQR0] = 4 << 16;
    c.pc = 0x801e_def4;
    decline(restore::<5>, &mut c, &mut m);
    c.pc = 0x801e_e970;
    decline(restore::<2>, &mut c, &mut m);
}

#[test]
fn invalidation_rereads_the_bank_size_after_an_aliasing_write() {
    let mut m = memory();
    let mut c = example(0x801e_ddb8, 0, &mut m);
    m.write_u32(CHANNEL + 0x4bc, CHANNEL + 0x4c3 - 41).unwrap();
    c.gpr[30] = 2;
    assert_eq!(init::invalidate(&mut c, &mut m), Some(0x801e_ddb8));
    assert_eq!(c.gpr[0], 2);
    assert_eq!(c.gpr[5], 1);
}
