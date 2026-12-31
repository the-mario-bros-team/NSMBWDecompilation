//! Single-step comparisons and independent AX voice ownership tests.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const SP: u32 = 0x8002_0100;
const SDA: u32 = 0x8004_0000;
const NODE: u32 = 0x9001_0041;
const PARAM: u32 = 0x8008_0021;
const PAIR: u32 = 0x800a_0001;
const HEAD: u32 = 0x8037_8c10;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for base in [
        SP - 128,
        SDA - 0x5200,
        NODE,
        PARAM,
        PAIR,
        HEAD,
        HEAD + 0x1200,
        HEAD + 0x2400,
    ] {
        m.mark_code(base, 4096).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let edge = [
        0,
        1,
        2,
        3,
        7,
        8,
        9,
        31,
        32,
        95,
        96,
        97,
        0x8000_0000,
        u32::MAX,
        0x7fff_ffff,
        seed,
    ];
    let value = edge[(i % 16) as usize];
    let mut c = Cpu::new();
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 0x0707_0707));
    c.pc = pc;
    c.calls = 7;
    c.cycles = 5;
    c.lr = !seed;
    c.cr = seed;
    c.xer = !seed;
    c.ctr = [0, 1, 2, seed][(i % 4) as usize];
    c.gpr[1] = SP;
    c.gpr[3] = NODE;
    c.gpr[4] = PARAM;
    c.gpr[5] = PAIR;
    c.gpr[6] = PAIR;
    c.gpr[7] = NODE;
    c.gpr[8] = PARAM;
    c.gpr[13] = SDA;
    c.gpr[29] = NODE;
    c.gpr[30] = NODE;
    c.gpr[31] = value;
    let addr = pc & 65535;
    for base in [SP - 128, SDA - 0x5200, NODE, PARAM, PAIR, HEAD] {
        for j in 0..96 {
            m.write_u32(base + 4 * j, seed ^ (j * 719)).unwrap();
        }
    }
    for off in [0x5188, 0x5180, 0x506c, 0x5058] {
        m.write_u32(SDA - off, value).unwrap();
    }
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u32(SDA - 0x5078, PARAM).unwrap();
    m.write_u32(SDA - 0x5074, PAIR).unwrap();
    m.write_u32(SDA - 0x5070, NODE).unwrap();
    m.write_u32(NODE, PARAM).unwrap();
    m.write_u32(NODE + 4, PAIR).unwrap();
    m.write_u32(NODE + 12, i % 32).unwrap();
    m.write_u16(NODE + 0x38, value as u16).unwrap();
    let head = HEAD + 4 * (i % 32);
    m.write_u32(head, if i % 4 == 0 { 0 } else { NODE })
        .unwrap();
    m.write_u32(head + 128, if i % 3 == 0 { NODE } else { PAIR })
        .unwrap();
    match addr {
        0x0050 if i % 4 == 0 => c.gpr[1] = (SDA - 0x5188 + 16) | 0x4000_0000,
        0x008c if i % 4 == 0 => c.gpr[1] = (SDA - 0x5188 - 20) | 0x4000_0000,
        0x00c0 => c.gpr[3] = i % 32,
        0x00e0 if i % 4 == 0 => c.gpr[1] = (SDA - 0x5180 + 32) | 0x4000_0000,
        0x0168 => c.gpr[29] = value,
        0x01b0 | 0x0210 | 0x0230 if i % 3 == 0 => c.gpr[5] = (PARAM | 0x4000_0000) + i % 7,
        0x0240 if i % 4 == 1 => c.gpr[3] = HEAD | 0x4000_0000,
        0x02a8 => c.gpr[0] = if i % 3 == 0 { NODE } else { value },
        0x02c4 => c.gpr[7] = if i % 3 == 0 { NODE } else { value },
        0x02cc => c.gpr[6] = i % 16,
        0x02e0 if i % 4 == 0 => m.write_u32(NODE + 4, (PARAM | 0x4000_0000) + 4).unwrap(),
        0x0344 if i % 4 == 1 => c.gpr[30] = HEAD | 0x4000_0000,
        0x0540 => {
            c.gpr[30] = i % 32;
            if i % 3 == 2 {
                c.gpr[29] = head | 0x4000_0000;
            }
        }
        0x0564 => {
            c.gpr[5] = 0;
            m.write_u32(
                PARAM,
                if i % 3 == 0 {
                    (PARAM | 0x4000_0000) - 4
                } else {
                    PAIR
                },
            )
            .unwrap();
        }
        0x0608 | 0x0630 if i % 3 == 0 => c.gpr[6] = (PARAM | 0x4000_0000) + 2,
        0x2190 | 0x2200 => {
            let input = if i < 16 {
                value
            } else {
                [17, 18, 19, 95, 96, 97, 0x7fff_ffff, seed][(i % 8) as usize]
                    .wrapping_mul(if i % 16 < 8 { 1 } else { u32::MAX })
            };
            m.write_u32(NODE, input).unwrap();
        }
        0x21e8 | 0x2258 if i % 4 == 0 => c.gpr[4] = (NODE | 0x4000_0000) + 1,
        0x2ef8 | 0x2f2c => c.gpr[6] = value,
        0x2f58 | 0x2f8c | 0x2fbc | 0x2ff0 => c.gpr[5] = value,
        0x3030 => {
            c.gpr[25] = i % 8;
            c.gpr[26] = seed;
            c.gpr[27] = !seed;
            c.gpr[31] = if i % 2 == 0 {
                value.wrapping_sub(1)
            } else {
                seed
            };
            if i % 5 == 0 {
                m.write_u32(
                    SDA - 0x5070,
                    ((SDA - 0x506c - 0x18) | 0x4000_0000) - c.gpr[25],
                )
                .unwrap();
            }
        }
        0x3090 | 0x30a4 | 0x30bc if i % 3 == 1 => c.gpr[5] = (NODE | 0x4000_0000) + 0x28 + i % 4,
        0x30ec | 0x30fc => c.gpr[31] = seed,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn fault_input(c: &mut Cpu, m: &mut Mem) -> bool {
    match c.pc & 65535 {
        0x0050 | 0x0068 | 0x008c | 0x00e0 | 0x0190 | 0x05b0 | 0x23f0 | 0x25b0 | 0x2e20 | 0x2e70
        | 0x2eb4 | 0x2f44 | 0x2fa4 | 0x30ec | 0x30fc | 0x3108 | 0x3360 | 0x3370 => {
            c.gpr[13] = END + 0x6200
        }
        0x00c0 => c.gpr[3] = (END - HEAD) / 4,
        0x0170 | 0x0300 | 0x0364 | 0x0510 | 0x0590 | 0x06b4 | 0x2270 | 0x23d4 | 0x2ea0 | 0x311c
        | 0x3130 | 0x3188 => {
            c.gpr[1] = if matches!(c.pc & 65535, 0x0300 | 0x0510 | 0x2270 | 0x2ea0 | 0x3130) {
                END - 4
            } else {
                END - 16
            }
        }
        0x01b0 => c.gpr[4] = END - 60,
        0x0210 | 0x0230 => c.gpr[5] = END - 60,
        0x0240 | 0x0270 => c.gpr[3] = END - 12,
        0x02cc => m.write_u32(NODE + 4, END).unwrap(),
        0x02e0 => m.write_u32(NODE, END - 4).unwrap(),
        0x0328 | 0x3150 | 0x3164 => c.gpr[30] = END - 0x38,
        0x0344 => c.gpr[30] = END - 12,
        0x0540 => c.gpr[29] = END - 4,
        0x0564 => m.write_u32(PARAM, END - 4).unwrap(),
        0x0584 => c.gpr[29] = END - 12,
        0x0608 | 0x0630 => c.gpr[6] = END - 32,
        0x2190 | 0x2200 => c.gpr[3] = END - 2,
        0x21e8 | 0x2258 => c.gpr[5] = END - 1,
        0x2e30 => c.gpr[3] = END - 0x13c,
        0x2f04 => c.gpr[7] = END - 28,
        0x2f64 | 0x2fc8 => c.gpr[4] = END - 28,
        0x3030 => m.write_u32(SDA - 0x5070, END - 0x13c).unwrap(),
        0x3090 => c.gpr[3] = END - 0x2a,
        0x30a4 | 0x30bc => c.gpr[5] = END - 0x48,
        0x317c => c.gpr[30] = END - 32,
        _ => return false,
    }
    m.clear_dirty();
    true
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |c: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| c.step(mem));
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
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        assert_eq!(c.ctr, expected.ctr, "ctr {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    let mut expected = example(pc, 0, oracle);
    if !fault_input(&mut c, m) {
        return;
    }
    assert!(fault_input(&mut expected, oracle));
    let fault = step(&mut expected, oracle);
    assert!(matches!(fault, Err(Stop::Fault { .. })), "fault {pc:x}");
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == fault);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_studio_and_pools_match_steps_and_reject_patches() {
    recorded(0x801a_2180..0x801a_2ea0, 32, memory, select, differential);
    recorded(0x801a_2ea0..0x801a_3130, 23, memory, select, differential);
    recorded(0x801a_3130..0x801a_4000, 8, memory, select, differential);
}

#[test]
fn recorded_lists_match_steps_and_reject_patches() {
    recorded(0x801a_0000..0x801a_0510, 25, memory, select, differential);
    recorded(0x801a_05b0..0x801a_06d0, 7, memory, select, differential);
}

#[test]
fn priority_paths_match_when_the_recording_contains_priority_calls() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    // The standard route never sets a priority. If the routine is reached,
    // require every recorded variant from the four-player route.
    let profile = std::fs::read_to_string(path).unwrap();
    let range = 0x801a_0510..0x801a_05b0;
    let present = profile.lines().skip(1).any(|line| {
        let pc = u32::from_str_radix(line.split('\t').next().unwrap(), 16).unwrap();
        range.contains(&pc)
    });
    recorded(
        range,
        if present { 6 } else { 0 },
        memory,
        select,
        differential,
    );
}

#[test]
fn signed_fades_match_truncated_units_for_both_rates() {
    for value in [
        i32::MIN,
        -193,
        -96,
        -95,
        -19,
        -18,
        -17,
        0,
        17,
        18,
        19,
        95,
        96,
        193,
        i32::MAX,
    ] {
        assert_eq!(Fade::from_accumulator(value, false).units, value / 96);
        assert_eq!(Fade::from_accumulator(value, true).units, value / 18);
    }
}

#[test]
fn invalid_neighbors_and_devices_leave_both_links_untouched() {
    let mut m = memory();
    let mut c = example(0x801a_02e0, 1, &mut m);
    m.write_u32(NODE, 0xcc00_0000).unwrap();
    decline(unlink, &mut c, &mut m);
    assert_eq!(word(&m, PAIR), Some(0x9e37_79b9));
    c.gpr[3] = END - 12;
    decline(free_push::<false>, &mut c, &mut m);
}

#[test]
fn stack_clear_resumes_between_the_last_pair_of_stores() {
    let mut m = memory();
    let mut c = example(0x801a_01b0, 1, &mut m);
    let before = word(&m, PAIR + 60);
    let epoch = m.code_epoch();
    assert_eq!(clear_pairs::<0, 31>(&mut c, &mut m), Some(0x801a_0230));
    assert_eq!(m.code_epoch(), epoch + 31);
    assert_eq!(word(&m, PAIR + 60), before);
    assert_eq!((c.ctr, c.gpr[4], c.gpr[5]), (1, PARAM + 64, PAIR));
    assert_eq!(clear_pairs::<31, 32>(&mut c, &mut m), Some(0x801a_023c));
    assert_eq!(word(&m, PAIR + 60), Some(NODE));
}

#[test]
fn count_is_read_after_record_fields_even_through_a_mirror() {
    let mut m = memory();
    let mut c = example(0x801a_3030, 0, &mut m);
    c.gpr[31] = 7;
    m.write_u32(SDA - 0x506c, 8).unwrap();
    assert_eq!(record(&mut c, &mut m), Some(0x801a_30a4));
    assert_eq!((c.gpr[4], c.gpr[0]), (7, 6));
}

#[test]
fn priority_registration_reloads_head_after_yield() {
    let mut m = memory();
    let mut c = example(0x801a_0540, 1, &mut m);
    assert_eq!(prepend(&mut c, &mut m), Some(0x801a_0564));
    m.write_u32(HEAD + 4, PAIR).unwrap();
    assert_eq!(replace_head(&mut c, &mut m), Some(0x801a_0584));
    assert_eq!(word(&m, PAIR + 4), Some(NODE));
    assert_eq!(word(&m, HEAD + 4), Some(NODE));
}
