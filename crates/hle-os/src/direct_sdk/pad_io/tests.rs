//! Match every recorded transfer against CPU steps, including page notifications.
use super::super::checks::{check, recorded, NoIo};
use super::*;

const STACK: u32 = 0x8002_0400;
const CTRL: u32 = 0x9001_0100;
const SRC: u32 = 0x8003_0200;
const DST: u32 = 0x8004_0200;
const LOCAL: u32 = 0x8005_0200;
const MIRROR: u32 = 0x4000_0000;
const SCALE: u32 = 0x803a_1ac8;
fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK,
        CTRL,
        CTRL + 0x800,
        SRC,
        DST,
        LOCAL,
        TABLE,
        SCALE,
        SCALE + 0x1000,
    ] {
        m.mark_code(addr - 512, 2048).unwrap();
    }
    m
}
fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let value = [
        0,
        1,
        2,
        3,
        4,
        10,
        11,
        12,
        15,
        31,
        32,
        62,
        63,
        255,
        u32::MAX,
        seed,
    ][i as usize % 16];
    let ctrl = CTRL + n;
    let sp = STACK + n;
    let src = SRC + n;
    let dst = DST + n;
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | 3;
    c.ctr = i % 3;
    c.xer = seed;
    c.cr = !seed;
    c.msr = if i % 2 == 0 {
        guest_cpu::MSR_FP
    } else {
        guest_cpu::MSR_FP_FORCE
    };
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.fpr = std::array::from_fn(|j| [seed as f64 / (j + 1) as f64, j as f64 - 2.0]);
    c.gpr[0] = value;
    c.gpr[1] = sp;
    c.gpr[3] = n;
    c.gpr[4] = src;
    c.gpr[5] = dst;
    c.gpr[6] = ctrl;
    c.gpr[7] = src + 7;
    c.gpr[8] = i % 43;
    c.gpr[13] = LOCAL + 0x4c10 + n;
    c.gpr[23] = value;
    c.gpr[24] = dst;
    c.gpr[25] = n;
    c.gpr[26] = src;
    c.gpr[27] = src;
    c.gpr[28] = dst;
    c.gpr[29] = ctrl;
    c.gpr[30] = ctrl;
    c.gpr[31] = ctrl;
    for addr in [
        sp - 160,
        sp,
        ctrl,
        ctrl + 0xa0,
        ctrl + 0x800,
        ctrl + 0x900,
        src,
        dst,
        LOCAL,
    ] {
        for off in (0..256).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off % 31) ^ off)
                .unwrap();
        }
    }
    m.write_u32(TABLE + 4 * n, ctrl).unwrap();
    m.write_u8(0x8039_f340 + n, i as u8 % 7).unwrap();
    m.write_u16(c.gpr[13] - 0x4c0e, if n == 1 { 10 } else { value as u16 })
        .unwrap();
    m.write_u8(ctrl + SELECTOR, n as u8).unwrap();
    m.write_u32(ctrl + FORMAT, value).unwrap();
    m.write_u8(ctrl + DEVICE, if n == 2 { 0xfd } else { value as u8 })
        .unwrap();
    m.write_u8(src, value as u8).unwrap();
    m.write_u8(src + 4, i as u8 % 5).unwrap();
    m.write_u32(ctrl + 0x8dc, value).unwrap();
    m.write_u32(ctrl + 0x988, seed).unwrap();
    match pc {
        0x801d_fbd0 | 0x801d_fbf8 | 0x801e_0744 | 0x801e_078c | 0x801e_07dc | 0x801e_d418 => {
            c.gpr[3] = value
        }
        0x801e_0700 => c.gpr[3] = if i < 32 { src } else { (sp - 90) | MIRROR },
        0x801e_07c0 => c.gpr[29] = value,
        0x801e_07f0 => {
            c.gpr[28] = if i < 32 {
                n
            } else {
                (sp + 36).wrapping_sub(c.gpr[13] - 0x4bd0)
            }
        }
        0x801e_0f6c | 0x801e_dac4 => c.gpr[30] = value,
        0x801e_0f74 => c.gpr[30] = if i < 32 { dst } else { (ctrl + 0x8bc) | MIRROR },
        0x801e_1294 if i >= 32 => c.gpr[31] = (sp + 12 - 0x988) | MIRROR,
        0x801e_1be8 | 0x801e_1bf0 => c.gpr[4] = value,
        0x801e_4c50 => {
            c.gpr[4] = value;
            c.gpr[5] = [0, 1, 0x8000_0000, seed][n as usize];
        }
        0x801e_4ca0 => {
            c.gpr[4] = i & 15;
            m.write_u32(0x8034_3e4c + 4 * (i & 15), seed).unwrap();
        }
        0x801e_4de0..=0x801e_4e64 => {
            m.write_u8(ctrl, seed as u8).unwrap();
            m.write_u8(ctrl + 1, value as u8).unwrap();
            m.write_u32(ctrl + 8, if i < 32 { value.wrapping_add(1) } else { seed })
                .unwrap();
        }
        0x801e_6a30 => c.gpr[4] = value,
        0x801e_6c28 | 0x801e_6cb8 => {
            c.gpr[31] = TABLE;
            c.gpr[30] = n * 4;
        }
        0x801e_6c4c => c.gpr[5] = value,
        0x801e_6c64 => m
            .write_u32(
                PARSERS.wrapping_add((value as u8 as u32).wrapping_sub(32) << 2),
                seed,
            )
            .unwrap(),
        0x801e_6c9c if i >= 32 => c.gpr[24] = (src - 41) | MIRROR,
        0x801e_73cc => {
            c.gpr[25] = TABLE;
            c.gpr[24] = n * 4;
        }
        0x801e_73f4 if i >= 32 => c.gpr[28] = (ctrl + DEVICE) | MIRROR,
        0x801e_7458 => c.gpr[24] = value,
        0x801e_82d0 if i >= 32 => c.gpr[5] = (ctrl + FORMAT - 40) | MIRROR,
        0x801e_831c if i >= 32 => c.gpr[5] = src | MIRROR,
        0x801e_839c => c.gpr[3] = ctrl,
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

// The four-player reference also reaches data format, WPADRead, exclusion
// and pointer state, plus three more paths through channel assignment.
fn four_player() -> bool {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return false;
    };
    std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|line| line.starts_with("801e18d0\t"))
}
#[test]
fn recorded_channel() {
    recorded(
        0x801d_df00..0x801e_0f40,
        if four_player() { 26 } else { 23 },
        memory,
        select,
        differential,
    )
}
#[test]
fn recorded_read() {
    recorded(
        0x801e_0f40..0x801e_4c50,
        if four_player() { 36 } else { 16 },
        memory,
        select,
        differential,
    )
}
#[test]
fn recorded_queue() {
    recorded(0x801e_4c50..0x801e_6a30, 16, memory, select, differential)
}
#[test]
fn recorded_info() {
    recorded(0x801e_6a30..0x801e_6be0, 8, memory, select, differential)
}
#[test]
fn recorded_parser() {
    recorded(0x801e_6be0..0x801e_7380, 15, memory, select, differential)
}
#[test]
fn recorded_ack() {
    recorded(0x801e_7380..0x801e_82d0, 14, memory, select, differential)
}
#[test]
fn recorded_accel() {
    recorded(0x801e_82d0..0x801e_a7f0, 4, memory, select, differential)
}
#[test]
fn recorded_sample() {
    recorded(0x801e_a7f0..0x801e_eff0, 15, memory, select, differential)
}

use super::super::checks::decline;
const END: u32 = 0x8180_0000;
#[test]
fn channel_claim_precedes_saved_link_reload() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[13] = (STACK + 36 + 0x4bd0) | MIRROR;
    c.gpr[28] = 1;
    m.write_u32(STACK + 36, 0x8030_1237).unwrap();
    assert_eq!(channel::claim(&mut c, &mut m), Some(0x8001_1234));
    assert_eq!(c.gpr[3], 1);
    assert_eq!(c.lr, 0x8001_1237);
}
#[test]
fn changed_callback_slot_defers_before_saving() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = (TABLE + 16) | MIRROR;
    m.write_u32(TABLE, CTRL).unwrap();
    decline(read::info, &mut c, &mut m);
    decline(info::begin, &mut c, &mut m);
}
#[test]
fn late_callback_fault_keeps_pointer() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[31] = END - 0x98c;
    c.gpr[1] = STACK;
    m.write_u32(END - 4, 9).unwrap();
    decline(read::complete, &mut c, &mut m);
    assert_eq!(word(&m, END - 4), Some(9));
}
#[test]
fn probe_rereads_mirrored_status() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = (CTRL + 0x8bc) | MIRROR;
    c.gpr[31] = CTRL;
    m.write_u32(CTRL + 0x8bc, u32::MAX).unwrap();
    m.write_u8(CTRL + DEVICE, 7).unwrap();
    assert_eq!(read::device(&mut c, &mut m), Some(20));
    assert_eq!(c.gpr[30], 7);
}
#[test]
fn selector_uses_opposite_buffer_for_completed_reports() {
    let mut m = memory();
    for (value, active, completed) in [(0, 0, 96), (1, 96, 0), (2, 192, 0)] {
        m.write_u8(CTRL + SELECTOR, value).unwrap();
        assert_eq!(
            SampleBuffer::read(&m, CTRL, true).unwrap().data(),
            CTRL + REPORT + active
        );
        assert_eq!(
            SampleBuffer::read(&m, CTRL, false).unwrap().data(),
            CTRL + REPORT + completed
        );
    }
}
#[test]
fn counter_wraps_in_memory_only() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[31] = CTRL;
    m.write_u16(CTRL + 0x984, u16::MAX).unwrap();
    assert_eq!(read::count(&mut c, &mut m), Some(RESTORE));
    assert_eq!(half(&m, CTRL + 0x984), Some(0));
    assert_eq!(c.gpr[0], 65536);
}
#[test]
fn command_preserves_padding_and_callback() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[6] = 0x8123_4560;
    let base = STACK - 128;
    m.write_u32(base + 60, 0x1234_5678).unwrap();
    assert_eq!(queue::begin(&mut c, &mut m), Some(80));
    assert_eq!(queue::stage(&mut c, &mut m), Some(DISABLE));
    assert_eq!(word(&m, base + 12), Some(0x0434_5678));
    assert_eq!(word(&m, base + 52), Some(0x8123_4560));
    assert_eq!(m.ram(base + 8, 48), m.ram(base + 56, 48));
}
#[test]
fn queue_reloads_after_clear_call() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = CTRL;
    c.gpr[1] = STACK;
    m.write_u8(CTRL + 1, 255).unwrap();
    m.write_u32(CTRL + 4, DST).unwrap();
    assert_eq!(queue::transfer::<false>(&mut c, &mut m), Some(ZERO));
    assert_eq!(c.gpr[3], DST - 48);
    m.write_u8(CTRL + 1, 2).unwrap();
    m.write_u32(CTRL + 4, SRC).unwrap();
    assert_eq!(queue::transfer::<true>(&mut c, &mut m), Some(COPY));
    assert_eq!(c.gpr[3], SRC + 96);
    assert_eq!(c.gpr[4], STACK + 8);
}
#[test]
fn missing_capacity_does_not_reset_indices() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = END - 8;
    decline(queue::clear, &mut c, &mut m);
    decline(queue::advance, &mut c, &mut m);
}
#[test]
fn checksum_covers_forty_seven_bytes() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[4] = SRC;
    for i in 0..47 {
        m.write_u8(SRC + i, i as u8).unwrap();
    }
    let value = (0x55 + 46 * 47 / 2) as u8;
    m.write_u8(SRC + 47, value).unwrap();
    c.pc = 0x801e_6a68;
    c.pc = info::pair::<true>(&mut c, &mut m).unwrap();
    c.pc = info::group::<true>(&mut c, &mut m).unwrap();
    assert_eq!(c.pc, 0x801e_6a74);
    c.pc = info::pair::<false>(&mut c, &mut m).unwrap();
    c.pc = info::group::<false>(&mut c, &mut m).unwrap();
    assert_eq!(c.pc, 0x801e_6b38);
    assert_eq!(c.gpr[8], 42);
    assert_eq!(info::checksum(&mut c, &mut m), Some(0x801e_6b78));
    assert_eq!(c.gpr[0], u32::from(value));
}
#[test]
fn hid_status_store_can_change_the_next_report_id() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[26] = SRC;
    c.gpr[24] = (SRC - 41) | MIRROR;
    m.write_u8(SRC, 62).unwrap();
    assert_eq!(parser::status::<true>(&mut c, &mut m), Some(20));
    assert_eq!(c.gpr[0], 252);
}
#[test]
fn parser_slot_is_reloaded_on_publication() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[31] = TABLE;
    c.gpr[30] = 4;
    m.write_u32(TABLE + 4, CTRL).unwrap();
    m.write_u8(CTRL + SELECTOR, 1).unwrap();
    assert_eq!(parser::swap(&mut c, &mut m), Some(RESTORE));
    assert_eq!(byte(&m, CTRL + SELECTOR), Some(0));
}
#[test]
fn acknowledgement_preserves_reserved_buttons() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[27] = SRC;
    c.gpr[28] = DST;
    c.gpr[30] = CTRL;
    m.write_u16(DST, 0x6000).unwrap();
    m.write_u8(SRC + 1, 0xff).unwrap();
    m.write_u8(SRC + 2, 1).unwrap();
    assert_eq!(ack::buttons(&mut c, &mut m), Some(0x801e_742c));
    assert_eq!(half(&m, DST), Some(0x611f));
}
#[test]
fn missing_status_does_not_clear_callback() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = END - 0x8bc;
    decline(ack::clear::<true>, &mut c, &mut m);
}
#[test]
fn axes_reload_the_low_bits_after_mirrored_output() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[4] = SRC;
    c.gpr[5] = SRC | MIRROR;
    c.gpr[6] = CTRL;
    m.write_u32(TABLE, CTRL).unwrap();
    m.write_u8(SRC + 2, 0x20).unwrap();
    m.write_u8(SRC + 4, 12).unwrap();
    m.write_u16(CTRL + 0x876, 50).unwrap();
    assert_eq!(accel::axes(&mut c, &mut m), Some(128));
    assert_eq!(half(&m, SRC + 4), Some(0xfffe));
}
#[test]
fn invalid_calibration_keeps_flag_and_report_unchanged() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[4] = SRC;
    c.gpr[5] = DST;
    c.gpr[6] = CTRL;
    m.write_u32(TABLE, END - 0x876).unwrap();
    decline(accel::axes, &mut c, &mut m);
}
#[test]
fn scale_requires_floating_point_and_two_words() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.msr = 0;
    decline(sample::scale, &mut c, &mut m);
    c.msr = guest_cpu::MSR_FP;
    c.fpr[1][0] = 0.5;
    c.fpr[2][0] = -1.5;
    assert_eq!(sample::scale(&mut c, &mut m), Some(0));
    assert_eq!(word(&m, SCALE + 0xb0), Some(0.5f32.to_bits()));
    assert_eq!(word(&m, SCALE + 0xb4), Some((-1.5f32).to_bits()));
}
#[test]
fn unmapped_sample_status_defers_before_epilogue() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[30] = END;
    decline(sample::publish, &mut c, &mut m);
}
