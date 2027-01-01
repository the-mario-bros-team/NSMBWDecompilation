//! Differential, aliasing, FP-unavailable and fault-retry checks for NW4R
//! sound manager, AX voice and mix ramp blocks (`0x8026_0f18..0x8026_3768`).

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE};

const STACK: u32 = 0x8002_0800;
const OBJ: u32 = 0x8004_0200;
const VPB: u32 = 0x8005_0200;
const MIX: u32 = 0x8006_0200;
const SDA: u32 = 0x8008_8000;
const SDA2: u32 = 0x8009_8000;
const VTBL: u32 = 0x800a_0200;
const NODE: u32 = 0x800b_0200;
const AX_MGR: u32 = 0x803f_c810;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [
        STACK - 0x200,
        OBJ - 0x100,
        VPB - 0x100,
        MIX - 0x100,
        SDA - 0x5000,
        SDA2 - 0x5000,
        VTBL,
        NODE,
        AX_MGR & !0xfff,
    ] {
        m.mark_code(addr, 0x2000).unwrap();
    }
    m
}

fn fp_samples() -> [f64; 16] {
    [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        123.75,
        -123.75,
        1e-20,
        1e20,
        f64::from_bits(0x3ff0_0000_0000_0001),
        f64::from_bits(0x380f_ffff_e000_0000),
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_1234),
        f64::from_bits(0xfff0_0000_0000_0005),
    ]
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let align = i & 3;
    let vals = [
        0u32,
        1,
        2,
        3,
        4,
        5,
        0x7f,
        0x80,
        0xff,
        0x7fff,
        0x8000,
        0xffff,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX,
        seed,
    ];
    let v = vals[i as usize % vals.len()];
    let fvals = fp_samples();
    let sp = STACK + align;
    let obj = OBJ + align;
    let vpb = VPB + align;
    let mix = MIX + align;
    let r13 = SDA + align;
    let r2 = SDA2 + align;
    let node = NODE + align;
    let vtbl = VTBL + align;

    let mut c = Cpu::new();
    c.pc = pc;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.lr = (seed & !3) | (i & 3);
    c.ctr = seed;
    c.cr = if i & 2 == 0 {
        !seed | (1 << 25)
    } else {
        !seed & !(1 << 25)
    };
    c.xer = seed;
    c.fpscr = seed;
    c.calls = 7;
    c.cycles = 13;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.fpr = std::array::from_fn(|j| {
        [
            fvals[(i as usize * 3 + j) % fvals.len()],
            f64::from_bits(0x3ff0_0000_0000_0000u64 ^ ((j as u64) << 12) ^ u64::from(i)),
        ]
    });

    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = r2;
    c.gpr[3] = obj;
    c.gpr[4] = mix;
    c.gpr[5] = v;
    c.gpr[12] = (0x8026_1200 + align * 4) | (i & 3);
    c.gpr[13] = r13;
    c.gpr[17] = obj;
    c.gpr[18] = mix;
    c.gpr[23] = AX_MGR;
    c.gpr[24] = obj;
    c.gpr[25] = v;
    c.gpr[27] = node;
    c.gpr[28] = node;
    c.gpr[29] = obj;
    c.gpr[30] = obj;
    c.gpr[31] = obj;

    for addr in [
        sp - 0x80,
        obj,
        vpb,
        mix,
        node - 4,
        vtbl,
        AX_MGR,
        r13 - 0x49c0,
        r2 - 0x48c0,
    ] {
        for off in (0..0x140u32).step_by(4) {
            m.write_u32(addr + off, seed.rotate_left(off)).unwrap();
        }
    }

    // Seed pointers, flags, float constants, and equal/unequal halfword tables.
    m.write_u32(obj, if i % 4 == 0 { 0 } else { vpb }).unwrap();
    m.write_u32(obj + 0x10, v).unwrap();
    m.write_u32(obj + 0x14, [0, 1, 2, 3, 4, u32::MAX][i as usize % 6])
        .unwrap();
    m.write_u8(obj + 0x1c, if i & 1 == 0 { 0 } else { v as u8 })
        .unwrap();
    m.write_u32(obj + 0x24, v).unwrap();
    m.write_u32(obj + 0x28, vals[(i as usize + 5) % vals.len()])
        .unwrap();
    m.write_u16(vpb + 0x38, (i % 3) as u16).unwrap();
    m.write_u16(vpb + 0x94, v as u16).unwrap();
    m.write_u8(r13 - 0x4994, [0u8, 1, 0x7f, 0x80, 0xff][i as usize % 5])
        .unwrap();
    m.write_u32(r2 - 0x48a8, (fvals[i as usize % 16] as f32).to_bits())
        .unwrap();
    m.write_u32(r2 - 0x4894, (fvals[(i as usize + 3) % 16] as f32).to_bits())
        .unwrap();
    m.write_u32(AX_MGR, [0, 1, 2, 3][i as usize % 4]).unwrap();
    m.write_u32(AX_MGR + 0x0c, node).unwrap();
    m.write_u32(AX_MGR + 0x14, if i & 1 == 0 { 0 } else { node })
        .unwrap();
    m.write_u32(AX_MGR + 0xb4, if i & 1 == 0 { 0 } else { v })
        .unwrap();
    m.write_u32(AX_MGR + 0xb8, node).unwrap();
    for k in 0..4u32 {
        m.write_u8(AX_MGR + 0xf0 + k, [0, 1, 2, 0xff][i as usize % 4])
            .unwrap();
    }
    m.write_u32(node - 4, vtbl).unwrap();
    m.write_u32(node, node + 16).unwrap();
    m.write_u32(node + 8, (0x8026_1200 + align * 4) | (i & 3))
        .unwrap();
    m.write_u32(vtbl + 0x14, (0x8026_1a80 + align * 4) | (i & 3))
        .unwrap();

    // Seed matching and mismatching halfwords for mix comparison & writeback.
    for ch in 0..12u32 {
        let a = if i & 1 == 0 {
            0
        } else {
            (v.wrapping_add(ch * 17)) as u16
        };
        let b = if (i + ch) % 3 == 0 {
            a
        } else if (i + ch) % 3 == 1 {
            0
        } else {
            a.wrapping_add(0x1234)
        };
        m.write_u16(obj + 0x1e + ch * 2, a).unwrap();
        m.write_u16(mix + ch * 2, b).unwrap();
    }

    match pc {
        0x8026_0fb4 => c.gpr[4] = if i & 1 == 0 { v } else { v.wrapping_add(1) },
        0x8026_10c0 if i >= 48 => {
            let alias = if i & 1 == 0 { sp - 32 } else { sp + 4 };
            c.gpr[2] = alias.wrapping_add(0x48a8 + (i % 4)) | MIRROR;
        }
        0x8026_113c => c.gpr[4] = v,
        0x8026_11fc => c.gpr[31] = node,
        0x8026_1238 => c.gpr[31] = if i & 1 == 0 { c.gpr[30] } else { node },
        0x8026_17d4 if i >= 48 => {
            c.gpr[24] = (sp + 8 + (i % 4)) | MIRROR;
            c.gpr[13] = (sp + 12 + (i % 8)).wrapping_add(0x4994) | MIRROR;
        }
        0x8026_1828 | 0x8026_18e8 | 0x8026_1938 | 0x8026_1aec => c.gpr[29] = i % 4,
        0x8026_189c | 0x8026_18a4 => {
            c.gpr[25] = v;
            c.gpr[30] = vals[(i as usize + 3) % vals.len()];
        }
        0x8026_1a50 | 0x8026_1a68 => {
            c.gpr[23] = 0x8040_0000;
            c.gpr[28] = node;
        }
        0x8026_1aa8 => c.gpr[28] = if i & 1 == 0 { c.gpr[27] } else { node + 4 },
        0x8026_1db0 => c.gpr[3] = if i & 1 == 0 { 0 } else { obj },
        0x8026_1dcc | 0x8026_1ee4 | 0x8026_1f08 | 0x8026_1f40 | 0x8026_1f68 | 0x8026_1f70
        | 0x8026_2598 | 0x8026_2670 | 0x8026_2694 => {
            c.gpr[3] = v;
            c.gpr[4] = vals[(i as usize + 5) % vals.len()];
            c.gpr[30] = vals[(i as usize + 9) % vals.len()];
        }
        0x8026_1eb8 | 0x8026_2648 | 0x8026_3240 => c.gpr[4] = vpb,
        0x8026_1ed8 => c.gpr[3] = if i & 1 == 0 { 0 } else { v },
        0x8026_2874 => {
            c.gpr[4] = if i >= 48 {
                (obj + 4 + (i % 4)).wrapping_sub(0xfe) | MIRROR
            } else {
                vpb
            };
        }
        0x8026_28ec => {
            c.gpr[4] = vpb;
            if i >= 48 {
                // Redirect *(obj) via uncached mirror into another valid VPB address.
                let new_lo = (VPB + 0x100) as u16;
                m.write_u16(obj + 8, new_lo).unwrap();
                m.write_u16(vpb + 0x94, 0).unwrap();
                m.write_u32(obj, (obj + 2 - 0x92) | MIRROR).unwrap();
            } else {
                m.write_u32(obj, vpb).unwrap();
            }
        }
        0x8026_292c | 0x8026_29ac if i >= 48 => {
            c.gpr[31] = (sp + (i % 8)).wrapping_sub(0x16) | MIRROR;
        }
        0x8026_32cc if i >= 48 => {
            c.gpr[17] = (sp + (i % 8)).wrapping_sub(0x16) | MIRROR;
            c.gpr[18] = (sp + 8 + (i % 4)) | MIRROR;
        }
        0x8026_3344 | 0x8026_3378 => {
            c.gpr[0] = v;
            c.gpr[4] = vals[(i as usize + 5) % vals.len()];
            c.gpr[5] = vals[(i as usize + 9) % vals.len()];
        }
        0x8026_35e8 => c.gpr[31] = if i & 1 == 0 { 0 } else { v },
        0x8026_3614 => c.gpr[30] = if i & 1 == 0 { 0 } else { v },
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
        for j in 0..32 {
            assert_eq!(
                c.fpr[j][0].to_bits(),
                expected.fpr[j][0].to_bits(),
                "f{j}.ps0 {pc:x} case {i}"
            );
            assert_eq!(
                c.fpr[j][1].to_bits(),
                expected.fpr[j][1].to_bits(),
                "f{j}.ps1 {pc:x} case {i}"
            );
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.fpscr, expected.fpscr, "fpscr {pc:x} case {i}");
        assert_eq!(c.lr, expected.lr, "lr {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_nw4r_snd_b() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let multi = std::fs::read_to_string(path)
        .expect("profile unavailable")
        .lines()
        .any(|row| row.starts_with("802627c0\t"));
    recorded(
        0x8026_0f18..0x8026_3768,
        if multi { 164 } else { 163 },
        memory,
        select,
        differential,
    );
}

#[test]
fn fp_unavailable_declines() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.msr = 0;
    c.gpr[1] = STACK;
    c.gpr[2] = SDA2;
    c.gpr[3] = OBJ;
    c.gpr[12] = 0x8026_1a80;
    c.gpr[23] = 0x8040_0000;
    c.gpr[28] = NODE;
    m.write_u32(NODE - 4, VTBL).unwrap();
    m.write_u32(VTBL + 0x14, 0x8026_1a80).unwrap();

    decline(ax_mgr::fade_enter, &mut c, &mut m);
    decline(ax_mgr::fade_load_target, &mut c, &mut m);
    decline(ax_mgr::fade_commit, &mut c, &mut m);
    decline(ax_mgr::aux_invoke::<true>, &mut c, &mut m);
    decline(ax_mgr::aux_invoke::<false>, &mut c, &mut m);
}

#[test]
fn update_mix_sync_pointer_redirect_and_fault() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.gpr[4] = VPB;
    c.gpr[31] = OBJ;
    // Redirect the high half of *(OBJ) to an unmapped address (0x8180_xxxx) via store #2.
    m.write_u16(VPB + 0x94, 0).unwrap();
    m.write_u16(OBJ + 8, 0x8180).unwrap();
    m.write_u32(OBJ, (OBJ - 0x92) | MIRROR).unwrap();
    decline(voice::update_mix_sync, &mut c, &mut m);
}

#[test]
fn late_failures_leave_no_writes() {
    let mut c = Cpu::new();
    let mut m = memory();
    c.msr = MSR_FP;

    c.gpr[1] = STACK;
    c.gpr[2] = END + 0x48a8;
    decline(ax_mgr::fade_enter, &mut c, &mut m);

    c.gpr[3] = END - 0x20;
    decline(ax_mgr::fade_commit, &mut c, &mut m);

    c.gpr[1] = STACK;
    c.gpr[24] = OBJ;
    c.gpr[13] = END + 0x4994;
    decline(ax_mgr::aux_copy_ptrs, &mut c, &mut m);

    c.gpr[13] = END - 8 + 0x49a8;
    decline(voice::init_sda_tables, &mut c, &mut m);

    c.gpr[3] = END - 0x40;
    decline(voice::ctor_fields, &mut c, &mut m);

    c.gpr[4] = VPB;
    c.gpr[30] = END - 4;
    decline(voice::set_param_commit, &mut c, &mut m);

    c.gpr[1] = STACK;
    c.gpr[31] = END - 0x28;
    decline(voice::update_mix_pack_lo, &mut c, &mut m);

    c.gpr[1] = STACK;
    c.gpr[31] = END - 0x34;
    decline(voice::update_mix_pack_hi, &mut c, &mut m);

    c.gpr[1] = STACK;
    c.gpr[17] = OBJ;
    c.gpr[18] = END;
    decline(mix::set_mix_copy_cur, &mut c, &mut m);

    c.gpr[1] = END - 0x34;
    c.gpr[17] = OBJ;
    decline(mix::set_mix_store_deltas, &mut c, &mut m);

    c.gpr[17] = OBJ;
    c.gpr[18] = END;
    decline(mix::ramp_delta::<4, 5, 31, 0x02>, &mut c, &mut m);
}
