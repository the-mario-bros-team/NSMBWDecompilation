//! Check boundary behavior independently and compare every selected AX
//! frame block against single steps when an E1 recording is supplied.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::{Stop, XER_CA};

const SP: u32 = 0x8002_0000;
const SDA: u32 = 0x8004_0000;
const TIMING: u32 = 0x9001_0041;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for base in [SP - 128, SDA - 0x5200, TIMING] {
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
        17,
        18,
        19,
        383,
        384,
        385,
        388,
        u32::MAX,
        0xffff_fffe,
        0x7fff_ffff,
        0x8000_0000,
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
    c.ctr = seed.rotate_left(9);
    c.gpr[1] = SP;
    c.gpr[3] = value;
    c.gpr[4] = !seed;
    c.gpr[13] = SDA;
    c.gpr[29] = TIMING;
    c.gpr[30] = SDA - 0x5134;
    c.gpr[31] = TIMING;
    let addr = pc & 65535;
    let fill = if matches!(addr, 0xa1c | 0xa54 | 0xb20 | 0xb5c | 0xbdc | 0xc18) {
        i % 3
    } else {
        value
    };
    for base in [SP - 128, SDA - 0x5200, TIMING] {
        for j in 0..96 {
            m.write_u32(base + 4 * j, seed ^ (j * 719)).unwrap();
        }
    }
    for off in [
        0x5140, 0x5144, 0x5148, 0x5118, 0x5110, 0x50dc, 0x50d8, 0x50e4, 0x50d0, 0x5100,
    ] {
        m.write_u32(SDA - off, value).unwrap();
    }
    for off in [0x5134, 0x5138, 0x513c] {
        m.write_u8(SDA - off + i % 3, [0, 1, 0xff, 0x80][(i % 4) as usize])
            .unwrap();
    }
    m.write_u32(SDA - 0x5178, fill).unwrap();
    m.write_u32(SDA - 0x5174, edge[((i + 1) % 16) as usize])
        .unwrap();
    m.write_u32(SDA - 0x5170, edge[((i + 2) % 16) as usize])
        .unwrap();
    m.write_u32(SDA - 0x50f8, i % 3).unwrap();
    m.write_u32(
        SDA - 0x50fc,
        [18, 180, seed, value.wrapping_add(18)][(i % 4) as usize],
    )
    .unwrap();
    m.write_u32(SDA - 0x5104, value.wrapping_add(i % 3).wrapping_sub(1))
        .unwrap();
    match addr {
        0x06dc | 0x06f8 | 0x0710 | 0x07bc | 0x07d8 | 0x07f0 | 0x089c | 0x08b8 | 0x08d0 => {
            c.gpr[3] = TIMING
        }
        0x08f0 if i % 4 == 1 => c.gpr[1] = (SDA - 0x5170 + 96) | 0x4000_0000,
        0x0a54 | 0x0b5c if i % 3 == 0 => {
            c.gpr[30] = (SDA - if addr == 0xa54 { 0x5144 } else { 0x5148 }) | 0x4000_0000
        }
        0x0c18 if i % 3 == 0 => c.gpr[30] = (SDA - 0x5178 + 3) | 0x4000_0000,
        0x0c18 | 0x0c24 if i % 4 == 1 => c.gpr[1] = (SDA - 0x5170 - 100) | 0x4000_0000,
        0x0cc0 | 0x0d30 | 0x0da0 => c.gpr[31] = value,
        0x0df0 | 0x0e10 | 0x0e30 => {
            let arg = SDA - 0x514c - (addr - 0x0df0) / 8;
            c.gpr[3] = if i % 3 == 1 {
                (arg | 0x4000_0000) + i % 4
            } else {
                TIMING
            };
            c.gpr[4] = TIMING + i % 8;
        }
        0x1a00 if i % 4 == 0 => c.gpr[29] = (SDA - 0x50dc - 24) | 0x4000_0000,
        0x1a20 if i % 4 == 0 => c.gpr[31] = (SDA - 0x5100 - 32) | 0x4000_0000,
        0x1a20 if i % 4 == 1 => c.gpr[1] = (TIMING + 24) | 0x4000_0000,
        0x1ba0 | 0x1c60 | 0x1fd0 if i % 4 == 1 => {
            let field = match addr {
                0x1ba0 => 0x50e4,
                0x1c60 => 0x50d8,
                _ => 0x50dc,
            };
            c.gpr[1] = (SDA - field + 16) | 0x4000_0000;
        }
        0x1c9c if i % 4 == 1 => c.gpr[1] = (SDA - 0x50d8 - 20) | 0x4000_0000,
        _ => {}
    }
    m.clear_dirty();
    c
}

fn fault_input(c: &mut Cpu) -> bool {
    match c.pc & 65535 {
        0x06dc | 0x06f8 | 0x0710 | 0x07bc | 0x07d8 | 0x07f0 | 0x089c | 0x08b8 | 0x08d0 => {
            c.gpr[3] = END - 2
        }
        0x08f0 => c.gpr[13] = END + 0x5158,
        0x09d0 => c.gpr[1] = END - 0x38,
        0x0ad0 => c.gpr[1] = END - 0x1c,
        0x0b80 => c.gpr[1] = END - 0x10,
        0x0a0c | 0x0b10 | 0x0bc0 => c.gpr[1] = END,
        0x0a54 | 0x0b5c => c.gpr[13] = END + 0x5144 + 4,
        0x0c18 | 0x0c24 => c.gpr[1] = END - 100,
        0x0ca0 | 0x0d10 | 0x0d80 | 0x1940 => c.gpr[1] = END - 4,
        0x0cec | 0x0d5c | 0x0dcc | 0x1c40 | 0x1c9c | 0x1ff8 => c.gpr[1] = END - 20,
        0x0df0 | 0x0e10 | 0x0e30 => c.gpr[4] = END - 2,
        0x1964 => c.gpr[31] = END - 4,
        0x19e0 | 0x1b0c => c.gpr[31] = END,
        0x19f4 | 0x1a00 | 0x1b1c => c.gpr[29] = END,
        0x1a20 => c.gpr[1] = END - 20,
        0x1b80 => c.gpr[1] = END - 52,
        0x1fd0 => c.gpr[13] = END + 0x50dc,
        0x06d0 | 0x07b0 | 0x0890 | 0x0970 | 0x09f8 | 0x0a1c | 0x0a60 | 0x0a6c | 0x0afc | 0x0b20
        | 0x0b68 | 0x0b74 | 0x0bac | 0x0bd0 | 0x0bdc | 0x0cc0 | 0x0d30 | 0x0da0 | 0x0e50
        | 0x0e60 | 0x1974 | 0x1a68 | 0x1a6c | 0x1a88 | 0x1a8c | 0x1aac | 0x1ae8 | 0x1ba0
        | 0x1bb8 | 0x1bc4 | 0x1be8 | 0x1c50 | 0x1c60 | 0x1ff0 => c.gpr[13] = END + 0x5200,
        _ => return false,
    }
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
        assert_eq!(c.lr, expected.lr, "link {pc:x} case {i}");
        check(&c, &expected, m, oracle);
    }
    let mut c = example(pc, 0, m);
    example(pc, 0, oracle);
    if !fault_input(&mut c) {
        return;
    }
    let mut expected = c.clone();
    let fault = step(&mut expected, oracle);
    assert!(matches!(fault, Err(Stop::Fault { .. })), "fault {pc:x}");
    decline(run, &mut c, m);
    assert!(step(&mut c, m) == fault);
    check(&c, &expected, m, oracle);
}

#[test]
fn recorded_aux_banks_and_callbacks_match_steps_and_reject_patches() {
    recorded(0x801a_06d0..0x801a_0e90, 61, memory, select, differential);
}

#[test]
fn recorded_output_frames_and_interrupts_match_steps_and_reject_patches() {
    recorded(0x801a_1940..0x801a_1cc0, 32, memory, select, differential);
    recorded(0x801a_1fd0..0x801a_2020, 3, memory, select, differential);
}

#[test]
fn hook_argument_is_read_after_the_first_output_store() {
    let mut m = memory();
    let mut c = example(0x801a_0df0, 0, &mut m);
    c.gpr[3] = (SDA - 0x514c) | 0x4000_0000;
    m.write_u32(SDA - 0x5140, 41).unwrap();
    m.write_u32(SDA - 0x514c, 56).unwrap();
    assert_eq!(read_pair::<0>(&mut c, &mut m), Some(c.lr & !3));
    assert_eq!(m.read_u32(TIMING), Ok(41));
    assert_eq!(c.gpr[0], 41);
}

#[test]
fn callback_and_buffer_are_reloaded_after_each_boundary() {
    let mut m = memory();
    let mut c = example(0x801a_09d0, 0, &mut m);
    c.gpr[8] = 0x8037_8d20;
    let epoch = m.code_epoch();
    assert_eq!(prepare::<0>(&mut c, &mut m), Some(0x801a_c440));
    assert_eq!(m.code_epoch(), epoch + 3);
    m.write_u32(SDA - 0x5140, 0x8000_7003).unwrap();
    m.write_u32(SDA - 0x514c, 99).unwrap();
    c.pc = c.lr;
    assert_eq!(invoke::<0>(&mut c, &mut m), Some(0x8000_7000));
    assert_eq!((c.gpr[3], c.gpr[4], c.ctr), (SP + 0x30, 99, 0x8000_7003));
    m.write_u32(SP + 0x30, 123).unwrap();
    c.pc = c.lr;
    assert_eq!(sync::<0>(&mut c, &mut m), Some(0x801a_c4d0));
    assert_eq!((c.gpr[3], c.gpr[4]), (123, 0x480));
}

#[test]
fn rotate_stops_before_return_only_for_the_long_block() {
    for reset in [true, false] {
        let mut m = memory();
        let mut c = example(if reset { 0x801a_0c18 } else { 0x801a_0c24 }, 1, &mut m);
        c.gpr[1] = SP;
        m.write_u32(SP + 100, 0x8001_2003).unwrap();
        m.write_u32(SDA - 0x5170, u32::MAX).unwrap();
        let next = if reset {
            rotate::<true>(&mut c, &mut m)
        } else {
            rotate::<false>(&mut c, &mut m)
        };
        assert_eq!(next, Some(if reset { 0x801a_0c98 } else { 0x8001_2000 }));
        assert_eq!(m.read_u32(SDA - 0x5170), Ok(0));
        assert_eq!(c.lr, 0x8001_2003);
    }
}

#[test]
fn rotate_reloads_the_link_after_an_aliased_index_store() {
    let mut m = memory();
    let mut c = example(0x801a_0c24, 1, &mut m);
    assert_eq!(c.gpr[1] + 100, (SDA - 0x5170) | 0x4000_0000);
    m.write_u32(SDA - 0x5170, 4).unwrap();
    assert_eq!(rotate::<false>(&mut c, &mut m), Some(0));
    assert_eq!(c.lr, 2);
}

#[test]
fn frame_budget_preserves_carry_until_a_full_word_overflows() {
    let mut m = memory();
    let mut c = example(0x801a_1974, 1, &mut m);
    for (bytes, left, carry) in [(383, 1, XER_CA), (387, 0, XER_CA), (388, u32::MAX, 0)] {
        c.gpr[3] = bytes;
        c.xer = !carry;
        assert_eq!(budget(&mut c, &mut m), Some(0x801a_198c));
        assert_eq!((c.gpr[3], c.xer & XER_CA), (left, carry));
        assert_eq!(c.xer | XER_CA, u32::MAX);
    }
}

#[test]
fn late_faults_and_device_addresses_do_not_publish_partial_state() {
    let mut m = memory();
    let mut c = example(0x801a_1a20, 2, &mut m);
    c.gpr[1] = END - 20;
    decline(routes, &mut c, &mut m);
    c.gpr[1] = SP;
    c.gpr[31] = 0xcc00_0000;
    decline(routes, &mut c, &mut m);
    c.gpr[30] = 0xcc00_0000;
    decline(rotate::<true>, &mut c, &mut m);
    c.gpr[4] = 0xcc00_0000;
    c.gpr[3] = TIMING;
    decline(read_pair::<0>, &mut c, &mut m);
}
