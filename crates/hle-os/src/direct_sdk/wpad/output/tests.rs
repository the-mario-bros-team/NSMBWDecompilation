//! Native commands, live reply windows and completion through RAM mirrors.
use super::*;
use crate::direct_sdk::{checks::NoIo, select};
use guest_cpu::direct::Session;

const A: u32 = 0x9000_1001;
const B: u32 = A + 0x1000;
const SRC: u32 = 0x8000_3fed;
const MIRROR: u32 = 0x4000_0000;

fn state(m: &Mem, control: u32) -> Pending {
    let key = m.view().offset(control + 0x850, 0x138).unwrap();
    with_native_state(|r: &mut Requests| r.0.iter().flatten().find(|(k, _)| *k == key).unwrap().1)
        .unwrap()
}

#[test]
fn command_preserves_stack_residue_and_numeric_fields() {
    assert_eq!(std::mem::size_of::<Command>(), 48);
    assert_eq!(std::mem::offset_of!(Command, length), 26);
    assert_eq!(std::mem::offset_of!(Command, read_length), 32);
    assert_eq!(std::mem::offset_of!(Command, callback), 44);
    assert_eq!(std::mem::offset_of!(Pending, destination), 8);
    assert_eq!(std::mem::offset_of!(Pending, length), 28);
    assert_eq!(std::mem::offset_of!(Pending, delayed), 32);
    let mut m = Mem::new(Box::new(NoIo));
    for n in 0..=255u32 {
        let words: [u32; 12] =
            std::array::from_fn(|i| (n * 12 + i as u32).wrapping_mul(0x9e37_79b9));
        for (i, v) in words.iter().enumerate() {
            m.write_u32(SRC + i as u32 * 4, *v).unwrap();
        }
        let cmd = Command::read(&m, SRC | MIRROR).unwrap();
        assert_eq!(cmd.words(), words);
        assert_eq!(cmd.data_pad, (words[6] >> 16) as u8);
        assert_eq!(cmd.read_pad, words[8] as u16);
        assert_eq!(cmd.read_length, (words[8] >> 16) as u16);
    }
}

#[test]
fn request_is_replaced_during_callback_and_recycled_between_sessions() {
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(A, 0x988).unwrap();
    m.write_u32(SRC + 28, 0x9000_4000).unwrap();
    m.write_u16(SRC + 32, 56).unwrap();
    m.write_u32(SRC + 36, 0x4a4_0062).unwrap();
    m.write_u32(SRC + 40, 0x9000_8800).unwrap();
    m.write_u32(SRC + 44, 0x8000_4000).unwrap();
    let epoch = m.code_epoch();
    assert_eq!(request(&mut m, A, SRC), Some(0x9000_4000));
    assert_eq!(m.code_epoch(), epoch + 4);
    assert_eq!(schedule(&mut m, A, SRC, 0x17, None), Some(0x8000_4000));
    assert_eq!(arm(&mut m, A, u64::MAX - 1, 9), Some(7));
    let p = state(&m, A);
    assert_eq!(
        (p.address, p.length, p.callback, p.id, p.deadline),
        (0x4a4_0062, 56, 0x8000_4000, 0x17, 7)
    );
    assert_eq!(status(&mut m, B, SRC, 0), Some(0x9000_8800));
    assert_eq!(state(&m, B).busy, 1);
    fail(&mut m, A);
    assert_eq!(state(&m, A).error, u32::MAX);
    m.write_u32((A + 0x978) | MIRROR, 0x176c).unwrap();
    m.write_u32((A + 0x89c) | MIRROR, 0x8000_5000).unwrap();
    assert_eq!(address(&m, A), Some(0x176c));
    assert_eq!(callback(&m, A | MIRROR), Some(0x8000_5000));
    m.write_u16(SRC + 32, 42).unwrap();
    m.write_u32(SRC + 28, 0x8000_0080).unwrap();
    assert_eq!(request(&mut m, A | MIRROR, SRC), Some(0x8000_0080));
    clear_callback(&mut m, A).unwrap();
    assert_eq!(
        (
            state(&m, A).callback,
            state(&m, A).length,
            state(&m, A).error
        ),
        (0, 42, 0)
    );
    assert_eq!(state(&m, B).info, 0x9000_8800);
    clear_info(&mut m, B);
    clear_busy(&mut m, B);
    assert_eq!(state(&m, B), Pending::default());
    drop(session);
    let _next = Session::start_with_native(&[], false, true, select).unwrap();
    with_native_state(|r: &mut Requests| assert!(r.0.iter().all(Option::is_none))).unwrap();
}

#[test]
fn mirrored_interleaved_reads_and_short_commands() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let dst = A + 0x974;
    let command = (dst - 28) | MIRROR;
    m.write_u32(dst, 0x8000_4000).unwrap();
    m.write_u32(dst + 4, 0x8000_0001).unwrap();
    m.write_u32(dst + 8, 0x1234_5678).unwrap();
    assert_eq!(request(&mut m, A, command), Some(0x8000_4000));
    let p = state(&m, A);
    assert_eq!((p.address, p.length, p.error), (0, 0, 0));
    assert_eq!(status(&mut m, A, (A + 0x8bc - 40) | MIRROR, 77), Some(77));
    let end = 0x8180_0000;
    m.write_u32(end - 4, 22).unwrap();
    assert_eq!(request(&mut m, A, end - 40), Some(0));
    assert_eq!(state(&m, A).address, 22);
    let before = state(&m, A);
    assert_eq!(request(&mut m, A, end - 39), None);
    assert_eq!(schedule(&mut m, A, end - 47, 1, Some(SRC)), None);
    assert_eq!(state(&m, A), before);
    assert_eq!(m.read_u8(SRC).unwrap(), 0);
    assert_eq!(arm(&mut m, end - 0x911, 7, 1), Some(8));
    assert_eq!(deadline(&m, end - 0x911), Some(8));
    assert_eq!(arm(&mut m, end - 0x910, 7, 1), None);
}

#[test]
fn live_register_replies_and_overlapping_requests_match_e1() {
    use crate::direct_sdk::{
        checks::{check, recorded},
        wpad, Native,
    };
    use guest_cpu::Cpu;
    const PCS: [u32; 22] = [
        0x801d_dd34,
        0x801d_ddd4,
        0x801d_ddf8,
        0x801d_de10,
        0x801d_de1c,
        0x801d_de2c,
        0x801d_deb4,
        0x801d_dec4,
        0x801e_6f90,
        0x801e_6ff8,
        0x801e_7004,
        0x801e_7020,
        0x801e_70a8,
        0x801e_70e0,
        0x801e_70f0,
        0x801e_7128,
        0x801e_713c,
        0x801e_7188,
        0x801e_72bc,
        0x801e_72d8,
        0x801e_7458,
        0x801e_7480,
    ];
    fn memory() -> Mem {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        m.mark_code(A, 0x988).unwrap();
        m.mark_code(SRC, 48).unwrap();
        m
    }
    fn differential(pc: u32, len: usize, run: Native, m: &mut Mem, oracle: &mut Mem) {
        for n in 0..32u32 {
            let seed = n.wrapping_mul(0x9e37_79b9);
            let mut c = Cpu::new();
            c.pc = pc;
            c.gpr = std::array::from_fn(|i| seed.rotate_left(i as u32));
            c.xer = seed;
            c.cr = !seed;
            if pc == 0x801d_dd34 {
                c.gpr[3] = 0;
                c.gpr[4] = SRC;
            }
            c.gpr[21] = SRC;
            c.gpr[24] = match pc {
                // Slide the 12-byte read parameters across the 14-byte
                // response, including partial and mirrored aliases.
                0x801d_ddd4 => (A + 0x974 - 28 - 14 + n) | MIRROR,
                0x801d_ddf8 if n & 1 == 0 => (A + 0x8bc - 40) | MIRROR,
                _ => SRC,
            };
            c.gpr[26] = (SRC + 32 + (n & 15)) | MIRROR;
            c.gpr[27] = A;
            c.gpr[28] = if matches!(pc, 0x801d_deb4 | 0x801d_dec4) {
                SRC
            } else {
                A | MIRROR
            };
            c.gpr[29] = A;
            c.gpr[30] = if pc == 0x801e_6f90 { 0 } else { A | MIRROR };
            c.gpr[31] = wpad::TABLE;
            for mem in [&mut *m, &mut *oracle] {
                mem.write_u32(wpad::TABLE, A).unwrap();
                mem.write_u32(0x8000_00f8, !seed).unwrap();
                for off in (0..48).step_by(4) {
                    mem.write_u32(SRC + off, seed.wrapping_add(off)).unwrap();
                    mem.write_u32(A + 0x964 + off, !seed.wrapping_add(off))
                        .unwrap();
                }
                mem.write_u32(A + 0x89c, seed).unwrap();
                mem.write_u8(A + 0x8c8, n as u8).unwrap();
                mem.clear_dirty();
            }
            let mut expected = c.clone();
            for _ in 0..len {
                expected.step(oracle).unwrap();
            }
            assert_eq!(run(&mut c, m), Some(expected.pc), "{pc:x} {n}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&c, &expected, m, oracle);
        }
    }
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    recorded(
        PCS[0]..PCS[21] + 4,
        PCS.len(),
        memory,
        |pc, words| {
            if PCS.contains(&pc) {
                select(pc, words)
            } else {
                None
            }
        },
        differential,
    );
}

#[test]
fn reset_preserves_the_connection_callback_and_uses_the_second_clock() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    m.mark_code(A, 0x988).unwrap();
    m.write_u32(A + 0x8a4, 0x8000_4000).unwrap();
    m.write_u32(SRC + 44, 0x8000_0100).unwrap();
    m.write_u32(SRC + 40, 0x9000_0080).unwrap();
    status(&mut m, A, SRC, 0).unwrap();
    schedule(&mut m, A, SRC, 0x15, None).unwrap();
    arm(&mut m, A, 9, 2).unwrap();
    assert_eq!(reset_command(&m, A | MIRROR), (0, 0, 0));
    let first = state(&m, A);
    assert_eq!((first.deadline, first.id), (11, 0x15));
    // Simulate the stores followed by a new command during the clock call.
    for field in [0x850, 0x89c] {
        m.write_u32(A + field, 0).unwrap();
    }
    m.write_u8(A + 0x8c0, 0).unwrap();
    m.write_u32((A + 0x89c) | MIRROR, 0x8000_2000).unwrap();
    let epoch = m.code_epoch();
    reset_read(&mut m, A, 0x1234_5678_90ab_cdef, 0);
    let p = state(&m, A);
    assert_eq!(m.code_epoch(), epoch + 9);
    assert_eq!(p.deadline, 0x1234_5678_90ab_cdef);
    assert_eq!((p.callback, p.id), (0x8000_2000, 0x15));
    assert_eq!(m.read_u32(A + 0x8a4).unwrap(), 0x8000_4000);
    reset_read(&mut m, A | MIRROR, 7, 0x1234_abcd);
    let p = state(&m, A);
    assert_eq!(
        (p.destination, p.address, p.error),
        (0x1234_abcd, 0x1234_abcd, 0x1234_abcd)
    );
    assert_eq!((p.deadline, p.length, p.delayed), (7, 0xabcd, 0xcd));
    assert_eq!(deadline(&m, A), Some(7));
}
