//! Differential, aliasing, floating-point and fault-retry checks for sound SDK blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE};

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const OBJ2: u32 = 0x8005_0200;
const VTBL: u32 = 0x8006_0200;
const SDA: u32 = 0x8008_0000;
const SDA2: u32 = 0x8009_0000;
const GLOBALS: u32 = 0x8037_8000;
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
        SDA2 - 0x6000,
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
        15,
        16,
        22,
        23,
        24,
        0x7f,
        0x80,
        0xff,
        0x7fff_ffff,
        0x8000_0000,
        0x8000_0001,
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
    c.calls = 5;
    c.cycles = 3;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.fpr = std::array::from_fn(|j| [j as f64 + 0.25, -(j as f64) - 0.5]);

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = sda2;
    c.gpr[3] = obj;
    c.gpr[4] = v;
    c.gpr[6] = obj;
    c.gpr[7] = (i % 16) * 100;
    c.gpr[13] = sda;
    c.gpr[30] = obj;
    c.gpr[31] = obj2;

    for off in (0..=0x980).step_by(4) {
        let w = seed.rotate_left(off % 31) ^ off;
        m.write_u32(obj + off, w).unwrap();
        m.write_u32(obj2 + off, !w).unwrap();
    }
    for off in (0..=0x100).step_by(4) {
        m.write_u32(sp - 48 + off, seed.rotate_left(off % 31))
            .unwrap();
        m.write_u32(vtbl + off, (seed.rotate_left(off % 31) & !3) | (i & 3))
            .unwrap();
    }
    for off in [
        0x0u32, 0x10, 0x60, 0x68, 0x5bc, 0x904, 0x908, 0x910, 0x91c, 0x950,
    ] {
        m.write_u32(obj + off, v).unwrap();
        m.write_u32(obj2 + off, v).unwrap();
    }
    for off in [0x64u32, 0x8f2, 0x8f4, 0x93c, 0x940, 0x942, 0x96c] {
        m.write_u8(obj + off, v as u8).unwrap();
        m.write_u8(obj2 + off, v as u8).unwrap();
    }
    m.write_u32(obj, vtbl).unwrap();
    m.write_u32(obj + 0x74, obj2).unwrap();
    m.write_u32(sp + 8, if i % 3 == 0 { 0 } else { obj })
        .unwrap();
    m.write_u32(sp + 12, obj2).unwrap();

    for off in [
        0x61e8u32, 0x51f8, 0x51f4, 0x51e0, 0x51dc, 0x51d8, 0x51d4, 0x51d0, 0x51cc,
    ] {
        m.write_u32(sda - off, if i % 3 == 0 { 0 } else { obj })
            .unwrap();
    }
    m.write_u32(sda - 0x51f8, obj).unwrap();
    m.write_u32(sda - 0x51d0, obj).unwrap();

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
    for (k, off) in [0x52e8u32, 0x51a8, 0x51a4].into_iter().enumerate() {
        m.write_u32(sda2 - off, floats[(i as usize + k) % floats.len()])
            .unwrap();
    }

    m.write_u8(0x8037_8070, v as u8).unwrap();
    m.write_u8(0x8037_8071, (v.rotate_right(1)) as u8).unwrap();
    m.write_u32(0x8037_8730, v).unwrap();
    m.write_u32(0x8037_8738, v).unwrap();
    m.write_u32(0x8037_873c, obj).unwrap();
    m.write_u32(0x8037_8c00, v).unwrap();
    m.write_u32(0x8037_8c08, v).unwrap();
    m.write_u32(0x8037_8c0c, v.rotate_left(1)).unwrap();

    match pc {
        0x8019_0f00 if i >= 48 => {
            c.gpr[1] = (0x8037_8070 + 16) | MIRROR;
        }
        0x8019_0f48 => {
            c.gpr[31] = if i >= 48 {
                (0x8037_8071u32.wrapping_add(0x7f90)) | MIRROR
            } else {
                0x8038_0000
            };
        }
        0x8019_0f84 => {
            c.gpr[30] = if i >= 48 {
                (sp + 8 + (i % 16)).wrapping_add(0x7f8f) | MIRROR
            } else {
                0x8038_0000
            };
        }
        0x8019_1d20 if i >= 48 => {
            c.gpr[1] = (0x8037_8730 + 32) | MIRROR;
        }
        0x8019_2a9c | 0x8019_2ac0 | 0x8019_4cb0 | 0x8019_59e0 => c.gpr[31] = v,
        0x8019_3f00 => {
            c.gpr[3] = (i % 16) as u32;
            if i >= 48 {
                c.gpr[1] = (0x8037_873c + 4) | MIRROR;
                c.gpr[31] = obj2;
            }
        }
        0x8019_4600 => c.gpr[30] = v,
        0x8019_4950 | 0x8019_b180 | 0x8019_b440 | 0x8019_ddd0 => {
            let off = match pc {
                0x8019_4950 => 0x51f8,
                0x8019_b180 => 0x51e0,
                0x8019_b440 => 0x51d8,
                _ => 0x51d0,
            };
            m.write_u32(sda - off, v).unwrap();
            if i >= 48 {
                c.gpr[1] = (sda - off - 4) | MIRROR;
            }
        }
        0x8019_4970 | 0x8019_4bcc | 0x8019_4c0c | 0x8019_4ca4 | 0x8019_59d4 | 0x8019_6488
        | 0x8019_64b0 | 0x8019_b1a0 | 0x8019_b460 | 0x8019_b6d0 | 0x8019_b6ec | 0x8019_bbc4
        | 0x8019_ddf0 => c.gpr[3] = v,
        0x8019_497c | 0x8019_b1ac | 0x8019_b46c | 0x8019_ddfc if i >= 48 => {
            let off = match pc {
                0x8019_497c => 0x51f8,
                0x8019_b1ac => 0x51e0,
                0x8019_b46c => 0x51d8,
                _ => 0x51d0,
            };
            c.gpr[1] = (sda - off - 20) | MIRROR;
        }
        0x8019_49f4 if i >= 48 => {
            c.gpr[31] = (obj + 0x8f8) | MIRROR;
        }
        0x8019_4a74 if i >= 48 => {
            c.gpr[1] = (obj + 0x950 - 8) | MIRROR;
        }
        0x8019_643c => {
            m.write_u32(sp + 8, obj).unwrap();
        }
        0x8019_64d4 if i >= 48 => {
            c.gpr[31] = (sp + 12 + (i % 4)).wrapping_sub(0x96c) | MIRROR;
        }
        0x8019_69b0 if i >= 48 => {
            c.gpr[1] = (sda - 0x51d0 + 4) | MIRROR;
            c.gpr[31] = obj2;
        }
        0x8019_bba0 if i >= 48 => {
            c.gpr[1] = (sda - 0x51f8 + 4) | MIRROR;
            c.gpr[31] = obj2;
        }
        0x8019_bbcc if i >= 48 => {
            c.gpr[31] = (vtbl + 0x94).wrapping_sub(0x3a) | MIRROR;
        }
        0x8019_bc00 if i >= 48 => {
            c.gpr[1] = (sda - 0x61e8 - 12) | MIRROR;
        }
        0x8019_de48 if i >= 48 => {
            c.gpr[1] = (obj2 + 0x10 - 12) | MIRROR;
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
fn recorded_sdk_snd() {
    recorded(0x8019_0f00..0x8019_f0b0, 153, memory, select, differential)
}

#[test]
fn fp_unavailable_declines_without_side_effects() {
    let mut m = memory();
    let mut c = setup(0x8019_49f4, 0, &mut m);
    c.msr = 0;
    decline(manager::ctor_fields, &mut c, &mut m);
    decline(manager::setup_volume, &mut c, &mut m);
    decline(scene::ctor_c_fields, &mut c, &mut m);
    decline(scene::fade_call::<0x51a8>, &mut c, &mut m);
    decline(scene::fade_call::<0x51a4>, &mut c, &mut m);
}

#[test]
fn bad_addresses_decline_without_partial_writes() {
    let mut m = memory();

    let mut c = setup(0x8019_0f00, 0, &mut m);
    c.gpr[1] = END + 4;
    decline(driver::sinit_entry, &mut c, &mut m);
    decline(driver::voice_enter, &mut c, &mut m);
    decline(driver::update_enter, &mut c, &mut m);
    decline(driver::list_enter, &mut c, &mut m);
    decline(manager::setup_enter, &mut c, &mut m);
    decline(playback::handle_enter, &mut c, &mut m);
    decline(scene::guard_enter, &mut c, &mut m);

    // Late-stage pointer-chain faults after pending stack/object stores.
    let mut c = setup(0x8019_3f00, 0, &mut m);
    c.gpr[3] = 0;
    m.write_u32(0x8037_873c, END - 10).unwrap();
    decline(driver::channel_entry, &mut c, &mut m);

    let mut c = setup(0x8019_69b0, 0, &mut m);
    m.write_u32(c.gpr[13] - 0x51d0, END - 18).unwrap();
    decline(playback::scene_id_check, &mut c, &mut m);

    let mut c = setup(0x8019_bba0, 0, &mut m);
    m.write_u32(c.gpr[13] - 0x51f8, END - 0x5be).unwrap();
    decline(scene::stop_enter, &mut c, &mut m);

    let mut c = setup(0x8019_bbcc, 0, &mut m);
    m.write_u32(OBJ, END - 0x96).unwrap();
    decline(scene::stop_vcall, &mut c, &mut m);

    // Late field/stack faults on multi-store constructors and epilogues.
    let mut c = setup(0x8019_49f4, 0, &mut m);
    c.gpr[30] = END - 0x94a;
    decline(manager::ctor_fields, &mut c, &mut m);

    let mut c = setup(0x8019_4a74, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(manager::ctor_finish, &mut c, &mut m);

    let mut c = setup(0x8019_b4f0, 0, &mut m);
    c.gpr[3] = END - 0x44;
    decline(scene::ctor_b_fields, &mut c, &mut m);

    let mut c = setup(0x8019_b660, 0, &mut m);
    c.gpr[1] = END - 4;
    decline(scene::start_enter, &mut c, &mut m);

    let mut c = setup(0x8019_de48, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(scene::ctor_c_fields, &mut c, &mut m);

    let mut c = setup(0x8019_497c, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(singleton_store::<0x51f8, 2268>, &mut c, &mut m);

    let mut c = setup(0x8019_64d4, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(playback::handle_store_exit, &mut c, &mut m);

    let mut c = setup(0x8019_bc00, 0, &mut m);
    c.gpr[1] = END - 22;
    decline(scene::stop_exit, &mut c, &mut m);

    let mut c = setup(0x8019_e8a0, 0, &mut m);
    c.gpr[30] = END - 0x62;
    decline(scene::fade_commit, &mut c, &mut m);

    let mut c = setup(0x8019_1d68, 0, &mut m);
    c.gpr[7] = END.wrapping_sub(OBJ2);
    decline(driver::voice_probe::<false>, &mut c, &mut m);
}
