//! Differential, aliasing, floating-point, paired-single and fault-retry checks for `EGG` arc/audio/effect blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, SPR_GQR0};

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const OBJ2: u32 = 0x8005_0200;
const VTBL: u32 = 0x8006_0200;
const SDA: u32 = 0x8008_0000;
const SDA2: u32 = 0x8009_0000;
const GLOBALS: u32 = 0x8042_4000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK - 1024,
        OBJ,
        OBJ2,
        VTBL,
        SDA - 0x7000,
        SDA2 - 0x4000,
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
        4,
        15,
        0x7f,
        0x80,
        0xff,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
        u32::MAX - 2,
        u32::MAX - 1,
        u32::MAX,
        seed,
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
    let fbits: [u64; 8] = [
        0x0000_0000_0000_0000,
        0x8000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0xbff0_0000_0000_0000,
        0x7ff0_0000_0000_0012,
        0xfff8_abcd_ffff_1234,
        0x37f0_0000_0000_0000,
        0x4045_0000_0000_0000,
    ];
    c.fpr = std::array::from_fn(|j| {
        [
            f64::from_bits(fbits[(j + i as usize) % 8]),
            f64::from_bits(fbits[(j + i as usize + 3) % 8]),
        ]
    });

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = sda2;
    c.gpr[3] = obj;
    c.gpr[4] = obj2;
    c.gpr[5] = obj2;
    c.gpr[6] = obj2;
    c.gpr[7] = obj2;
    c.gpr[8] = obj2;
    c.gpr[9] = obj2;
    c.gpr[10] = v;
    c.gpr[11] = obj;
    c.gpr[12] = obj;
    c.gpr[13] = sda;
    c.gpr[27] = obj;
    c.gpr[28] = obj;
    c.gpr[29] = obj2;
    c.gpr[30] = obj;
    c.gpr[31] = obj2;

    for off in (0..=0x8c0).step_by(4) {
        let w = seed.rotate_left(off % 31) ^ off;
        m.write_u32(obj + off, w).unwrap();
        m.write_u32(obj2 + off, !w).unwrap();
    }
    for off in (0..=0x100).step_by(4) {
        m.write_u32(sp - 80 + off, seed.rotate_left(off % 31))
            .unwrap();
        m.write_u32(vtbl + off, (seed.rotate_left(off % 31) & !3) | (i & 3))
            .unwrap();
    }
    for off in [0x8u32, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x100, 0x4cc, 0x5d4] {
        m.write_u32(obj + off, v).unwrap();
        m.write_u32(obj2 + off, v).unwrap();
    }
    m.write_u32(obj2 + 0x4, v).unwrap();
    m.write_u32(obj2 + 0x8, v).unwrap();
    for off in [0x4u32, 0x6] {
        m.write_u8(obj + off, v as u8).unwrap();
        m.write_u8(obj2 + off, v as u8).unwrap();
    }
    m.write_u32(obj, vtbl).unwrap();
    m.write_u32(obj2, vtbl).unwrap();
    m.write_u32(obj2 + 0x10, vtbl).unwrap();
    m.write_u32(obj2 + 0x7c, vtbl).unwrap();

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
        0x42c8_0000,
        seed,
    ];
    for (k, off) in [
        0x3aa0u32, 0x3a9c, 0x3a98, 0x3a90, 0x3a8c, 0x3a88, 0x3a84, 0x3a80, 0x3a7c, 0x3a78, 0x3a74,
        0x3a70, 0x3a6c, 0x3a50, 0x3a40, 0x3a3c, 0x3a08,
    ]
    .into_iter()
    .enumerate()
    {
        m.write_u32(sda2 - off, floats[(i as usize + k) % floats.len()])
            .unwrap();
    }
    m.write_u32(obj + 0x20, floats[i as usize % floats.len()])
        .unwrap();

    let idx = i % 16;
    m.write_u32(sda - 0x46fc, idx).unwrap();
    m.write_u32(sda - 0x46f8, idx).unwrap();
    m.write_u8(sda - 0x46f4, v as u8).unwrap();
    m.write_u8(sda - 0x4700, v as u8).unwrap();
    m.write_u32(0x8042_4be8 + idx * 12 + 8, v).unwrap();

    match pc {
        0x802d_39c4 | 0x802d_3ed4 => c.gpr[5] = v,
        0x802d_39fc | 0x802d_3a3c | 0x802d_3af8 | 0x802d_3efc | 0x802d_49e4 | 0x802d_4a08
        | 0x802d_501c | 0x802d_6150 | 0x802d_6a90 => c.gpr[3] = v,
        0x802d_48ec | 0x802d_4970 => c.gpr[28] = v,
        0x802d_4940 | 0x802d_6c50 => c.gpr[31] = v,
        0x802d_4c70 => c.gpr[6] = v,
        0x802d_5040 => c.gpr[29] = v,
        0x802d_66b0 => c.gpr[4] = v,
        0x802d_4fd0 | 0x802d_4ffc | 0x802d_6438 => {
            m.write_u32(obj2, v).unwrap();
            if pc == 0x802d_4fd0 && i >= 48 {
                c.gpr[1] = (obj2 + 32) | MIRROR;
            }
        }
        0x802d_646c => {
            m.write_u32(obj2 + 0x10, v).unwrap();
        }
        0x802d_6948 => {
            m.write_u32(sda - 0x46fc, v).unwrap();
            let other = [v, v.wrapping_add(1), 0, u32::MAX][i as usize % 4];
            m.write_u32(sda - 0x46f8, other).unwrap();
        }
        0x802d_7090 => {
            let other = if i % 3 == 0 { v } else { v.rotate_left(1) };
            m.write_u32(obj + 0x24, v).unwrap();
            m.write_u32(obj + 0x28, other).unwrap();
        }
        // Mirror-aliasing stress cases for blocks with store-before-load order.
        0x802d_3e90 if i >= 48 => {
            c.gpr[1] = (obj + 0x4cc + 32) | MIRROR;
        }
        0x802d_3f28 if i >= 48 => {
            c.gpr[28] = (sp + 0x10 + (i % 16)).wrapping_sub(5) | MIRROR;
        }
        0x802d_4740 if i >= 48 => {
            c.gpr[30] = (sp + 8) | MIRROR;
        }
        0x802d_4848 if i >= 48 => {
            c.gpr[31] = (sp + 12).wrapping_sub(0x24) | MIRROR;
        }
        0x802d_48f8 if i >= 48 => {
            c.gpr[27] = (obj + 36 + 0x34).wrapping_sub(0x6e4) | MIRROR;
        }
        0x802d_4954 if i >= 48 => {
            c.gpr[13] = (obj + 0x28 + 0x4710) | MIRROR;
        }
        0x802d_49b0 if i >= 48 => {
            c.gpr[1] = (obj + 0x5bc + 32) | MIRROR;
        }
        0x802d_4ca4 if i >= 48 => {
            c.gpr[30] = sp | MIRROR;
        }
        0x802d_6110 if i >= 48 => {
            c.gpr[1] = (obj + 0x20 + 16) | MIRROR;
        }
        0x802d_61d8 if i >= 48 => {
            c.gpr[31] = (sp + 12).wrapping_sub(0x1c) | MIRROR;
        }
        0x802d_62b8 if i >= 48 => {
            c.gpr[31] = sp | MIRROR;
        }
        0x802d_6534 if i >= 48 => {
            c.gpr[31] = (sp + 0x44 + (i % 12)).wrapping_sub(4) | MIRROR;
        }
        0x802d_6714 if i >= 48 => {
            c.gpr[1] = (0x8042_4be8 + idx * 12 + 1).wrapping_sub(20) | MIRROR;
        }
        0x802d_6930 if i >= 48 => {
            c.gpr[1] = (sda - 0x46f4 + 16) | MIRROR;
        }
        0x802d_6a60 if i >= 48 => {
            c.gpr[1] = (sda - 0x4700 + 32) | MIRROR;
        }
        0x802d_7adc if i >= 48 => {
            c.gpr[30] = (vtbl + 0x98).wrapping_sub(0x24) | MIRROR;
            m.write_u32(c.gpr[30], vtbl).unwrap();
        }
        0x802d_8840 if i >= 48 => {
            c.gpr[1] = (sda2 - 0x3a40 + 16) | MIRROR;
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
fn recorded_sdk_egg_arc() {
    recorded(0x802d_39b0..0x802d_c69c, 155, memory, select, differential)
}

#[test]
fn fp_unavailable_and_quantization_decline_without_side_effects() {
    let mut m = memory();
    for run in [
        audio_mgr::arg_ctor_finish as Native,
        audio_mgr::init_3d_begin,
        audio_mgr::lfs_r30_call::<0x4, 0x8027_50c0>,
        audio_sys::sinit_fx_defaults_0,
        audio_sys::sinit_fx_defaults_1,
        audio_sys::sinit_fx_defaults_2,
        audio_sys::sys_ctor,
        audio_sys::sys_calc_save,
        audio_sys::sys_calc_load_vol,
        audio_sys::sys_calc_exit,
        effect::effect_clear_enter,
        effect::ex_param_reset_0,
        effect::ex_param_reset_1,
    ] {
        let mut c = setup(0x802d_c570, 0, &mut m);
        c.msr = 0;
        decline(run, &mut c, &mut m);
    }
    for tag in 4..=7 {
        let mut c = setup(0x802d_707c, 0, &mut m);
        c.spr[SPR_GQR0] = (tag << 16) | tag;
        decline(audio_sys::sys_calc_save, &mut c, &mut m);
        decline(audio_sys::sys_calc_exit, &mut c, &mut m);
    }
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut m = memory();

    // Stack/object faults after pending writes in prologues & epilogues.
    let mut c = setup(0x802d_3e90, 0, &mut m);
    c.gpr[3] = END - 0x4ca;
    decline(arc_player::load_group_enter, &mut c, &mut m);

    let mut c = setup(0x802d_3f28, 0, &mut m);
    c.gpr[1] = END - 0x22;
    decline(arc_player::load_group_exit, &mut c, &mut m);

    let mut c = setup(0x802d_4740, 0, &mut m);
    c.gpr[1] = END - 18;
    decline(audio_mgr::simple_ctor_exit, &mut c, &mut m);

    let mut c = setup(0x802d_4848, 0, &mut m);
    c.gpr[31] = END - 0x66;
    decline(audio_mgr::arg_ctor_finish, &mut c, &mut m);

    let mut c = setup(0x802d_48f8, 0, &mut m);
    c.gpr[27] = END - 0x6ea;
    decline(audio_mgr::init_3d_begin, &mut c, &mut m);

    let mut c = setup(0x802d_4954, 0, &mut m);
    c.gpr[27] = END - 0x5ba;
    decline(audio_mgr::init_publish_3d, &mut c, &mut m);

    let mut c = setup(0x802d_49b0, 0, &mut m);
    c.gpr[3] = END - 0x5ba;
    decline(audio_mgr::open_arc_enter, &mut c, &mut m);

    let mut c = setup(0x802d_4ca4, 0, &mut m);
    c.gpr[1] = END - 18;
    decline(audio_mgr::fx_init_exit, &mut c, &mut m);

    let mut c = setup(0x802d_4fd0, 0, &mut m);
    c.gpr[5] = END - 2;
    decline(audio_mgr::fx_mgr_init_enter, &mut c, &mut m);

    let mut c = setup(0x802d_6030, 0, &mut m);
    c.gpr[7] = END - 0x22;
    decline(audio_sys::sinit_fx_defaults_1, &mut c, &mut m);

    let mut c = setup(0x802d_60b0, 0, &mut m);
    c.gpr[3] = END - 0x0e;
    decline(audio_sys::sinit_fx_defaults_2, &mut c, &mut m);

    let mut c = setup(0x802d_6110, 0, &mut m);
    c.gpr[3] = END - 0x1e;
    decline(audio_sys::heap_create_enter, &mut c, &mut m);

    let mut c = setup(0x802d_6138, 0, &mut m);
    m.write_u32(OBJ2 + 0x10, END - 10).unwrap();
    decline(audio_sys::heap_create_alloc, &mut c, &mut m);

    let mut c = setup(0x802d_61d8, 0, &mut m);
    c.gpr[1] = END - 18;
    decline(audio_sys::arg_ctor_exit, &mut c, &mut m);

    let mut c = setup(0x802d_6210, 0, &mut m);
    c.gpr[3] = END - 6;
    decline(audio_sys::exp_ctor_enter, &mut c, &mut m);

    let mut c = setup(0x802d_62b8, 0, &mut m);
    c.gpr[1] = END - 18;
    decline(audio_sys::exp_ctor_exit, &mut c, &mut m);

    let mut c = setup(0x802d_6534, 0, &mut m);
    c.gpr[1] = END - 0x52;
    decline(audio_sys::exp_init_exit, &mut c, &mut m);

    let mut c = setup(0x802d_66c4, 0, &mut m);
    m.write_u32(c.gpr[13] - 0x46fc, 0x0200_0000).unwrap();
    decline(audio_sys::rmt_task_check_cb, &mut c, &mut m);

    let mut c = setup(0x802d_6714, 0, &mut m);
    c.gpr[1] = END - 18;
    decline(audio_sys::rmt_task_exit, &mut c, &mut m);

    let mut c = setup(0x802d_7010, 0, &mut m);
    c.gpr[13] = END + 0x46de;
    decline(audio_sys::sys_ctor, &mut c, &mut m);

    let mut c = setup(0x802d_707c, 0, &mut m);
    c.gpr[1] = END - 0x2a;
    decline(audio_sys::sys_calc_save, &mut c, &mut m);

    let mut c = setup(0x802d_7148, 0, &mut m);
    c.gpr[1] = END - 0x32;
    decline(audio_sys::sys_calc_exit, &mut c, &mut m);

    let mut c = setup(0x802d_7adc, 0, &mut m);
    m.write_u32(OBJ, END - 0x96).unwrap();
    decline(effect::effect_ctor_clear, &mut c, &mut m);

    let mut c = setup(0x802d_8840, 0, &mut m);
    c.gpr[3] = END - 0x3e;
    decline(effect::effect_clear_enter, &mut c, &mut m);

    let mut c = setup(0x802d_c4f0, 0, &mut m);
    c.gpr[3] = END - 0x4e;
    decline(effect::ex_param_reset_0, &mut c, &mut m);

    let mut c = setup(0x802d_c570, 0, &mut m);
    c.gpr[3] = END - 0x92;
    decline(effect::ex_param_reset_1, &mut c, &mut m);
}
