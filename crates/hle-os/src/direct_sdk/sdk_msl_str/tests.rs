//! Differential checks across all 141 MSL C/C++ runtime, stdio and string
//! blocks (`0x802d_c69c..0x802e_0bf0`), plus standalone fault-retry, FP-disabled
//! and mirror-aliasing tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP, MSR_FP_FORCE, XER_CA, XER_SO};

const STACK: u32 = 0x8002_1000;
const BUF: u32 = 0x8004_0200;
const AUX: u32 = 0x8005_0200;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const FP_TABLE: u32 = 0x802f_d338;
const LOCALE: u32 = 0x8035_0e30;
const JUMP_TABLE: u32 = 0x8035_0e78;
const FRAG_TABLE: u32 = 0x8042_4cf8;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for (addr, len) in [
        (STACK - 0x1000, 0x4000),
        (0x8004_0000, 0x4000),
        (0x8005_0000, 0x4000),
        (SDA - 0x6000, 0x6000),
        (0x802f_d000, 0x1000),
        (0x8035_0000, 0x2000),
        (0x8042_4000, 0x1000),
    ] {
        m.mark_code(addr, len).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let align = i % 4;
    let sp = STACK + align;
    let buf = BUF + align;
    let aux = AUX + align;
    let sda = SDA + align;

    let chars = [
        0u32,
        1,
        2,
        3,
        9,
        10,
        32,
        35,
        37,
        42,
        43,
        45,
        46,
        48,
        65,
        76,
        88,
        100,
        104,
        105,
        106,
        108,
        111,
        116,
        117,
        120,
        122,
        127,
        128,
        255,
        256,
        509,
        510,
        u32::MAX,
    ];
    let val = chars[i as usize % chars.len()];
    let val2 = chars[(i as usize + 11) % chars.len()];

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = 0x802d_f000 | (i & 3);
    c.ctr = [0, 1, 2, 32, u32::MAX, seed][i as usize % 6];
    c.cr = match i % 4 {
        0 => 0,
        1 => 0xffff_ffff,
        2 => 0x8421_8421,
        _ => !seed,
    };
    c.xer = seed;
    c.msr = if i & 1 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.fpscr = seed;
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = [0, 1, 2, 4, 8, 10, 16, 0x37, val][i as usize % 9];
    c.gpr[1] = sp;
    c.gpr[2] = 0x8036_0000;
    c.gpr[3] = buf;
    c.gpr[4] = aux;
    c.gpr[5] = buf + 0x80;
    c.gpr[6] = aux + 0x80;
    c.gpr[7] = buf + 0x100;
    c.gpr[8] = val;
    c.gpr[9] = val2;
    c.gpr[11] = [0, 1, 9, 10, 15, 0xff, u32::MAX][i as usize % 7];
    c.gpr[13] = sda;
    c.gpr[25] = [0, 1, 2, 8, val][i as usize % 5];
    c.gpr[26] = buf + 0x140;
    c.gpr[27] = [0, 1, 4, 16, val2][i as usize % 5];
    c.gpr[28] = buf + 0x180;
    c.gpr[29] = aux + 0x100;
    c.gpr[30] = aux + 0x180;
    c.gpr[31] = buf + 0x200;

    let fp_bits = [
        0.0f64.to_bits(),
        (-0.0f64).to_bits(),
        (-1.5f64).to_bits(),
        1.5f64.to_bits(),
        2_147_483_647.9f64.to_bits(),
        2_147_483_648.0f64.to_bits(),
        4_294_967_295.9f64.to_bits(),
        4_294_967_296.0f64.to_bits(),
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::NAN.to_bits(),
        0x7ff0_0000_0000_0001u64,
        0x0000_0000_0000_0001u64,
        0xfff8_0000_8000_0000u64,
    ];
    c.fpr = std::array::from_fn(|j| {
        [
            f64::from_bits(fp_bits[(j + i as usize) % fp_bits.len()]),
            f64::from_bits(fp_bits[(j + i as usize + 5) % fp_bits.len()]),
        ]
    });

    for base in [
        sp - 0x40,
        buf - 0x20,
        aux - 0x20,
        sda - 0x5ae0,
        sda - 0x46c0,
        FRAG_TABLE - 0x10,
    ] {
        for off in (0..0x280).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off)).unwrap();
        }
    }

    // Fixed SDK data tables.
    m.write_u64(FP_TABLE, 0.0f64.to_bits()).unwrap();
    m.write_u64(FP_TABLE + 8, 4_294_967_296.0f64.to_bits())
        .unwrap();
    m.write_u64(FP_TABLE + 16, 2_147_483_648.0f64.to_bits())
        .unwrap();
    m.write_u32(LOCALE + 0x38, aux).unwrap();
    m.write_u32(aux + 8, aux + 0x200).unwrap();
    for off in (0..0x200).step_by(2) {
        m.write_u16(aux + 0x200 + off, ((off + i) as u16) & 0x0f)
            .unwrap();
    }
    for idx in 0..64u32 {
        m.write_u32(JUMP_TABLE + idx * 4, 0x802d_f84c + ((idx % 7) << 2))
            .unwrap();
    }
    m.write_u32(FRAG_TABLE + 8, [0, 1, u32::MAX, seed][i as usize % 4])
        .unwrap();

    // Populate common fields with branch-covering values.
    m.write_u8(buf, val as u8).unwrap();
    m.write_u8(buf + 1, val as u8).unwrap();
    m.write_u8(aux + 1, val2 as u8).unwrap();
    m.write_u32(buf, [0, 1, i32::MIN as u32, seed][i as usize % 4])
        .unwrap();
    m.write_u32(buf + 4, [0, 1, u32::MAX, seed][i as usize % 4])
        .unwrap();
    m.write_u32(buf + 8, [0, 1, u32::MAX, seed][i as usize % 4])
        .unwrap();
    m.write_u32(
        sda.wrapping_add(0xffff_a528),
        [(-2i32) as u32, 0, 1, seed][i as usize % 4],
    )
    .unwrap();
    m.write_u32(sp + 8, [0, 1, 8, seed][i as usize % 4])
        .unwrap();
    m.write_u32(sp + 0x10, [0, 509, 510, u32::MAX, seed][i as usize % 5])
        .unwrap();
    m.write_u32(sp + 0x18, [0, 1, 4, seed][i as usize % 4])
        .unwrap();
    m.write_u8(sp + 0xa, [0, 1][i as usize % 2]).unwrap();
    m.write_u8(sp + 0xc, [0, 3, 9, 10][i as usize % 4]).unwrap();

    let f = c.gpr[28];
    m.write_u32(
        f + 4,
        [
            0,
            0x0040_0000,
            0x0100_0000,
            0x0200_0000,
            0x0400_0000,
            0x1800_0000,
            0x0800_0000,
            seed,
        ][i as usize % 8],
    )
    .unwrap();
    m.write_u32(f + 8, [0, 0x2000_0000, 0x4000_0000, seed][i as usize % 4])
        .unwrap();
    m.write_u8(f + 0xa, [0, 1][i as usize % 2]).unwrap();
    m.write_u32(f + 0x1c, buf).unwrap();
    m.write_u32(f + 0x20, [0, 16, 64, seed][i as usize % 4])
        .unwrap();
    m.write_u32(f + 0x24, if i & 1 == 0 { buf } else { buf + 8 })
        .unwrap();
    m.write_u32(f + 0x28, [0, 1, 16, seed][i as usize % 4])
        .unwrap();

    let fmt = c.gpr[5];
    m.write_u8(fmt, [0, 1, 2, 3][i as usize % 4]).unwrap();
    m.write_u8(fmt + 1, [0, 1, 2, 3][i as usize % 4]).unwrap();
    m.write_u8(fmt + 3, [0, 1][i as usize % 2]).unwrap();
    m.write_u8(
        fmt + 5,
        [b'd', b'i', b'o', b'u', b'x', b'X'][i as usize % 6],
    )
    .unwrap();
    m.write_u32(fmt + 0xc, [0, 1, 509, 510, u32::MAX][i as usize % 5])
        .unwrap();

    match pc {
        0x802d_c6b8 | 0x802d_c6fc | 0x802d_c76c => {
            c.gpr[4] = [0, 1, 2, 3, 4, u32::MAX][i as usize % 6];
        }
        0x802d_c71c => {
            c.gpr[7] = [0, 7, 8, 9, u32::MAX][i as usize % 5];
            c.gpr[0] = [0, 8, i32::MAX as u32, i32::MIN as u32][i as usize % 4];
        }
        0x802d_c9fc | 0x802d_ca0c => {
            c.gpr[30] = [0, 1, 2, 5, u32::MAX][i as usize % 5];
        }
        0x802d_ca18 => {
            c.gpr[4] = [0, 1, 509, 510, u32::MAX][i as usize % 5];
        }
        0x802d_cc4c if i >= 48 => {
            c.gpr[1] = (FP_TABLE + 0x10 + (i % 3) * 8) | MIRROR;
        }
        0x802d_d1ec => {
            c.gpr[5] = [0, 1, 15, 31, 32, 33, 48, 63, 64, 65, 95, u32::MAX][i as usize % 12];
        }
        0x802d_d2e0 if i >= 48 => {
            c.gpr[1] = (sda.wrapping_add(0xffff_a528).wrapping_add(0x10)) | MIRROR;
        }
        0x802d_d308 if i >= 48 => {
            c.gpr[1] = (sda.wrapping_add(0xffff_a528).wrapping_sub(0x14)) | MIRROR;
        }
        0x802d_e55c if i >= 48 => {
            c.gpr[1] = (buf.wrapping_add(0x24)) | MIRROR;
        }
        0x802d_e588 if i >= 48 => {
            c.gpr[30] = (buf.wrapping_add(0x28).wrapping_sub(0x48)) | MIRROR;
        }
        0x802d_e5b8 | 0x802d_e640 | 0x802d_e7c0 | 0x802d_e844 => {
            c.gpr[3] = [0, 1, u32::MAX, i32::MIN as u32][i as usize % 4];
        }
        0x802d_e5a8 | 0x802d_e768 => {
            c.gpr[31] = [0, 1, u32::MAX][i as usize % 3];
        }
        0x802d_e794 if i >= 48 => {
            c.gpr[1] = (f.wrapping_add(4).wrapping_sub(8)) | MIRROR;
        }
        0x802d_e7ac => {
            c.gpr[5] = [0, 1, u32::MAX][i as usize % 3];
        }
        0x802d_e7f0 if i >= 48 => {
            c.gpr[1] = (f.wrapping_add(0x24).wrapping_sub(8)) | MIRROR;
        }
        0x802d_e824 => {
            c.gpr[25] = [0, 1, u32::MAX][i as usize % 3];
        }
        0x802d_e864 | 0x802d_e87c | 0x802d_e74c => {
            c.gpr[30] = [0, 1, 16, u32::MAX][i as usize % 4];
        }
        0x802d_e8fc if i >= 48 => {
            c.gpr[1] = (f.wrapping_add(0x28).wrapping_sub(0x14 + 4 * (i % 8))) | MIRROR;
        }
        0x802d_f050 | 0x802d_f07c => {
            c.gpr[4] = [val & 0xff, 0, 1, 0xff][i as usize % 4];
        }
        0x802d_f05c | 0x802d_f088 => {
            c.gpr[5] = [0, 1, 2, i32::MIN as u32, u32::MAX][i as usize % 5];
        }
        0x802d_f0a8 | 0x802d_f0b8 => {
            c.gpr[6] = buf;
            c.gpr[7] = if i & 1 == 0 { buf | MIRROR } else { aux };
        }
        0x802d_f0d4 => {
            c.gpr[4] = [0, 1, 2, i32::MIN as u32, u32::MAX][i as usize % 5];
        }
        0x802d_f4b8 if i >= 48 => {
            c.gpr[3] = (sp.wrapping_sub(0x30).wrapping_sub(1)) | MIRROR;
        }
        0x802d_f534..=0x802d_f824
            if pc != 0x802d_f600
                && pc != 0x802d_f6a4
                && pc != 0x802d_f6bc
                && pc != 0x802d_f6c8
                && pc != 0x802d_f6e0 =>
        {
            c.gpr[6] = val;
            if pc == 0x802d_f64c {
                c.gpr[6] = i % 256;
            }
        }
        0x802d_f834 => {
            c.gpr[0] = i % 56;
        }
        0x802d_fa34 if i >= 48 => {
            c.gpr[30] = (sp.wrapping_add(0x24 + 4 * (i % 4))) | MIRROR;
        }
        0x802d_fa74 | 0x802d_faf0 | 0x802d_fb3c | 0x802d_fb48 | 0x802d_fb78 | 0x802d_fb80 => {
            c.gpr[3] = [0, 1, 9, 10, 15, 16, 100, i32::MIN as u32, u32::MAX][i as usize % 9];
            c.gpr[6] = aux + 0x80;
            c.gpr[4] = aux + 0x90;
        }
        0x802d_fac4..=0x802d_fadc => {
            c.gpr[9] = [b'd', b'i', b'o', b'u', b'x', b'X', 0][i as usize % 7] as u32;
        }
        0x802d_fc40 => {
            c.gpr[7] = [0, 1, 509, 510, u32::MAX][i as usize % 5];
        }
        _ => {}
    }

    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0u32..64 {
        let mut c = setup(pc, i, m);
        setup(pc, i, oracle);
        m.clear_dirty();
        oracle.clear_dirty();
        let mut expected = c.clone();
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:#x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "block {pc:#x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        assert_eq!(c.gpr, expected.gpr, "gpr {pc:#x} case {i}");
        assert_eq!(c.cr, expected.cr, "cr {pc:#x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:#x} case {i}");
        assert_eq!(c.fpscr, expected.fpscr, "fpscr {pc:#x} case {i}");
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_msl_str_blocks_match_steps_and_reject_patches() {
    recorded(0x802d_c69c..0x802e_0bf0, 141, memory, select, differential);
}

#[test]
fn fp_blocks_decline_when_fp_unavailable() {
    let mut m = memory();
    for (pc, run) in [
        (0x802d_cc4c, runtime::cvt_fp2unsigned_entry as Native),
        (0x802d_cc7c, runtime::cvt_fp2unsigned_cmp_half),
        (0x802d_cc8c, runtime::cvt_fp2unsigned_trunc),
    ] {
        let mut c = setup(pc, 0, &mut m);
        c.msr = 0;
        decline(run, &mut c, &mut m);
    }
}

#[test]
fn shl2i_edge_shifts_and_carry() {
    let mut m = memory();
    for (shift, want_hi, want_lo, want_ca) in [
        (0, 0x1234_5678, 0x9abc_def0, false),
        (4, 0x2345_6789, 0xabcd_ef00, false),
        (31, 0x4d5e_6f78, 0x0000_0000, false),
        (32, 0x9abc_def0, 0x0000_0000, true),
        (36, 0xabcd_ef00, 0x0000_0000, true),
        (63, 0x0000_0000, 0x0000_0000, true),
        (64, 0x1234_5678, 0x9abc_def0, true),
    ] {
        let mut c = Cpu::new();
        c.gpr[3] = 0x1234_5678;
        c.gpr[4] = 0x9abc_def0;
        c.gpr[5] = shift;
        c.lr = 0x8000_1237;
        c.xer = XER_SO;
        assert_eq!(runtime::shl2i(&mut c, &mut m), Some(0x8000_1234));
        assert_eq!((c.gpr[3], c.gpr[4]), (want_hi, want_lo));
        assert_eq!(c.xer & XER_CA != 0, want_ca);
        assert_eq!(c.xer & XER_SO, XER_SO);
    }
}

#[test]
fn bad_memory_addresses_decline_without_side_effects() {
    let mut m = memory();
    for (run, reg, offset, wide) in [
        (runtime::strlen_entry as Native, 3, 0, false),
        (runtime::strlen_loop, 4, 1, false),
        (runtime::va_arg_entry, 3, 0, false),
        (runtime::va_arg_reg_slot, 6, 0, false),
        (runtime::register_global_object, 5, 8, true),
        (runtime::construct_array_entry, 1, -0x30, true),
        (runtime::check_triple_zero, 3, 8, true),
        (runtime::cvt_fp2unsigned_trunc, 1, 8, true),
        (runtime::init_cpp_exc_entry, 13, -0x5ad8, true),
        (runtime::init_cpp_exc_leave, 1, 0x14, true),
        (runtime::register_fragment_store, 5, 8, true),
        (file_io::prep_buffer, 3, 0x34, true),
        (file_io::flush_buffer_entry, 3, 0x24, true),
        (file_io::flush_buffer_call, 30, 0x48, true),
        (file_io::fwrite_entry, 1, -0x30, true),
        (file_io::fwrite_enter_write_state, 28, 8, true),
        (file_io::fwrite_chunk_size, 1, 8, true),
        (file_io::fwrite_advance_buffer, 28, 0x28, true),
        (file_io::fwrite_mark_error, 28, 0x28, true),
        (file_io::fwrite_clear_and_leave, 1, 0x34, true),
        (file_io::fwrite_leave, 1, 0x34, true),
        (mem_ops::memchr_step::<1>, 3, 1, false),
        (mem_ops::memchr_step::<-1>, 3, -1, false),
        (mem_ops::memcmp_step, 7, 1, false),
        (mem_ops::memcmp_diff, 7, 0, false),
        (printf_fmt::set_default_handler, 13, -0x4688, true),
        (printf_fmt::parse_format_entry, 3, 1, false),
        (printf_fmt::check_isdigit, 4, 8, true),
        (printf_fmt::precision_dot, 1, 0xa, false),
        (printf_fmt::store_star_precision, 1, 0x14, true),
        (printf_fmt::parse_format_leave, 30, 0xc, true),
        (long2str::entry, 4, -1, false),
        (long2str::hex_digit_step, 5, 1, false),
        (long2str::emit_digit::<true>, 6, -1, false),
        (long2str::emit_digit::<false>, 6, -1, false),
        (long2str::check_precision_limit, 5, 0xc, true),
    ] {
        let addrs: &[u32] = if wide {
            &[0xcc00_0000, 0x8180_0000, 0x817f_fffe]
        } else {
            &[0xcc00_0000, 0x8180_0000]
        };
        for &bad in addrs {
            let mut c = setup(0x802d_c69c, 0, &mut m);
            c.gpr[reg] = bad.wrapping_sub_signed(offset);
            decline(run, &mut c, &mut m);
        }
    }
}
