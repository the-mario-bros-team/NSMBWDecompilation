//! Differential, aliasing, floating-point and fault-retry checks for nw4r_snd_a blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, SPR_GQR0};

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const OBJ2: u32 = 0x8005_0200;
const VTBL: u32 = 0x8006_0200;
const SDA: u32 = 0x8008_0000;
const SDA2: u32 = 0x8009_0000;
const GLOBALS: u32 = 0x803f_c000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK - 1024,
        OBJ - 0x200,
        OBJ2 - 0x200,
        VTBL - 0x200,
        SDA - 0x6000,
        SDA2 - 0x5000,
        GLOBALS,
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
        7,
        8,
        20,
        21,
        31,
        32,
        0x1_0000,
        0x1_0001,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX - 1,
        u32::MAX,
    ][i as usize % 16];
    let sp = STACK + n;
    let obj = OBJ + n;
    let obj2 = OBJ2 + n;
    let vtbl = VTBL + n;
    let sda = SDA + n;
    let sda2 = SDA2 + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.lr = (seed & !3) | (i & 3);
    c.ctr = [0, 1, 2, 16][i as usize % 4];
    c.cr = !seed;
    c.xer = seed;
    c.fpscr = seed;
    c.spr[SPR_GQR0] = ((i & 3) << 16) | ((i >> 2) & 3);
    c.calls = 5;
    c.cycles = 3;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));

    let fvals: [f64; 16] = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        32767.5,
        -0.25,
        1.0 + 2f64.powi(-24) * 1.5,
        1e20,
        -1e20,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0001),
        f64::from_bits(0xfff8_0000_1234_5678),
        f64::from_bits(0x3ff0_0000_0800_0000),
        f64::from_bits(0x3ff0_0000_07ff_ffff),
    ];
    c.fpr = std::array::from_fn(|j| {
        [
            fvals[(i as usize + j) % fvals.len()],
            fvals[(i as usize + j + 5) % fvals.len()],
        ]
    });

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = sda2;
    c.gpr[3] = obj;
    c.gpr[4] = v;
    c.gpr[5] = v.rotate_left(1);
    c.gpr[6] = obj;
    c.gpr[7] = obj2;
    c.gpr[9] = (i % 16) * 12;
    c.gpr[10] = i % 16;
    c.gpr[13] = sda;
    c.gpr[23] = i % 16;
    c.gpr[24] = obj;
    c.gpr[26] = obj;
    c.gpr[27] = (i % 16) * 4;
    c.gpr[28] = (i % 16) * 68;
    c.gpr[29] = obj;
    c.gpr[30] = obj2;
    c.gpr[31] = obj2;

    for off in (0..=0x160).step_by(4) {
        let w = seed.rotate_left(off % 31) ^ off;
        m.write_u32(obj + off, w).unwrap();
        m.write_u32(obj2 + off, !w).unwrap();
    }
    for off in (0..=0x160).step_by(4) {
        m.write_u32(sp - 0x40 + off, seed.rotate_left(off % 31))
            .unwrap();
        m.write_u32(vtbl + off, (seed.rotate_left(off % 31) & !3) | (i & 3))
            .unwrap();
    }
    m.write_u32(obj, vtbl).unwrap();
    m.write_u32(obj + 4, obj2).unwrap();
    m.write_u32(obj + 8, obj2).unwrap();
    m.write_u32(obj + 12, obj2).unwrap();
    m.write_u32(obj2, v).unwrap();
    m.write_u32(obj2 + 4, obj).unwrap();
    m.write_u32(obj2 + 8, obj).unwrap();
    m.write_u32(obj2 + 12, obj).unwrap();
    m.write_u16(obj + 2, (i % 16) as u16).unwrap();
    m.write_u16(obj2, (i % 16) as u16).unwrap();
    m.write_u8(obj + 0x18, (v & 3) as u8).unwrap();

    for off in [
        0x24u32, 0x28, 0x34, 0x38, 0x44, 0x48, 0x5c, 0x60, 0x8c, 0x90,
    ] {
        let a = [0, 1, 2, 0x7fff_ffff, 0x8000_0000, u32::MAX][((i + off) as usize) % 6];
        m.write_u32(obj + off, a).unwrap();
        m.write_u32(obj2 + off, a.wrapping_add(i & 3)).unwrap();
    }

    m.write_u32(sda - 0x5c30, v).unwrap();
    m.write_u8(sda - 0x4994, [0, 1, 0x7f, 0x80, 0xff][i as usize % 5])
        .unwrap();

    let floats: [u32; 16] = [
        0x0000_0000,
        0x8000_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x0000_0001,
        0x007f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7fc0_0001,
        0x7f80_0001,
        0xffc0_0001,
        0x3e20_0000,
        0x46ff_fe00,
        seed,
    ];
    for (k, off) in [
        0x48e8u32, 0x48e0, 0x48dc, 0x48d8, 0x48d4, 0x48d0, 0x48cc, 0x48c8, 0x48c4, 0x48c0, 0x48bc,
        0x48b8, 0x48a8, 0x48a4, 0x48a0, 0x489c, 0x4898,
    ]
    .into_iter()
    .enumerate()
    {
        m.write_u32(sda2 - off, floats[(i as usize + k) % floats.len()])
            .unwrap();
    }

    match pc {
        0x8025_9480 | 0x8025_94b0 => {
            c.gpr[30] = [0, 30, 31, 32, 33, u32::MAX][i as usize % 6];
        }
        0x8025_9af4 => {
            let delta: i32 = [
                -8,
                -5,
                -4,
                -3,
                -2,
                -1,
                0,
                1,
                2,
                3,
                4,
                8,
                76,
                80,
                84,
                i32::MIN,
            ][i as usize % 16];
            c.gpr[3] = obj;
            c.gpr[4] = obj.wrapping_add(delta as u32);
        }
        0x8025_9b1c => c.gpr[7] = v,
        0x8025_9b24 | 0x8025_9b34 => {
            c.gpr[27] = obj;
            c.gpr[28] = if i % 3 == 0 { obj } else { obj2 };
        }
        0x8025_9b48 => {
            c.gpr[29] = vtbl;
            c.gpr[26] = obj;
            c.gpr[31] = obj2;
        }
        0x8025_9b5c | 0x8025_ef2c => c.gpr[3] = v,
        0x8025_9b64 | 0x8025_9b68 | 0x8025_9b6c => {
            c.gpr[26] = obj;
            c.gpr[28] = if i % 3 == 0 { obj + 4 } else { obj2 };
        }
        0x8025_9b74 => {
            c.gpr[27] = obj;
            c.gpr[31] = if i % 3 == 0 { obj } else { obj2 };
        }
        0x8025_9b7c => {
            c.gpr[27] = obj;
            c.gpr[30] = if i % 3 == 0 { obj + 4 } else { obj2 };
            c.gpr[31] = if i >= 48 {
                (obj + (i % 4)) | MIRROR
            } else {
                obj2
            };
        }
        0x8025_9b8c | 0x8025_9b90 => {
            c.gpr[27] = obj;
            c.gpr[30] = if i % 3 == 0 { obj + 4 } else { obj2 };
        }
        0x8025_eeb0 if i >= 48 => {
            c.gpr[1] = (sda - 0x5c30 + 16) | MIRROR;
        }
        0x8025_eecc => c.gpr[31] = v,
        0x8025_f2c0 => {
            m.write_u32(obj, v).unwrap();
        }
        0x8025_f2cc if i >= 48 => {
            c.gpr[3] = (sda2 - 0x48e8) | MIRROR;
        }
        0x8025_f440 => {
            c.gpr[4] = if i >= 48 {
                (sp - 16 + (i % 2) * 20) | MIRROR
            } else {
                obj2
            };
        }
        0x8025_f48c | 0x8025_f4cc | 0x8025_f54c | 0x8025_f5cc if i >= 48 => {
            c.gpr[31] = (sp + 12 + (i % 2) * 8) | MIRROR;
        }
        0x8025_f70c if i >= 48 => {
            m.write_u32(obj + 12, obj | MIRROR).unwrap();
            c.gpr[9] = 0;
        }
        0x8025_f74c if i >= 48 => {
            m.write_u32(sda2 - 0x48d0, obj2 + 0x40).unwrap();
            if i < 56 {
                m.write_u32(obj + 12, (obj + 15) | MIRROR).unwrap();
            } else {
                c.gpr[1] = (obj + 12 - 0x14) | MIRROR;
            }
        }
        0x8025_f8d8 if i >= 48 => {
            c.gpr[1] = ((sda2 - 0x48bc).wrapping_sub(0x5c) + (i % 2) * 4) | MIRROR;
        }
        0x8025_f908 => {
            m.write_u16(obj2, [0, 1, 2, 3, 0xffff][i as usize % 5])
                .unwrap();
            if i >= 48 {
                c.gpr[31] = (sp + if i & 1 == 0 { 0x5c } else { 0x18 }) | MIRROR;
            }
        }
        0x8025_f930 | 0x8025_f988 | 0x8025_f9e4 => {
            let (slot_off, stack_off) = match pc {
                0x8025_f930 => (0u32, 228u32),
                0x8025_f988 => (68, 160),
                _ => (136, 92),
            };
            if i % 3 == 0 {
                m.write_u32(obj2 + 4, sp.wrapping_add(stack_off).wrapping_sub(slot_off))
                    .unwrap();
            }
        }
        0x8025_f940 | 0x8025_f99c | 0x8025_f9f8 | 0x8025_fa68 => {
            c.gpr[4] = obj2;
        }
        0x8025_f958 | 0x8025_f9b4 => {
            m.write_u16(obj2, [0, 1, 2, 3, 0xffff][i as usize % 5])
                .unwrap();
            if i >= 48 {
                let off = if pc == 0x8025_f958 { 0u32 } else { 4u32 };
                let target = if i & 1 == 0 {
                    (sp + 0x15).wrapping_sub(off)
                } else {
                    obj2.wrapping_sub(off)
                };
                m.write_u32(obj2 + 8, target | MIRROR).unwrap();
            }
        }
        0x8025_fa10 if i >= 48 => {
            m.write_u32(obj2 + 8, (sp + 0x15 - 8) | MIRROR).unwrap();
        }
        0x8025_fa58 => {
            c.gpr[29] = if i % 3 == 0 {
                obj.wrapping_add(c.gpr[28])
            } else {
                sp + 24
            };
        }
        0x8025_fa80 if i >= 48 => {
            m.write_u32(obj2 + 8, obj2.wrapping_sub(c.gpr[27]) | MIRROR)
                .unwrap();
        }
        0x8025_fd50 | 0x8025_fdc0 => {
            m.write_u32(obj, if i % 3 == 0 { 0 } else { obj2 }).unwrap();
        }
        0x8025_fd60 | 0x8025_fdd0 => {
            m.write_u32(obj + 4, v).unwrap();
        }
        0x8025_fd88 | 0x8025_fda8 => {
            c.gpr[4] = i % 16;
        }
        0x8025_fd9c | 0x8025_fe04 => {
            m.write_u16(obj, (i % 16) as u16).unwrap();
            m.write_u16(obj2, (i % 16) as u16).unwrap();
            c.gpr[4] = [0, 1, 7, 15, 16, u32::MAX][i as usize % 6];
            c.gpr[5] = [0, 1, 7, 15, 16, u32::MAX][i as usize % 6];
        }
        0x8026_05d0 if i >= 48 => {
            let off = [0u32, 20, 12][i as usize % 3];
            c.gpr[2] = ((sp - 16 + off).wrapping_add(0x48a8)) | MIRROR;
        }
        0x8026_066c | 0x8026_06c0 => {
            c.gpr[4] = obj2 + 32;
            c.gpr[6] = obj2;
            c.gpr[7] = obj2;
        }
        0x8026_078c if i >= 48 => {
            c.gpr[31] = (sp + 12 + (i % 2) * 8).wrapping_sub(0x74) | MIRROR;
        }
        0x8026_0860 if i >= 48 => {
            c.gpr[1] = (sda - 0x4994 + 16) | MIRROR;
        }
        0x8026_08a0 if i >= 48 => {
            c.gpr[13] = (sp + 12 + (i % 2) * 8).wrapping_add(0x4994) | MIRROR;
        }
        0x8026_0950 if i >= 48 => {
            c.gpr[1] = (obj + 0x18 + 32) | MIRROR;
        }
        0x8026_0a18 => {
            c.gpr[31] = 0x8040_0000;
            c.gpr[30] = if i % 3 == 0 { 0 } else { sp + 8 };
        }
        0x8026_0af0 | 0x8026_0b00 if i >= 48 => {
            let sp_eff = if pc == 0x8026_0af0 { sp - 112 } else { sp };
            c.gpr[2] = (sp_eff + 0x60).wrapping_add(0x48a0) | MIRROR;
            c.gpr[3] = (sp_eff + 0x24).wrapping_sub(0x8c) | MIRROR;
        }
        0x8026_0d00 => {
            c.gpr[30] = [0, 1, 2, 3, u32::MAX][i as usize % 5];
        }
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
            assert_eq!(
                c.fpr[j].map(f64::to_bits),
                expected.fpr[j].map(f64::to_bits),
                "f{j} {pc:x} case {i}"
            );
        }
        assert_eq!(c.fpscr, expected.fpscr, "fpscr {pc:x} case {i}");
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_nw4r_snd_a() {
    recorded(0x8025_8b68..0x8026_0f18, 164, memory, select, differential)
}

#[test]
fn fp_unavailable_and_quantized_gqr_decline() {
    let mut m = memory();
    let mut c = setup(0x8026_05d0, 0, &mut m);
    c.msr = 0;
    decline(mixer::clear_params, &mut c, &mut m);
    decline(routing::set_scale_call::<232>, &mut c, &mut m);
    decline(routing::set_delay_call::<0xe4, 232>, &mut c, &mut m);
    decline(routing::set_bus0_stage1, &mut c, &mut m);
    decline(routing::set_bus0_stage2, &mut c, &mut m);
    decline(routing::set_bus2_filter, &mut c, &mut m);
    decline(ax_init::ctor_part1, &mut c, &mut m);
    decline(ax_init::ctor_part2, &mut c, &mut m);
    decline(ax_init::ramp_loop_body::<7, 6, 0x8026_0680>, &mut c, &mut m);
    decline(ax_init::ctor_ramp2_head, &mut c, &mut m);
    decline(ax_init::ctor_part3, &mut c, &mut m);
    decline(ax_init::ctor_part4, &mut c, &mut m);
    decline(
        ax_update::lfs_branch::<3, 1, 0x20, 0x8026_0ae4>,
        &mut c,
        &mut m,
    );
    decline(ax_update::update_enter::<true>, &mut c, &mut m);
    decline(ax_update::update_enter::<false>, &mut c, &mut m);
    decline(ax_update::clamp_max, &mut c, &mut m);
    decline(ax_update::clamp_min, &mut c, &mut m);
    decline(ax_update::set_master_vol, &mut c, &mut m);
    decline(ax_update::update_exit, &mut c, &mut m);

    // Integer quantization in GQR0 must decline paired-single save/restore blocks.
    let mut c = setup(0x8026_0af0, 0, &mut m);
    c.spr[SPR_GQR0] = 4;
    decline(ax_update::update_enter::<true>, &mut c, &mut m);
    decline(ax_update::update_enter::<false>, &mut c, &mut m);
    c.spr[SPR_GQR0] = 4 << 16;
    decline(ax_update::update_exit, &mut c, &mut m);
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut m = memory();

    let mut c = setup(0x8025_8bd0, 0, &mut m);
    c.gpr[1] = END + 4;
    decline(player::get_channel_enter, &mut c, &mut m);
    decline(mixer::init_enter, &mut c, &mut m);
    decline(mixer::set_fx_param, &mut c, &mut m);
    decline(ax_init::singleton_enter, &mut c, &mut m);
    decline(ax_init::init_enter, &mut c, &mut m);
    decline(ax_update::update_enter::<true>, &mut c, &mut m);
    decline(ax_update::append_enter, &mut c, &mut m);
    c.gpr[1] = END + 32;
    decline(ax_update::get_vol_check, &mut c, &mut m);

    // Late-stage pointer-chain and secondary-address faults after pending writes.
    let mut c = setup(0x8025_90f0, 0, &mut m);
    m.write_u32(OBJ, END - 10).unwrap();
    decline(player::vcall_tail, &mut c, &mut m);

    let mut c = setup(0x8025_9b7c, 0, &mut m);
    c.gpr[27] = END - 2;
    decline(player::sort_swap_step, &mut c, &mut m);

    let mut c = setup(0x8025_f2cc, 0, &mut m);
    c.gpr[2] = END + 0x48e6;
    decline(mixer::clear_params, &mut c, &mut m);

    let mut c = setup(0x8025_f4cc, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(mixer::fx_wrap_exit::<1>, &mut c, &mut m);

    let mut c = setup(0x8025_f74c, 0, &mut m);
    m.write_u32(OBJ + 12, END - 6).unwrap();
    decline(routing::setup_defaults, &mut c, &mut m);

    let mut c = setup(0x8025_f8d8, 0, &mut m);
    c.gpr[2] = END + 0x48b6;
    decline(routing::set_bus2_filter, &mut c, &mut m);

    let mut c = setup(0x8025_f908, 0, &mut m);
    c.gpr[31] = END - 1;
    decline(routing::finish_bus_flags, &mut c, &mut m);

    let mut c = setup(0x8025_f958, 0, &mut m);
    m.write_u32(OBJ2 + 8, END - 2).unwrap();
    decline(
        routing::copy_four_and_cmp::<0, 1, 0x8025_f9d8>,
        &mut c,
        &mut m,
    );

    let mut c = setup(0x8026_05d0, 0, &mut m);
    c.gpr[3] = END - 0x4a;
    decline(ax_init::ctor_part1, &mut c, &mut m);

    let mut c = setup(0x8026_070c, 0, &mut m);
    c.gpr[31] = END - 0xf6;
    decline(ax_init::ctor_part3, &mut c, &mut m);

    let mut c = setup(0x8026_078c, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(ax_init::ctor_part4, &mut c, &mut m);

    let mut c = setup(0x8026_08a0, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(ax_init::singleton_exit::<true>, &mut c, &mut m);

    let mut c = setup(0x8026_0a18, 0, &mut m);
    c.gpr[29] = END - 0x18;
    decline(ax_init::init_fill_table, &mut c, &mut m);

    let mut c = setup(0x8026_0b00, 0, &mut m);
    c.gpr[3] = END - 0x92;
    decline(ax_update::update_enter::<false>, &mut c, &mut m);

    let mut c = setup(0x8026_0e60, 0, &mut m);
    c.gpr[1] = END - 0x1c;
    decline(ax_update::set_master_vol, &mut c, &mut m);

    let mut c = setup(0x8026_0ef8, 0, &mut m);
    c.gpr[1] = END - 10;
    decline(ax_update::append_body, &mut c, &mut m);
}
