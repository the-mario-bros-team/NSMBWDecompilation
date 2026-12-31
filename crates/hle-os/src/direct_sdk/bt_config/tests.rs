//! Controller settings, event framing and inquiry reset checks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
const STACK: u32 = 0x8002_0800;
const SLOT: u32 = 0x9001_0200;
const EVENT: u32 = 0x8004_0200;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [STACK - 512, SLOT, EVENT, BTM - 0x600] {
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
        8,
        16,
        18,
        32,
        64,
        128,
        255,
        4096,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let sp = STACK + n;
    let slot = SLOT + n;
    let event = EVENT + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.cr = !seed;
    c.xer = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = event;
    c.gpr[4] = slot;
    c.gpr[5] = event;
    c.gpr[27] = slot;
    c.gpr[28] = v;
    c.gpr[29] = slot;
    c.gpr[30] = slot;
    c.gpr[31] = slot;
    for addr in [sp, event, slot, BTM] {
        for off in (0..=48).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
        m.write_u8(addr, v as u8).unwrap();
        m.write_u8(addr + 26, v as u8).unwrap();
    }
    for addr in [slot, BTM] {
        for off in [
            0x640, 0x641, 0x643, 0x644, 0x645, 0x64e, 0x650, 0x1674, 0x16ae, 0x1844, 0x1848,
            0x27be, 0x27c0,
        ] {
            m.write_u8(addr + off, v as u8).unwrap();
        }
        for off in [
            0x4c4, 0x654, 0x656, 0x1698, 0x169a, 0x169c, 0x169e, 0x16a0, 0x16a2, 0x16a4, 0x16a6,
        ] {
            m.write_u16(addr + off, v as u16).unwrap();
        }
        for off in [0x568, 0x56c, 0x570, 0x58c, 0x61c, 0x1678, 0x16dc] {
            m.write_u32(addr + off, v).unwrap();
        }
    }
    m.write_u8(BTM + 0x636, v as u8).unwrap();
    m.write_u8(BTM + 0x16e4 + 26, v as u8).unwrap();
    match pc & 0xffff {
        0x3014 if i >= 32 => c.gpr[3] = (BTM + 0x58c + n) | MIRROR,
        0x303c if i >= 32 => c.gpr[3] = (slot + 0x640 - 3 + n) | MIRROR,
        0x3184 if i >= 32 => c.gpr[31] = (BTM + 0x656 - 0x641) | MIRROR,
        0x31b4 if i >= 32 => c.gpr[31] = (slot + 0x656 - 0x641) | MIRROR,
        0x31c8 | 0x31e8 | 0x3208 if i >= 32 => c.gpr[31] = (BTM + 0x656 - 0x644 + n) | MIRROR,
        0x3250 if i >= 32 => c.gpr[31] = (slot + 0x1908 - 0x645) | MIRROR,
        0x3264 | 0x41a4 | 0x4620 => c.gpr[5] = v,
        0x34fc | 0x354c | 0x3640 | 0x3760 | 0x3868 | 0x3a74 | 0x3ae4 | 0x3b34 | 0x4150 | 0x42f4
        | 0x43c0 | 0x43e0 | 0x440c | 0x441c | 0x442c | 0x4470 | 0x4490 | 0x44bc | 0x44cc
        | 0x44dc | 0x4520 | 0x453c | 0x456c | 0x4584 | 0x45cc | 0x45ec | 0x46f0 | 0x31a4
        | 0x328c => c.gpr[3] = v,
        0x368c if i >= 32 => c.gpr[3] = (BTM + 0x630 - 2 + n) | MIRROR,
        0x3870 | 0x3894 => c.gpr[30] = v,
        0x38c8 if i >= 32 => c.gpr[1] = (BTM + 0x61c + n) | MIRROR,
        0x3a44 => c.gpr[31] = if i < 16 { v } else { seed },
        0x3d44 if i >= 32 => c.gpr[3] = (sp + 6 + n) | MIRROR,
        0x3e88 | 0x3f08 | 0x3f88 if i >= 32 => {
            c.gpr[5] = (sp + i % 16) | MIRROR;
            c.gpr[3] = sp + 15 + n;
        }
        0x419c | 0x4618 => c.gpr[4] = v,
        0x41e8 | 0x4220 | 0x4bfc => c.gpr[31] = v,
        0x4294 | 0x4664 => c.gpr[27] = v,
        0x467c | 0x4684 | 0x468c | 0x46ac => c.gpr[29] = if i < 32 { v } else { seed },
        0x4fd8 if i >= 32 => c.gpr[29] = (BTM + 0x16e4 + 26 - 0x16b4 - n) | MIRROR,
        0x5054 if i >= 32 => c.gpr[31] = (slot + 0x1698 - 0x16e0 + n) | MIRROR,
        _ => {}
    }
    m.clear_dirty();
    c
}
fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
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
    }
}

#[test]
fn recorded_features() {
    recorded(0x8020_3000..0x8020_34fc, 41, memory, select, differential)
}
#[test]
fn recorded_settings() {
    recorded(0x8020_34fc..0x8020_3aa4, 47, memory, select, differential)
}
#[test]
fn recorded_events() {
    recorded(0x8020_3aa4..0x8020_4008, 19, memory, select, differential)
}
#[test]
fn recorded_discovery() {
    recorded(0x8020_4008..0x8020_5088, 92, memory, select, differential)
}

#[test]
fn feature_copy_reads_each_byte_after_the_previous_store() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8020_303c;
    c.gpr[31] = SLOT;
    c.gpr[3] = (SLOT + 0x63e) | MIRROR;
    m.write_u8(SLOT + 0x63f, 0x81).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(features::install(&mut c, &mut m), Some(0x8020_3094));
    assert_eq!(m.ram(SLOT + 0x640, 8).unwrap(), &[0x81; 8]);
    assert_eq!(half(&m, SLOT + 0x654), Some(24));
    assert_eq!(c.gpr[0], 0x81);
    assert_ne!(m.code_epoch(), epoch);
}
#[test]
fn timeout_retains_signed_shift_carry_and_truncates_only_on_store() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8020_3a44;
    for ticks in [0i32, 1, -1, 8, -8, 1000, -1000, 1234567, i32::MIN, i32::MAX] {
        c.gpr[31] = ticks as u32;
        c.xer = 0xffff_ffff;
        assert_eq!(local::convert(&mut c, &mut m), Some(ALLOC));
        let scaled = ticks.wrapping_mul(625);
        let high = (i64::from(scaled) * 0x1062_4dd3) >> 32;
        assert_eq!(c.gpr[0], (scaled / 1000) as u32);
        assert_eq!(half(&m, BTM + 0x64c), Some(c.gpr[0] as u16));
        assert_eq!(c.xer & guest_cpu::XER_CA != 0, high < 0 && high % 64 != 0);
        assert_eq!(c.xer | guest_cpu::XER_CA, u32::MAX);
    }
}
#[test]
fn completion_reads_owner_from_saved_frame_then_clears_it() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8020_38c8;
    c.gpr[1] = (BTM + 0x61c + 4) | MIRROR;
    c.gpr[31] = 0x1237;
    m.write_u8(BTM + 0x650, 1).unwrap();
    assert_eq!(vendor::complete(&mut c, &mut m), Some(0x8020_3900));
    assert_eq!(c.gpr[31], 0x1237);
    assert_eq!(word(&m, BTM + 0x61c), Some(0));
    assert_eq!(byte(&m, BTM + 0x650), Some(0));
}
#[test]
fn entry_keeps_live_byte_at_both_block_limits() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = EVENT;
    c.gpr[5] = EVENT + 2;
    m.write_u8(EVENT + 1, 1).unwrap();
    for i in 0..22 {
        m.write_u8(EVENT + 2 + i, i as u8).unwrap();
    }
    c.pc = 0x8020_3e88;
    assert_eq!(records::stage(&mut c, &mut m), Some(0x8020_3f08));
    assert_eq!(c.gpr[0], 18);
    c.pc = 0x8020_3f08;
    assert_eq!(records::reverse(&mut c, &mut m), Some(0x8020_3f88));
    assert_eq!(c.gpr[0], 12);
    c.pc = 0x8020_3f88;
    assert_eq!(records::tail(&mut c, &mut m), Some(0x8020_3fd0));
    for i in 0..22 {
        assert_eq!(
            byte(&m, EVENT + 2 + i),
            Some(if i < 6 { 5 - i } else { 27 - i })
        );
    }
}
#[test]
fn inquiry_reset_preserves_unrelated_fields() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[29] = SLOT;
    c.gpr[31] = BTM;
    c.gpr[1] = STACK;
    c.pc = 0x8020_5054;
    m.ram_mut(SLOT + 0x1698, 16).unwrap().fill(0xaa);
    assert_eq!(database::finish_reset(&mut c, &mut m), Some(0x802d_cdc0));
    assert_eq!(word(&m, SLOT + 0x1698), Some(0));
    assert_eq!(word(&m, SLOT + 0x16a4), Some(0));
    assert_eq!(m.ram(SLOT + 0x169c, 8).unwrap(), &[0xaa; 8]);
    assert_eq!(c.gpr[11], STACK + 288);
}
#[test]
fn bad_final_pointers_are_retryable() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = END - 8;
    c.gpr[31] = SLOT;
    decline(features::install, &mut c, &mut m);
    c.gpr[3] = END - 6;
    decline(local::reverse, &mut c, &mut m);
    c.gpr[3] = END - 4;
    decline(records::reply, &mut c, &mut m);
    c.gpr[5] = END - 18;
    decline(records::stage, &mut c, &mut m);
    c.gpr[5] = END - 21;
    decline(records::reverse, &mut c, &mut m);
    c.gpr[3] = END - 1;
    c.gpr[5] = EVENT;
    decline(records::tail, &mut c, &mut m);
    c.gpr[29] = END - 0x16a7;
    decline(database::finish_reset, &mut c, &mut m);
    c.gpr[31] = END - 0x167b;
    decline(database::register, &mut c, &mut m);
    c.gpr[3] = 0xcc00_0000;
    decline(features::start, &mut c, &mut m);
}
