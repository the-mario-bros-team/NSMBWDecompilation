//! USB boundary tests and optional comparisons against recorded E1 blocks.
use super::super::checks::{check, decline, recorded, NoIo};
use super::*;
use guest_cpu::Stop;

const SP: u32 = 0x8001_0080;
const SDA: u32 = 0x8003_0000;
const RECORD: u32 = 0x9001_0041;
const DATA: u32 = 0x8004_0001;
const END: u32 = 0x8180_0000;

fn memory() -> Mem {
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    for base in [SP - 128, SDA - 0x6000, SDA - 0x5000, RECORD, DATA] {
        m.mark_code(base, 4096).unwrap();
    }
    m
}

fn example(pc: u32, i: u32, m: &mut Mem) -> Cpu {
    let seed = i.wrapping_mul(0x9e37_79b9);
    let value = [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        0x8000_0000,
        65535,
        65536,
        0x7fff_ffff,
        u32::MAX,
        0xffff_ffea,
        0x1234_abcd,
        seed,
    ][(i % 16) as usize];
    let mut c = Cpu::new();
    c.gpr = std::array::from_fn(|j| seed ^ (j as u32 * 0x0707_0707));
    c.pc = pc;
    c.calls = 4;
    c.cycles = 6;
    c.lr = !seed;
    c.ctr = seed;
    c.xer = seed.rotate_left(4);
    c.cr = !seed;
    c.gpr[1] = SP;
    c.gpr[13] = SDA;
    // Follow the edge cases with distinct register values to detect swaps.
    if i < 64 {
        for r in [3, 6, 9, 14, 15, 24, 25, 26, 27, 28, 29, 30] {
            c.gpr[r] = value;
        }
    }
    c.gpr[12] = seed | 3;
    let addr = pc & 65535;
    match addr {
        0xec44 | 0xec54 | 0xecdc | 0xece4 | 0xecf0 | 0xed0c | 0xed18 => c.gpr[27] = RECORD,
        0xec90 | 0xeca4 => c.gpr[29] = RECORD,
        0xeea0 => c.gpr[28] = DATA,
        0xf494 | 0xfad8 => {
            for r in 24..=30 {
                c.gpr[r] = DATA + 32 * (r - 24) as u32;
            }
            let table = if addr == 0xf494 { 29 } else { 30 };
            c.gpr[table] = RECORD;
            // Mirrors and unaligned fields exercise the order of every store.
            if i % 4 == 1 {
                c.gpr[28] = (RECORD | 0x4000_0000) + 3;
            }
            if i % 4 == 2 {
                for r in 24..table {
                    c.gpr[r] = DATA + ((r & 1) as u32);
                }
            }
            if i % 4 == 3 {
                c.gpr[27] = (RECORD | 0x4000_0000) + i % 16;
            }
        }
        0xf578 | 0xf594 => c.gpr[26] = RECORD,
        0xfc10 | 0xfc2c => c.gpr[14] = RECORD,
        _ => {}
    }
    for base in [SP - 128, RECORD, DATA] {
        for j in 0..64 {
            m.write_u32(base + j * 4, seed ^ (j * 313)).unwrap();
        }
    }
    m.write_u32(RECORD, value).unwrap();
    m.write_u32(RECORD + 8, !seed).unwrap();
    m.write_u32(RECORD + 0x14, value).unwrap();
    m.write_u32(RECORD + 0x34, value).unwrap();
    m.write_u32(SDA - 0x5de0, value).unwrap();
    m.write_u32(SDA - 0x4b60, value).unwrap();
    m.write_u32(SDA - 0x4b5c, seed).unwrap();
    m.clear_dirty();
    c
}

fn fault_input(c: &mut Cpu) -> bool {
    match c.pc & 65535 {
        0xeb00 | 0xec10 | 0xedb0 | 0xf390 | 0xf6f0 | 0xf770 | 0xf810 | 0xf8b0 | 0xfe60 => {
            c.gpr[1] = END - 4
        }
        0xeb28 | 0xebb4 | 0xecb0 | 0xed64 | 0xedf0 | 0xeeac | 0xf3a4 | 0xf400 | 0xf434 | 0xf518
        | 0xf920 | 0xf954 | 0xf988 | 0xf9bc | 0xf9f0 | 0xfa24 | 0xfa58 | 0xfbb0 => {
            c.gpr[13] = END + 0x5de0
        }
        0xeb48 | 0xeb58 | 0xeba8 => c.gpr[13] = END + 0x4b60,
        0xeb60 | 0xeb7c => c.gpr[13] = END + 0x4b5c,
        0xebd8 | 0xed9c | 0xeee4 | 0xf754 | 0xf800 | 0xf8a0 => c.gpr[1] = END - 36,
        0xec44 | 0xec54 | 0xecdc | 0xece4 | 0xecf0 => c.gpr[27] = END - 0x34,
        0xec90 | 0xeca4 => c.gpr[29] = END - 0x14,
        0xed0c => c.gpr[27] = END - 3,
        0xed18 => c.gpr[27] = END - 8,
        0xeea0 => c.gpr[28] = END - 2,
        0xf494 => c.gpr[29] = END - 20,
        0xf578 => c.gpr[26] = END - 8,
        0xf594 => c.gpr[26] = END - 0x44,
        0xf6d8 | 0xfedc => c.gpr[1] = END - 68,
        0xf8c4 => c.gpr[1] = END - 0x5f,
        0xfad8 => c.gpr[30] = END - 52,
        0xfc10 => c.gpr[14] = END - 8,
        0xfc2c => c.gpr[14] = END - 0x45,
        0xfe44 => c.gpr[1] = END - 84,
        0xfe74 => c.gpr[1] = END - 0x48,
        0xfea4 => c.gpr[1] = END - 12,
        _ => return false,
    }
    true
}

fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
    let step = |c: &mut Cpu, mem: &mut Mem| (0..len).try_for_each(|_| c.step(mem));
    for i in 0..80 {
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
fn recorded_transfers_match_steps_and_reject_patches() {
    recorded(0x801e_eb00..0x801e_fef0, 132, memory, select, differential);
}

#[test]
fn setup_fields_are_little_endian_and_descriptor_lengths_are_big_endian() {
    let mut m = memory();
    let mut c = example(0x801e_fad8, 0, &mut m);
    c.gpr[18] = 0x1234;
    c.gpr[19] = 0x5678;
    c.gpr[20] = 0x100ab;
    let epoch = m.code_epoch();
    assert_eq!(control_vectors(&mut c, &mut m), Some(FLUSH));
    assert_eq!(m.code_epoch(), epoch + 20);
    for (r, bytes) in [(26, [0x34, 0x12]), (25, [0x78, 0x56]), (24, [0xab, 0])] {
        assert_eq!(m.ram(c.gpr[r], 2).unwrap(), bytes);
    }
    assert_eq!(m.read_u32(RECORD + 20), Ok(2));
    assert_eq!(m.read_u32(RECORD + 52), Ok(0x100ab));
    assert_eq!(c.lr, 0x801e_fb40);
}

#[test]
fn interrupt_length_and_callback_keep_different_widths() {
    let mut m = memory();
    let mut c = example(0x801e_f494, 0, &mut m);
    c.gpr[22] = 0x1234_5678;
    assert_eq!(block_vectors(&mut c, &mut m), Some(FLUSH));
    assert_eq!(m.read_u16(c.gpr[27]), Ok(0x5678));
    assert_eq!(m.read_u32(RECORD + 20), Ok(0x1234_5678));
    c.pc = 0x801e_f594;
    c.gpr[26] = DATA;
    assert_eq!(submit_block(&mut c, &mut m), Some(0x8022_58b0));
    assert_eq!(m.read_u16(DATA + 0x44), Ok(0x5678));
    assert_eq!(m.read_u32(DATA + 0x34), Ok(3));
    assert_eq!(c.gpr[8], COMPLETE);
}

#[test]
fn completion_observes_edits_at_each_call_boundary() {
    let mut m = memory();
    let mut c = example(0x801e_ecf0, 3, &mut m);
    assert_eq!(log_callback(&mut c, &mut m), Some(0x801e_ed08));
    assert_eq!(m.read_u32(RECORD + 0x34), Ok(0));
    m.write_u32(RECORD, 0x8003_0003).unwrap();
    c.pc = 0x801e_ed0c;
    assert_eq!(callback(&mut c, &mut m), Some(0x801e_ed18));
    m.write_u32(RECORD + 8, 45).unwrap();
    m.write_u32(RECORD, 0).unwrap();
    c.pc = 0x801e_ed18;
    assert_eq!(invoke(&mut c, &mut m), Some(0x8003_0000));
    assert_eq!(
        (c.ctr, c.lr, c.calls, c.gpr[4]),
        (0x8003_0003, 0x801e_ed28, 5, 45)
    );
}

#[test]
fn owned_callback_survives_guest_ram_and_preserves_the_alternate_field() {
    let saved = {
        let mut m = memory();
        m.write_u32(RECORD + 4, 91).unwrap();
        Callback {
            target: 9,
            argument: 5,
        }
        .publish(&mut m, RECORD)
        .unwrap();
        assert_eq!(m.read_u32(RECORD + 4), Ok(91));
        Callback::read(&m, RECORD).unwrap()
    };
    assert_eq!((saved.target, saved.argument), (9, 5));
}

#[test]
fn devices_and_last_store_faults_decline_without_partial_writes() {
    let mut m = memory();
    let mut c = example(0x801e_fad8, 0, &mut m);
    c.gpr[27] = 0xcc00_0000;
    decline(control_vectors, &mut c, &mut m);
    c.gpr[14] = END - 0x45;
    decline(submit_control, &mut c, &mut m);
    c.gpr[26] = END - 0x44;
    decline(submit_block, &mut c, &mut m);
    c.gpr[1] = END - 12;
    decline(request_control, &mut c, &mut m);
}

#[test]
fn completion_loop_reloads_live_count_and_buffer() {
    let mut m = memory();
    let mut c = example(0x801e_ec90, 3, &mut m);
    assert_eq!(log_buffer(&mut c, &mut m), Some(0x801e_eca0));
    m.write_u32(RECORD + 0x14, 0).unwrap();
    c.pc = 0x801e_eca4;
    assert_eq!(release_buffer(&mut c, &mut m), Some(0x801e_ecdc));
    c.gpr[27] = RECORD;
    c.gpr[28] = 0;
    m.write_u32(RECORD + 0x34, 1).unwrap();
    c.pc = 0x801e_ecdc;
    assert_eq!(more::<true>(&mut c, &mut m), Some(0x801e_ecf0));
}
