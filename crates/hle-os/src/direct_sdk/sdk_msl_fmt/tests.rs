//! Differential checks across all 151 MSL formatting, string and console I/O
//! blocks, plus standalone fault-retry and mirror-aliasing tests.

use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{XER_CA, XER_SO};

const STACK: u32 = 0x8002_1000;
const BUF_A: u32 = 0x8004_0200;
const BUF_B: u32 = 0x8004_1200;
const TABLE: u32 = 0x8004_2000;
const SDA: u32 = 0x8008_0000;
const MIRROR: u32 = 0x4000_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for (addr, len) in [
        (STACK - 0x1000, 0x3000),
        (0x8004_0000, 0x4000),
        (SDA - 0x5000, 0x6000),
    ] {
        m.mark_code(addr, len).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let n = i % 4;
    let vals = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        32,
        37,
        43,
        45,
        0x53,
        0x54,
        0x2000_0000,
        0x7fff_ffff,
        0x8000_0000,
        u32::MAX,
    ];
    let v = vals[i as usize % vals.len()];
    let sp = STACK + n;
    let a = BUF_A + n;
    let b = BUF_B + ((i / 4) % 4);
    let sda = SDA + n;

    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed | (i & 3);
    c.ctr = seed;
    c.cr = if i & 1 != 0 {
        !seed | (1 << 25)
    } else {
        !seed & !(1 << 25)
    };
    c.xer = (seed & !(XER_SO | XER_CA))
        | if i & 2 != 0 { XER_SO } else { 0 }
        | if i & 4 != 0 { XER_CA } else { 0 };
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[3] = a;
    c.gpr[4] = b;
    c.gpr[5] = v;
    c.gpr[6] = v;
    c.gpr[7] = a;
    c.gpr[13] = sda;
    c.gpr[15] = a;
    c.gpr[16] = v;
    c.gpr[18] = b;
    c.gpr[19] = v;
    c.gpr[20] = TABLE.wrapping_sub(0xf58);
    c.gpr[25] = seed | (i & 3);
    c.gpr[27] = a;
    c.gpr[28] = a;
    c.gpr[29] = v;
    c.gpr[30] = b;
    c.gpr[31] = v;

    for base in [sp - 0x300, sp, BUF_A, BUF_B, TABLE, sda - 0x4700] {
        for off in (0..0x300).step_by(4) {
            m.write_u32(base + off, seed.rotate_left(off)).unwrap();
        }
    }

    // Format struct fields at sp + 0x70..0x80 and string/word samples.
    let mod_vals = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 32, 37, 43, 45, 0x80, 0xff];
    m.write_u8(sp + 0x70, mod_vals[i as usize % mod_vals.len()])
        .unwrap();
    m.write_u8(sp + 0x72, if i & 1 == 0 { 0 } else { 1 })
        .unwrap();
    m.write_u8(sp + 0x73, if i & 2 == 0 { 0 } else { 1 })
        .unwrap();
    m.write_u8(sp + 0x74, mod_vals[(i as usize + 1) % mod_vals.len()])
        .unwrap();
    m.write_u8(
        sp + 0x75,
        [0, 36, 37, 38, 100, 115, 120, 121, 0xff][i as usize % 9],
    )
    .unwrap();
    m.write_u32(sp + 0x78, v).unwrap();
    m.write_u32(sp + 0x7c, v).unwrap();

    let word_samples = [
        0x0000_0000,
        0x0041_4243,
        0x4100_4243,
        0x4142_0043,
        0x4142_4300,
        0x4142_4344,
        0x0101_0101,
        0x8080_8080,
        0x7f7f_7f7f,
        0xffff_ffff,
    ];
    let ws = word_samples[i as usize % word_samples.len()];
    m.write_u32(a, ws).unwrap();
    m.write_u32(a + 4, ws).unwrap();
    m.write_u32(b, if i & 1 == 0 { ws } else { seed }).unwrap();
    m.write_u32(b + 4, if i & 2 == 0 { ws } else { !seed })
        .unwrap();
    m.write_u8(a, mod_vals[i as usize % mod_vals.len()])
        .unwrap();
    m.write_u8(a + 1, mod_vals[(i as usize + 2) % mod_vals.len()])
        .unwrap();
    m.write_u8(
        b,
        if i & 1 == 0 {
            mod_vals[i as usize % mod_vals.len()]
        } else {
            mod_vals[(i as usize + 3) % mod_vals.len()]
        },
    )
    .unwrap();
    m.write_u8(
        b + 1,
        if i & 2 == 0 {
            mod_vals[(i as usize + 2) % mod_vals.len()]
        } else {
            mod_vals[(i as usize + 5) % mod_vals.len()]
        },
    )
    .unwrap();
    m.write_u32(a + 4, v).unwrap();
    m.write_u32(a + 8, vals[(i as usize + 4) % vals.len()])
        .unwrap();
    m.write_u32(sda - 0x4690, if i & 1 == 0 { 0 } else { v })
        .unwrap();

    // Per-block targeting for edge cases, switch tables, and mirror aliasing.
    match pc {
        0x802e_0c44 | 0x802e_0c58 | 0x802e_0c7c | 0x802e_0cac | 0x802e_0e3c | 0x802e_0f98
        | 0x802e_1190 | 0x802e_1418 | 0x802e_1594 | 0x802e_179c | 0x802e_1888 | 0x802e_44f8
        | 0x802e_45a0 | 0x802e_45c4 | 0x802e_45d4 => {
            c.gpr[3] = v;
        }
        0x802e_0c8c => {
            c.gpr[3] = if i & 1 == 0 { c.gpr[15] } else { v };
        }
        0x802e_0ce0 => {
            c.gpr[0] = i % 32;
        }
        0x802e_1104 | 0x802e_1130 | 0x802e_1794 | 0x802e_1880 => {
            c.gpr[18] = v;
            c.gpr[27] = v;
            c.gpr[28] = v;
        }
        0x802e_12fc if i >= 48 => {
            // Alias r18 with sp + 9 via uncached mirror.
            c.gpr[18] = (sp + 9) | MIRROR;
            c.gpr[3] = [0, 32, 43, 45, 0x80, 0xff][i as usize % 6];
        }
        0x802e_14c8 => {
            c.gpr[3] = if i & 1 == 0 { c.gpr[31] } else { v };
        }
        0x802e_14f4 if i >= 48 => {
            // Alias __StringWrite destination struct with pushed stack frame.
            c.gpr[3] = (sp - 16) | MIRROR;
        }
        0x802e_1538 if i >= 48 => {
            // Alias r30 + 8 with saved register / LR slot on stack.
            let target = sp + [8, 12, 20][i as usize % 3];
            c.gpr[30] = target.wrapping_sub(8) | MIRROR;
        }
        0x802e_17a4 => {
            c.gpr[28] = a;
            c.gpr[3] = i % 32;
        }
        0x802e_1890 => {
            c.gpr[27] = a;
            c.gpr[3] = i % 32;
        }
        0x802e_1990 => {
            m.write_u32(b, ws).unwrap();
        }
        0x802e_19b0 | 0x802e_19b4 => {
            m.write_u32(b + 4, ws).unwrap();
            c.gpr[5] = if i & 1 == 0 { 0x8080_8080 } else { v };
            c.gpr[8] = ws;
            if i >= 48 {
                // Mirror and partial-overlap alias between stwu and lwzu.
                let off = i % 4;
                let base = if pc == 0x802e_19b0 { b + 4 } else { b };
                c.gpr[7] = (base + off) | MIRROR;
            }
        }
        0x802e_19d0 => {
            if i >= 48 {
                c.gpr[7] = b.wrapping_sub(4) | MIRROR;
            }
        }
        0x802e_19e4 => {
            if i >= 48 {
                c.gpr[7] = b | MIRROR;
            }
        }
        0x802e_1a08 => {
            c.gpr[6] = if i >= 48 { b | MIRROR } else { a };
        }
        0x802e_1a20 => {
            c.gpr[6] = a;
            c.gpr[5] = [0, 1, 2, 3, 0x8000_0000, u32::MAX][i as usize % 6];
        }
        0x802e_1a24 | 0x802e_1a30 => {
            c.gpr[5] = [0, 1, 2, 3, 0x8000_0000, u32::MAX][i as usize % 6];
        }
        0x802e_1af4 => {
            c.gpr[6] = [0, 1, 2, 3, 4, 0x8000_0000, u32::MAX][i as usize % 7];
        }
        0x802e_1b30 => {
            m.write_u32(a + 1, ws).unwrap();
            m.write_u32(b + 1, if i & 1 == 0 { ws } else { seed })
                .unwrap();
        }
        0x802e_1b38 => {
            m.write_u32(a, ws).unwrap();
            m.write_u32(b, if i & 1 == 0 { ws } else { seed }).unwrap();
        }
        0x802e_1b60 => {
            m.write_u32(a + 4, ws).unwrap();
            m.write_u32(b + 4, if i & 1 == 0 { ws } else { !seed })
                .unwrap();
            c.gpr[6] = if i & 1 == 0 { 0x8080_8080 } else { v };
        }
        0x802e_1b78 => {
            c.gpr[7] = ws;
            c.gpr[8] = if i & 1 == 0 { ws } else { !ws };
        }
        0x802e_1c00 => {
            c.gpr[6] = [0, 1, 2, 3, 0x8000_0000, u32::MAX][i as usize % 6];
        }
        0x802e_1c1c => {
            c.gpr[4] = if i & 1 == 0 { c.gpr[0] } else { v };
        }
        0x802e_4500 => {
            let modes = [0, 1 << 22, 7 << 22, 0x0010_0000, 0x0020_0000, u32::MAX];
            m.write_u32(a + 4, modes[i as usize % modes.len()]).unwrap();
        }
        0x802e_4514 => {
            c.gpr[5] = [0, 1 << 20, 2 << 20, 3 << 20, u32::MAX][i as usize % 5];
        }
        0x802e_4530 => {
            c.gpr[4] = [0, 1, -1i32 as u32, i32::MIN as u32, i32::MAX as u32][i as usize % 5];
        }
        _ => {}
    }

    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64u32 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            assert!(expected.step(oracle).is_ok(), "oracle {pc:x} case {i}");
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_msl_fmt() {
    recorded(0x802e_0bf0..0x802e_5db8, 151, memory, select, differential);
}

#[test]
fn decline_unmapped_without_side_effects() {
    let mut m = memory();
    let mut c = Cpu::new();
    c.gpr[1] = STACK;
    c.gpr[3] = BUF_A;
    c.gpr[4] = BUF_B;
    c.gpr[6] = BUF_A;
    c.gpr[7] = BUF_A;
    c.gpr[13] = SDA;
    c.gpr[15] = BUF_A;
    c.gpr[18] = BUF_B;
    c.gpr[20] = TABLE.wrapping_sub(0xf58);
    c.gpr[30] = BUF_A;

    // __pformatter prologue/epilogue and multi-load/store blocks.
    c.gpr[1] = END - 4;
    decline(pformatter::enter, &mut c, &mut m);
    decline(pformatter::exit::<true>, &mut c, &mut m);
    c.gpr[1] = END - 0x74;
    decline(pformatter::load_int_arg, &mut c, &mut m);
    decline(pformatter::format_int::<0x50>, &mut c, &mut m);
    c.gpr[1] = STACK;

    // store_pad_check_plus: late fault on r18 must not write sp + 9.
    c.gpr[18] = END;
    decline(pformatter::store_pad_check_plus, &mut c, &mut m);
    c.gpr[18] = BUF_B;

    // __StringWrite: late fault must not push stack or update written count.
    c.gpr[3] = END - 8;
    decline(printf::string_write_enter, &mut c, &mut m);
    c.gpr[3] = BUF_A;
    c.gpr[1] = END - 4;
    decline(printf::string_write_exit, &mut c, &mut m);
    c.gpr[1] = END - 0x70;
    decline(printf::snprintf_call, &mut c, &mut m);
    decline(printf::sprintf_call, &mut c, &mut m);
    c.gpr[1] = STACK;

    // strcpy / strncpy / strcmp / strncmp: late fault on second pointer leaves state intact.
    c.gpr[4] = END - 4;
    decline(string::strcpy_word_loop::<true>, &mut c, &mut m);
    decline(string::strcpy_word_loop::<false>, &mut c, &mut m);
    c.gpr[4] = BUF_B;
    c.gpr[7] = END - 4;
    decline(string::strcpy_tail_first, &mut c, &mut m);
    c.gpr[7] = END - 1;
    decline(string::copy_byte_loop::<7, 0x802e_19e4>, &mut c, &mut m);
    c.gpr[7] = BUF_A;

    c.gpr[4] = END;
    decline(string::strcmp_byte_at, &mut c, &mut m);
    c.gpr[4] = END - 1;
    decline(string::strcmp_byte_inc, &mut c, &mut m);
    decline(string::strncmp_step, &mut c, &mut m);
    c.gpr[4] = END - 2;
    decline(string::strcmp_word_head::<true>, &mut c, &mut m);
    decline(string::strcmp_word_head::<false>, &mut c, &mut m);
    c.gpr[4] = END - 4;
    decline(string::strcmp_word_step, &mut c, &mut m);
    c.gpr[4] = BUF_B;

    // fwide store fault.
    c.gpr[3] = END - 4;
    decline(console::fwide_set_narrow, &mut c, &mut m);
}

#[test]
fn special_semantics_and_mirror_aliasing() {
    let mut m = memory();

    // store_pad_check_plus sees the pad byte stored at sp + 9 when r18 aliases via mirror.
    let mut c = Cpu::new();
    c.pc = 0x802e_12fc;
    c.gpr[1] = STACK;
    c.gpr[3] = 43;
    c.gpr[18] = (STACK + 9) | MIRROR;
    m.write_u8(STACK + 9, 0x7f).unwrap();
    assert_eq!(
        pformatter::store_pad_check_plus(&mut c, &mut m),
        Some(0x802e_1320)
    );
    assert_eq!(c.gpr[0], 43);

    // __StringWrite exit updates written count before popping stack slots when aliased.
    let mut c = Cpu::new();
    c.pc = 0x802e_1538;
    c.gpr[1] = STACK;
    c.gpr[30] = (STACK + 0x14 - 8) | MIRROR;
    c.gpr[31] = 4;
    m.write_u32(STACK + 0x14, 0x8000_1000).unwrap();
    assert_eq!(printf::string_write_exit(&mut c, &mut m), Some(0x8000_1004));
    assert_eq!(c.lr, 0x8000_1004);
    assert_eq!(c.gpr[3], 1);

    // strcpy_word_loop writes r8 before loading next word when dst aliases src via mirror.
    let mut c = Cpu::new();
    c.pc = 0x802e_19b4;
    c.gpr[4] = BUF_B;
    c.gpr[5] = 0x8080_8080;
    c.gpr[7] = BUF_B | MIRROR;
    c.gpr[8] = 0x4142_4344;
    m.write_u32(BUF_B + 4, 0).unwrap();
    assert_eq!(
        string::strcpy_word_loop::<false>(&mut c, &mut m),
        Some(0x802e_19b4)
    );
    assert_eq!(c.gpr[8], 0x4142_4344);

    // subfic carry semantics in strcmp_align_count.
    let mut c = Cpu::new();
    c.pc = 0x802e_1af4;
    c.gpr[6] = 3;
    assert_eq!(
        string::strcmp_align_count(&mut c, &mut m),
        Some(0x802e_1b30)
    );
    assert_ne!(c.xer & XER_CA, 0);
    c.gpr[6] = 4;
    assert_eq!(
        string::strcmp_align_count(&mut c, &mut m),
        Some(0x802e_1b04)
    );
    assert_eq!(c.xer & XER_CA, 0);

    // addic. carry semantics in dec_loop.
    let mut c = Cpu::new();
    c.pc = 0x802e_1a24;
    c.gpr[5] = 1;
    assert_eq!(
        string::dec_loop::<5, 0x802e_1a20>(&mut c, &mut m),
        Some(0x802e_1a2c)
    );
    assert_ne!(c.xer & XER_CA, 0);
    c.gpr[5] = 0;
    assert_eq!(
        string::dec_loop::<5, 0x802e_1a20>(&mut c, &mut m),
        Some(0x802e_1a20)
    );
    assert_eq!(c.xer & XER_CA, 0);

    // strcmp_word_step keeps r5 = w7 + 0xfeff_0000 and omits andc.
    let mut c = Cpu::new();
    c.pc = 0x802e_1b60;
    c.gpr[3] = BUF_A;
    c.gpr[4] = BUF_B;
    c.gpr[6] = 0x8080_8080;
    m.write_u32(BUF_A + 4, 0x8181_8181).unwrap();
    m.write_u32(BUF_B + 4, 0x8181_8181).unwrap();
    assert_eq!(string::strcmp_word_step(&mut c, &mut m), Some(0x802e_1b80));
    assert_eq!(c.gpr[5], 0x8181_8181u32.wrapping_add(0xfeff_0000));
    assert_eq!(c.gpr[0], 0x8080_8080);
}
