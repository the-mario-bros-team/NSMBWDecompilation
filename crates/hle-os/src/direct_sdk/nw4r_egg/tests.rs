//! Compare register results, dirty RAM, code invalidation and FIFO writes.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE};
use guest_mem::Mmio;
use std::{cell::RefCell, rc::Rc};

type Trace = Rc<RefCell<Vec<(u32, u32)>>>;
struct Port(Trace);
impl Mmio for Port {
    fn read(&mut self, _: u32, _: u32) -> u32 {
        panic!("unexpected device read")
    }
    fn write(&mut self, addr: u32, size: u32, value: u32) {
        assert_eq!(addr, 0xcc00_8000);
        self.0.borrow_mut().push((size, value));
    }
}

fn bus(m: &mut Mem) -> Trace {
    let trace = Trace::default();
    m.mmio = Box::new(Port(trace.clone()));
    trace
}

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(0x8000_0000, 0x90000).unwrap();
    m
}

fn fixture(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed;
    c.cr = seed.rotate_right(4);
    c.ctr = i & 3;
    c.xer = seed;
    c.fpscr = !seed;
    c.calls = 7;
    c.cycles = 13;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    let samples = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        1e25,
        -1e-40,
        f64::INFINITY,
        f64::NEG_INFINITY,
        33.75,
        -128.5,
        f64::from_bits(0x7ff8_0000_0000_1234),
        f64::from_bits(0xfff0_0000_0000_0011),
        1.0 + f64::EPSILON,
        -1e18,
    ];
    c.fpr = std::array::from_fn(|j| {
        [
            samples[(i as usize + j) % 16],
            samples[(i as usize * 3 + j + 5) % 16],
        ]
    });
    c.gpr = std::array::from_fn(|j| {
        let base = 0x10000 + (i & 3);
        if i & 4 == 0 {
            base + j as u32 * 128
        } else {
            base
        }
    });
    c.gpr[1] = 0x8004_0000 + (i & 3);
    c.gpr[2] = 0x8006_0000 + (i & 3);
    c.gpr[13] = 0x8008_0000 + (i & 3);
    for j in 0..32 {
        m.write_u32(c.gpr[j], 0x10000 + (seed & 0x3ff)).unwrap();
    }
    match pc {
        0x8028_3700 => {
            let pitches = [
                i32::MIN,
                -257,
                -256,
                -255,
                -1,
                0,
                1,
                255,
                256,
                257,
                i32::MAX,
            ];
            c.gpr[3] = pitches[i as usize % pitches.len()] as u32;
        }
        0x8027_dab8 => {
            c.gpr[21] = i & 7;
            c.gpr[24] = 32;
        }
        0x8028_3498 => m.write_u32(c.gpr[3] + 4, 0x8005_0080).unwrap(),
        0x802c_1570 | 0x802c_16a4 if i & 8 != 0 => c.gpr[29] = 0xcc01_0000,
        0x802c_2830..=0x802c_2dc8 if i & 8 != 0 => c.gpr[24] = 0xcc01_0000,
        _ => {}
    }
    c
}

fn reset(m: &mut Mem) {
    for page in m.dirty_pages().collect::<Vec<_>>() {
        assert!(m.fill_ram(page, 0, 4096));
    }
    m.clear_dirty();
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let actual_writes = bus(m);
    let expected_writes = bus(oracle);
    m.clear_dirty();
    oracle.clear_dirty();
    for i in 0..32 {
        let mut c = fixture(pc, i, m);
        let mut expected = fixture(pc, i, oracle);
        for _ in 0..len {
            expected
                .step(oracle)
                .unwrap_or_else(|err| panic!("reference {pc:x} case {i} {err:?}"));
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert_eq!(c.gpr, expected.gpr, "registers {pc:x} case {i}");
        for j in 0..32 {
            assert_eq!(
                c.fpr[j].map(f64::to_bits),
                expected.fpr[j].map(f64::to_bits),
                "f{j} {pc:x} case {i}"
            );
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(
            actual_writes.take(),
            expected_writes.take(),
            "port {pc:x} case {i}"
        );
        assert_eq!(
            (c.ctr, c.lr, c.fpscr, c.calls),
            (expected.ctr, expected.lr, expected.fpscr, expected.calls),
            "special {pc:x} case {i}"
        );
        assert!(c.spr == expected.spr, "spr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
        reset(m);
        reset(oracle);
    }
}

#[test]
fn recorded_sound_layout_and_egg() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let four = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .any(|row| row.starts_with("80265fa8\t"));
    recorded(
        0x8026_3768..0x802d_0000,
        if four { 2604 } else { 2560 },
        memory,
        select,
        differential,
    );
}

#[test]
fn mirrored_edits_are_ordered_and_retryable() {
    let mut m = memory();
    let ptr = 0x8000_0ffe;
    m.write_u32(ptr, 0x1122_3344).unwrap();
    m.clear_dirty();
    let epoch = m.code_epoch();
    let mut fields = Edits::<3>::new();
    fields.stage(&m, ptr + 1, 2, 0xaabbu32).unwrap();
    fields.stage(&m, 0xc000_1000, 1, 0xccu32).unwrap();
    assert_eq!(fields.read::<4>(&m, 0xffe), Some([0x11, 0xaa, 0xcc, 0x44]));
    assert!(fields.stage(&m, 0x817f_ffff, 4, 1u32).is_none());
    assert_eq!(word(&m, ptr), Some(0x1122_3344));
    assert_eq!(m.dirty_pages().count(), 0);
    assert_eq!(m.code_epoch(), epoch);
    fields.commit(&mut m);
    assert_eq!(word(&m, ptr), Some(0x11aa_cc44));
    assert_eq!(m.dirty_pages().count(), 2);
}

#[test]
fn failed_dispatch_leaves_receiver_unchanged() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[31] = 0x8000_1000;
    m.write_u32(c.gpr[31], 0x817f_fff8).unwrap();
    decline(callback::<31, 8>, &mut c, &mut m);
    m.write_u32(c.gpr[31], 0x8000_4000).unwrap();
    m.write_u32(0x8000_4008, 0x8000_2003).unwrap();
    assert_eq!(callback::<31, 8>(&mut c, &mut m), Some(0x8000_2000));
    assert_eq!(c.gpr[3], c.gpr[31]);
    assert_eq!(c.ctr, 0x8000_2003);
    assert_eq!(c.calls, 1);
}

#[test]
fn late_vertex_fault_keeps_fifo_empty() {
    let mut c = Cpu::new();
    c.msr = MSR_FP;
    c.gpr[1] = 0x8180_0000 - 76;
    let mut m = memory();
    let writes = bus(&mut m);
    decline(texture::emit_fan_origin, &mut c, &mut m);
    assert!(writes.borrow().is_empty());
}

#[test]
fn voice_frame_requires_fp_and_float_quantization() {
    let mut c = Cpu::new();
    c.gpr[1] = 0x8000_1000;
    let mut m = memory();
    c.msr = 0;
    decline(channels::set_src, &mut c, &mut m);
    c.msr = MSR_FP;
    c.spr[SPR_GQR0] = 4;
    decline(channels::set_src, &mut c, &mut m);
}

#[test]
fn saved_float_restores_full_scalar_and_packed_second_lane() {
    let mut m = memory();
    let addr = 0x8000_0ff8;
    let scalar = 1.0 + f64::EPSILON;
    let mut fields = Edits::<4>::new();
    SavedFloat([scalar, -2.5])
        .stage(&mut fields, &m, addr)
        .unwrap();
    // A later scalar write changes only the redundant packed first lane.
    fields.stage(&m, 0x1000, 4, 0u32).unwrap();
    let pending = SavedFloat::read(&fields, &m, 0xc000_0ff8).unwrap();
    assert_eq!(pending.0, [scalar, -2.5]);
    fields.commit(&mut m);
    assert_eq!(
        SavedFloat::read(&Edits::<0>::new(), &m, addr).unwrap().0,
        pending.0
    );
}

#[test]
fn mix_record_keeps_signed_delta_and_adjacent_bytes() {
    let mut m = memory();
    let addr = 0x8000_2001;
    m.fill_ram(addr - 1, 0x55, 6);
    let mut fields = Edits::<2>::new();
    MixLevel {
        volume: 0xff00,
        delta: -2,
    }
    .stage(&mut fields, &m, addr)
    .unwrap();
    fields.commit(&mut m);
    assert_eq!(
        m.ram(addr - 1, 6).unwrap(),
        &[0x55, 0xff, 0, 0xff, 0xfe, 0x55]
    );
}

#[test]
fn pitch_ratio_replaces_incoming_count_and_carry() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.pc = 0x8028_35f0;
    c.ctr = 0;
    c.gpr[5] = 1;
    assert_eq!(mix::calc_pitch_ratio_3(&mut c, &mut m), Some(0x8028_3600));
    assert_eq!(c.ctr, 0);
    c.pc = 0x8028_3700;
    for (pitch, whole, fraction, outgoing) in [
        (-257, -1, -1, 0),
        (-256, -1, 0, 0),
        (-255, 0, -255, XER_CA),
        (255, 0, 255, 0),
    ] {
        for incoming in [0, XER_CA] {
            c.xer = incoming;
            c.gpr[3] = pitch as u32;
            let next = if whole == 0 { 0x8028_3734 } else { c.pc + 32 };
            assert_eq!(mix::calc_pitch_ratio_16(&mut c, &mut m), Some(next));
            assert_eq!(c.gpr[3] as i32, fraction);
            assert_eq!(c.gpr[5] as i32, whole);
            assert_eq!(c.xer, outgoing);
        }
    }
}

// Additional E1 course profiles exercise the parser, a split mix frame
// after an FP trap, a scene flag and a nonempty scheduling queue.
#[test]
fn course_command_blocks_match_cpu_steps() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    let has = |pc: &str| profile.lines().any(|row| row.starts_with(pc));
    if !has("8026e2b0\t") {
        return;
    }
    recorded(
        0x8019_bc30..0x8028_226c,
        if has("801b4d0c\t") { 68 } else { 64 },
        memory,
        |pc, words| match pc {
            0x8019_bc30
            | 0x801b_4d0c
            | 0x8026_e2b0..=0x8026_f4c0
            | 0x8027_1ce0
            | 0x8027_1ce8
            | 0x8027_33a8..=0x8027_3410
            | 0x8028_21e8
            | 0x8028_2268 => crate::direct_sdk::select(pc, words),
            _ => None,
        },
        |pc, len, run, m, oracle| {
            // The harness just installed the block. Only data written
            // after this point belongs to the per-case reset.
            m.clear_dirty();
            oracle.clear_dirty();
            for i in 0..64u32 {
                let setup = |mem: &mut Mem| {
                    let mut c = fixture(pc, i, mem);
                    let ptr = 0x8003_0000 + i;
                    let track = c.gpr[4];
                    let field = track + 32;
                    let cmd = [
                        0xa2, 0xa3, 0xa4, 0xa5, 0xa0, 0xa1, 0x80, 0xf0, 0xfe, 0xff, 0x7f, 0x81,
                        0x8a, 0x84, 0x00, 0x100,
                    ][i as usize % 16];
                    match pc {
                        0x8019_bc30 => {
                            if i & 1 != 0 {
                                c.gpr[3] = (c.gpr[13] - 0x51f8 + (i & 3) - 63) | 0x4000_0000;
                            }
                            mem.write_u32(c.gpr[13] - 0x51f8, !i).unwrap();
                        }
                        0x801b_4d0c => {
                            let t = c.gpr[30];
                            mem.write_u32(t + 0x2dc, ptr).unwrap();
                            mem.write_u32(t + 0x2d0, i).unwrap();
                            c.gpr[4] = match i % 4 {
                                0 => (t - 4) | 0xc000_0000,
                                1 => t - 16,
                                2 => (c.gpr[13] - 0x4f78 - 0x2e0) | 0x4000_0000,
                                _ => c.gpr[4],
                            };
                        }
                        0x8026_e2c4 | 0x8026_e804 | 0x8026_e890 | 0x8026_f324 | 0x8026_f348
                        | 0x8026_f350 => {
                            let cursor = if pc >= 0x8026_f000 { track } else { field };
                            mem.write_u16(ptr, (cmd as u16) << 8 | 0x5a).unwrap();
                            let data = if i & 16 == 0 {
                                ptr
                            } else {
                                (cursor - 1 + (i & 7)) | 0xc000_0000
                            };
                            mem.write_u32(cursor, data).unwrap();
                            if i & 32 != 0 {
                                c.gpr[3] = 0;
                            }
                        }
                        0x8026_e8cc | 0x8026_e8fc | 0x8027_33b8 => {
                            let receiver = if pc == 0x8027_33b8 {
                                c.gpr[30]
                            } else {
                                c.gpr[25]
                            };
                            mem.write_u32(receiver, ptr).unwrap();
                            mem.write_u32(ptr + 8, !i).unwrap();
                            mem.write_u32(ptr + 12, !i).unwrap();
                        }
                        0x8026_e988 => {
                            c.gpr[0] = i;
                            mem.write_u32(0x8034_ecd8 + i * 4, !i).unwrap();
                        }
                        0x8027_1ce0 | 0x8027_1ce8 => c.gpr[4] = i.wrapping_sub(16),
                        0x8027_33d0 => c.gpr[3] = i % 3,
                        0x8028_21e8 => mem.write_u32(c.gpr[2] - 0x4574, !i).unwrap(),
                        0x8028_2268 => {
                            if i & 2 != 0 {
                                c.gpr[3] = (c.gpr[1] + 80 - 188) | 0x4000_0000;
                            }
                            mem.write_u32(c.gpr[3] + 188, i).unwrap();
                        }
                        _ => {
                            c.gpr[5] = cmd;
                            c.gpr[6] = i;
                            c.gpr[7] = i % 4;
                            c.gpr[26] = cmd;
                            c.gpr[28] = cmd;
                            c.gpr[29] = i & 1;
                        }
                    }
                    c
                };
                let mut c = setup(m);
                let mut expected = setup(oracle);
                for _ in 0..len {
                    expected
                        .step(oracle)
                        .unwrap_or_else(|e| panic!("CPU {pc:x}, case {i}: {e:?}"));
                }
                assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x}, case {i}");
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= len as u64;
                assert_eq!(c.gpr, expected.gpr, "registers {pc:x}, case {i}");
                check(&c, &expected, m, oracle);
                reset(m);
                reset(oracle);
            }
        },
    );
}

#[test]
fn course_command_reads_do_not_publish_a_partial_cursor() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8026_f324;
    c.gpr[4] = 0x8001_0000;
    let run = command::table::lookup(c.pc, 9).unwrap().1;
    for addr in [0x817f_ffff, 0xcc00_8000] {
        m.write_u32(c.gpr[4], addr).unwrap();
        decline(run, &mut c, &mut m);
        assert_eq!(word(&m, c.gpr[4]), Some(addr));
    }
    // The first and second cursor stores feed successive aliased reads.
    m.write_u32(c.gpr[4], 0xc001_0002).unwrap();
    assert_eq!(run(&mut c, &mut m), Some(0x8026_f428));
    assert_eq!(c.gpr[3], 4);
    assert_eq!(word(&m, c.gpr[4]), Some(0xc001_0004));
}

#[test]
fn resumed_mix_frame_checks_fp_and_the_last_read_before_writing() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = 0x8003_0000;
    c.gpr[2] = 0x8002_0000;
    c.gpr[3] = 0xcc00_0000;
    c.msr = 0;
    c.pc = 0x8028_21e8;
    decline(voice::calc_mix_param::<true>, &mut c, &mut m);
    c.pc = 0x8028_2268;
    c.msr = MSR_FP;
    decline(voice::calc_mix_param_2::<true>, &mut c, &mut m);
}

#[test]
fn recorded_depth_of_field_passes() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    if !std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .any(|line| line.starts_with("802c3cb0\t"))
    {
        return;
    }
    recorded(
        0x802c_3cb0..0x802c_3d7c,
        12,
        memory,
        select,
        |pc, len, run, m, oracle| {
            m.clear_dirty();
            oracle.clear_dirty();
            for i in 0..64u32 {
                let setup = |mem: &mut Mem| {
                    let mut c = fixture(pc, i, mem);
                    let object = 0x8002_0100 + (i & 3);
                    c.gpr[3] = object;
                    c.gpr[4] = i & 3;
                    c.gpr[30] = object;
                    c.gpr[31] = i & 3;
                    mem.write_u32(c.gpr[13] - 0x5b00, i).unwrap();
                    mem.write_u16(object + 28, i as u16).unwrap();
                    mem.write_u32(object + 32, i & 3).unwrap();
                    mem.write_u32(object + 136, i & 1).unwrap();
                    for offset in [8, 12, 20] {
                        mem.write_u32(c.gpr[1] + offset, !i).unwrap();
                    }
                    if pc == 0x802c_3d5c && i >= 32 {
                        let clear = c.gpr[1] + (i & 31);
                        c.gpr[30] = (clear - 136) | 0x4000_0000;
                    }
                    c
                };
                let mut c = setup(m);
                let mut expected = setup(oracle);
                for _ in 0..len {
                    expected.step(oracle).unwrap();
                }
                assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x}, case {i}");
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= len as u64;
                check(&c, &expected, m, oracle);
                reset(m);
                reset(oracle);
            }
        },
    );
}

#[test]
fn recorded_emitter_and_message_tables() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).unwrap();
    for (first, end, count) in [
        (0x8028_9098, 0x8028_9134, 7),
        (0x802d_79a0, 0x802d_7a94, 11),
    ] {
        let prefix = format!("{first:08x}\t");
        if !profile.lines().any(|line| line.starts_with(&prefix)) {
            continue;
        }
        recorded(
            first..end,
            count,
            memory,
            select,
            |pc, len, run, m, oracle| {
                m.clear_dirty();
                oracle.clear_dirty();
                for i in 0..64u32 {
                    let setup = |mem: &mut Mem| {
                        let mut c = fixture(pc, i, mem);
                        let object = 0x8002_0100 + (i & 3);
                        let ids = 0xc003_0000 + (i & 3);
                        let info = ids + 256;
                        let seed = c.lr;
                        c.gpr[3] = object;
                        c.gpr[4] = seed;
                        c.gpr[30] = object;
                        c.gpr[31] = if i & 1 == 0 { 0 } else { seed };
                        if pc < 0x802d_0000 {
                            mem.write_u32(object + 244, if i & 1 == 0 { seed } else { 0 })
                                .unwrap();
                            mem.write_u32(object + 188, seed).unwrap();
                            mem.write_u8(object + 288, 1).unwrap();
                            for (j, bits) in
                                [seed, 0x8000_0000, 0x7f80_0001].into_iter().enumerate()
                            {
                                mem.write_u32(object + 168 + 4 * j as u32, bits).unwrap();
                            }
                        } else {
                            mem.write_u32(object + 16, ids).unwrap();
                            mem.write_u32(object + 4, info).unwrap();
                            mem.write_u16(ids + 8, i as u16).unwrap();
                            mem.write_u16(info + 10, seed as u16).unwrap();
                            mem.write_u32(ids + 16 + (seed & 0xffff) * 4, seed).unwrap();
                            mem.write_u8(ids + 11, i as u8).unwrap();
                            mem.write_u32(0x802f_d2e8 + 4 * i, i).unwrap();
                            mem.write_u32(0x802f_d300 + 8 * i, !seed).unwrap();
                            mem.write_u32(0x802f_d304 + 8 * i, seed).unwrap();
                            c.gpr[25] = if i & 1 == 0 { object & seed } else { seed };
                            c.gpr[26] = if i & 2 == 0 { u32::MAX } else { seed };
                            c.gpr[27] = i;
                            c.gpr[28] = !seed;
                            c.gpr[29] = seed;
                        }
                        c
                    };
                    let mut c = setup(m);
                    let mut expected = setup(oracle);
                    for _ in 0..len {
                        expected.step(oracle).unwrap();
                    }
                    assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x}, case {i}");
                    expected.finish_native_leaf(0);
                    expected.pc = pc;
                    expected.cycles -= len as u64;
                    assert_eq!(c.gpr, expected.gpr, "registers {pc:x}, case {i}");
                    check(&c, &expected, m, oracle);
                    reset(m);
                    reset(oracle);
                }
            },
        );
    }
}

#[test]
fn message_ids_follow_guest_table_changes_and_decline_devices() {
    let mut m = memory();
    let mut c = Cpu::new();
    let resource = 0x8001_0000;
    c.pc = 0x802d_7a80;
    c.lr = 0x8000_0103;
    c.gpr[4] = 0xffff_0002;
    let (_, lookup) = message::lookup(c.pc, 5).unwrap();
    for (table, id) in [(0x8002_0000, 5), (0xc003_0000, 7)] {
        m.write_u32(resource + 16, table).unwrap();
        m.write_u32(table + 24, id).unwrap();
        c.gpr[3] = resource;
        assert_eq!(lookup(&mut c, &mut m), Some(0x8000_0100));
        assert_eq!(c.gpr[3], id);
    }
    c.gpr[3] = resource;
    m.write_u32(resource + 16, 0xcc00_0000).unwrap();
    decline(lookup, &mut c, &mut m);
    c.pc = 0x802d_7a40;
    c.gpr[30] = resource;
    c.gpr[26] = u32::MAX;
    decline(message::lookup(c.pc, 6).unwrap().1, &mut c, &mut m);
}

#[test]
fn emitter_checks_all_rotation_components_before_changing_registers() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.pc = 0x8028_90f8;
    c.msr = MSR_FP;
    c.gpr[30] = 0x8180_0000 - 176;
    decline(mix::emitter_rotation, &mut c, &mut m);
    c.gpr[30] = 0x8002_0000;
    c.msr = 0;
    decline(mix::emitter_rotation, &mut c, &mut m);
    c.pc = 0x8028_912c;
    c.gpr[30] = 0xcc00_0000;
    decline(mix::emitter_clean, &mut c, &mut m);
}
