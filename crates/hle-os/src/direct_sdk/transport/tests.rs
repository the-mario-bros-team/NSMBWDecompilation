//! Check each E1 transport block against single stepping and replay faults
//! from the unchanged entry state. No real device access is allowed.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{Stop, XER_CA};

const SP: u32 = 0x8003_0000;
const CTRL: u32 = 0x9001_0021;
const MSG: u32 = 0x8004_0200;
const DATA: u32 = 0x8005_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [SP - 0x300, CTRL, MSG, DATA, TABLE, 0x8000_00f8] {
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
        0x10,
        0x15,
        0x16,
        0x17,
        0x18,
        127,
        128,
        255,
        0x8000_0000,
        0x7fff_ffff,
        u32::MAX,
        seed,
    ][i as usize % 16];
    c.pc = pc;
    c.gpr = std::array::from_fn(|r| seed ^ (r as u32 * 751));
    c.cr = !seed;
    c.xer = seed;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.calls = 5;
    c.cycles = 11;
    let sp = SP + (i % 4);
    c.gpr[1] = sp;
    c.gpr[3] = i % 4;
    c.gpr[4] = v;
    c.gpr[13] = DATA + 0x4bc8;
    c.gpr[24] = MSG;
    c.gpr[25..28].fill(v);
    c.gpr[28] = CTRL;
    c.gpr[29] = if pc >= 0x801d_fe00 { CTRL } else { v };
    c.gpr[30] = v;
    c.gpr[31] = !v;
    let mirror = CTRL | 0x4000_0000;
    match pc {
        0x801d_dd34 => c.gpr[4] = MSG + i % 4,
        0x801d_dd78 if i % 2 == 0 => c.gpr[13] = mirror + 0x8bc + 0x4bc8,
        0x801d_ddd4 => {
            c.gpr[24] = [MSG, mirror + 0x958, mirror + 0x960, mirror + 0x954][i as usize % 4]
        }
        0x801d_ddf8 if i % 2 == 0 => c.gpr[24] = mirror + 0x8bc - 0x28,
        0x801d_de10 => {
            c.gpr[26] = if i % 2 == 0 {
                MSG + 4
            } else {
                (MSG | 0x4000_0000) + 44
            }
        }
        0x801d_de2c => {
            c.gpr[3] = v;
            c.gpr[4] = if i % 2 == 0 { seed } else { u32::MAX };
        }
        0x801d_de7c => c.gpr[3] = DATA + i % 4,
        0x801d_fea8 => c.gpr[3] = seed | 1,
        _ => {}
    }
    for off in (0..0x290).step_by(4) {
        m.write_u32(sp + off, seed ^ (off * 379)).unwrap();
    }
    for off in (0..52).step_by(4) {
        m.write_u32(MSG + off, seed ^ (off * 431)).unwrap();
    }
    for off in (0x840..0x9a0).step_by(4) {
        m.write_u32(CTRL + off, seed ^ off).unwrap();
    }
    m.write_u32(TABLE + (i % 4) * 4, CTRL).unwrap();
    m.write_u32(0x8000_00f8, seed).unwrap();
    m.write_u32(DATA, !seed).unwrap();
    m.write_u8(CTRL + 0x8c3, v as u8).unwrap();
    m.write_u8(CTRL + 0x8c1, v as u8).unwrap();
    m.write_u32(CTRL + 0x8e0, if i % 3 == 0 { 0 } else { seed })
        .unwrap();
    m.write_u8(CTRL + 0x160, (seed >> 8) as u8).unwrap();
    m.write_u8(CTRL + 0x161, v as u8).unwrap();
    m.write_u32(CTRL + 0x164, seed).unwrap();
    m.write_u32(CTRL + 0x168, if i < 16 { v.wrapping_add(1) } else { 8 })
        .unwrap();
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
        }
        assert_eq!(c.cr, expected.cr, "cr {pc:x} case {i}");
        assert_eq!(c.xer, expected.xer, "xer {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 1, m);
    example(pc, 1, oracle);
    c.gpr[1] = if matches!(pc, 0x801d_dd20 | 0x801d_fe00) {
        END - 4
    } else {
        END
    };
    c.gpr[28] = END;
    c.gpr[29] = END;
    match pc {
        0x801d_dd34 => c.gpr[4] = END - 26,
        0x801d_fe14 => c.gpr[3] = (END - TABLE) >> 2,
        0x801d_de7c => c.gpr[3] = END - 18,
        _ => {}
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
fn sends_match_steps_and_reject_patches() {
    recorded(0x801d_dd20..0x801d_df00, 24, memory, select, differential);
}

#[test]
fn connection_matches_steps_and_rejects_patches() {
    recorded(0x801d_fe00..0x801e_0700, 57, memory, select, differential);
}

#[test]
fn deadline_wraps_both_words_and_keeps_final_carry() {
    let mut m = memory();
    let mut c = example(0x801d_de2c, 0, &mut m);
    c.gpr[3] = u32::MAX;
    c.gpr[4] = u32::MAX;
    m.write_u32(0x8000_00f8, 7).unwrap();
    assert_eq!(send::deadline(&mut c, &mut m), Some(RESTORE));
    assert_eq!(word(&m, CTRL + 0x908), Some(0));
    assert_eq!(word(&m, CTRL + 0x90c), Some(1));
    assert_eq!(c.xer & XER_CA, XER_CA);
}

#[test]
fn marked_payload_may_update_the_callback_before_it_is_read() {
    let mut m = memory();
    let mut c = example(0x801d_de10, 1, &mut m);
    m.write_u32(MSG + 44, 1).unwrap();
    assert_eq!(send::schedule::<true>(&mut c, &mut m), Some(0x801b_5fb0));
    assert_eq!(word(&m, CTRL + 0x89c), Some(0x0200_0001));
}

#[test]
fn late_controller_faults_do_not_publish_partial_messages() {
    let mut m = memory();
    let mut c = example(0x801d_de10, 0, &mut m);
    c.gpr[28] = END - 0x987;
    decline(send::schedule::<true>, &mut c, &mut m);
    c.gpr[28] = END - 0x910;
    decline(send::deadline, &mut c, &mut m);
    c.gpr[28] = CTRL;
    c.gpr[13] = 0xcc00_4bc8;
    decline(send::busy, &mut c, &mut m);
    c.gpr[1] = END - 0x25c;
    decline(attach::control::<true>, &mut c, &mut m);
}

#[test]
fn register_and_length_are_reloaded_after_copies() {
    let mut m = memory();
    let mut c = example(0x801e_013c, 0, &mut m);
    assert_eq!(attach::prepare::<0x140>(&mut c, &mut m), Some(COPY));
    c.pc = c.lr;
    assert_eq!(attach::size::<0x140>(&mut c, &mut m), Some(COPY));
    c.pc = c.lr;
    m.write_u32(SP + 24, 0x1122_3344).unwrap();
    m.write_u16(SP + 12, 0x55aa).unwrap();
    assert_eq!(attach::read::<0x140>(&mut c, &mut m), Some(DISABLE));
    assert_eq!(half(&m, SP + 0x190), Some(0x55aa));
    assert_eq!(word(&m, SP + 0x194), Some(0x1122_3344));
    assert_eq!(m.ram(SP + 0x140, 48), m.ram(SP + 0x170, 48));
}
