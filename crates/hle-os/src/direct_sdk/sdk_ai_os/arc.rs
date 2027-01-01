//! Checked E1 ARC and EGG archive calls. The SDK still exposes offsets
//! to its callers, even when the file data itself is in memory.
use super::*;
use crate::direct_sdk::edits::Edits;
use records::{field, Handle};

mod path;
mod records;

pub(super) fn mount(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let address = c.gpr[31];
    let next = ai::arc_init_fill(c, m)?;
    // Import the published bytes after all overlapping writes have landed.
    if let Some(handle) = Handle::read(m, address) {
        handle.bind(m);
    }
    Some(next)
}

fn table(m: &Mem, address: u32) -> Option<u32> {
    if let Some(handle) = Handle::read(m, address) {
        handle.bind(m);
        Some(handle.table)
    } else {
        word(m, address.wrapping_add(4))
    }
}

fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fst = table(m, c.gpr[3])?;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = fst;
    c.gpr[29] = c.gpr[5];
    call(c, 0x8019_fa00, c.pc + 20)
}

fn check_result(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let entry = c.gpr[3] as i32;
    branch(c, entry.cmp(&0), entry >= 0, 0x8019_f960, 8)
}

fn fast_open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = c.gpr[4] as i32;
    c.gpr[6] = table(m, c.gpr[3])?;
    branch(c, entry.cmp(&0), entry < 0, 0x8019_f9d8, 12)
}

fn fast_bounds(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = c.gpr[4];
    let count = word(m, c.gpr[3].wrapping_add(12))?;
    c.gpr[0] = count;
    branch(c, entry.cmp(&count), entry >= count, 0x8019_f9d8, 12)
}

fn file_kind<const FAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (reg, fst, target) = if FAST {
        (4, 6, 0x8019_f9e0)
    } else {
        (3, 28, 0x8019_f978)
    };
    let offset = c.gpr[reg].wrapping_mul(12);
    let kind = field::<0>(m, c.gpr[fst].wrapping_add(offset))? & 0xff00_0000;
    c.gpr[reg] = offset;
    c.gpr[0] = kind;
    branch(c, (kind as i32).cmp(&0), kind == 0, target, 16)
}

fn not_file(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x8019_f994)
}

// The output may alias its own table entry. Each write must feed the
// next load, including partial overlap through a second memory mirror.
fn publish<const FAST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (handle, entry, out) = if FAST {
        (c.gpr[3], c.gpr[6].wrapping_add(c.gpr[4]), c.gpr[5])
    } else {
        (c.gpr[26], c.gpr[28].wrapping_add(c.gpr[3]), c.gpr[29])
    };
    let mut edits = Edits::<3>::new();
    edits.stage(m, out, 4, handle)?;
    let offset = u32::from_be_bytes(edits.read(m, entry.wrapping_add(4))?);
    edits.stage(m, out.wrapping_add(4), 4, offset)?;
    let length = u32::from_be_bytes(edits.read(m, entry.wrapping_add(8))?);
    edits.stage(m, out.wrapping_add(8), 4, length)?;
    edits.commit(m);
    c.gpr[0] = length;
    c.gpr[3] = 1;
    c.gpr[4] = entry;
    if FAST {
        Some(c.lr & !3)
    } else {
        c.gpr[11] = c.gpr[1].wrapping_add(160);
        call(c, 0x802d_cdbc, c.pc + 36)
    }
}

fn return_flag<const VALUE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE;
    Some(c.lr & !3)
}

fn start_address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let info = c.gpr[3];
    let owner = word(m, info)?;
    let offset = word(m, info.wrapping_add(4))?;
    let base = Handle::read(m, owner)
        .map(|h| h.base)
        .or_else(|| word(m, owner))?;
    c.gpr[0] = offset;
    c.gpr[3] = base.wrapping_add(offset);
    c.gpr[4] = owner;
    Some(c.lr & !3)
}

fn file_field<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3].wrapping_add(OFFSET))?;
    Some(c.lr & !3)
}

fn get_file(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<48, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = 0;
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    c.gpr[3] = c.gpr[3].wrapping_add(24);
    call(c, 0x8019_f700, c.pc + 48)
}

fn check_open(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ok = u32::from(c.gpr[3] != 0);
    c.gpr[0] = ok;
    branch(c, ok.cmp(&0), ok == 0, 0x802b_7738, 16)
}

fn mount_type(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = word(m, c.gpr[29].wrapping_add(16))? as i32;
    c.gpr[0] = kind as u32;
    branch(c, kind.cmp(&1), kind != 1, 0x802b_7718, 12)
}

fn file_call<const DEST: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, DEST, c.pc + 8)
}

fn metadata<const MEMORY: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if MEMORY {
        c.gpr[31] = c.gpr[3];
    }
    let ptr = c.gpr[30] as i32;
    branch(
        c,
        ptr.cmp(&0),
        ptr == 0,
        0x802b_7738,
        if MEMORY { 12 } else { 8 },
    )
}

fn write_field<const OFFSET: u32, const DEST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30].wrapping_add(OFFSET), c.gpr[3])?;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, DEST, c.pc + 12)
}

fn return_address(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = c.gpr[31];
    let next = pop::<48, 29>(c, m)?;
    c.gpr[3] = start;
    Some(next)
}

pub(super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        (0x8019_f700, 5) => (0x6836_5008_05fb_7bfc, enter::<160, 0x802d_cd70>),
        (0x8019_f714, 5) => (0x594a_5415_66b9_65d9, open),
        (0x8019_f728, 2) => (0x9f56_faa9_19e8_18ae, check_result),
        (0x8019_f960, 4) => (0x9227_d2b2_a0cc_18e8, file_kind::<false>),
        (0x8019_f970, 2) => (0x0578_1072_71e7_0375, not_file),
        (0x8019_f978, 9) => (0x5b70_ae01_1ab4_0c90, publish::<false>),
        (0x8019_f994, 2) => (0x9826_be65_a055_054d, leave::<160, 0x802d_cdbc>),
        (0x8019_f99c, 4) => (0x4bca_5265_6cc3_d35a, finish::<160>),
        (0x8019_f9b0, 3) => (0x8b99_453b_1f50_ecb9, fast_open),
        (0x8019_f9bc, 3) => (0x09a2_505f_0a84_b27c, fast_bounds),
        (0x8019_f9c8, 4) => (0x50d7_0306_fc52_8033, file_kind::<true>),
        (0x8019_f9d8, 2) => (0x70c5_385f_517c_34d3, return_flag::<0>),
        (0x8019_f9e0, 8) => (0x7122_3d76_a884_c85f, publish::<true>),
        (0x8019_fa00, 13) => (0xb839_ed8c_6167_0ad8, path::start),
        (0x8019_fa28, 3) => (0xd263_7848_476c_d677, path::first),
        (0x8019_fa34, 2) => (0x5aec_6d00_7099_834c, path::found),
        (0x8019_fa3c, 2) => (0xb4c1_f8ef_f806_3b6a, path::unless::<0, 47, 0x8019_fa50>),
        (0x8019_fa44, 3) => (0x6a56_85a7_b070_005e, path::root),
        (0x8019_fa50, 2) => (0xc171_5c1a_7556_7f4d, path::unless::<0, 46, 0x8019_fac4>),
        (0x8019_fa58, 4) => (0xa471_3294_8efb_8a19, path::lookahead::<1, 46, 0x8019_faa4>),
        (0x8019_fa68, 4) => (0x4121_3639_077d_9417, path::lookahead::<2, 47, 0x8019_fa8c>),
        (0x8019_fa78, 5) => (0xb3b6_eb29_4ea3_1f58, path::parent::<true>),
        (0x8019_fa8c, 2) => (0x876f_b34c_ed8c_862f, path::unless::<0, 0, 0x8019_fac4>),
        (0x8019_fa94, 4) => (0xaad6_d779_d72f_0bfa, path::parent::<false>),
        (0x8019_faa4, 2) => (0xb4c1_fcef_f806_4236, path::unless::<0, 47, 0x8019_fab4>),
        (0x8019_faac, 2) => (0x06a4_0521_5c75_dc3a, path::here),
        (0x8019_fab4, 2) => (0x876f_cb4c_ed8c_aef7, path::unless::<0, 0, 0x8019_fac4>),
        (0x8019_fabc, 2) => (0x5af6_6700_70a1_cd9f, path::found),
        (0x8019_fac4, 2) => (0xc8b2_0721_6d9c_3436, path::span),
        (0x8019_fad0, 4) => (0x3adc_e788_8a5a_4284, path::scan::<true>),
        (0x8019_fad4, 3) => (0x2f6a_bbd9_274d_5f1a, path::scan::<false>),
        (0x8019_fae0, 2) => (0x889b_d8f3_529d_88af, cmp_eq_s::<0, 47, 0x8019_faf4>),
        (0x8019_faec, 2) => (0xb271_6591_9182_ed8d, path::leaf),
        (0x8019_faf4, 8) => (0x9682_43a7_4ef8_c913, path::children::<true>),
        (0x8019_faf8, 7) => (0x35db_19e2_2572_d548, path::children::<false>),
        (0x8019_fb18, 5) => (0x4766_2494_a9a4_8329, path::candidate::<true>),
        (0x8019_fb20, 3) => (0x4a77_282b_5f83_8a1c, path::candidate::<false>),
        (0x8019_fb2c, 2) => (0x400a_c7ff_bf33_8175, cmp_eq_s::<0, 1, 0x8019_fc18>),
        (0x8019_fb34, 6) => (0xcce6_4f45_762d_15bc, path::name),
        (0x8019_fb4c, 3) => (0xd525_c219_573a_c389, path::dot),
        (0x8019_fb58, 3) => (0x99c9_4238_3a6f_7d9d, path::skip_dot),
        (0x8019_fb64, 2) => (0x9937_21d0_5d4a_2c2e, path::begin_name),
        (0x8019_fb70, 6) => (0xef9e_3d36_7600_21b9, path::next_name),
        (0x8019_fb88, 3) => (0x0885_88ed_d5ed_a884, path::ascii::<31, 0x8019_fb98>),
        (0x8019_fb8c, 2) => (0x1750_bb32_2434_b33f, cmp_eq_s::<31, 0, 0x8019_fb98>),
        (0x8019_fb98, 8) => (0xa546_0de5_eec9_d439, path::next_path::<true>),
        (0x8019_fba0, 6) => (0x442e_6866_9a45_ce6f, path::next_path::<false>),
        (0x8019_fbb8, 3) => (0x3aad_da05_efc7_0576, path::ascii::<29, 0x8019_fbc8>),
        (0x8019_fbbc, 2) => (0x1dca_aa16_d89f_7b51, cmp_eq_s::<29, 0, 0x8019_fbc8>),
        (0x8019_fbc8, 4) => (0x2361_47d6_d540_e379, path::equal::<true>),
        (0x8019_fbd0, 2) => (0xc2c4_5bbe_eab9_c293, path::equal::<false>),
        (0x8019_fbd8, 2) => (0x9264_b667_3602_4f98, path::matched::<0>),
        (0x8019_fbe0, 3) => (0x02ce_d73f_0949_930d, path::remaining),
        (0x8019_fbec, 4) => (0x0d63_167d_772e_4764, path::separator),
        (0x8019_fbfc, 2) => (0x88b9_642b_7a35_a6ba, path::unless::<11, 0, 0x8019_fc0c>),
        (0x8019_fc04, 2) => (0x9c69_c9bc_ce30_4d3f, path::matched::<1>),
        (0x8019_fc0c, 3) => (0x1caf_4f71_c7e9_47c1, path::prefix),
        (0x8019_fc10, 2) => (0xd2c7_af4d_8daf_59e0, cmp_eq_s::<11, 1, 0x8019_fc48>),
        (0x8019_fc18, 5) => (0x7f9f_e4b1_7132_a745, path::skip),
        (0x8019_fc2c, 2) => (0x8150_3d0f_4aa4_62e8, path::skip_directory),
        (0x8019_fc34, 3) => (0xeda6_1881_d6d8_4240, path::more::<true>),
        (0x8019_fc38, 2) => (0xac85_d6f5_fee8_d2b5, path::more::<false>),
        (0x8019_fc40, 2) => (0x14f2_0aeb_b22d_ba5b, path::missing),
        (0x8019_fc48, 2) => (0x876f_cb4c_ed8c_aef7, path::unless::<0, 0, 0x8019_fc58>),
        (0x8019_fc50, 2) => (0x5af3_6d00_709f_a1fa, path::found),
        (0x8019_fc58, 3) => (0xc4c7_edcc_6b4d_55df, path::descend),
        (0x8019_fc64, 6) => (0x34f8_8caa_cc76_3c2c, path::finish),
        (0x8019_fe50, 5) => (0x7716_9102_ed46_8490, start_address),
        (0x8019_fe70, 2) => (0x0f46_5200_b4b0_bb46, file_field::<4>),
        (0x8019_fe80, 2) => (0x333a_250f_25c6_1572, file_field::<8>),
        (0x8019_fe90, 2) => (0xe6ab_012b_1225_7434, return_flag::<1>),
        (0x802b_76c0, 12) => (0x9acc_b283_b579_8e9c, get_file),
        (0x802b_76f0, 4) => (0xc624_0823_e738_071a, check_open),
        (0x802b_7700, 3) => (0x25da_cc57_bb75_c707, mount_type),
        (0x802b_770c, 2) => (0xf698_c305_bae8_0363, file_call::<0x8019_fe50>),
        (0x802b_7714, 3) => (0x1bf0_2394_71f7_5d76, metadata::<true>),
        (0x802b_7718, 2) => (0xf5dc_de7b_c6c0_2044, metadata::<false>),
        (0x802b_7720, 2) => (0xf698_cf05_bae8_17c7, file_call::<0x8019_fe70>),
        (0x802b_7728, 3) => (0xc335_c72e_0f31_02ad, write_field::<0, 0x8019_fe80>),
        (0x802b_7734, 3) => (0x5d20_cc13_a2ab_d415, write_field::<4, 0x8019_fe90>),
        (0x802b_7738, 2) => (0xf698_b705_bae7_eeff, file_call::<0x8019_fe90>),
        (0x802b_7740, 8) => (0x8d82_5772_e727_15ff, return_address),
        _ => return None,
    })
}
