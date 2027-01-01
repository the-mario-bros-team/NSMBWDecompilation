//! Synchronous NAND creation, open, write and close. Keep error conversion,
//! absolute path resolution and IOS calls at their original boundaries.
use super::*;
use crate::direct_sdk::edits::Edits;

#[repr(C)]
struct FileStatus {
    fd: i32,
    mark_offset: u32,
    mark: u32,
}

unsafe extern "C" {
    fn ogws_inspect_permission(perm: u8) -> u32;
    fn ogws_file_status(result: i32, opening: u32) -> FileStatus;
}

impl FileStatus {
    fn update(fd: u32, opening: bool) -> Self {
        // SAFETY: the SDK bridge takes scalar arguments. Its return value
        // contains an i32 descriptor and two u32 fields, with no pointers.
        unsafe { ogws_file_status(fd as i32, opening as u32) }
    }
}

/// Return the descriptor and mark published by a successful open or close.
///
/// # Original
/// E1 0x801D95B0 and 0x801D9850.
/// # Confidence
/// On close only the mark is published.
pub fn status(fd: u32, opening: bool) -> (u32, u8) {
    let update = FileStatus::update(fd, opening);
    (update.fd as u32, update.mark as u8)
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_84e0, 10) => (0x776f_3e77_f653_21f6, begin_create),
        (0x801d_8508, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_8518>),
        (0x801d_8510, 2) => (0x304f_e4cc_be3e_506a, error::<-128, 0x801d_85cc>),
        (0x801d_8518, 23) => (0x2878_7794_b0d6_186b, prepare),
        (0x801d_8574, 2) => (0xdd47_7069_1aab_15ea, private),
        (0x801d_857c, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_858c>),
        (0x801d_8584, 2) => (0x7c68_dfcb_ae1a_3934, error::<-102, 0x801d_85c8>),
        (0x801d_858c, 2) => (0x2357_bf15_0b31_a96f, inspect),
        (0x801d_8594, 2) => (0x866d_b721_4647_d0e7, error::<-101, 0x801d_85c8>),
        (0x801d_859c, 5) => (0xb624_390b_d6a3_4b57, split),
        (0x801d_85b0, 6) => (0xb5cf_da1a_1b58_65c7, create),
        (0x801d_85cc, 7) => (0x3790_b16c_f369_baae, pop::<112, 29>),
        (0x801d_8ae0, 10) => (0x9578_b86c_3425_7b10, file::begin),
        (0x801d_8b08, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x801d_8b28>),
        (0x801d_8b10, 4) => (0x1f65_2bce_1722_4bb4, write),
        (0x801d_8b2c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801d_9548, 2) => (0x9739_8b2d_e847_5ef5, test::<27, 2, true, 0x801d_9564>),
        (0x801d_9564, 3) => (0xa42d_aece_01a9_c374, write_mode),
        (0x801d_958c, 3) => (0x27aa_cbf9_b7a4_9f1d, open),
        (0x801d_95b0, 10) => (0x959e_8c6c_3445_ff89, file::begin),
        (0x801d_95d8, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_95e8>),
        (0x801d_95e0, 2) => (0x304f_60cc_be3d_701e, error::<-128, 0x801d_9620>),
        (0x801d_95e8, 6) => (0xbebe_268e_8a35_fcd7, open_args),
        (0x801d_9600, 2) => (0xe8c5_e6b6_5816_ce51, opened),
        (0x801d_9608, 5) => (0xec97_882e_e961_afac, publish),
        (0x801d_9620, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801d_9850, 6) => (0xd6bd_0f8d_78b4_f9b7, begin_close),
        (0x801d_9868, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_9878>),
        (0x801d_9870, 2) => (0x304f_58cc_be3d_6286, error::<-128, 0x801d_98a8>),
        (0x801d_9878, 3) => (0x0539_63b8_3abb_0c7a, mark),
        (0x801d_9884, 2) => (0x545c_3ac0_24ba_618a, error::<-8, 0x801d_98a8>),
        (0x801d_988c, 2) => (0xbcd1_f4da_b64d_07ba, close),
        (0x801d_9894, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x801d_98a4>),
        (0x801d_989c, 3) => (0x6582_173e_a814_2c7b, closed),
        (0x801d_98a8, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

pub(super) fn error<const RESULT: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = RESULT as u32;
    Some(TARGET)
}

fn begin_create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<112, 29>(c, m)?;
    c.gpr.copy_within(3..6, 29);
    call(c, INITIALIZED, c.pc + 40)
}

fn prepare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let outputs = c.gpr[1].wrapping_add(8);
    let path = c.gpr[1].wrapping_add(24);
    m.ram(outputs, 12)?;
    zero_path(m, path)?;
    for i in [0, 4, 8] {
        m.write_u32(outputs + i, 0).unwrap();
    }
    c.gpr[0] = 0;
    c.gpr[4] = c.gpr[29];
    c.gpr[3] = path;
    call(c, ABSOLUTE, c.pc + 92)
}

fn private(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    call(c, PRIVATE, c.pc + 8)
}

fn inspect(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    // SAFETY: nandInspectPermission takes the low byte by value and
    // returns the tested bit, including its original position.
    let read = unsafe { ogws_inspect_permission(c.gpr[30] as u8) };
    c.gpr[0] = read;
    branch(c, read.cmp(&0), read != 0, 0x801d_859c, 8)
}

fn split(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    for reg in 4..=6 {
        c.gpr[reg] = c.gpr[1].wrapping_add((reg as u32 - 2) * 4);
    }
    call(c, 0x801d_9130, c.pc + 20)
}

fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let owner = word(m, sp.wrapping_add(8))?;
    let group = word(m, sp.wrapping_add(12))?;
    let other = word(m, sp.wrapping_add(16))?;
    c.gpr[3] = sp.wrapping_add(24);
    c.gpr[4] = c.gpr[31];
    c.gpr[5..8].copy_from_slice(&[owner, group, other]);
    call(c, 0x8022_73a0, c.pc + 24)
}

fn write(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = records::File::descriptor(m, c.gpr[29])?;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    call(c, 0x8022_7970, c.pc + 16)
}

fn write_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 2;
    let async_flag = c.gpr[29] as i32;
    branch(c, async_flag.cmp(&0), async_flag == 0, 0x801d_958c, 12)
}

fn open(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31];
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8022_75a0, c.pc + 12)
}

fn open_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[31];
    c.gpr[5..=7].fill(0);
    call(c, 0x801d_94a0, c.pc + 24)
}

fn opened(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    branch(c, result.cmp(&0), result < 0, 0x801d_961c, 8)
}

fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let update = FileStatus::update(c.gpr[3], true);
    let info = c.gpr[30];
    let mut edits = Edits::<2>::new();
    edits.stage(m, info, 4, update.fd as u32)?;
    edits.stage(m, info.wrapping_add(update.mark_offset), 1, update.mark)?;
    edits.commit(m);
    c.gpr[0] = update.mark;
    c.gpr[3] = 0;
    Some(0x801d_9620)
}

fn begin_close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[31] = c.gpr[3];
    call(c, INITIALIZED, c.pc + 24)
}

fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let open = FileStatus::update(0, true);
    let mark = records::File::mark(m, c.gpr[31])?;
    c.gpr[0] = mark;
    branch(c, mark.cmp(&open.mark), mark == open.mark, 0x801d_988c, 12)
}

fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = records::File::descriptor(m, c.gpr[31])?;
    call(c, 0x8022_7a40, c.pc + 8)
}

fn closed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let update = FileStatus::update(0, false);
    put(m, c.gpr[31].wrapping_add(update.mark_offset), update.mark)?;
    c.gpr[0] = update.mark;
    call(c, ERROR, c.pc + 12)
}

#[test]
fn open_and_close_preserve_the_safe_file_fields() {
    use crate::direct_sdk::checks::{decline, NoIo};
    let mut m = Mem::new(Box::new(NoIo));
    m.track_writes();
    let mut c = Cpu::new();
    let info = 0x8001_0000;
    c.gpr[3] = 0x1234;
    c.gpr[30] = 0x8180_0000 - 0x8a;
    decline(publish, &mut c, &mut m);
    m.ram_mut(info, 0x8c).unwrap().fill(0xab);
    c.gpr[30] = info;
    assert_eq!(publish(&mut c, &mut m), Some(0x801d_9620));
    let mut expected = [0xab; 0x8c];
    expected[..4].copy_from_slice(&0x1234u32.to_be_bytes());
    expected[0x8a] = 1;
    assert_eq!(m.ram(info, expected.len()).unwrap(), expected);
    c.gpr[31] = info | 0x4000_0000;
    assert_eq!(mark(&mut c, &mut m), Some(0x801d_988c));
    assert_eq!(closed(&mut c, &mut m), Some(ERROR));
    expected[0x8a] = 2;
    assert_eq!(m.ram(info, expected.len()).unwrap(), expected);
}
