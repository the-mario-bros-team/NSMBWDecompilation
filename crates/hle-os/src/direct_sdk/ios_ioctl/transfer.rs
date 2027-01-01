//! Synchronous IOS writes and seeks share the read allocator, message
//! header and submission code. Only a write flushes a caller buffer.
use super::*;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8022_5220, 13) => (0x3679_200c_6f8b_eab6, transfer),
        (0x8022_5254, 2) => (0xed70_ef34_8a5d_7501, fail::<-4, 0x8022_52a4>),
        (0x8022_525c, 4) => (0x2ceb_2edd_fdcf_e031, allocate),
        (0x8022_526c, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_5278, 2) => (0xd3bf_51b8_e068_696b, fail::<-22, 0x8022_52a4>),
        (0x8022_5280, 11) => (0x199b_a735_f5d0_961c, init::<4, false, 28, 31, 0x8022_5304>),
        (0x8022_52a4, 2) => (0x99fb_d729_e19e_b42e, status::<0x8022_5304>),
        (0x8022_52ac, 4) => (0x2372_4bbe_73e5_ce2c, request::<5, 31>),
        (0x8022_52bc, 2) => (0xed70_8f34_8a5c_d1e1, fail::<-4, 0x8022_52ec>),
        (0x8022_52c4, 2) => (0x1dca_ae16_d89f_821d, write_buffer),
        (0x8022_52cc, 2) => (0x4ef4_f53c_2682_8bf2, address::<29>),
        (0x8022_52d8, 5) => (0x8058_60ec_6122_d8ae, write_args),
        (0x8022_52ec, 2) => (0x99fc_0f29_e19f_1356, check_status),
        (0x8022_52f4, 3) => (0x85d4_5299_b33c_f899, submit::<false>),
        (0x8022_5300, 10) => (0x2397_678a_baf0_9b79, pop::<32, 28>),
        (0x8022_5304, 9) => (0x61b9_99af_16db_fd67, return_status),
        (0x8022_5410, 13) => (0x3679_200c_6f8b_eab6, transfer),
        (0x8022_5444, 2) => (0xed70_ef34_8a5d_7501, fail::<-4, 0x8022_5494>),
        (0x8022_544c, 4) => (0x2ce4_42dd_fdc9_e37f, allocate),
        (0x8022_545c, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_5468, 2) => (0xd3bf_51b8_e068_696b, fail::<-22, 0x8022_5494>),
        (0x8022_5470, 11) => (0x4d4f_71e9_3cca_0a27, init::<5, false, 28, 31, 0x8022_54d4>),
        (0x8022_5494, 2) => (0x99fc_3729_e19f_574e, status::<0x8022_54d4>),
        (0x8022_549c, 4) => (0x614f_84ae_ca52_3bb6, request::<3, 31>),
        (0x8022_54ac, 2) => (0xed70_af34_8a5d_0841, fail::<-4, 0x8022_54bc>),
        (0x8022_54b4, 4) => (0xc14c_de83_50de_240e, seek_args),
        (0x8022_54bc, 2) => (0x99fc_0f29_e19f_1356, check_status),
        (0x8022_54c4, 3) => (0x85cd_de99_b337_c7cf, submit::<false>),
        (0x8022_54d0, 10) => (0x2397_678a_baf0_9b79, pop::<32, 28>),
        (0x8022_54d4, 9) => (0x61b9_99af_16db_fd67, return_status),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn transfer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr.copy_within(3..6, 28);
    c.gpr[31] = 0;
    output(c, c.pc + 60, 52)
}

fn fail<const ERROR: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = ERROR as u32;
    Some(TARGET)
}

fn status<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rc = c.gpr[31] as i32;
    branch(c, rc.cmp(&0), rc != 0, TARGET, 8)
}

fn write_buffer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let buffer = c.gpr[29] as i32;
    branch(c, buffer.cmp(&0), buffer == 0, 0x8022_52d4, 8)
}

// The IOS union uses the same two words for (physical source, length)
// and (signed file offset, origin). Preserve the full signed bit pattern.
fn arguments(m: &mut Mem, message: u32, first: u32, second: u32) -> Option<()> {
    let dst = message.wrapping_add(12);
    m.ram(dst, 8)?;
    m.write_u32(dst, first).unwrap();
    m.write_u32(dst + 4, second).unwrap();
    Some(())
}

fn write_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    arguments(m, c.gpr[5], c.gpr[0], c.gpr[30])?;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    call(c, FLUSH, c.pc + 20)
}

fn seek_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    arguments(m, c.gpr[3], c.gpr[29], c.gpr[30])?;
    let rc = c.gpr[31] as i32;
    branch(c, rc.cmp(&0), rc != 0, 0x8022_54d4, 16)
}

fn return_status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let rc = c.gpr[31];
    let next = pop::<32, 28>(c, m)?;
    c.gpr[3] = rc;
    Some(next)
}

#[test]
fn write_and_seek_preserve_words_and_decline_a_short_request() {
    use crate::direct_sdk::checks::{decline, NoIo};
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    c.gpr[5] = 0x8180_0000 - 16;
    decline(write_args, &mut c, &mut m);
    c.gpr[5] = 0x8001_0200;
    c.gpr[0] = 0x1002_0000;
    c.gpr[29] = 0x9002_0000;
    c.gpr[30] = 0x1122;
    assert_eq!(write_args(&mut c, &mut m), Some(FLUSH));
    assert_eq!(&c.gpr[3..5], &[0x9002_0000, 0x1122]);
    assert_eq!(word(&m, 0x8001_020c), Some(0x1002_0000));
    assert_eq!(word(&m, 0x8001_0210), Some(0x1122));
    c.gpr[3] = c.gpr[5];
    c.gpr[29] = (-16i32) as u32;
    c.gpr[30] = 2;
    c.pc = 0x8022_54b4;
    assert_eq!(seek_args(&mut c, &mut m), Some(0x8022_54c4));
    assert_eq!(word(&m, 0x8001_020c), Some(0xffff_fff0));
    assert_eq!(word(&m, 0x8001_0210), Some(2));
}
