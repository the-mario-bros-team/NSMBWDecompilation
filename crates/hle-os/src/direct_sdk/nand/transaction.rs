//! Resumable NAND safe writes. See ACreTeam/cf-decomp, NANDOpenClose.c
//! (ecef279ab1d55d74c40b0ad86c0964951495a9ca, nandSafeOpen/nandSafeClose).
//! E1 calls ISFS between stages. Keep each result, including negative file
//! descriptors, visible to error conversion and the next dispatch.
use super::*;

#[cfg(test)]
mod tests;

const TEMP: u32 = 0x8034_3598;

#[repr(C)]
pub(super) struct SafeFile {
    pub(super) fd: u32,
    original_fd: u32,
    pub(super) original: u32,
    temporary: u32,
    pub(super) access: u32,
    pub(super) stage: u32,
    pub(super) mark: u32,
}

unsafe extern "C" {
    fn ogws_safe_file(base: u32) -> SafeFile;
}

pub(super) fn file(base: u32) -> SafeFile {
    // SAFETY: the C bridge returns seven u32 guest addresses by value.
    unsafe { ogws_safe_file(base) }
}

/// Return the original and temporary path addresses in a safe file.
///
/// # Original
/// E1 NANDSimpleSafeOpen and NANDSimpleSafeClose.
/// # Confidence
/// Both paths have the offsets supplied by ogws NANDFileInfo.
pub fn file_paths(base: u32) -> (u32, u32) {
    let f = file(base);
    (f.original, f.temporary)
}

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_9a48, 4) => (0x05fc_4da1_5e98_4b71, writable::<27, 0x801d_9cec>),
        (0x801d_9a58, 13) => (0x4a1f_f1a9_95a0_cd4a, temporary_directory),
        (0x801d_9a8c, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x801d_9aa4>),
        (0x801d_9a94, 2) => (0x5c9b_b42c_69f7_dd79, test::<3, -105, true, 0x801d_9aa4>),
        (0x801d_9aa4, 10) => (0x32e2_2318_6895_b18b, attributes),
        (0x801d_9acc, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9adc>),
        (0x801d_9adc, 3) => (0x2c1e_b821_aae3_6a27, safe::read_only),
        (0x801d_9ae8, 3) => (0x883e_e7d6_02c8_ac24, original_fd),
        (0x801d_9afc, 4) => (0xb2c5_df22_e466_f12f, original_ready),
        (0x801d_9b10, 4) => (0x300f_d438_30ae_6c4e, next_number),
        (0x801d_9b20, 6) => (0x3a9d_2c61_9442_578f, directory_name),
        (0x801d_9b3c, 6) => (0x21e8_5b73_d8ff_5f0b, create_directory),
        (0x801d_9b54, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9b64>),
        (0x801d_9b64, 5) => (0x5c5f_4f54_d9cd_5a54, relative::<true>),
        (0x801d_9b6c, 3) => (0x697e_4584_0099_31ea, relative::<false>),
        (0x801d_9b78, 2) => (0x99fc_2729_e19f_3c1e, test::<31, 0, false, 0x801d_9ba8>),
        (0x801d_9b80, 8) => (0x700e_ca6a_cead_e5b2, temporary_name::<false>),
        (0x801d_9ba8, 6) => (0x7220_1921_78c0_59be, temporary_name::<true>),
        (0x801d_9bc4, 6) => (0xeb90_29e0_7839_6ba5, create_temporary),
        (0x801d_9bdc, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9bec>),
        (0x801d_9bec, 4) => (0x8ab4_20d6_7e9c_f47f, created),
        (0x801d_9bfc, 3) => (0x48b0_8392_0a18_b5ed, open_temporary::<2>),
        (0x801d_9c08, 2) => (0x2b3a_897d_69b1_035d, save_fd),
        (0x801d_9c10, 2) => (0xaedc_41ff_0d1e_073b, read_write),
        (0x801d_9c18, 3) => (0x3ee7_aa3c_721d_15f2, open_temporary::<3>),
        (0x801d_9c28, 3) => (0x7915_119f_0787_d4e8, opened),
        (0x801d_9c3c, 8) => (0x4892_d4c1_929b_64a5, begin_copy),
        (0x801d_9c4c, 4) => (0x6c7d_ee47_e41d_282c, read),
        (0x801d_9c5c, 3) => (0x5f05_956d_2dd6_f962, read_count),
        (0x801d_9c68, 2) => (0x05fe_b004_b5e6_d869, end_copy),
        (0x801d_9c78, 3) => (0x937a_b621_af4e_56d7, write),
        (0x801d_9c84, 2) => (0x9eaa_78a9_1956_38f3, written),
        (0x801d_9c90, 2) => (0xf08c_b9ef_64df_0431, test::<5, 0, true, 0x801d_9ca4>),
        (0x801d_9c98, 2) => (0x4d49_5328_41fb_5d3c, copy_error),
        (0x801d_9ca4, 4) => (0xfdbd_c097_74c6_5559, rewind),
        (0x801d_9cb4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9cc4>),
        (0x801d_9cc4, 2) => (0x1750_d332_2434_dc07, test::<31, 0, true, 0x801d_9cd8>),
        (0x801d_9ccc, 3) => (0xb022_6b4f_d0f4_5620, simple_open),
        (0x801d_9cd8, 4) => (0xe49b_2f4e_c8e2_2ed5, normal_open),
        (0x801d_9ce0, 2) => (0x055d_3372_71d0_7736, success),
        (0x801d_9e0c, 4) => (0xa001_e10b_9046_6a47, writable::<3, 0x801d_9ec4>),
        (0x801d_9e1c, 2) => (0x4340_041a_7382_52a9, safe::close),
        (0x801d_9e24, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9e34>),
        (0x801d_9e34, 4) => (0xe2b2_6b81_c666_c703, close_original),
        (0x801d_9e44, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9e54>),
        (0x801d_9e54, 5) => (0xf23c_1b57_2a3f_1a8a, rename),
        (0x801d_9e68, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_9e78>),
        (0x801d_9e78, 4) => (0xb059_08c5_cdcb_079d, renamed),
        (0x801d_9e88, 3) => (0xf863_c8de_c815_ef8b, parent),
        (0x801d_9e94, 2) => (0x84d1_1710_db5f_8886, remove_directory),
        (0x801d_9e9c, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x801d_9ebc>),
        (0x801d_9ea4, 5) => (0x68eb_7de8_7082_f5db, removed),
        (0x801d_9eb8, 2) => (0x0b59_d14b_184a_e8ca, simple_closed),
        (0x801d_9ec4, 3) => (0x424e_c3a6_f232_976c, illegal),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn writable<const R: usize, const ERROR_PC: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[R].wrapping_sub(2) & 0xff;
    c.gpr[0] = mode;
    branch(c, mode.cmp(&1), mode > 1, ERROR_PC, 16)
}

fn temporary_directory(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let name = c.gpr[1].wrapping_add(32);
    m.ram(name, 13)?;
    for off in [0, 4, 8] {
        m.write_u32(name + off, 0).unwrap();
    }
    m.write_u8(name + 12, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[26] = u32::MAX;
    c.gpr[3..8].copy_from_slice(&[TEMP, 0, 3, 3, 3]);
    call(c, 0x8022_6740, c.pc + 52)
}

fn attributes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = file(c.gpr[28]);
    put(m, f.stage, 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = f.original;
    let sp = c.gpr[1];
    c.gpr[4..10].copy_from_slice(&[28, 8, 24, 20, 16, 12].map(|off| sp.wrapping_add(off)));
    call(c, 0x8022_6bf0, c.pc + 40)
}

fn original_fd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = c.gpr[3] as i32;
    store(m, file(c.gpr[28]).original_fd, fd as u32)?;
    branch(c, fd.cmp(&0), fd >= 0, 0x801d_9afc, 12)
}

fn original_ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, file(c.gpr[28]).stage, 2)?;
    c.gpr[0] = 2;
    let simple = c.gpr[31] as i32;
    branch(c, simple.cmp(&0), simple != 0, 0x801d_9b6c, 16)
}

fn next_number(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[13].wrapping_sub(0x4c48);
    let n = word(m, p)?;
    store(m, p, n.wrapping_add(1))?;
    c.gpr[26] = n;
    c.gpr[0] = n.wrapping_add(1);
    call(c, 0x801b_1180, c.pc + 16)
}

fn directory_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(48);
    c.gpr[4] = c.gpr[13].wrapping_sub(0x6008);
    c.gpr[5] = TEMP;
    c.gpr[6] = c.gpr[26];
    c.cr &= !(1 << 25);
    Some(c.pc + 24)
}

fn create_directory(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(48);
    c.gpr[4..8].copy_from_slice(&[0, 3, 0, 0]);
    call(c, 0x8022_6740, c.pc + 24)
}

fn relative<const NUMBERED: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = file(c.gpr[28]);
    if NUMBERED {
        put(m, f.stage, 3)?;
        c.gpr[0] = 3;
    }
    c.gpr[3] = c.gpr[1].wrapping_add(32);
    c.gpr[4] = f.original;
    call(c, 0x801d_a2d0, 0x801d_9b78)
}

fn temporary_name<const SIMPLE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let name = c.gpr[1].wrapping_add(32);
    c.gpr[3] = file(c.gpr[28]).temporary;
    c.gpr[5] = TEMP;
    if SIMPLE {
        c.gpr[4] = c.gpr[13].wrapping_sub(0x6000);
        c.gpr[6] = name;
    } else {
        c.gpr[4] = TEMP + 12;
        c.gpr[6] = c.gpr[26];
        c.gpr[7] = name;
    }
    c.cr &= !(1 << 25);
    Some(c.pc + if SIMPLE { 24 } else { 32 })
}

fn create_temporary(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[1].wrapping_add(12);
    m.ram(ptr, 16)?;
    c.gpr[3] = file(c.gpr[28]).temporary;
    for (r, off) in (4..8).zip([12, 8, 4, 0]) {
        c.gpr[r] = word(m, ptr + off).unwrap();
    }
    call(c, 0x8022_73a0, c.pc + 24)
}

fn created(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, file(c.gpr[28]).stage, 4)?;
    c.gpr[0] = 4;
    let mode = c.gpr[27];
    branch(c, mode.cmp(&2), mode != 2, 0x801d_9c10, 16)
}

fn open_temporary<const MODE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = file(c.gpr[28]).temporary;
    c.gpr[4] = MODE;
    call(c, 0x8022_75a0, c.pc + 12)
}

fn save_fd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, file(c.gpr[28]).fd, c.gpr[3])?;
    Some(0x801d_9c28)
}

fn read_write(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[27];
    branch(c, mode.cmp(&3), mode != 3, 0x801d_9c28, 8)
}

fn opened(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fd = records::File::descriptor(m, c.gpr[28])? as i32;
    c.gpr[3] = fd as u32;
    branch(c, fd.cmp(&0), fd >= 0, 0x801d_9c3c, 12)
}

fn begin_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = file(c.gpr[28]);
    let original = word(m, f.original_fd)?;
    put(m, f.stage, 5)?;
    c.gpr[0] = 5;
    c.gpr[26] = original;
    c.gpr[27] = c.gpr[3];
    read(c, m)
}

fn read(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    call(c, 0x8022_78a0, 0x801d_9c5c)
}

fn read_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[3] as i32;
    c.gpr[5] = n as u32;
    branch(c, n.cmp(&0), n != 0, 0x801d_9c70, 12)
}

fn end_copy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = 0;
    Some(0x801d_9c90)
}

fn write(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[29];
    call(c, 0x8022_7970, c.pc + 12)
}

fn written(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rc = c.gpr[3] as i32;
    branch(c, rc.cmp(&0), rc >= 0, 0x801d_9c4c, 8)
}

fn copy_error(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[5];
    call(c, ERROR, c.pc + 8)
}

fn rewind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = records::File::descriptor(m, c.gpr[28])?;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    call(c, 0x8022_7800, c.pc + 16)
}

fn simple_open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, file(c.gpr[28]).mark, 5)?;
    c.gpr[0] = 5;
    Some(0x801d_9ce0)
}

fn normal_open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, file(c.gpr[28]).mark, 3)?;
    c.gpr[0] = 3;
    success(c, m)
}

fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    call(c, ERROR, 0x801d_9ce8)
}

fn close_original(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = file(c.gpr[29]);
    let fd = word(m, f.original_fd)?;
    put(m, f.stage, 6)?;
    c.gpr[31] = 6;
    c.gpr[3] = fd;
    call(c, 0x8022_7a40, c.pc + 16)
}

fn rename(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = file(c.gpr[29]);
    put(m, f.stage, 7)?;
    c.gpr[0] = 7;
    c.gpr[3] = f.temporary;
    c.gpr[4] = f.original;
    call(c, 0x8022_7040, c.pc + 20)
}

fn renamed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, file(c.gpr[29]).stage, 8)?;
    c.gpr[0] = 8;
    let simple = c.gpr[30] as i32;
    branch(c, simple.cmp(&0), simple != 0, 0x801d_9eb8, 16)
}

fn parent(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = file(c.gpr[29]).temporary;
    call(c, 0x801d_a7b0, c.pc + 12)
}

fn remove_directory(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8022_6e90, c.pc + 8)
}

fn removed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = file(c.gpr[29]);
    m.ram(f.mark, 1)?;
    put(m, f.stage, 9)?;
    m.write_u8(f.mark, 4).unwrap();
    c.gpr[4] = 9;
    c.gpr[0] = 4;
    Some(0x801d_9ebc)
}

fn simple_closed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, file(c.gpr[29]).mark, c.gpr[31])?;
    call(c, ERROR, c.pc + 8)
}

fn illegal(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = TEMP + 24;
    c.cr &= !(1 << 25);
    Some(c.pc + 12)
}
