//! Compare recorded calibration blocks with single steps, including both
//! floating-point lanes, side effects, fault retries and patched code.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{Stop, MSR_FP, MSR_FP_FORCE, SPR_GQR0};

const CTRL: u32 = 0x9001_0001;
const SP: u32 = 0x8003_0000;
const BASE: u32 = 0x8005_0000;
const DATA: u32 = 0x8006_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [CTRL, SP - 0x300, BASE, DATA, TABLE] {
        m.mark_code(addr, 0x1000).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let v = [
        0,
        1,
        2,
        3,
        4,
        5,
        0x176c,
        0x4a4,
        0x2a,
        0x62,
        0x04a4_0020,
        0x04a4_00fa,
        u32::MAX,
        0x8000_0000,
        0x7fff_ffff,
        seed,
    ][i as usize % 16];
    let n = i % 4;
    let sp = SP + n;
    c.pc = pc;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 173));
    c.gpr[0] = v;
    c.gpr[1] = sp;
    c.gpr[2] = BASE + 0x4d98;
    c.gpr[3] = v;
    c.gpr[4] = v;
    c.gpr[5] = v;
    c.gpr[8] = v;
    c.gpr[15] = v;
    c.gpr[16] = v;
    c.gpr[17] = DATA;
    c.gpr[20] = v;
    c.gpr[26] = n;
    c.gpr[27] = DATA;
    c.gpr[28] = CTRL;
    c.gpr[29] = 4 * n;
    c.gpr[30] = DATA + 0x80;
    c.gpr[31] = seed;
    c.cr = seed;
    c.xer = !seed;
    c.ctr = i % 3;
    c.lr = seed ^ 0x8004_0003;
    c.calls = 3;
    c.cycles = 7;
    c.msr = if i % 2 == 0 { MSR_FP } else { MSR_FP_FORCE };
    c.spr[SPR_GQR0] = (i & 3) << 16 | (i >> 2 & 3);
    c.fpscr = seed;
    c.fpr = std::array::from_fn(|j| {
        [
            f64::from(seed as i32) / ((j + 1) as f64 * 97.0),
            -0.25 - j as f64,
        ]
    });
    let bits = [
        0,
        1,
        0x8000_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0x7ff8_1000_0000_0100,
        0x37f0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x3ff1_2345_6789_abcd,
    ];
    c.fpr[i as usize % 32][0] = f64::from_bits(bits[(i / 4) as usize % 8]);
    for addr in [sp, BASE, DATA, CTRL + 0x800] {
        for off in (0..0x200).step_by(4) {
            m.write_u32(
                addr + off,
                seed.rotate_left(off % 31) ^ off.wrapping_mul(0x21013),
            )
            .unwrap();
        }
    }
    m.write_u32(TABLE + 4 * n, CTRL).unwrap();
    m.write_u32(CTRL + 0x978, v).unwrap();
    m.write_u32(CTRL + 0x8e0, v).unwrap();
    m.write_u32(CTRL + 0x89c, v).unwrap();
    m.write_u32(CTRL + 0x97c, v).unwrap();
    m.write_u8(CTRL + 0x8c8, n as u8).unwrap();
    match pc {
        0x801e_55f4 => {
            c.gpr[3] = n;
            if i > 48 {
                c.gpr[1] = (CTRL | 0x4000_0000) + 0x844;
            }
        }
        0x801e_57dc | 0x801e_5ee4 => c.gpr[4] = i,
        0x801e_5840 | 0x801e_5f48 => c.gpr[5] = DATA + i,
        0x801e_5854 => c.gpr[16] = i,
        0x801e_5f5c => c.gpr[15] = i,
        0x801e_5f80 | 0x801e_6000 if i > 48 => c.gpr[17] = (CTRL | 0x4000_0000) + 0x870 + n,
        0x801e_5a74..=0x801e_5ddc => {
            c.gpr[6] = 4 * n;
            c.gpr[15] = n;
            c.gpr[16] = sp + 8;
            c.gpr[17] = sp + 16;
            c.gpr[20] = sp + 0x38;
            c.gpr[21] = sp + 0x48;
            if pc >= 0x801e_5b98 {
                c.gpr[15] = DATA + 0x90;
                c.gpr[16] = 4 * n;
                c.gpr[17] = DATA + 0x80;
                if i >= 48 {
                    c.gpr[30] = (sp | 0x4000_0000) + 0x18;
                }
            }
            if pc >= 0x801e_5c90 {
                c.gpr[20] = c.gpr[30] + 0x30;
                c.gpr[21] = c.gpr[30] + 0x20;
            }
            if pc >= 0x801e_5d18 {
                c.gpr[15] = n;
                c.gpr[17..20].copy_from_slice(&[sp + 0x28, sp + 0x18, 4 * n]);
                let sum = c.gpr[30] + 64;
                c.gpr[22..27].copy_from_slice(&[sum, sp + 0x38, sp + 0x48, sp + 8, sp + 16]);
            }
        }
        0x801e_7050..=0x801e_737f => {
            c.gpr[3] = if pc == 0x801e_7064 {
                n | 0xffff_0000
            } else {
                v
            };
            c.gpr[21] = DATA + n;
            c.gpr[22] = sp;
            c.gpr[23] = i;
            c.gpr[24] = v;
            c.gpr[25] = v;
            c.gpr[27] = CTRL;
            c.gpr[28] = 4 * n;
            c.gpr[30] = TABLE;
            c.gpr[31] = v;
            if i >= 48 {
                c.gpr[21] = (CTRL | 0x4000_0000) + 0x89a;
                c.gpr[22] = CTRL + 0x8c0;
            }
        }
        _ => {}
    }
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |cpu: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| cpu.step(mem));
    for i in 0..64 {
        let mut c = example(pc, i, m);
        let mut expected = example(pc, i, oracle);
        assert!(
            step(&mut expected, oracle).is_ok(),
            "oracle {pc:x} case {i}"
        );
        assert_eq!(run(&mut c, m), Some(expected.pc), "next {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        for r in 0..32 {
            assert_eq!(c.gpr[r], expected.gpr[r], "r{r} {pc:x} case {i}");
            assert_eq!(
                c.fpr[r].map(f64::to_bits),
                expected.fpr[r].map(f64::to_bits),
                "f{r} {pc:x} case {i}"
            );
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    if (0..len).any(|i| guest_cpu::is_fp(word(m, pc + 4 * i as u32).unwrap())) {
        c.msr = 0;
        decline(run, &mut c, m);
        c.msr = MSR_FP;
    }
    c.gpr[1] = if pc == 0x801e_7050 { END - 4 } else { END };
    c.gpr[2] = END + 0x4d98;
    c.gpr[17] = END;
    c.gpr[20] = END;
    c.gpr[21] = END;
    c.gpr[22] = END;
    c.gpr[27] = END;
    c.gpr[28] = END;
    c.gpr[30] = END;
    if pc == 0x801e_5840 || pc == 0x801e_5f48 {
        c.gpr[5] = END;
    }
    let mut expected = c.clone();
    let result = step(&mut expected, oracle);
    if result.is_ok() {
        return;
    }
    assert!(matches!(result, Err(Stop::Fault { .. })));
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == result);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_defaults() {
    recorded(0x801e_55c0..0x801e_5704, 4, memory, select, differential);
}
#[test]
fn recorded_corner_records() {
    recorded(0x801e_5704..0x801e_5a74, 20, memory, select, differential);
}
#[test]
fn recorded_coordinates() {
    recorded(0x801e_5a74..0x801e_5b2c, 5, memory, select, differential);
}
#[test]
fn recorded_offsets() {
    recorded(0x801e_5b2c..0x801e_5c10, 9, memory, select, differential);
}
#[test]
fn recorded_centers() {
    recorded(0x801e_5c10..0x801e_5d18, 2, memory, select, differential);
}
#[test]
fn recorded_angles() {
    recorded(0x801e_5d18..0x801e_5dfc, 5, memory, select, differential);
}
#[test]
fn recorded_axes() {
    recorded(0x801e_5dfc..0x801e_60b0, 25, memory, select, differential);
}
#[test]
fn recorded_user_reports() {
    recorded(0x801e_7050..0x801e_7380, 36, memory, select, differential);
}

#[test]
fn single_operations_keep_first_nan_payload() {
    let x = f64::from_bits(0x7ff8_1111_1111_1111);
    let y = f64::from_bits(0xfff8_2222_2222_2222);
    for (a, b) in [(x, y), (y, x)] {
        let bits = guest_cpu::fp::round_single(a).to_bits();
        assert_eq!(angles::add(a, b).to_bits(), bits);
        assert_eq!(angles::mul(a, b).to_bits(), bits);
    }
}

#[test]
fn integer_quantization_leaves_frame_untouched() {
    let mut m = memory();
    let mut c = example(0x801e_55d0, 0, &mut m);
    c.spr[SPR_GQR0] = 4;
    decline(angles::save, &mut c, &mut m);
    c.pc = 0x801e_6070;
    c.spr[SPR_GQR0] = 4 << 16;
    decline(angles::restore, &mut c, &mut m);
}

#[test]
fn invalid_tail_or_device_address_declines_before_writes() {
    let mut m = memory();
    let mut c = example(0x801e_70e0, 0, &mut m);
    c.gpr[21] = END - 5;
    decline(user::header::<true>, &mut c, &mut m);
    c.pc = 0x801e_5674;
    c.gpr[1] = END - 0x80;
    c.gpr[28] = CTRL;
    decline(defaults::rest, &mut c, &mut m);
    c.pc = 0x801e_5b2c;
    c.gpr[2] = 0xcc00_4d84;
    decline(angles::averages, &mut c, &mut m);
}

#[test]
fn register_address_is_reloaded_after_read_call() {
    let mut m = memory();
    let mut c = example(0x801e_7284, 0, &mut m);
    c.gpr[27] = CTRL;
    m.write_u32(CTRL + 0x978, 0x2a).unwrap();
    assert_eq!(user::address::<0x2a>(&mut c, &mut m), Some(0x801e_7290));
    c.pc = 0x801e_7290;
    assert_eq!(user::read::<0>(&mut c, &mut m), Some(0x801e_6a30));
    c.pc = c.lr;
    m.write_u32(CTRL + 0x978, 0x62).unwrap();
    assert_eq!(user::address::<0x62>(&mut c, &mut m), Some(0x801e_72ac));
    assert_eq!(c.gpr[0], 0x62);
}

#[test]
fn mirrored_stack_cannot_redirect_table_lookup() {
    let mut m = memory();
    let mut c = example(0x801e_55f4, 0, &mut m);
    c.gpr[1] = (TABLE | 0x4000_0000) - 16;
    decline(defaults::first, &mut c, &mut m);
}

#[test]
fn corner_tail_wraps_stack_address_before_ram_check() {
    let mut m = memory();
    let mut c = example(0x801e_5af4, 0, &mut m);
    c.gpr[1] = 0xffff_ff80;
    c.fpr[29][0] = 1.0;
    m.write_u64(0, 3.5f64.to_bits()).unwrap();
    assert_eq!(corners::finish(&mut c, &mut m), Some(0x801e_5b1c));
    assert_eq!(c.fpr[0], [2.5; 2]);
}
