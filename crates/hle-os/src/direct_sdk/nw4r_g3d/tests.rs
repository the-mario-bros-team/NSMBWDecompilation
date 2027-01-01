//! Differential, aliasing, floating-point, paired-single, GQR and fault-retry checks for `nw4r::g3d` blocks.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, SPR_GQR0};

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const OBJ2: u32 = 0x8005_0200;
const SDA: u32 = 0x8008_0000;
const SDA2: u32 = 0x8009_0000;
const TRIG_TABLE: u32 = 0x802f_74a0;
const TMEM_TABLE: u32 = 0x802f_8700;
const FIFO_STATE: u32 = 0x803d_a500;
const G3D_STATE: u32 = 0x803d_ef00;
const RENDER_MODE: u32 = 0x803e_43e0;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for (addr, len) in [
        (STACK - 1024, 4096),
        (OBJ, 0x8000),
        (OBJ2, 0x8000),
        (SDA - 0x7000, 0x8000),
        (SDA2 - 0x6000, 0x7000),
        (TRIG_TABLE, 0x2000),
        (TMEM_TABLE, 0x1000),
        (FIFO_STATE, 0x1000),
        (G3D_STATE, 0x2000),
        (RENDER_MODE, 0x1000),
    ] {
        m.mark_code(addr, len).unwrap();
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
        5,
        6,
        7,
        8,
        9,
        10,
        31,
        32,
        0x7f,
        0x80,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX,
    ][i as usize % 16];
    let sp = STACK + n;
    let obj = OBJ + n;
    let obj2 = OBJ2 + n;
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
    // Cover all 8 load types, all 8 store types, and signed 6-bit scales on GQR3.
    let ld_ty = i & 7;
    let st_ty = (i >> 3) & 7;
    let ld_scale = ((i.wrapping_mul(7)) & 0x3f) << 24;
    let st_scale = ((i.wrapping_mul(11)) & 0x3f) << 8;
    c.spr[SPR_GQR0 + 3] = ld_scale | (ld_ty << 16) | st_scale | st_ty;
    c.calls = 5;
    c.cycles = 3;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));

    let fbits: [u64; 12] = [
        0x0000_0000_0000_0000,
        0x8000_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0xbff0_0000_0000_0000,
        0x406f_f800_0000_0000, // 255.75
        0xc060_1000_0000_0000, // -128.5
        0x7ff0_0000_0000_0000, // +inf
        0xfff0_0000_0000_0000, // -inf
        0x7ff0_0000_0000_0012, // sNaN
        0xfff8_abcd_ffff_1234, // qNaN
        0x37f0_0000_0000_0000, // small positive
        0x4045_0000_0000_0000, // 42.0
    ];
    c.fpr = std::array::from_fn(|j| {
        [
            f64::from_bits(fbits[(j + i as usize) % fbits.len()]),
            f64::from_bits(fbits[(j + i as usize + 5) % fbits.len()]),
        ]
    });

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = sda2;
    c.gpr[3] = obj;
    c.gpr[4] = obj2;
    c.gpr[5] = obj2;
    c.gpr[6] = v;
    c.gpr[7] = obj;
    c.gpr[8] = seed;
    c.gpr[9] = obj2;
    c.gpr[13] = sda;
    c.gpr[23] = obj;
    c.gpr[27] = obj;
    c.gpr[28] = obj;
    c.gpr[29] = obj2;
    c.gpr[30] = obj;
    c.gpr[31] = obj2;

    for off in (0..=0x300).step_by(4) {
        let w = seed.rotate_left(off % 31) ^ off;
        m.write_u32(obj + off, w).unwrap();
        m.write_u32(obj2 + off, !w).unwrap();
    }
    for off in (0..=0x100).step_by(4) {
        m.write_u32(sp - 80 + off, seed.rotate_left(off % 31))
            .unwrap();
    }

    let floats: [u32; 16] = [
        0x0000_0000,
        0x8000_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x3f00_0000,
        0x4040_0000,
        0x4380_0000,
        0x0000_0001,
        0x007f_ffff,
        0x0080_0000,
        0x7f7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7fc0_0001,
        0x7f80_0001,
        seed,
    ];
    for (k, off) in [
        0x4becu32, 0x4be8, 0x4be0, 0x4bdc, 0x4bb8, 0x4bb4, 0x4a08, 0x4990, 0x498c, 0x4988, 0x4984,
        0x4980, 0x497c, 0x4978, 0x4974, 0x4970, 0x496c, 0x4908,
    ]
    .into_iter()
    .enumerate()
    {
        m.write_u32(sda2 - off, floats[(i as usize + k) % floats.len()])
            .unwrap();
    }
    for off in (0..0x1000u32).step_by(16) {
        let base = TRIG_TABLE + off;
        for k in 0..4u32 {
            m.write_u32(
                base + k * 4,
                floats[(i as usize + (off as usize / 16) + k as usize) % floats.len()],
            )
            .unwrap();
        }
    }
    for off in (0..0x800u32).step_by(4) {
        m.write_u32(TMEM_TABLE + off, seed.rotate_left(off % 29) ^ off)
            .unwrap();
    }
    m.write_u32(sda - 0x4a10, v).unwrap();
    m.write_u32(sda - 0x49d8, v).unwrap();
    m.write_u32(sda - 0x49d4, v).unwrap();
    m.write_u32(sda - 0x49b8, seed).unwrap();
    m.write_u32(obj, v).unwrap();
    m.write_u32(obj + 0xd4, v).unwrap();
    m.write_u32(obj + 0xe4, v).unwrap();
    m.write_u32(obj2 + 0xd4, v).unwrap();
    m.write_u32(obj2 + 0xe4, v).unwrap();
    m.write_u32(0x803d_a560 + 0x340, seed).unwrap();

    match pc {
        0x8023_3e78 => c.gpr[4] = v,
        0x8023_4658 => c.gpr[30] = obj + 0x5aa0,
        0x8023_7bd0 | 0x8023_7c40 if i >= 48 => {
            c.gpr[2] = (sp - 16 + 0x4be0) | MIRROR;
        }
        0x8023_7bec if i >= 48 => {
            c.gpr[2] = (sp + 8 + 0x4bdc) | MIRROR;
        }
        0x8024_a1d0 if i >= 48 => {
            c.gpr[13] = (sp - 32 + 0x49d8) | MIRROR;
        }
        0x8024_a23c | 0x8024_dbcc => c.gpr[28] = v,
        0x8024_a300 | 0x8024_a30c => c.gpr[31] = v,
        0x8024_a35c | 0x8024_a3e4 | 0x8025_7dd0 | 0x8025_8a7c => c.gpr[3] = v,
        0x8024_a3f8 => c.gpr[3] = (i % 3) + 1,
        0x8024_a4e0 => c.gpr[23] = v,
        0x8024_a530 | 0x8024_a538 => c.gpr[5] = v,
        0x8024_a5d8 | 0x8024_a5dc => {
            c.gpr[5] = [0, 1, 2, 4][i as usize % 4];
            if i >= 48 {
                c.gpr[3] = (obj2 + (i % 4) * 8) | MIRROR;
            }
        }
        0x8024_a610 | 0x8024_a61c | 0x8024_a6b8 => c.gpr[4] = v,
        0x8024_b670 => c.gpr[27] = v,
        0x8024_d504 if i >= 48 => {
            c.gpr[3] = 0x803e_43e8 | MIRROR;
        }
        0x8024_d5e0 | 0x8024_d5f0 | 0x8024_d608 | 0x8024_d61c | 0x8024_d630 | 0x8024_d660
        | 0x8024_d67c | 0x8024_d68c | 0x8024_d6c0 | 0x8024_d6d4 | 0x8024_d6e4 => {
            c.gpr[3] = if i & 1 == 0 { 0 } else { 0x7ff } ^ (1 << (i % 12));
        }
        0x8024_db50 | 0x8024_db88 => {
            c.gpr[3] = (i % 16) * 8;
            c.gpr[0] = [1, 2, 3, 251][i as usize % 4];
        }
        0x8024_dbb8 => c.gpr[30] = (i % 32) * 48,
        0x8024_dc88 => {
            c.gpr[4] = obj + (i % 4) * 48;
            c.gpr[0] = obj + 96;
        }
        0x8024_dcac if i >= 48 => {
            c.gpr[28] = (sp + 0x10 + (i % 4) * 4).wrapping_sub(4) | MIRROR;
        }
        0x8025_3830 => {
            if i >= 48 {
                c.gpr[3] = (sp - 32) | MIRROR;
            }
        }
        0x8025_384c if i >= 48 => {
            c.gpr[2] = (obj + 0x70 + 0x4990) | MIRROR;
            c.gpr[1] = (obj + 0xb0).wrapping_sub(8) | MIRROR;
        }
        0x8025_38cc if i >= 48 => {
            c.gpr[1] = (obj + 0xc0).wrapping_sub(8) | MIRROR;
        }
        0x8025_3c7c if i >= 48 => {
            c.gpr[3] = obj | MIRROR;
        }
        0x8025_7170 if i >= 48 => {
            c.gpr[31] = (sp + 0x3c).wrapping_sub(0x9c) | MIRROR;
        }
        0x8025_7d34 => c.gpr[6] = v,
        0x8025_7e20 => c.gpr[30] = v,
        0x8025_7fd4 | 0x8025_7ff0 | 0x8025_89f4 | 0x8025_8b20 => c.gpr[4] = v,
        0x8025_821c => c.gpr[28] = v,
        0x8025_8738 if i >= 48 => {
            c.gpr[29] = (sp + 0x14).wrapping_sub(0xdc) | MIRROR;
        }
        0x8025_8a64 | 0x8025_8a98 => c.gpr[3] = v,
        0x8025_8a8c => {
            c.gpr[3] = [0, 1, 0u32.wrapping_sub(10380), u32::MAX, obj][i as usize % 5];
        }
        0x8025_8b3c => {
            c.gpr[4] = [0, 1, 2, 16, 31, 32, 33, 64, 65, u32::MAX][i as usize % 10];
            m.write_u32(obj + 0xcc, seed).unwrap();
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
fn recorded_nw4r_g3d() {
    recorded(0x8023_3e10..0x8025_8b68, 164, memory, select, differential);
}

#[test]
fn fp_unavailable_and_quantization_decline_without_side_effects() {
    let mut m = memory();
    for run in [
        math::fr_sqrt as Native,
        math::trig_enter::<3, 0x8023_7be4>,
        math::fcmpo_gt::<3, 0x8023_7be0>,
        math::sin_fidx_body,
        math::sin_fidx_neg_exit,
        math::trig_enter::<1, 0x8023_7c54>,
        math::fcmpo_gt::<1, 0x8023_7c50>,
        math::cos_fidx_body,
        math::mtx34_zero,
        math::mtx44_identity,
        tmem::fast_copy32_loop::<true>,
        tmem::fast_copy32_loop::<false>,
        tmem::fast_zero32_enter,
        tmem::fast_zero32_loop::<true>,
        tmem::fast_zero32_loop::<false>,
        scene::cam_init_data_0,
        scene::cam_init_data_1,
        scene::cam_set_ortho,
        scene::cam_set_scissor,
        scene::scn_obj_ctor_exit,
    ] {
        let mut c = setup(0x8023_7ba0, 0, &mut m);
        c.msr = 0;
        decline(run, &mut c, &mut m);
    }
    for tag in 4..=7 {
        for run in [
            math::mtx34_zero as Native,
            math::mtx44_identity,
            tmem::fast_zero32_loop::<true>,
            tmem::fast_zero32_loop::<false>,
        ] {
            let mut c = setup(0x8023_8110, 0, &mut m);
            c.spr[SPR_GQR0] = (tag << 16) | tag;
            decline(run, &mut c, &mut m);
        }
    }
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut m = memory();

    let mut c = setup(0x8023_3e80, 0, &mut m);
    c.gpr[13] = END + 0x4a0e;
    decline(sys::list_prepend, &mut c, &mut m);

    let mut c = setup(0x8023_4658, 0, &mut m);
    c.gpr[30] = END + 0x5aa0 - 0x359;
    decline(sys::fifo_init_thread, &mut c, &mut m);

    let mut c = setup(0x8023_7bd0, 0, &mut m);
    c.gpr[2] = END + 0x4bde;
    decline(math::trig_enter::<3, 0x8023_7be4>, &mut c, &mut m);

    let mut c = setup(0x8023_7bec, 0, &mut m);
    c.gpr[2] = END + 0x4bda;
    decline(math::sin_fidx_body, &mut c, &mut m);

    let mut c = setup(0x8023_7c5c, 0, &mut m);
    c.gpr[1] = END - 10;
    decline(math::cos_fidx_body, &mut c, &mut m);

    let mut c = setup(0x8023_84b0, 0, &mut m);
    c.gpr[3] = END - 60;
    decline(math::mtx44_identity, &mut c, &mut m);

    let mut c = setup(0x8024_a1d0, 0, &mut m);
    c.gpr[13] = END + 0x49d6;
    decline(tmem::set_layout_enter, &mut c, &mut m);

    let mut c = setup(0x8024_a5d8, 0, &mut m);
    c.gpr[3] = END - 28;
    decline(tmem::fast_copy32_loop::<true>, &mut c, &mut m);

    let mut c = setup(0x8024_a6b8, 0, &mut m);
    c.gpr[3] = END - 28;
    decline(tmem::fast_zero32_loop::<true>, &mut c, &mut m);

    let mut c = setup(0x8024_d504, 0, &mut m);
    c.gpr[3] = END - 0x36;
    decline(state::set_render_mode_0, &mut c, &mut m);

    let mut c = setup(0x8024_d584, 0, &mut m);
    c.gpr[23] = END - 0x36;
    decline(state::set_render_mode_1, &mut c, &mut m);

    let mut c = setup(0x8024_d68c, 0, &mut m);
    c.gpr[13] = END + 0x49c6;
    decline(state::invalidate_bit6, &mut c, &mut m);

    let mut c = setup(0x8024_da70, 0, &mut m);
    c.gpr[13] = END + 0x49d0;
    decline(state::init_enter, &mut c, &mut m);

    let mut c = setup(0x8024_dad0, 0, &mut m);
    c.gpr[13] = END + 0x49c2;
    decline(state::init_clear_0, &mut c, &mut m);

    let mut c = setup(0x8024_db50, 0, &mut m);
    c.gpr[7] = END - 4;
    decline(state::init_clear_1, &mut c, &mut m);

    let mut c = setup(0x8024_dcac, 0, &mut m);
    c.gpr[1] = END - 0x26;
    decline(state::init_exit, &mut c, &mut m);

    let mut c = setup(0x8025_3830, 0, &mut m);
    c.gpr[3] = END - 2;
    decline(scene::cam_init_data_enter, &mut c, &mut m);

    let mut c = setup(0x8025_384c, 0, &mut m);
    c.gpr[1] = END - 10;
    decline(scene::cam_init_data_0, &mut c, &mut m);

    let mut c = setup(0x8025_38cc, 0, &mut m);
    c.gpr[3] = END - 0x106;
    decline(scene::cam_init_data_1, &mut c, &mut m);

    let mut c = setup(0x8025_3c7c, 0, &mut m);
    c.gpr[3] = END - 0xc6;
    decline(scene::cam_set_ortho, &mut c, &mut m);

    let mut c = setup(0x8025_7100, 0, &mut m);
    c.gpr[3] = END - 0xd8;
    decline(scene::scn_obj_ctor_enter, &mut c, &mut m);

    let mut c = setup(0x8025_7170, 0, &mut m);
    c.gpr[1] = END - 0x42;
    decline(scene::scn_obj_ctor_exit, &mut c, &mut m);

    let mut c = setup(0x8025_8738, 0, &mut m);
    c.gpr[1] = END - 0x22;
    decline(scene::scn_group_ctor_exit, &mut c, &mut m);

    let mut c = setup(0x8025_8a98, 0, &mut m);
    c.gpr[5] = END - 20;
    decline(scene::scn_root_init_gather, &mut c, &mut m);
}
