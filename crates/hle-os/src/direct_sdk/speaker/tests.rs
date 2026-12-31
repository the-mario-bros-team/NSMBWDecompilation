//! Single-step comparisons and independent checks for speaker queue lifetimes.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const SP: u32 = 0x8003_0000;
const CTRL: u32 = 0x9001_0021;
const SAMPLE: u32 = 0x8007_0000;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for addr in [SP - 0x600, CTRL, TABLE - 0x40, SAMPLE] {
        m.mark_code(addr, 0x1000).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let mut c = Cpu::new();
    let seed = i.wrapping_mul(0x9e37_79b9);
    let value = [
        0,
        1,
        2,
        3,
        4,
        5,
        7,
        8,
        127,
        128,
        255,
        u32::MAX,
        0x8000_0000,
        0x7fff_ffff,
        0xffff_ff80,
        seed,
    ][i as usize % 16];
    c.pc = pc;
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 431));
    c.cr = seed;
    c.xer = !seed;
    c.lr = seed ^ 0x8010_0003;
    c.ctr = !seed;
    c.cycles = 7;
    c.calls = 11;
    let sp = if pc == 0x801e_1e34 && i >= 48 {
        TABLE + 4 * (i % 4) - 0x2c
    } else {
        SP + (i >> 4)
    };
    c.gpr[1] = sp;
    c.gpr[2] = if i % 2 == 0 { SAMPLE } else { sp + 0x2a } + 0x4da0;
    c.gpr[3] = i % 4;
    c.gpr[13] = SAMPLE + 0x4bc9;
    c.gpr[25..31].fill(value);
    c.gpr[28] = seed;
    c.gpr[31] = CTRL;
    for offset in (0..0x608).step_by(4) {
        m.write_u32(sp + offset, seed ^ (offset * 743)).unwrap();
    }
    m.write_u32(TABLE + 4 * (i % 4), CTRL).unwrap();
    m.write_u32(SAMPLE, seed).unwrap();
    m.write_u32(SAMPLE + 4, !seed).unwrap();
    for offset in [0x83c, 0x8bc, 0x8dc] {
        m.write_u32(CTRL + offset, seed ^ offset).unwrap();
    }
    m.write_u8(CTRL + 0x160, (seed >> 16) as u8).unwrap();
    m.write_u8(CTRL + 0x161, value as u8).unwrap();
    m.write_u32(CTRL + 0x164, !seed).unwrap();
    let capacity = [value.wrapping_add(1), 8, 0, seed][(i / 16) as usize];
    m.write_u32(CTRL + 0x168, capacity).unwrap();
    m.clear_dirty();
    c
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
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 1, m);
    example(pc, 1, oracle);
    c.gpr[1] = if pc == 0x801e_1e20 { END - 4 } else { END };
    c.gpr[31] = END;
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
fn recorded_commands_match_steps_and_reject_patches() {
    recorded(0x801e_1e20..0x801e_3420, 88, memory, select, differential);
}

#[test]
fn retained_link_and_slot_do_not_borrow_ram() {
    let (state, slot) = {
        let mut m = memory();
        example(0, 0, &mut m);
        m.write_u8(CTRL + 0x161, 2).unwrap();
        m.write_u32(CTRL + 0x164, 0xffff_fff0).unwrap();
        (
            Connection::read(&m, CTRL).unwrap(),
            QueueSlot::read(&m, CTRL).unwrap(),
        )
    };
    assert_eq!(
        (state.state, state.link, state.connected),
        (0x83c, 0x8bc, 0x8dc)
    );
    assert_eq!((slot.offset, slot.destination), (96, 80));
}

#[test]
fn completion_keeps_padding_and_callback() {
    let mut m = memory();
    let mut c = example(0x801e_2e4c, 3, &mut m);
    let mut expected = m.ram(SP + 0x158, 48).unwrap().to_vec();
    expected[..4].copy_from_slice(&0x15u32.to_be_bytes());
    expected[4] = 0;
    expected[26..28].copy_from_slice(&1u16.to_be_bytes());
    expected[40..44].fill(0);
    expected[44..].copy_from_slice(&c.gpr[28].to_be_bytes());
    assert_eq!(completion(&mut c, &mut m), Some(DISABLE));
    for slot in [0x158, 0x188] {
        assert_eq!(m.ram(SP + slot, 48).unwrap(), expected);
    }
}

#[test]
fn queue_destination_is_read_again_after_clear() {
    let mut m = memory();
    let mut c = example(0x801e_26e4, 1, &mut m);
    m.write_u32(CTRL + 0x164, SP).unwrap();
    assert_eq!(transfer::<0>(&mut c, &mut m), Some(0x8000_46b4));
    assert_eq!(c.gpr[3], SP + 48);
    c.pc = c.lr;
    m.write_u8(CTRL + 0x161, 3).unwrap();
    m.write_u32(CTRL + 0x164, SAMPLE).unwrap();
    assert_eq!(transfer::<0x3c8>(&mut c, &mut m), Some(COPY));
    assert_eq!(c.gpr[3..6], [SAMPLE + 144, SP + 0x3c8, 48]);
}

#[test]
fn signed_head_selects_slots_before_the_base() {
    let mut m = memory();
    let mut c = example(0x801e_26e4, 0, &mut m);
    m.write_u32(CTRL + 0x164, SP).unwrap();
    for (head, distance) in [(0x80, 6144), (0xff, 48)] {
        m.write_u8(CTRL + 0x161, head).unwrap();
        assert_eq!(transfer::<0>(&mut c, &mut m), Some(0x8000_46b4));
        assert_eq!(c.gpr[0], 0u32.wrapping_sub(distance));
        assert_eq!(c.gpr[3], SP - distance);
    }
}

#[test]
fn sampling_mode_changes_only_the_fifth_template_byte() {
    let mut m = memory();
    let mut c = example(0x801e_2b94, 0, &mut m);
    m.write_u8(SAMPLE, 0x73).unwrap();
    let mut bytes = m.ram(SP + 0x2c, 7).unwrap().to_vec();
    bytes[4] = 0x73;
    assert_eq!(prepare::<0x218>(&mut c, &mut m), Some(COPY));
    assert_eq!(m.ram(SP + 0x2c, 7).unwrap(), bytes);
    assert_eq!(c.gpr[3..6], [SP + 0x21c, SP + 0x18, 4]);
    assert_eq!(c.lr, 0x801e_2bd8);
}

#[test]
fn late_faults_and_device_fields_leave_state_untouched() {
    let mut m = memory();
    let mut c = example(0x801e_2620, 1, &mut m);
    c.gpr[1] = END - 0x3f4;
    decline(simple::<0x398, 0x14, 4>, &mut c, &mut m);
    c.gpr[1] = SP;
    c.gpr[13] = 0xcc00_4bc9;
    decline(prepare::<0x218>, &mut c, &mut m);
    c.gpr[31] = END - 0x168;
    decline(advance, &mut c, &mut m);
    c.gpr[3] = (END - TABLE) >> 2;
    decline(template, &mut c, &mut m);
}

#[test]
fn cursor_wrap_sets_carry_and_restores_inner_token() {
    let mut m = memory();
    let mut c = example(0x801e_2724, 6, &mut m);
    c.gpr[30] = 42;
    c.xer = 0;
    assert_eq!(advance(&mut c, &mut m), Some(RESTORE));
    assert_eq!(c.gpr[3], 42);
    assert_eq!(m.ram(CTRL + 0x161, 1).unwrap(), [0]);
    assert_eq!(c.xer, XER_CA);
    advance(&mut c, &mut m).unwrap();
    assert_eq!(m.ram(CTRL + 0x161, 1).unwrap(), [1]);
    assert_eq!(c.xer, 0);
}
