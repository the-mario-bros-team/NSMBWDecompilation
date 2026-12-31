//! E1 GX control and submission. Keep device events in guest order and
//! complete all address checks before a device write or frame change.
use super::transport::finish;
use super::wpad::call;
use super::{after_store, branch, byte, pop, push, put, store, word, Cpu, Mem, Native};

mod dirty;
mod draw;
mod pixel;
#[cfg(test)]
mod tests;
mod texture;

const FIFO: u32 = 0xcc00_8000;
const DEVICE: u32 = FIFO + 0x8000;
const DIRTY: u32 = 0x5fc;
const MODE: u32 = 0x254;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_47d0, 5) => (0x4ebd_cd6f_71b2_d852, texture::begin),
        (0x801c_47e4, 6) => (0xb45c_52ad_bdc6_5a15, texture::select_source),
        (0x801c_483c, 2) => (0x6c02_c96d_216f_d2b3, texture::source::<5>),
        (0x801c_4844, 2) => (0x7608_18c2_b99e_364e, texture::source::<6>),
        (0x801c_484c, 2) => (0x85b5_df3c_b8b2_f999, texture::source::<7>),
        (0x801c_4854, 2) => (0xf4dc_a86b_9eb7_d63c, texture::source::<8>),
        (0x801c_485c, 2) => (0x0435_bf6b_0129_5747, texture::source::<9>),
        (0x801c_4864, 2) => (0x1139_da10_1b1c_eb02, texture::source::<10>),
        (0x801c_486c, 2) => (0x1b3e_b965_b34a_904d, texture::source::<11>),
        (0x801c_4874, 4) => (0x40c3_61a2_2043_fec9, texture::kind::<true>),
        (0x801c_4878, 3) => (0xdd71_3f90_d816_51e0, texture::kind::<false>),
        (0x801c_4884, 2) => (0x52ab_7a54_2162_5ba1, equal::<4, 1, 0x801c_48a0>),
        (0x801c_48a0, 4) => (0xd70e_57e7_b4a5_fe68, texture::encode),
        (0x801c_4914, 16) => (0xd8be_4891_3462_9e22, texture::store_coord),
        (0x801c_4954, 2) => (0xa6d6_3fa5_044c_1a94, equal::<3, 1, 0x801c_4998>),
        (0x801c_495c, 2) => (0x1620_6ee0_41a7_065d, equal::<3, 2, 0x801c_49a8>),
        (0x801c_4964, 2) => (0xe030_8625_2d6a_2736, equal::<3, 3, 0x801c_49b8>),
        (0x801c_496c, 2) => (0x0cd8_5935_28a5_fba7, equal::<3, 4, 0x801c_49c8>),
        (0x801c_4974, 2) => (0x2d6d_3075_2c6a_04c0, equal::<3, 5, 0x801c_49d8>),
        (0x801c_497c, 2) => (0x9f61_4b85_4ee6_8cd9, equal::<3, 6, 0x801c_49e8>),
        (0x801c_4988, 4) => (0x7d39_b063_5482_9c6a, texture::matrix::<0>),
        (0x801c_4998, 4) => (0x1e79_5fa7_cf3d_5df4, texture::matrix::<1>),
        (0x801c_49a8, 4) => (0xaf0e_2a56_f7bf_a1f9, texture::matrix::<2>),
        (0x801c_49b8, 4) => (0x5e42_32e4_18a2_7133, texture::matrix::<3>),
        (0x801c_49c8, 4) => (0x5d37_1d19_602e_9799, texture::matrix::<4>),
        (0x801c_49d8, 4) => (0xb75e_3d51_c12e_8fd2, texture::matrix::<5>),
        (0x801c_49e8, 4) => (0xb5c6_acf9_b533_c76c, texture::matrix::<6>),
        (0x801c_49f8, 7) => (0xebb6_cca9_c5c0_1ddb, texture::matrix::<7>),
        (0x801c_4a04, 4) => (0x5695_6153_133b_02ff, texture::mark),
        (0x801c_4a20, 9) => (0x43cf_2bbd_f72e_4a9b, texture::count),
        (0x801c_4a50, 2) => (0xa6d6_67a5_044c_5e8c, equal::<3, 1, 0x801c_4a6c>),
        (0x801c_4a6c, 9) => (0x10da_9e16_a291_1c20, texture::misc),
        (0x801c_4ad0, 7) => (0xb4c9_2016_e66b_2f1a, flush),
        (0x801c_4af0, 11) => (0x7b8b_7d0b_76c0_9fc4, pad::<0>),
        (0x801c_4b1c, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801c_4b30, 4) => (0x0ed7_40f1_da0b_692d, gather),
        (0x801c_4b40, 2) => (0x9bc4_4f19_78d5_055a, busy),
        (0x801c_4b48, 3) => (0xae48_aa71_11bd_9bbc, reset),
        (0x801c_4b54, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801c_4ea0, 7) => (0x6262_8fd4_9b21_6b2e, pixel::draw),
        (0x801c_4ebc, 11) => (0x21ba_1b59_cfaa_cf7e, pixel::signal),
        (0x801c_4eec, 11) => (0xc987_bb7f_82cf_2f13, pad::<31>),
        (0x801c_4f18, 3) => (0x5e1a_d018_2184_d9f2, pixel::clear),
        (0x801c_4f24, 2) => (0xd750_2b0a_7543_c33f, pixel::lock),
        (0x801c_4f2c, 2) => (0x5f3d_bc86_eaa5_67d0, pixel::saved),
        (0x801c_4f34, 2) => (0xdb10_6a5e_0380_fe68, pixel::queue::<0x801b_5c90>),
        (0x801c_4f3c, 3) => (0xa335_4512_c8fa_059c, pixel::waiting),
        (0x801c_4f48, 2) => (0x72be_c728_eef9_aa34, pixel::unlock),
        (0x801c_4f50, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801c_4fa0, 4) => (0x6a29_7de3_d891_ff61, pixel::alpha),
        (0x801c_4fb0, 6) => (0x2e44_32ef_b6a1_ab63, pixel::read_mode),
        (0x801c_4fd0, 5) => (0x8fa6_7829_dc01_759e, pixel::update::<4>),
        (0x801c_4ff0, 5) => (0x148d_c8d9_3f61_1e3f, pixel::blend),
        (0x801c_5004, 2) => (0x5d84_ee2d_6fff_5393, pixel::logic),
        (0x801c_5010, 15) => (0x3e0d_be45_98f8_af7b, pixel::commit),
        (0x801c_5050, 5) => (0x2e34_2712_d06c_00f1, pixel::update::<3>),
        (0x801c_5070, 6) => (0xac1a_11cc_7e35_7d7e, pixel::destination),
        (0x801c_5090, 5) => (0x58b4_94ba_d26a_c163, pixel::update::<2>),
        (0x801c_50b0, 7) => (0xa698_c9e8_9c14_64d6, pixel::depth),
        (0x801c_5200, 14) => (0x35ef_0174_e2db_546f, pixel::interrupt),
        (0x801c_5264, 2) => (0xdb16_f65e_0386_57fa, pixel::queue::<0x801b_5d80>),
        (0x801c_526c, 5) => (0xb3d4_b164_66cb_f064, pop::<736, 31>),
        (0x801c_5280, 7) => (0xc2c1_cbc8_abc3_29bc, pixel::init),
        (0x801c_529c, 4) => (0x9fde_da95_330f_9e63, pixel::handler),
        (0x801c_52ac, 2) => (0xe6bd_6f5e_0af8_9336, pixel::queue::<0x801b_4b20>),
        (0x801c_52b4, 2) => (0x44b4_65da_40a2_f0d1, pixel::unmask::<0x2000>),
        (0x801c_52bc, 2) => (0x1160_daa8_5086_b1a9, pixel::unmask::<0x1000>),
        (0x801c_52c4, 8) => (0xb38d_106c_f6de_bfb6, pixel::enable),
        (0x801c_52f0, 9) => (0x3841_951d_c726_1b67, dirty::begin),
        (0x801c_5318, 2) => (0xe2f2_85b0_a4c6_bc95, dirty::test::<30, 0, 2, 0x801c_5324>),
        (0x801c_5324, 2) => (0x080d_4a79_c4c2_241b, dirty::test::<30, 0, 4, 0x801c_534c>),
        (0x801c_532c, 10) => (0xe4b5_d25a_db87_2682, dirty::mode::<true>),
        (0x801c_534c, 2) => (0xc64e_b369_3edc_bf51, dirty::test::<30, 0, 8, 0x801c_5358>),
        (0x801c_5358, 2) => (0xfc88_0b07_e09d_50ee, dirty::test::<30, 0, 16, 0x801c_5364>),
        (0x801c_5364, 2) => (0x3499_c038_dffd_b040, dirty::test::<30, 0, 24, 0x801c_5370>),
        (0x801c_5370, 2) => (
            0xfff6_d32f_f679_71d7,
            dirty::test::<30, 30, 0xffff_ff00, 0x801c_5550>,
        ),
        (0x801c_5378, 2) => (
            0x4356_81e5_2b92_2175,
            dirty::test::<30, 4, 0xf00, 0x801c_5410>,
        ),
        (0x801c_5380, 2) => (
            0x50cb_e809_e294_ebf6,
            dirty::test::<4, 0, 0x100, 0x801c_53a4>,
        ),
        (0x801c_5388, 9) => (0xeb4f_805d_c6b6_60e1, dirty::color::<0, 0x801c_53c8>),
        (0x801c_53a4, 2) => (
            0xebb9_66ea_659d_3b44,
            dirty::test::<4, 0, 0x200, 0x801c_53c8>,
        ),
        (0x801c_53ac, 9) => (0x07f2_f802_a2db_1e64, dirty::color::<1, 0x801c_53ec>),
        (0x801c_53c8, 2) => (
            0x8544_db45_2d40_7082,
            dirty::test::<4, 0, 0x400, 0x801c_53ec>,
        ),
        (0x801c_53d0, 9) => (0x5fe0_d4e7_1908_6e53, dirty::color::<2, 0x801c_5410>),
        (0x801c_53f4, 10) => (0x94b8_9cb9_45f8_f038, dirty::color::<3, 0x801c_548c>),
        (0x801c_5410, 3) => (0x8e71_68af_8a6b_8ef4, dirty::channels),
        (0x801c_541c, 3) => (0xc2b5_ea18_862c_4ff0, dirty::register::<false>),
        (0x801c_5428, 13) => (0xd4cb_15d6_f7b7_4732, dirty::header::<false>),
        (0x801c_5460, 2) => (0x7f75_4fc1_9399_c544, dirty::test::<7, 0, 1, 0x801c_5478>),
        (0x801c_5468, 9) => (0x72a1_dcfa_8453_1ffe, dirty::channel::<true>),
        (0x801c_5478, 5) => (0xaf8d_4000_6b10_7200, dirty::channel::<false>),
        (0x801c_5484, 2) => (0x7531_0cac_3ac9_2095, dirty::pending::<7, 0x801c_5460>),
        (0x801c_548c, 2) => (
            0xa160_b9a4_bb0d_5052,
            dirty::test::<30, 8, 0x02ff_0000, 0x801c_5518>,
        ),
        (0x801c_5494, 3) => (0x0da1_3524_10a6_bad5, dirty::register::<true>),
        (0x801c_54a0, 13) => (0x70c9_aa76_2628_a83f, dirty::header::<true>),
        (0x801c_54d8, 3) => (0xc59f_91ef_c5b0_11bb, dirty::has_coordinate),
        (0x801c_54e4, 13) => (0x60a2_618b_bbeb_31e7, dirty::coordinate),
        (0x801c_5510, 2) => (0x5dba_50cf_4288_a390, dirty::pending::<8, 0x801c_54d8>),
        (0x801c_5518, 2) => (
            0xb303_17ef_3056_99c1,
            dirty::test::<30, 0, 0x0400_0000, 0x801c_5530>,
        ),
        (0x801c_5520, 2) => (0x0636_5372_7288_9e56, dirty::matrix::<0>),
        (0x801c_5528, 2) => (0xc702_959e_002a_484d, dirty::matrix::<5>),
        (0x801c_5530, 2) => (
            0x851d_0bb3_306a_be34,
            dirty::test::<30, 0, 0x1000_0000, 0x801c_553c>,
        ),
        (0x801c_553c, 2) => (
            0x489c_8b25_e91b_5813,
            dirty::test::<30, 0, 0x0800_0000, 0x801c_5548>,
        ),
        (0x801c_5548, 10) => (0x79d2_d6a6_f7cd_e09e, dirty::clear::<true>),
        (0x801c_5550, 8) => (0x5311_467f_6559_eeb2, dirty::clear::<false>),
        (0x801c_5570, 14) => (0xa01d_cfec_bb1f_994f, draw::begin),
        (0x801c_55ac, 3) => (0xc78c_89a1_6c6e_51aa, draw::ready),
        (0x801c_568c, 12) => (0xeb68_8331_5202_293e, draw::emit),
        (0x801c_57a0, 13) => (0x04e2_3a73_4c2d_84c2, draw::size::<false>),
        (0x801c_57e0, 13) => (0x7dc8_4ff2_c0c1_7d33, draw::size::<true>),
        (0x801c_5820, 15) => (0x83b4_bb23_6f82_11ed, draw::offsets),
        (0x801c_5860, 10) => (0xe236_5171_f234_9ca8, draw::cull),
        (0x801c_58b0, 15) => (0xbd4b_731f_2c70_9a75, draw::planar),
        (0x801c_58f0, 9) => (0xf5eb_c946_10f8_111c, dirty::mode::<false>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn state_slot(c: &Cpu) -> u32 {
    c.gpr[2].wrapping_sub(0x4ef8)
}
fn state(c: &Cpu, m: &Mem) -> Option<u32> {
    word(m, state_slot(c))
}

// Reject a frame that might overwrite the base pointer before its load,
// including when the stack is mapped through a different RAM mirror.
fn frame_pointer(c: &Cpu, m: &Mem, size: u32, slot: u32) -> Option<u32> {
    let frame = m
        .ram(c.gpr[1].wrapping_sub(size), size as usize + 8)?
        .as_ptr_range();
    let pointer = m.ram(slot, 4)?.as_ptr_range();
    if frame.start < pointer.end && pointer.start < frame.end {
        return None;
    }
    word(m, slot)
}

fn equal<const R: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[R] as i32;
    branch(c, v.cmp(&VALUE), v == VALUE, TARGET, 8)
}

fn bp(m: &mut Mem, value: u32) {
    m.write_u8(FIFO, 97).unwrap();
    m.write_u32(FIFO, value).unwrap();
}

fn flush(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let gx = after_store(m, state_slot(c), sp.wrapping_sub(16), sp)?;
    let flags = gx.wrapping_add(DIRTY);
    m.ram(flags, 4)?;
    push::<16, 32>(c, m)?;
    let value = word(m, flags).unwrap() as i32;
    c.gpr[0] = value as u32;
    c.gpr[3] = gx;
    branch(c, value.cmp(&0), value == 0, 0x801c_4af0, 28)
}

fn pad<const ZERO: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    for _ in 0..8 {
        m.write_u32(FIFO, 0).unwrap();
    }
    c.gpr[3] = DEVICE;
    c.gpr[ZERO] = 0;
    call(c, 0x801a_9b90, c.pc + 44)
}

fn gather(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801a_9c90, c.pc + 16)
}

fn busy(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[3] & 1;
    c.gpr[0] = bit;
    branch(c, bit.cmp(&0), bit != 0, 0x801c_4b3c, 8)
}

fn reset(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x0c00_8000;
    call(c, 0x801a_9ca0, c.pc + 12)
}
