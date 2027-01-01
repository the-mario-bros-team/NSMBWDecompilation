//! Checked E1 IPC profiler and ISFS library blocks.
use super::transport::{enter, finish};
use super::wpad::call;
use super::{branch, pop, push, store, word, Cpu, Mem, Native};

mod create;
mod isfs;
mod metadata;
pub(super) mod prof;
#[cfg(test)]
mod tests;

const REQ_ADDRS: u32 = 0x803d_a040;
const REQ_CMDS: u32 = 0x803d_9fc0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8022_62b0, 32) => (0x11e4_6562_585a_8b00, prof::init_head),
        (0x8022_62d8, 32) => (0x0670_3c4f_816d_39e8, prof::init_loop),
        (0x8022_6330, 13) => (0x048e_7ffe_eaf9_5538, prof::init_tail),
        (0x8022_6358, 3) => (0x9356_7222_1edd_cf44, prof::init_end),
        (0x8022_6370, 17) => (0x48a6_5f45_e076_a414, prof::queue_start),
        (0x8022_63a8, 3) => (0x20b5_95e8_324c_c66b, prof::queue_addr),
        (0x8022_63b4, 3) => (0xcfe0_b9ac_3275_779e, prof::queue_cmd),
        (0x8022_63c0, 8) => (0x4f52_0c6a_e883_4526, prof::queue_store),
        (0x8022_63e0, 4) => (
            0xa7be_2973_0058_cee9,
            prof::step_loop::<8, 9, 7, 0x8022_63a8>,
        ),
        (0x8022_6400, 4) => (0x67c3_ac37_03c9_c2f8, prof::ack),
        (0x8022_6410, 13) => (0xc939_e5b2_7286_2ddb, prof::reply_start),
        (0x8022_6438, 3) => (0x442b_0bc0_1225_d14c, prof::reply_addr),
        (0x8022_6444, 3) => (0xde20_a848_8265_1f32, prof::reply_cmd),
        (0x8022_6450, 10) => (0x730a_a01d_8130_1ef2, prof::reply_clear),
        (0x8022_6478, 4) => (
            0x9b52_a095_cf30_3a37,
            prof::step_loop::<6, 7, 5, 0x8022_6438>,
        ),
        (0x8022_6490, 9) => (0xed6a_c8e2_ac45_f6a1, isfs::open_lib),
        (0x8022_64b8, 2) => (0x859e_a7b9_9042_be30, isfs::save_lo),
        (0x8022_64c0, 8) => (0xb2d4_7b31_a027_ee16, isfs::align_buf),
        (0x8022_64e0, 4) => (
            0x75bb_522a_8cd2_57e5,
            isfs::check_bounds::<3, 4, 64, 0x8022_6508>,
        ),
        (0x8022_6508, 2) => (0xb92d_bc97_3d93_27f2, isfs::copy_dev),
        (0x8022_6510, 3) => (0xa8e8_aaeb_21a8_dc99, isfs::open_dev),
        (0x8022_651c, 3) => (
            0x8642_0d16_cd35_3e81,
            isfs::store_nonneg::<0x5d10, 0x8022_6530>,
        ),
        (0x8022_6530, 4) => (0xb44c_1fa8_6689_bc04, isfs::check_heap_init),
        (0x8022_6540, 4) => (
            0x9dd9_e81a_99e0_f60e,
            isfs::check_bounds::<30, 3, 5440, 0x8022_6568>,
        ),
        (0x8022_6568, 2) => (
            0xf5e8_b546_31ff_06e3,
            isfs::branch_zero::<4, false, 0x8022_6580>,
        ),
        (0x8022_6570, 2) => (0x881c_f42e_f935_7de5, isfs::advance_lo),
        (0x8022_6578, 5) => (0x8926_3a92_f8ab_9fa2, isfs::create_heap),
        (0x8022_658c, 3) => (
            0xd197_59a1_abc7_24e6,
            isfs::store_nonneg::<0x4a9c, 0x8022_659c>,
        ),
        (0x8022_659c, 7) => (0x9ecc_a547_0f01_542b, isfs::epilogue::<31>),
        (0x8022_65c0, 9) => (0x327e_0786_c042_be94, isfs::cb_enter),
        (0x8022_65e4, 3) => (0xe6bb_50b0_8783_28c4, isfs::cb_kind),
        (0x8022_65f0, 2) => (0x4cac_98e8_ad97_419c, isfs::cb_case::<2, 0x8022_6628>),
        (0x8022_65f8, 2) => (0x7ff3_29ce_dcb3_7fef, isfs::cb_case::<3, 0x8022_664c>),
        (0x8022_6600, 2) => (0x534a_2ebe_e175_b486, isfs::cb_case::<4, 0x8022_66a4>),
        (0x8022_6608, 2) => (0x893b_cf79_f5b5_7f55, isfs::cb_case::<5, 0x8022_66dc>),
        (0x8022_66ec, 5) => (0x7a93_9ff6_208f_e225, isfs::cb_finish),
        (0x8022_6700, 4) => (0x02ec_8513_ceb7_ec66, isfs::cb_invoke),
        (0x8022_6710, 2) => (
            0x1750_d332_2434_dc07,
            isfs::branch_zero::<31, true, 0x8022_6724>,
        ),
        (0x8022_6718, 3) => (0xd113_b716_a140_7363, isfs::free_block::<31>),
        (0x8022_6724, 7) => (0x89be_991e_ef30_2753, isfs::epilogue::<30>),
        (0x8022_6740..=0x8022_6824 | 0x8022_73a0..=0x8022_7484, _) => {
            return create::select(pc, words)
        }
        (0x8022_6940, 5) => (0x74f3_640b_210f_8b72, enter::<32, 0x802d_cd70>),
        (0x8022_6954, 6) => (0x3719_9ba4_72de_cfec, isfs::readdir_args),
        (0x8022_696c, 2) => (
            0xf08c_e5ef_64df_4ef5,
            isfs::branch_zero::<5, true, 0x8022_699c>,
        ),
        (0x8022_6974, 3) => (0x5d60_f172_e4b8_d499, isfs::readdir_fd),
        (0x8022_6980, 2) => (0x77fc_3786_9da9_91e8, isfs::readdir_align),
        (0x8022_6988, 2) => (0xded7_4050_54d5_f9b6, isfs::readdir_len),
        (0x8022_6990, 3) => (0x6069_5661_5f24_6acc, isfs::readdir_len_check),
        (0x8022_69a4, 4) => (0x7a87_e079_0a07_45cc, isfs::readdir_alloc),
        (0x8022_69b4, 3) => (0x7472_f791_888a_0a2a, isfs::save_nonzero::<29, 0x8022_69c8>),
        (0x8022_69c8, 6) => (0x5e6e_822a_2dc6_332a, isfs::readdir_copy_path),
        (0x8022_69e0, 10) => (0xacf0_a32b_d485_760e, isfs::readdir_vecs),
        (0x8022_6a34, 6) => (0x81e7_e2f6_3888_2f43, isfs::readdir_ioctlv),
        (0x8022_6a4c, 3) => (0xe62f_d03a_7020_3450, isfs::save_nonzero::<31, 0x8022_6a60>),
        (0x8022_6a60, 2) => (
            0x1dca_b616_d89f_8fb5,
            isfs::branch_zero::<29, true, 0x8022_6a78>,
        ),
        (0x8022_6a6c, 3) => (0x9c9b_fa58_615f_4af0, isfs::free_block::<29>),
        (0x8022_6a78, 3) => (0x440d_4f8c_0033_cbeb, isfs::readdir_restore),
        (0x8022_6a84, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8022_6bf0..=0x8022_6d38 | 0x8022_7040..=0x8022_7134 | 0x8022_7970..=0x8022_7980, _) => {
            return metadata::select(pc, words)
        }
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
