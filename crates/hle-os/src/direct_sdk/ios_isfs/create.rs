//! E1 ISFS_CreateDir and ISFS_CreateFile. Keep allocator, path copy, IOS
//! dispatch and free as separate calls, including the two failure exits.
use super::*;
use crate::direct_sdk::edits::Edits;

#[repr(C)]
struct CreateFields {
    command: u32,
    size: u32,
    offset: u32,
    owner: u8,
    group: u8,
    other: u8,
    attr: u8,
}

unsafe extern "C" {
    fn ogws_create_fields(file: u32, attr: u32, owner: u32, group: u32, other: u32)
        -> CreateFields;
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8022_6740, 5) => (0x1d65_d607_1335_7de0, enter::<48, 0x802d_cd6c>),
        (0x8022_73a0, 5) => (0x1dd5_b607_1394_4f37, enter::<48, 0x802d_cd6c>),
        (0x8022_6754 | 0x8022_73b4, 8) => (0x75d4_27f7_f5ff_8848, args),
        (0x8022_6774 | 0x8022_73d4, 3) => (0x5d61_2972_e4b9_33c1, fd),
        (0x8022_6780, 2) => (0xded0_8450_54d0_4e94, isfs::readdir_len),
        (0x8022_73e0, 2) => (0xdefd_0450_54f6_62ff, isfs::readdir_len),
        (0x8022_6788 | 0x8022_73e8, 3) => (0x6069_5661_5f24_6acc, length),
        (0x8022_6794 | 0x8022_73f4, 2) => (0xfc22_3be6_8e22_58d8, error::<-101, 108>),
        (0x8022_679c, 4) => (0x7a8e_a479_0a0c_fe86, isfs::readdir_alloc),
        (0x8022_73fc, 4) => (0x7ace_a879_0a42_e947, isfs::readdir_alloc),
        (0x8022_67ac, 3) => (0xf5bb_de5a_0b01_a2f3, isfs::save_nonzero::<30, 0x8022_67c0>),
        (0x8022_740c, 3) => (0xf5bb_de5a_0b01_a2f3, isfs::save_nonzero::<30, 0x8022_7420>),
        (0x8022_67b8 | 0x8022_7418, 2) => (0xd3be_edb8_e067_bf7f, error::<-22, 72>),
        (0x8022_67c0, 4) => (0x9056_8aa6_4bfc_7498, copy),
        (0x8022_7420, 4) => (0x909b_32a6_4c37_5edc, copy),
        (0x8022_67d0, 11) => (0x1c8b_edb0_4430_6688, submit::<false>),
        (0x8022_7430, 11) => (0x88e3_cd87_678a_2fe5, submit::<true>),
        (0x8022_67fc | 0x8022_745c, 3) => (0x1bf0_2b94_71f7_6b0e, complete),
        (0x8022_6800, 2) => (
            0xf5dc_d67b_c6c0_12ac,
            isfs::branch_zero::<30, true, 0x8022_6818>,
        ),
        (0x8022_7460, 2) => (
            0xf5dc_d67b_c6c0_12ac,
            isfs::branch_zero::<30, true, 0x8022_7478>,
        ),
        (0x8022_680c, 3) => (0x3894_2410_fcdc_7d12, isfs::free_block::<30>),
        (0x8022_746c, 3) => (0x38d7_c410_fd15_a6be, isfs::free_block::<30>),
        (0x8022_6818, 3) => (0xcdc2_9bbe_4121_7785, restore),
        (0x8022_7478, 3) => (0xce57_f3be_41a0_3101, restore),
        (0x8022_6824 | 0x8022_7484, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let path = c.gpr[3] as i32;
    c.gpr.copy_within(3..8, 25);
    c.gpr[30] = 0;
    branch(c, path.cmp(&0), path == 0, c.pc + 64, 32)
}

fn fd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = word(m, c.gpr[13].wrapping_sub(0x5d10))? as i32;
    c.gpr[0] = fd as u32;
    branch(c, fd.cmp(&0), fd < 0, c.pc + 32, 12)
}

fn length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[3];
    c.gpr[31] = len;
    branch(c, len.cmp(&64), len != 64, c.pc + 20, 12)
}

fn error<const RESULT: i32, const SKIP: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = RESULT as u32;
    Some(c.pc + SKIP)
}

fn copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[25];
    c.gpr[5] = c.gpr[31].wrapping_add(1);
    c.gpr[3] = c.gpr[3].wrapping_add(6);
    call(c, 0x8000_4364, c.pc + 16)
}

fn submit<const FILE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    // SAFETY: nand_fs.c uses only u32 arguments and returns the repr(C)
    // record by value. No guest address or backing store crosses the ABI.
    let f = unsafe { ogws_create_fields(FILE as u32, c.gpr[26], c.gpr[27], c.gpr[28], c.gpr[29]) };
    let at = c.gpr[30].wrapping_add(f.offset);
    let mut edits = Edits::<4>::new();
    for (offset, byte) in [(3, f.attr), (0, f.owner), (1, f.group), (2, f.other)] {
        edits.stage(m, at.wrapping_add(offset), 1, byte)?;
    }
    // The descriptor can alias the freshly packed fields via another mirror.
    let fd = u32::from_be_bytes(edits.read(m, c.gpr[13].wrapping_sub(0x5d10))?);
    edits.commit(m);
    let block = c.gpr[30];
    c.gpr[3..=8].copy_from_slice(&[fd, f.command, block, f.size, 0, 0]);
    call(c, 0x8022_5640, c.pc + 44)
}

fn complete(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    let block = c.gpr[30] as i32;
    branch(c, block.cmp(&0), block == 0, c.pc + 28, 12)
}

fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(48);
    c.gpr[3] = c.gpr[31];
    call(c, 0x802d_cdb8, c.pc + 12)
}

#[cfg(test)]
mod tests;
