//! Exercise physical entries with the same register and RAM checks as
//! the virtual SDK handlers. The oracle steps the private E1 recording.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{MSR_FP_FORCE, SPR_HID0, SPR_SRR0, SPR_SRR1};

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for (a, n) in [(0, 0x6000), (0x817f_f000, 4096), (0x9000_1000, 4096)] {
        m.mark_code(a, n).unwrap();
    }
    m
}

fn setup(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let mut c = Cpu::new();
    c.pc = pc;
    c.lr = seed.rotate_left(11) | 3;
    c.cr = seed.rotate_right(3);
    c.ctr = !seed;
    c.xer = seed.rotate_left(21);
    c.msr = seed | if i & 1 != 0 { MSR_FP_FORCE } else { 0 };
    c.gpr = std::array::from_fn(|j| seed.rotate_left(j as u32));
    c.spr[SPR_HID0] = seed.rotate_left(29);
    c.spr[SPR_SRR0] = !c.lr;
    c.spr[SPR_SRR1] = (seed & !2) | ((i >> 3) & 2);
    c.spr[528..576].fill(!seed);
    for j in 0..256 {
        m.write_u32(0x3000 + 4 * j, seed ^ j).unwrap();
    }
    // Low RAM aliases can replace the current-context pointer at 0xd4
    // with a saved register. Include an unaligned and a wrapping frame.
    let frame = [
        0x5000u32,
        0x8000_5000,
        0xc000_5001,
        0xd000_1000,
        0x817f_fe5c,
        0xc000_00c4,
        0x8000_0054,
        0xffff_fff4,
    ][i as usize % 8];
    m.write_u32(0xc0, frame).unwrap();
    m.write_u32(0xd4, seed.rotate_right(2)).unwrap();
    m.write_u16(frame.wrapping_add(0x1a2), seed as u16).unwrap();
    m.clear_dirty();
    c
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    for i in 0..64 {
        let mut c = setup(pc, i, m);
        let mut expected = setup(pc, i, oracle);
        for _ in 0..len {
            expected.step(oracle).unwrap();
        }
        assert_eq!(run(&mut c, m), Some(expected.pc), "PC {pc:x} case {i}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= len as u64;
        check(&c, &expected, m, oracle);
    }
}

#[test]
fn recorded_physical_entries_match_steps_and_reject_patches() {
    recorded(
        0x500..0x1b_2894,
        25,
        memory,
        super::super::select,
        differential,
    );
}

#[test]
fn bad_frames_decline_before_any_store_or_register_change() {
    let mut m = memory();
    let mut c = setup(0x500, 23, &mut m);
    for bad in [0xcc00_0000, 0x817f_fe5d, 0x817f_fff0, 0x93ff_ff00] {
        m.write_u32(0xc0, bad).unwrap();
        decline(enter::<4>, &mut c, &mut m);
    }
}

#[test]
fn saved_argument_can_supply_context_through_a_mirror() {
    let mut m = memory();
    let mut c = setup(0x800, 21, &mut m);
    c.gpr[4] = 0x8123_4567;
    c.spr[SPR_SRR1] = 2;
    c.msr = MSR_FP_FORCE;
    assert_eq!(enter::<7>(&mut c, &mut m), Some(0x888));
    assert_eq!(c.spr[272], 0x8123_4567);
    assert_eq!(word(&m, 0xd4), Some(0x8123_4567));
    assert_eq!(&c.gpr[3..6], &[7, 0x8123_4567, 2]);
    assert_eq!(c.spr[SPR_SRR1], 0x30);
    m.write_u32(0x301c, 0x8123_4567).unwrap();
    assert_eq!(dispatch(&mut c, &mut m), Some(0x8123_4564));
    assert_eq!(c.msr, MSR_FP_FORCE | 0x30);
}
