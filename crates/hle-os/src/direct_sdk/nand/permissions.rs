//! Resume nandSplitPerm at E1 branch boundaries. The upstream C function
//! decodes the mode. Only the stores already reached may be visible to IOS.
use super::*;
use crate::direct_sdk::edits::Edits;

#[repr(C)]
struct Permissions {
    owner: u32,
    group: u32,
    other: u32,
}

unsafe extern "C" {
    fn ogws_split_perm(perm: u8) -> Permissions;
    fn ogws_compose_perm(owner: u32, group: u32, other: u32) -> u8;
}

fn split(mode: u32) -> Permissions {
    // SAFETY: nand_fs.c takes a byte and returns three u32 fields by value.
    unsafe { ogws_split_perm(mode as u8) }
}

/// Decode an access byte, retaining the order of writes for the caller.
///
/// # Original
/// E1 0x801D9130, nandSplitPerm.
/// # Confidence
/// Two bits each for owner, group and other access.
pub fn split_fields(mode: u32) -> [u32; 3] {
    let p = split(mode);
    [p.owner, p.group, p.other]
}

/// Compose the permission byte returned by a status request.
///
/// # Original
/// E1 0x801D90D0, nandComposePerm.
/// # Confidence
/// The SDK ignores bits above the two access flags in each group.
pub fn compose(owner: u32, group: u32, other: u32) -> u8 {
    // SAFETY: the bridge accepts three integer flags and returns one byte.
    unsafe { ogws_compose_perm(owner, group, other) }
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_9130, 6) => (0xbe6b_c33c_aa83_f050, begin),
        (0x801d_9148, 5) => (0x4238_baee_a0d6_ff88, apply::<4, 1, 1>),
        (0x801d_9154, 2) => (0xb716_a16e_c41f_75f3, test_bit::<1>),
        (0x801d_915c, 5) => (0xe0b8_f4fd_9686_199a, apply::<4, 2, 2>),
        (0x801d_9168, 2) => (0xf843_9358_7706_216c, test_bit::<2>),
        (0x801d_9170, 5) => (0xdefe_3319_da48_8045, apply::<5, 1, 3>),
        (0x801d_917c, 2) => (0xb685_1047_f120_de9e, test_bit::<3>),
        (0x801d_9184, 5) => (0x22e3_0a87_d051_852e, apply::<5, 2, 4>),
        (0x801d_9190, 2) => (0xdb9f_b111_111c_08f8, test_bit::<4>),
        (0x801d_9198, 5) => (0x609f_fe15_aaa0_838d, apply::<6, 1, 5>),
        (0x801d_91a4, 2) => (0xc09c_d251_e6ea_90be, test_bit::<5>),
        (0x801d_91ac, 4) => (0x4b3c_1b16_15e6_52c1, apply::<6, 2, 6>),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut edits = Edits::<3>::new();
    for &addr in &c.gpr[4..=6] {
        edits.stage(m, addr, 4, 0u32)?;
    }
    edits.commit(m);
    let read = split(c.gpr[3]).owner & 1;
    c.gpr[0] = 0;
    branch(c, read.cmp(&0), read == 0, 0x801d_9154, 24)
}

// E1 leaves the tested bit in its original position in r0.
fn next<const STEP: usize>(c: &mut Cpu, bytes: u32) -> Option<u32> {
    let p = split(c.gpr[3]);
    let access = [p.owner << 4, p.group << 2, p.other][STEP / 2];
    let bit = access & [0x10, 0x20, 4, 8, 1, 2][STEP];
    c.gpr[0] = bit;
    let skip = if STEP == 5 {
        c.lr & !3
    } else {
        c.pc + bytes + 12
    };
    branch(c, bit.cmp(&0), bit == 0, skip, bytes)
}

fn test_bit<const STEP: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    next::<STEP>(c, 8)
}

fn apply<const REG: usize, const ACCESS: u32, const STEP: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    // Re-read the destination. Outputs may alias or change between steps.
    let value = word(m, c.gpr[REG])? | ACCESS;
    store(m, c.gpr[REG], value)?;
    if STEP == 6 {
        c.gpr[0] = value;
        return Some(c.lr & !3);
    }
    next::<STEP>(c, 20)
}

#[test]
fn every_nand_permission_byte() {
    for byte in 0..=255 {
        let p = split(0xffff_0000 | byte);
        assert_eq!(
            [p.owner, p.group, p.other],
            [byte >> 4 & 3, byte >> 2 & 3, byte & 3]
        );
    }
}

#[test]
fn inaccessible_last_output_leaves_first_two_intact() {
    use crate::direct_sdk::checks::{decline, NoIo};
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    c.gpr[4..=6].copy_from_slice(&[0x8001_4000, 0x8001_4004, 0x817f_fffd]);
    decline(begin, &mut c, &mut m);
}
