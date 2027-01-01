//! Differential, aliasing, floating-point and fault-retry checks for EGG screen/GX/ArcPlayer blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE};

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const OBJ2: u32 = 0x8005_0200;
const VTBL: u32 = 0x8006_0200;
const SDA: u32 = 0x8008_0000;
const SDA2: u32 = 0x8009_0000;
const TABLE: u32 = 0x8035_0000;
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
        VTBL - 1024,
        SDA - 0x6000,
        SDA2 - 0x4000,
        TABLE,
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
        7,
        8,
        9,
        10,
        15,
        16,
        0x10,
        0x7f,
        0x80,
        0x7fff_ffff,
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
    c.ctr = (seed & !3) | ((i >> 1) & 3);
    c.cr = !seed;
    c.xer = seed;
    c.fpscr = seed;
    c.calls = 5;
    c.cycles = 3;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.fpr = std::array::from_fn(|j| [j as f64 + 1.25, -(j as f64) - 0.75]);

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = sda2;
    c.gpr[3] = obj;
    c.gpr[4] = obj2;
    c.gpr[5] = obj2;
    c.gpr[6] = obj;
    c.gpr[8] = TABLE;
    c.gpr[13] = sda;
    c.gpr[27] = obj;
    c.gpr[29] = v;
    c.gpr[30] = v;
    c.gpr[31] = obj2;

    for off in (0..=0x500).step_by(4) {
        let w = seed.rotate_left(off % 31) ^ off;
        m.write_u32(obj + off, w).unwrap();
        m.write_u32(obj2 + off, !w).unwrap();
    }
    for off in (0..=0x100).step_by(4) {
        m.write_u32(sp - 64 + off, seed.rotate_left(off % 31))
            .unwrap();
        m.write_u32(vtbl + off, (seed.rotate_left(off % 31) & !3) | (i & 3))
            .unwrap();
    }
    for off in (0..0x80).step_by(4) {
        m.write_u32(0x8035_04e0 + off, seed.rotate_left(off % 31) ^ 0x0280_01e0)
            .unwrap();
    }
    for off in (0..0x200).step_by(4) {
        m.write_u32(0x8042_4710 + off, seed.rotate_left(off % 31) ^ off)
            .unwrap();
    }

    m.write_u32(obj, vtbl).unwrap();
    m.write_u32(obj2, vtbl).unwrap();
    m.write_u32(obj + 8, v).unwrap();
    m.write_u32(obj + 0x3c, v).unwrap();
    m.write_u32(0x8042_4714, v).unwrap();

    // SDA fields used by EGG::Screen and EGG::StateGX.
    let mode = i % 3;
    m.write_u32(sda - 0x4838, obj).unwrap();
    m.write_u32(sda - 0x4778, mode).unwrap();
    m.write_u32(sda - 0x4774, if i % 3 == 0 { 0 } else { obj2 })
        .unwrap();
    m.write_u32(sda - 0x4770, if i % 2 == 0 { 0 } else { v })
        .unwrap();
    m.write_u8(sda - 0x4758, v as u8).unwrap();
    m.write_u16(sda - 0x4748, (608 + i * 7) as u16).unwrap();
    m.write_u16(sda - 0x4746, (456 + i * 5) as u16).unwrap();
    m.write_u32(sda - 0x4744, v).unwrap();
    m.write_u32(sda - 0x4740, v.rotate_left(1)).unwrap();
    m.write_u32(sda - 0x473c, v).unwrap();
    m.write_u32(sda - 0x4738, v).unwrap();
    m.write_u32(sda - 0x4734, seed).unwrap();
    m.write_u16(sda - 0x4730, v as u16).unwrap();

    // SDA2 floating-point constants (doubles and singles).
    let doubles: [u64; 8] = [
        0x4330_0000_0000_0000,
        0x4330_0000_8000_0000,
        0x3ff0_0000_0000_0000,
        0x0000_0000_0000_0000,
        0x8000_0000_0000_0000,
        0x4084_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0x7ff8_0000_0000_1234,
    ];
    m.write_u64(sda2 - 0x3b08, doubles[i as usize % doubles.len()])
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
        0x43f0_0000,
        0x4420_0000,
        seed,
    ];
    for (k, off) in [
        0x3b10u32, 0x3b0c, 0x3b00, 0x3afc, 0x3af0, 0x3aec, 0x3ac0, 0x3abc, 0x3ab8, 0x3ab4,
    ]
    .into_iter()
    .enumerate()
    {
        m.write_u32(sda2 - off, floats[(i as usize + k) % floats.len()])
            .unwrap();
    }
    m.write_u64(sp + 0x10, 0x4330_0000_0000_0280 ^ (i as u64))
        .unwrap();
    m.write_u64(sp + 0x18, 0x4330_0000_0000_01e0 ^ ((i as u64) << 4))
        .unwrap();

    // Per-block branch diversity and physical-mirror aliasing stress cases.
    match pc {
        0x802d_0ae0 if i >= 48 => {
            c.gpr[1] = (obj + 48) | MIRROR;
        }
        0x802d_0b60 => {
            c.gpr[6] = if i >= 48 {
                (sp + 0x10).wrapping_sub(0x1c) | MIRROR
            } else {
                0x8035_04e0
            };
        }
        0x802d_0c18 => {
            c.gpr[31] = v;
            if i >= 48 {
                c.gpr[1] = (sda2 - 0x3b10 - 0x14) | MIRROR;
            }
        }
        0x802d_0c94 if i >= 48 => {
            c.gpr[5] = (sda - 0x4778 - 0x3c) | MIRROR;
        }
        0x802d_0cc0 if i >= 48 => {
            // Alias [sp + 0x34] (saved LR) onto [sda - 0x4778] (mode index).
            c.lr = i % 3;
            c.gpr[1] = (sda - 0x4778 - 4) | MIRROR;
        }
        0x802d_1250 => c.gpr[4] = v,
        0x802d_125c => {
            m.write_u32(sda - 0x4774, if i & 1 == 0 { v } else { v.wrapping_add(1) })
                .unwrap();
        }
        0x802d_1aa0 if i >= 48 => {
            c.gpr[1] = (sda - 0x4774 - 4) | MIRROR;
        }
        0x802d_1abc => {
            c.gpr[3] = i % 3;
            m.write_u32(sda - 0x4774, obj2).unwrap();
            if i >= 56 {
                // Alias stfs f0, 8(r6) onto stack slot sp + 0x10 before lfd.
                c.gpr[6] = (sp + 8) | MIRROR;
            } else if i >= 48 {
                // Alias first-half stack store onto callback pointer [sda - 0x4770].
                c.gpr[1] = (sda - 0x4770 - 8) | MIRROR;
            }
        }
        0x802d_1b60 | 0x802d_2668 | 0x802d_276c => c.gpr[3] = v,
        0x802d_1ce0 if i >= 48 => {
            c.gpr[1] = (sda2 - 0x3b10 + 32) | MIRROR;
        }
        0x802d_2610 if i >= 48 => {
            c.gpr[5] = (sda - 0x4734 + (i % 4)) | MIRROR;
        }
        0x802d_2670 if i >= 48 => {
            c.gpr[1] = (vtbl + 0x10 - 8) | MIRROR;
        }
        0x802d_268c if i >= 48 => {
            c.gpr[3] = (sp + 8 - 0x14 + (i % 4)) | MIRROR;
        }
        0x802d_2730 if i >= 48 => {
            c.gpr[1] = (sda - 0x4744 + 32) | MIRROR;
        }
        0x802d_2754 if i >= 48 => {
            // Alias sth at [sda - 0x472e] onto the vtable function pointer.
            let fake_sda = (vtbl + 0x10 + 0x472e) | MIRROR;
            c.gpr[13] = fake_sda;
            m.write_u32(fake_sda.wrapping_sub(0x4838), obj).unwrap();
        }
        0x802d_2788 if i >= 48 => {
            c.gpr[1] = (sda - 0x4734 - 8) | MIRROR;
        }
        0x802d_2800 if i >= 48 => {
            c.gpr[1] = (sda - 0x4730 + 16) | MIRROR;
        }
        0x802d_2cd4 => c.gpr[31] = v,
        0x802d_2df8 if i >= 48 => {
            c.gpr[1] = (sda2 - 0x3abc - 8) | MIRROR;
        }
        0x802d_2e90 => {
            c.gpr[3] = if i & 1 == 0 { v } else { !v };
            if i >= 48 {
                c.gpr[1] = (sda - 0x473c + 32) | MIRROR;
            }
        }
        0x802d_2ebc => {
            c.gpr[4] = if i & 1 == 0 { v } else { !v };
        }
        0x802d_2eec if i >= 48 => {
            c.gpr[1] = (sda - 0x473c - 20) | MIRROR;
        }
        0x802d_2f20 | 0x802d_2f80 | 0x802d_2fe0 if i >= 48 => {
            let off = match pc {
                0x802d_2f20 => 0xc,
                0x802d_2f80 => 0xd,
                _ => 0xe,
            };
            c.gpr[1] = (0x8042_48c0 + off + 32) | MIRROR;
        }
        0x802d_2f50 | 0x802d_2fb0 | 0x802d_3010 if i >= 48 => {
            let off = match pc {
                0x802d_2f50 => 0xc,
                0x802d_2fb0 => 0xd,
                _ => 0xe,
            };
            c.gpr[31] = (sp + 0x24 - off) | MIRROR;
        }
        0x802d_3064 if i >= 48 => {
            c.gpr[1] = (0x8042_48cf - 20) | MIRROR;
        }
        0x802d_3308 if i >= 48 => {
            c.gpr[31] = (sda - 0x4734 - 0x18) | MIRROR;
        }
        0x802d_3940 => c.gpr[6] = v,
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
fn recorded_sdk_egg_screen() {
    recorded(0x802d_0ae0..0x802d_39b0, 151, memory, select, differential);
}

#[test]
fn fp_unavailable_declines_without_side_effects() {
    let mut m = memory();
    for (pc, run) in [
        (0x802d_0ae0, screen::init_part1 as Native),
        (0x802d_0b60, screen::init_part2),
        (0x802d_0c18, screen::init_root_dims),
        (0x802d_0cc0, screen::ctor_enter),
        (0x802d_0d38, screen::ctor_fields),
        (0x802d_1abc, screen::set_tv_mode_apply),
        (0x802d_1ce0, screen::sinit_tables),
        (0x802d_26d8, gx_setup::init_tex_lod),
        (0x802d_2df8, gx_state::reset_pe_fog),
    ] {
        let mut c = setup(pc, 0, &mut m);
        c.msr = 0;
        decline(run, &mut c, &mut m);
    }
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut m = memory();

    // Late-stage stack/base faults on screen FPU blocks.
    let mut c = setup(0x802d_0ae0, 0, &mut m);
    c.gpr[4] = END - 2;
    decline(screen::init_part1, &mut c, &mut m);

    let mut c = setup(0x802d_0b60, 0, &mut m);
    c.gpr[6] = END - 0x20;
    decline(screen::init_part2, &mut c, &mut m);

    let mut c = setup(0x802d_0c18, 0, &mut m);
    c.gpr[1] = END - 0x18;
    decline(screen::init_root_dims, &mut c, &mut m);

    let mut c = setup(0x802d_0c94, 0, &mut m);
    c.gpr[5] = END - 0x3e;
    decline(screen::init_root_commit, &mut c, &mut m);

    // Late entry fault after pending stack stores in ctor_enter.
    let mut c = setup(0x802d_0cc0, 0, &mut m);
    m.write_u32(c.gpr[13] - 0x4778, 0x1000_0000).unwrap();
    decline(screen::ctor_enter, &mut c, &mut m);

    let mut c = setup(0x802d_0d38, 0, &mut m);
    c.gpr[31] = END - 0x54;
    decline(screen::ctor_fields, &mut c, &mut m);

    // Second-half pointer fault after five first-half stores in set_tv_mode_apply.
    let mut c = setup(0x802d_1abc, 0, &mut m);
    m.write_u32(c.gpr[13] - 0x4774, END - 0x34).unwrap();
    decline(screen::set_tv_mode_apply, &mut c, &mut m);

    let mut c = setup(0x802d_1ce0, 0, &mut m);
    c.gpr[13] = END + 0x4764;
    decline(screen::sinit_tables, &mut c, &mut m);

    // Pointer-chain faults after pending stores in gx_setup.
    let mut c = setup(0x802d_2610, 0, &mut m);
    m.write_u32(OBJ, END - 0x10).unwrap();
    decline(gx_setup::init_enter, &mut c, &mut m);

    let mut c = setup(0x802d_2670, 0, &mut m);
    m.write_u32(OBJ, END - 0x10).unwrap();
    decline(gx_setup::init_reget_xfb, &mut c, &mut m);

    let mut c = setup(0x802d_268c, 0, &mut m);
    c.gpr[3] = END - 0x16;
    decline(gx_setup::init_tex_obj, &mut c, &mut m);

    let mut c = setup(0x802d_2754, 0, &mut m);
    m.write_u32(OBJ, END - 0x10).unwrap();
    decline(gx_setup::frame_init_vcall1, &mut c, &mut m);

    let mut c = setup(0x802d_2788, 0, &mut m);
    c.gpr[13] = END + 0x4732;
    decline(gx_setup::frame_init_copy_color, &mut c, &mut m);

    // Epilogue and multi-store faults in gx_state and arc_player.
    let mut c = setup(0x802d_2df8, 0, &mut m);
    c.gpr[1] = END - 10;
    decline(gx_state::reset_pe_fog, &mut c, &mut m);

    let mut c = setup(0x802d_2eec, 0, &mut m);
    c.gpr[1] = END - 36;
    decline(gx_state::pixel_fmt_commit, &mut c, &mut m);

    let mut c = setup(0x802d_2f50, 0, &mut m);
    c.gpr[1] = END - 36;
    decline(gx_state::cached_flag_leave::<0xc>, &mut c, &mut m);

    let mut c = setup(0x802d_3064, 0, &mut m);
    c.gpr[1] = END - 20;
    decline(gx_state::cached_dst_alpha_leave, &mut c, &mut m);

    let mut c = setup(0x802d_3308, 0, &mut m);
    c.gpr[1] = END - 20;
    decline(gx_state::reset_efb_commit, &mut c, &mut m);

    let mut c = setup(0x802d_3824, 0, &mut m);
    c.gpr[3] = END - 10;
    decline(arc_player::ctor_init, &mut c, &mut m);

    let mut c = setup(0x802d_386c, 0, &mut m);
    c.gpr[27] = END - 0x4d0;
    decline(arc_player::ctor_finish, &mut c, &mut m);

    let mut c = setup(0x802d_3964, 0, &mut m);
    m.write_u32(OBJ, END - 0x10).unwrap();
    decline(arc_player::open_vcall, &mut c, &mut m);

    let mut c = setup(0x802d_3990, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(arc_player::open_exit, &mut c, &mut m);
}
