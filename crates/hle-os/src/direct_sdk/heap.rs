//! Checked E1 heap operations. Read only the live records for the current
//! block. List traversal and mutex calls return to the dispatcher.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{compare, store, word, Cpu, Mem, Native};

mod blocks;
mod recycle;
mod search;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_3880, 11) => (0x15e7_39dc_eecb_d1bb, search::begin::<false>),
        (0x801d_38ac, 3) => (0x1550_1447_9a30_fc26, search::low::<28, 0x801d_3984>),
        (0x801d_38b8, 3) => (0xf190_5778_cfd0_1b64, search::high::<28, 0x801d_3984>),
        (0x801d_38c4, 2) => (0x293f_9793_0318_e55a, search::descend::<31, 0x801d_3954>),
        (0x801d_38cc, 3) => (0x154f_e447_9a30_aa96, search::low::<28, 0x801d_3954>),
        (0x801d_38d8, 3) => (0xf191_0778_cfd1_4674, search::high::<28, 0x801d_3954>),
        (0x801d_3954, 3) => (0x1bfa_354f_b33d_87d0, search::next::<29, 31, 12>),
        (0x801d_3960, 3) => (0xe5a4_6a3a_6fa9_b78f, search::candidate::<31, 0x801d_38cc>),
        (0x801d_396c, 3) => (0xe754_9f04_6c62_3013, search::result::<true, 0x801d_397c>),
        (0x801d_397c, 2) => (0x44e2_c528_2005_440c, search::parent::<29, 0x801d_39a0>),
        (0x801d_3984, 3) => (0xa8ae_104c_1070_9c72, search::next::<30, 29, 0>),
        (0x801d_3990, 3) => (0x758d_1191_8979_be0d, search::candidate::<29, 0x801d_38ac>),
        (0x801d_399c, 9) => (0x70f4_6f1f_cd04_31a2, search::finish_search::<true>),
        (0x801d_39a0, 8) => (0xf7c3_b1d8_64bf_511a, search::finish_search::<false>),
        (0x801d_39c0, 5) => (0x2b7a_b90b_88a0_044c, enter::<32, 0x802d_cd74>),
        (0x801d_39d4, 10) => (0x1b16_0ae1_93ae_2bf6, search::initialize),
        (0x801d_39fc, 3) => (0xb127_7bb4_2e35_63e3, search::ready),
        (0x801d_3a08, 4) => (0x4077_8c1e_4a86_92b2, search::root),
        (0x801d_3a18, 3) => (0xc329_3f10_1bec_4645, search::mutex::<0x801b_2e20>),
        (0x801d_3a24, 4) => (0x8dbf_6e59_988e_5263, search::init_lock::<true>),
        (0x801d_3a2c, 2) => (0x5959_6a92_7516_8418, search::init_lock::<false>),
        (0x801d_3a34, 3) => (0xc329_1b10_1bec_0919, search::mutex::<0x801b_2e60>),
        (0x801d_3a40, 4) => (0xaa1e_f95a_0c88_cfc9, search::start),
        (0x801d_3a50, 3) => (0x9b26_707d_8748_4bbe, search::low::<27, 0x801d_3b28>),
        (0x801d_3a5c, 3) => (0x597b_ac15_f1bc_8949, search::high::<27, 0x801d_3b28>),
        (0x801d_3a68, 2) => (0x293f_9793_0318_e55a, search::descend::<31, 0x801d_3af8>),
        (0x801d_3a70, 3) => (0x9b26_407d_8747_fa2e, search::low::<27, 0x801d_3af8>),
        (0x801d_3a7c, 3) => (0x597c_3c15_f1bd_7df9, search::high::<27, 0x801d_3af8>),
        (0x801d_3a88, 2) => (0x7b34_ce52_92ec_6c8a, search::descend::<29, 0x801d_3ac8>),
        (0x801d_3a90, 3) => (0x9b26_d07d_8748_eede, search::low::<27, 0x801d_3ac8>),
        (0x801d_3a9c, 3) => (0x597c_8c15_f1be_05e9, search::high::<27, 0x801d_3ac8>),
        (0x801d_3aa8, 3) => (0x548c_b516_57a8_33f4, search::recurse::<27>),
        (0x801d_3ab4, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3ac0>),
        (0x801d_3ac0, 2) => (0x44e2_c528_2005_440c, search::parent::<29, 0x801d_3ae4>),
        (0x801d_3ac8, 3) => (0x418b_a984_2bf4_46f4, search::next::<31, 29, 12>),
        (0x801d_3ad4, 3) => (0x758d_7191_897a_612d, search::candidate::<29, 0x801d_3a90>),
        (0x801d_3ae0, 3) => (0xe754_9f04_6c62_3013, search::result::<true, 0x801d_3af0>),
        (0x801d_3ae4, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3af0>),
        (0x801d_3af0, 2) => (0x1ed0_f522_76f9_4b1c, search::parent::<31, 0x801d_3b14>),
        (0x801d_3af8, 3) => (0x2143_c26d_361a_099f, search::next::<30, 31, 12>),
        (0x801d_3b04, 3) => (0xe5a4_6a3a_6fa9_b78f, search::candidate::<31, 0x801d_3a70>),
        (0x801d_3b10, 3) => (0xe754_9f04_6c62_3013, search::result::<true, 0x801d_3b20>),
        (0x801d_3b14, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3b20>),
        (0x801d_3b20, 2) => (0x5441_920b_d1aa_e0b4, search::parent::<30, 0x801d_3b44>),
        (0x801d_3b28, 3) => (0x46d3_d3a4_a247_f661, search::next::<31, 30, 0x5da0>),
        (0x801d_3b34, 3) => (0xf5bf_645a_0b04_bc7c, search::candidate::<30, 0x801d_3a50>),
        (0x801d_3b40, 3) => (0xe754_9f04_6c62_3013, search::result::<true, 0x801d_3b50>),
        (0x801d_3b44, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3b50>),
        (0x801d_3b4c, 4) => (0x20c0_cf78_0d30_b7cb, search::append::<true>),
        (0x801d_3b50, 3) => (0xfae3_a593_3624_f421, search::append::<false>),
        (0x801d_3b5c, 3) => (0xc334_1310_1bf6_0306, search::mutex::<0x801b_2f40>),
        (0x801d_3b68, 2) => (0x3863_9026_f402_17fe, leave::<32, 0x802d_cdc0>),
        (0x801d_3b70, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_3cf0, 11) => (0x35d5_0413_0cac_9806, search::begin::<true>),
        (0x801d_3d1c, 3) => (0x1550_1447_9a30_fc26, search::low::<28, 0x801d_3df4>),
        (0x801d_3d28, 3) => (0xf190_5778_cfd0_1b64, search::high::<28, 0x801d_3df4>),
        (0x801d_3d34, 2) => (0xd0e6_0d08_5873_3c3a, search::descend::<30, 0x801d_3dc4>),
        (0x801d_3d3c, 3) => (0x154f_e447_9a30_aa96, search::low::<28, 0x801d_3dc4>),
        (0x801d_3d48, 3) => (0xf191_0778_cfd1_4674, search::high::<28, 0x801d_3dc4>),
        (0x801d_3d54, 2) => (0x293f_e793_0319_6d4a, search::descend::<31, 0x801d_3d94>),
        (0x801d_3d5c, 3) => (0x1550_7447_9a31_9f46, search::low::<28, 0x801d_3d94>),
        (0x801d_3d68, 3) => (0xf191_3778_cfd1_9804, search::high::<28, 0x801d_3d94>),
        (0x801d_3d74, 3) => (0x876a_faf3_3ebd_4ad2, search::recurse::<28>),
        (0x801d_3d80, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3d8c>),
        (0x801d_3d8c, 2) => (0x1ed0_f522_76f9_4b1c, search::parent::<31, 0x801d_3db0>),
        (0x801d_3d94, 3) => (0x214a_f26d_3620_79dd, search::next::<30, 31, 12>),
        (0x801d_3da0, 3) => (0xe5a4_1a3a_6fa9_2f9f, search::candidate::<31, 0x801d_3d5c>),
        (0x801d_3dac, 3) => (0xe754_9f04_6c62_3013, search::result::<true, 0x801d_3dbc>),
        (0x801d_3db0, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3dbc>),
        (0x801d_3dbc, 2) => (0x5441_920b_d1aa_e0b4, search::parent::<30, 0x801d_3de0>),
        (0x801d_3dc4, 3) => (0xa854_da6e_de32_21a1, search::next::<29, 30, 12>),
        (0x801d_3dd0, 3) => (0xf5bf_b45a_0b05_446c, search::candidate::<30, 0x801d_3d3c>),
        (0x801d_3ddc, 3) => (0xe754_9f04_6c62_3013, search::result::<true, 0x801d_3dec>),
        (0x801d_3de0, 2) => (0xd773_00b6_4e46_ec2b, search::result::<false, 0x801d_3dec>),
        (0x801d_3dec, 2) => (0x44e2_c528_2005_440c, search::parent::<29, 0x801d_3e10>),
        (0x801d_3df4, 3) => (0x4d28_9293_a2d8_efbe, search::next::<31, 29, 0x5da0>),
        (0x801d_3e00, 3) => (0x758d_1191_8979_be0d, search::candidate::<29, 0x801d_3d1c>),
        (0x801d_3e0c, 9) => (0x70f4_6f1f_cd04_31a2, search::finish_search::<true>),
        (0x801d_3e10, 8) => (0xf7c3_b1d8_64bf_511a, search::finish_search::<false>),
        (0x801d_3e30, 5) => (0x2b36_4d0b_8865_7ffc, enter::<32, 0x802d_cd70>),
        (0x801d_3e44, 16) => (0xfaff_17f1_48eb_f405, blocks::split),
        (0x801d_3e84, 2) => (0xa93b_9dd5_1130_4b78, link::<8, 12, 10, 0x801d_3e90>),
        (0x801d_3e8c, 3) => (0x9b95_16c8_2949_b2a0, blocks::unlink::<true>),
        (0x801d_3e90, 2) => (0x34e6_2fb2_4a32_4490, blocks::unlink::<false>),
        (0x801d_3e98, 2) => (0xbb3b_0428_1f0a_517a, link::<10, 8, 8, 0x801d_3ea4>),
        (0x801d_3ea0, 4) => (0xffed_d7b2_6d49_8f63, blocks::prefix::<true>),
        (0x801d_3ea4, 3) => (0x45ea_bb53_e588_0c77, blocks::prefix::<false>),
        (0x801d_3eb0, 2) => (0x7212_0aac_3821_f6d2, blocks::direction),
        (0x801d_3eb8, 3) => (0x93d2_9194_360b_2726, blocks::preserve::<0x801d_3ecc>),
        (0x801d_3ec4, 2) => (0x6f3e_abf0_b014_4c7f, blocks::keep_prefix),
        (0x801d_3ecc, 11) => (0xb8ae_ca75_337a_5265, free::<5, 29, 0x801d_3f04>),
        (0x801d_3f04, 5) => (0x0790_e8da_a143_760d, head::<5, 0x801d_3f20>),
        (0x801d_3f20, 5) => (0x3846_2690_a437_4998, blocks::suffix::<true>),
        (0x801d_3f28, 3) => (0x0a94_57d5_5aed_bb9a, blocks::suffix::<false>),
        (0x801d_3f34, 2) => (0xd018_3da8_5290_0e11, blocks::reverse),
        (0x801d_3f3c, 3) => (0x93d2_9194_360b_2726, blocks::preserve::<0x801d_3f50>),
        (0x801d_3f48, 2) => (0xcbd4_ff52_066a_2458, blocks::keep_suffix),
        (0x801d_3f50, 11) => (0xec8a_9508_35fc_5f35, free::<30, 6, 0x801d_3f88>),
        (0x801d_3f7c, 3) => (
            0x9c8f_fa33_b4fb_dbfa,
            blocks::insert::<8, 30, 4, 0x801d_3f90>,
        ),
        (0x801d_3f88, 5) => (0x79ee_1e01_5230_1f6b, head::<30, 0x801d_3fa4>),
        (0x801d_3f90, 3) => (
            0xaffa_cada_3c38_42ac,
            blocks::successor::<30, 4, 0x801d_3fa4>,
        ),
        (0x801d_3f9c, 2) => (0x0308_4835_dc23_d90a, link::<4, 8, 30, 0x801d_3fa8>),
        (0x801d_3fa4, 5) => (0x4446_d05d_55e3_0a71, blocks::clear::<true>),
        (0x801d_3fa8, 4) => (0xb564_e240_33b3_9197, blocks::clear::<false>),
        (0x801d_3fc4, 20) => (0xb100_3738_1332_b464, blocks::used),
        (0x801d_4014, 3) => (
            0xbe61_ddaa_960d_6002,
            blocks::insert::<4, 29, 3, 0x801d_4028>,
        ),
        (0x801d_4020, 5) => (0xfc1b_b7fe_0f59_4d37, blocks::first_used),
        (0x801d_4028, 3) => (
            0xe047_a008_f21a_0f68,
            blocks::successor::<29, 3, 0x801d_403c>,
        ),
        (0x801d_403c, 4) => (0x6a98_f793_4e19_5029, blocks::allocated),
        (0x801d_404c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_4210, 8) => (0x31ae_c14d_3c4c_da95, recycle::capture),
        (0x801d_4230, 3) => (0xa89c_467c_e491_fb17, recycle::position),
        (0x801d_423c, 2) => (0x7f3d_e609_50bc_e7ee, recycle::remember),
        (0x801d_4244, 3) => (0xc563_6e1d_5b81_03d9, recycle::adjacent),
        (0x801d_4250, 8) => (0x77bd_438a_1b5e_141d, recycle::merge_after),
        (0x801d_4278, 3) => (0x8c70_1595_3e34_4165, recycle::detach::<6, 0x801d_428c>),
        (0x801d_428c, 2) => (0xea55_0a5c_ea63_4ae0, link::<3, 4, 7, 0x801d_42a0>),
        (0x801d_4294, 3) => (0x7d80_380d_6696_1ecc, recycle::advance::<true>),
        (0x801d_4298, 2) => (0x8e67_c831_a262_d3e6, recycle::advance::<false>),
        (0x801d_42a0, 2) => (0x38b5_d2c2_197a_cd32, recycle::predecessor),
        (0x801d_42a8, 6) => (0x2a84_8fac_4f4b_4205, recycle::contiguous),
        (0x801d_42c0, 5) => (0x26bc_12e6_c9e2_8cef, recycle::merge_before),
        (0x801d_42dc, 3) => (0x0751_bc73_545d_80db, recycle::detach::<4, 0x801d_42f0>),
        (0x801d_42f0, 7) => (0xf8f9_48f4_ab95_a4ec, recycle::room::<true>),
        (0x801d_42f8, 5) => (0x6016_2d03_ccc5_ca4a, recycle::room::<false>),
        (0x801d_4314, 11) => (0x09f8_3782_115b_1d1d, free::<5, 6, 0x801d_434c>),
        (0x801d_434c, 5) => (0x0790_e8da_a143_760d, head::<5, 0x801d_4368>),
        (0x801d_4368, 4) => (0xeb86_fdd7_2c8d_8e0e, recycle::complete),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// A heap block has a four-byte tag, a length and two guest links.
const HEADER: u32 = 16;

struct Links {
    previous: u32,
    next: u32,
}
impl Links {
    fn read(m: &Mem, node: u32) -> Option<Self> {
        Some(Self {
            previous: word(m, node.wrapping_add(8))?,
            next: word(m, node.wrapping_add(12))?,
        })
    }
}

// A split and a recycled region use the same free header and store order.
fn free<const START: usize, const END: usize, const FIRST: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let node = c.gpr[START];
    m.ram(node, HEADER as usize)?;
    let size = c.gpr[END].wrapping_sub(node.wrapping_add(HEADER));
    let previous = c.gpr[8];
    m.write_u16(node, 0x4652).unwrap();
    m.write_u16(node + 2, 0).unwrap();
    m.write_u32(node + 4, size).unwrap();
    m.write_u32(node + 12, 0).unwrap();
    m.write_u32(node + 8, previous).unwrap();
    c.gpr[0] = size;
    c.gpr[4] = 0;
    compare(c, (previous as i32).cmp(&0));
    Some(if previous == 0 { FIRST } else { c.pc + 44 })
}

fn head<const NODE: usize, const EMPTY: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[NODE];
    let next = word(m, list)?;
    let link = node.wrapping_add(12);
    m.ram(link, 4)?;
    m.write_u32(list, node).unwrap();
    m.write_u32(link, next).unwrap();
    c.gpr[4] = next;
    compare(c, (next as i32).cmp(&0));
    Some(if next == 0 { EMPTY } else { c.pc + 20 })
}

fn link<const BASE: usize, const OFFSET: u32, const VALUE: usize, const RESUME: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    store(m, c.gpr[BASE].wrapping_add(OFFSET), c.gpr[VALUE])?;
    Some(RESUME)
}
