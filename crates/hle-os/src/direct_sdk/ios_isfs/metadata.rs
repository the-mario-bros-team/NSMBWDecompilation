//! ISFS_GetAttr and ISFS_Rename use one SDK command block per request.
//! Allocation, copies, device calls and release remain visible to the caller.
use super::*;
use crate::direct_sdk::edits::Edits;

#[cfg(test)]
mod tests;

#[repr(C)]
struct FsLayout {
    attr_command: u32,
    attr_size: u32,
    path_size: u32,
    rename_command: u32,
    rename_size: u32,
    owner_id: u32,
    group_id: u32,
    attr: u32,
    owner_perm: u32,
    group_perm: u32,
    other_perm: u32,
}

unsafe extern "C" {
    fn ogws_fs_layout() -> FsLayout;
}

fn layout() -> FsLayout {
    // SAFETY: nand_fs.c returns eleven u32 fields by value and has no inputs.
    unsafe { ogws_fs_layout() }
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8022_6bf0, 5) => (0x1d4e_0e07_1321_4b27, enter::<48, 0x802d_cd64>),
        (0x8022_6c04, 10) => (0x7a08_2cdd_a090_6848, attr_args),
        (0x8022_6c2c, 3) => (0x5d61_5972_e4b9_8551, fd::<0x8022_6c7c>),
        (0x8022_6c38, 2) => (0xdeaa_ec50_54b0_300f, isfs::readdir_len),
        (0x8022_6c40, 3) => (0x798e_fe64_e0fb_9239, length::<31, true, 0x8022_6c7c>),
        (0x8022_6c4c, 2) => (
            0x448e_bf59_97f5_4c5b,
            isfs::branch_zero::<23, true, 0x8022_6c7c>,
        ),
        (0x8022_6c54, 2) => (
            0x8ddd_bb67_36b8_4c72,
            isfs::branch_zero::<24, true, 0x8022_6c7c>,
        ),
        (0x8022_6c5c, 2) => (
            0xb1fb_97f2_794e_9db9,
            isfs::branch_zero::<25, true, 0x8022_6c7c>,
        ),
        (0x8022_6c64, 2) => (
            0xdde9_047d_9a4f_3888,
            isfs::branch_zero::<26, true, 0x8022_6c7c>,
        ),
        (0x8022_6c6c, 2) => (
            0x04b0_ccdd_c207_261f,
            isfs::branch_zero::<27, true, 0x8022_6c7c>,
        ),
        (0x8022_6c74, 2) => (
            0xc74d_7dc8_c37a_6873,
            isfs::branch_zero::<28, false, 0x8022_6c84>,
        ),
        (0x8022_6c7c, 2) => (0xfc21_a7e6_8e21_5d5c, error::<31, -101, 0x8022_6d14>),
        (0x8022_6c84, 4) => (0x7a7d_9079_09fe_6957, isfs::readdir_alloc),
        (0x8022_6c94, 3) => (0x7472_f791_888a_0a2a, isfs::save_nonzero::<29, 0x8022_6ca8>),
        (0x8022_6ca0, 2) => (0xd3bf_19b8_e068_0a43, error::<31, -22, 0x8022_6d14>),
        (0x8022_6ca8, 3) => (0x4b51_ca62_6dc3_1e4a, copy::<30, 31>),
        (0x8022_6cb4, 9) => (0x2ae8_8b7b_a5c8_d67d, get_attr),
        (0x8022_6cd8, 3) => (0xe62f_a83a_701f_f058, isfs::save_nonzero::<31, 0x8022_6d14>),
        (0x8022_6ce4, 14) => (0x25ab_6ec0_1397_7460, publish),
        (0x8022_6d14, 2) => (
            0x1dca_b616_d89f_8fb5,
            isfs::branch_zero::<29, true, 0x8022_6d2c>,
        ),
        (0x8022_6d20, 3) => (0x9c8a_3258_614f_83e5, isfs::free_block::<29>),
        (0x8022_6d2c, 3) => (0xcdd2_b3be_412e_6080, restore::<48, 31, 0x802d_cdb0>),
        (0x8022_6d38, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8022_7040, 5) => (0x7431_ec0b_206b_60ab, enter::<32, 0x802d_cd74>),
        (0x8022_7054, 5) => (0x9b51_7c06_fb5c_c939, rename_args),
        (0x8022_7068, 2) => (
            0x220e_ad42_d767_75a6,
            isfs::branch_zero::<4, true, 0x8022_70a8>,
        ),
        (0x8022_7070, 3) => (0x5d61_0172_e4b8_efc9, fd::<0x8022_70a8>),
        (0x8022_707c, 2) => (0xdeb8_c050_54bc_22a7, isfs::readdir_len),
        (0x8022_7084, 3) => (0x3bec_86bb_86b1_6c7a, length::<30, true, 0x8022_70a8>),
        (0x8022_7090, 3) => (0x3d43_8666_c6b2_25ef, second_length),
        (0x8022_709c, 3) => (0x6069_5661_5f24_6acc, length::<31, false, 0x8022_70b0>),
        (0x8022_70a8, 2) => (0x3850_bed3_386a_26ec, error::<30, -101, 0x8022_7110>),
        (0x8022_70b0, 4) => (0x7ad8_dc79_0a4b_9628, isfs::readdir_alloc),
        (0x8022_70c0, 3) => (0x7472_f791_888a_0a2a, isfs::save_nonzero::<29, 0x8022_70d4>),
        (0x8022_70cc, 2) => (0x3ba5_fb44_de89_b993, error::<30, -22, 0x8022_7110>),
        (0x8022_70d4, 3) => (0xb895_21dd_9fc0_d591, copy::<27, 30>),
        (0x8022_70e0, 4) => (0xa00b_fdfb_4dd2_22fd, copy_second),
        (0x8022_70f0, 7) => (0xdee9_983b_9114_58e2, rename),
        (0x8022_710c, 3) => (0x7b98_6841_0429_fdd4, renamed),
        (0x8022_7110, 2) => (
            0x1dca_b616_d89f_8fb5,
            isfs::branch_zero::<29, true, 0x8022_7128>,
        ),
        (0x8022_711c, 3) => (0x9cb4_2e58_6174_352d, isfs::free_block::<29>),
        (0x8022_7128, 3) => (0xdec9_90ce_db8a_29d0, restore::<32, 30, 0x802d_cdc0>),
        (0x8022_7134, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8022_7970, 2) => (
            0x220e_dd42_d767_c736,
            isfs::branch_zero::<4, true, 0x8022_7980>,
        ),
        (0x8022_7978, 2) => (0x3a9c_ab8f_077f_0bf9, write_alignment),
        (0x8022_7980, 2) => (0x71d0_1eec_cd05_f4d1, invalid_write),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn attr_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let path = c.gpr[3] as i32;
    c.gpr[30] = c.gpr[3];
    c.gpr.copy_within(4..10, 23);
    c.gpr[29] = 0;
    branch(c, path.cmp(&0), path == 0, 0x8022_6c7c, 40)
}

fn rename_args(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let path = c.gpr[3] as i32;
    c.gpr.copy_within(3..5, 27);
    c.gpr[29] = 0;
    branch(c, path.cmp(&0), path == 0, 0x8022_70a8, 20)
}

fn fd<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = word(m, c.gpr[13].wrapping_sub(0x5d10))? as i32;
    c.gpr[0] = fd as u32;
    branch(c, fd.cmp(&0), fd < 0, TARGET, 12)
}

fn length<const REG: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let len = c.gpr[3];
    c.gpr[REG] = len;
    let max = layout().path_size;
    branch(c, len.cmp(&max), (len == max) == EQ, TARGET, 12)
}

fn second_length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = layout().path_size;
    call(c, 0x8022_4390, c.pc + 12)
}

fn error<const REG: usize, const CODE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = CODE as u32;
    Some(TARGET)
}

fn copy<const PATH: usize, const LEN: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[PATH];
    c.gpr[5] = c.gpr[LEN].wrapping_add(1);
    call(c, 0x8000_4364, c.pc + 12)
}

fn copy_second(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28];
    c.gpr[3] = c.gpr[29].wrapping_add(layout().path_size);
    c.gpr[5] = c.gpr[31].wrapping_add(1);
    call(c, 0x8000_4364, c.pc + 16)
}

fn get_attr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = layout();
    let fd = word(m, c.gpr[13].wrapping_sub(0x5d10))?;
    let block = c.gpr[29];
    c.gpr[0] = block.wrapping_add(f.path_size + 31);
    let reply = c.gpr[0] & !31;
    c.gpr[30] = reply;
    c.gpr[3..=8].copy_from_slice(&[fd, f.attr_command, block, f.path_size, reply, f.attr_size]);
    call(c, 0x8022_5640, c.pc + 36)
}

fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = layout();
    let at = |offset| c.gpr[30].wrapping_add(offset);
    let mut edits = Edits::<6>::new();
    let owner = u32::from_be_bytes(edits.read(m, at(f.owner_id))?);
    edits.stage(m, c.gpr[23], 4, owner)?;
    let group = u16::from_be_bytes(edits.read(m, at(f.group_id))?);
    edits.stage(m, c.gpr[24], 2, group)?;
    // Only the group output is a halfword. The flag and modes widen to
    // words. Read through preceding stores, including partial RAM aliases.
    let mut last = 0;
    for (reg, offset) in [
        (25, f.attr),
        (26, f.owner_perm),
        (27, f.group_perm),
        (28, f.other_perm),
    ] {
        last = u32::from(edits.read::<1>(m, at(offset))?[0]);
        edits.stage(m, c.gpr[reg], 4, last)?;
    }
    edits.commit(m);
    c.gpr[0] = last;
    let block = c.gpr[29] as i32;
    branch(c, block.cmp(&0), block == 0, 0x8022_6d2c, 56)
}

fn rename(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = layout();
    let fd = word(m, c.gpr[13].wrapping_sub(0x5d10))?;
    let block = c.gpr[29];
    c.gpr[3..=8].copy_from_slice(&[fd, f.rename_command, block, f.rename_size, 0, 0]);
    call(c, 0x8022_5640, c.pc + 28)
}

fn renamed(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[3];
    let ptr = c.gpr[29] as i32;
    branch(c, ptr.cmp(&0), ptr == 0, 0x8022_7128, 12)
}

fn restore<const SIZE: u32, const REG: usize, const LOAD: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    c.gpr[3] = c.gpr[REG];
    call(c, LOAD, c.pc + 12)
}

fn write_alignment(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let low = c.gpr[4] & 31;
    c.gpr[0] = low;
    branch(c, low.cmp(&0), low == 0, 0x8022_7988, 8)
}

fn invalid_write(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = -101i32 as u32;
    Some(c.lr & !3)
}
