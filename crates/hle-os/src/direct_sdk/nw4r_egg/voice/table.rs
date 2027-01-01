//! E1 voice block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // pop_task
        (0x8028_0004, 2) => (
            0xd248_24f2_9bb6_369f,
            shared::setup_call_11::<31, 3, 0x801b_1140>,
        ),
        (0x8028_000c, 4) => (0x9db6_7902_adcd_1e92, voice::pop_task::<24, 0x8028_0028>),
        (0x8028_0020, 2) => (
            0x7b34_d652_92ec_7a22,
            shared::setup_next_2::<29, 0x8028_0048>,
        ),
        (0x8028_0028, 6) => (0x4f70_8c2a_1a1c_d47c, voice::pop_task_2::<28, 24, 16>),
        (0x8028_0040, 2) => (0x465b_f228_d587_8cec, resume::<30, 0x801b_1180>),
        (0x8028_0048, 2) => (
            0x1dca_b616_d89f_8fb5,
            shared::test_branch::<29, 0x8028_0060>,
        ),
        (0x8028_0050, 2) => (0xd15d_153d_a3d6_40d4, resume::<31, 0x801b_1180>),
        (0x8028_0058, 2) => (
            0x44e2_2528_2004_342c,
            shared::setup_next_6::<3, 29, 0x8028_011c>,
        ),
        (0x8028_0064, 4) => (0xf4cc_dbc0_244b_8946, voice::pop_task::<12, 0x8028_0080>),
        (0x8028_0080, 6) => (0x833d_39ed_abce_937c, voice::pop_task_2::<16, 12, 12>),
        (0x8028_0098, 2) => (0x4658_1e28_d583_eed9, resume::<30, 0x801b_1180>),
        (0x8028_00a0, 2) => (
            0x1dca_b616_d89f_8fb5,
            shared::test_branch::<29, 0x8028_00b8>,
        ),
        (0x8028_00a8, 2) => (0xd15a_713d_a3d4_a751, resume::<31, 0x801b_1180>),
        (0x8028_00b0, 2) => (
            0x44e2_8d28_2004_e4e4,
            shared::setup_next_6::<3, 29, 0x8028_011c>,
        ),
        (0x8028_011c, 8) => (0xc299_8ff8_0d74_9b7a, pop::<48, 28>),
        // get_next_task
        (0x8028_0140, 8) => (0xb81c_48ab_6bac_6940, shared::store_call_11::<0x801b_1140>),
        (0x8028_0160, 2) => (
            0xd226_44f2_9b99_8699,
            shared::setup_call_11::<31, 3, 0x801b_1140>,
        ),
        (0x8028_0168, 3) => (
            0x1e00_ff59_312c_414c,
            shared::inspect_branch_13::<29, 24, 0, 0x8028_0180>,
        ),
        (0x8028_0178, 2) => (
            0xd0e5_7108_5872_3326,
            shared::setup_next_2::<30, 0x8028_018c>,
        ),
        (0x8028_0180, 3) => (0x2c89_3f5b_a768_e710, voice::get_next_task::<28>),
        (0x8028_018c, 2) => (
            0xf5dc_d67b_c6c0_12ac,
            shared::test_branch::<30, 0x8028_01a4>,
        ),
        (0x8028_0194, 2) => (0xd17e_3d3d_a3f1_b832, resume::<31, 0x801b_1180>),
        (0x8028_019c, 2) => (
            0x5441_e20b_d1ab_68a4,
            shared::setup_next_6::<3, 30, 0x8028_0230>,
        ),
        (0x8028_01a8, 3) => (
            0x40f7_0721_279e_f5b0,
            shared::inspect_branch_13::<29, 12, 0, 0x8028_01c0>,
        ),
        (0x8028_01b8, 2) => (
            0xd0e5_7108_5872_3326,
            shared::setup_next_2::<30, 0x8028_01cc>,
        ),
        (0x8028_01c0, 3) => (0xf9ee_15de_5d92_8e6c, voice::get_next_task::<16>),
        (0x8028_01cc, 2) => (
            0xf5dc_d67b_c6c0_12ac,
            shared::test_branch::<30, 0x8028_01e4>,
        ),
        (0x8028_01d4, 2) => (0xd17e_7d3d_a3f2_24f2, resume::<31, 0x801b_1180>),
        (0x8028_01dc, 2) => (
            0x5441_220b_d1aa_2264,
            shared::setup_next_6::<3, 30, 0x8028_0230>,
        ),
        (0x8028_01e8, 3) => (
            0x67b1_fd19_40cb_5294,
            shared::inspect_branch::<29, 0, 0x8028_0200>,
        ),
        (0x8028_01f8, 2) => (
            0xd0e5_7108_5872_3326,
            shared::setup_next_2::<30, 0x8028_020c>,
        ),
        (0x8028_020c, 2) => (
            0xf5dc_d67b_c6c0_12ac,
            shared::test_branch::<30, 0x8028_0224>,
        ),
        (0x8028_0224, 2) => (0xd17e_ed3d_a3f2_e342, resume::<31, 0x801b_1180>),
        (0x8028_022c, 8) => (0x697d_3ee0_8bdb_aa06, voice::get_next_task_2),
        (0x8028_0230, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // execute_task
        (0x8028_0250, 8) => (0x9224_38ab_5539_b172, shared::store_call_11::<0x8027_ffe0>),
        (0x8028_0270, 3) => (
            0xf5bb_de5a_0b01_a2f3,
            shared::test_branch_17::<3, 30, 0x8028_0284>,
        ),
        (0x8028_0284, 7) => (0xd167_5909_3388_934c, voice::execute_task),
        (0x8028_02a0, 3) => (
            0x12ba_b6de_1d99_2f19,
            shared::store_call_12::<29, 36, 31, 29, 52, 3, 0x801b_5d80>,
        ),
        (0x8028_02ac, 8) => (0x95dc_9ee2_c47c_2917, shared::inspect_return_4::<30>),
        // cancel_task
        (0x8028_02d0, 5) => (0x72bf_0407_4331_510e, enter::<48, 0x802d_cd6c>),
        (0x8028_02e4, 3) => (
            0x704f_c176_bb6d_cda7,
            shared::setup_call_5::<25, 3, 26, 4, 0x801b_1140>,
        ),
        (0x8028_02f0, 4) => (
            0x05a5_6017_8b53_dfd3,
            shared::inspect_branch_21::<25, 36, 26, 30, 3, 0x8028_0330>,
        ),
        (0x8028_0330, 7) => (0xf10e_c720_da07_b44f, voice::cancel_task),
        (0x8028_033c, 4) => (0x7a71_6d5f_fb43_9a7c, voice::cancel_task_2),
        (0x8028_038c, 2) => (
            0x764e_2cbd_d5ec_e088,
            shared::test_branch_4::<4, 0, 0x8028_0350>,
        ),
        (0x8028_0394, 4) => (
            0xa378_f159_a25b_a020,
            shared::test_branch_5::<27, 31, 12, 0x8028_033c>,
        ),
        (0x8028_03a4, 2) => (0x46ba_5628_d5d7_185c, resume::<30, 0x801b_1180>),
        (0x8028_03ac, 2) => (0xc7b0_50aa_6dda_928d, leave::<48, 0x802d_cdb8>),
        (0x8028_03b4, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // wait_task
        (0x8028_03d0, 7) => (
            0x2d51_f32d_1c28_6c2f,
            shared::store_call_7::<30, 0x801b_1140>,
        ),
        (0x8028_03ec, 4) => (0x6d01_be91_1b5a_1df1, voice::wait_task),
        (0x8028_03fc, 2) => (
            0xd5c0_1d48_6015_3722,
            shared::setup_call_4::<30, 44, 3, 0x801b_5c90>,
        ),
        (0x8028_0404, 2) => (0x686c_1228_e8a8_0900, resume::<30, 0x8028_0140>),
        (0x8028_040c, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x8028_0420>),
        (0x8028_0414, 3) => (
            0x57d0_b81f_ab92_18c7,
            shared::inspect_branch_2::<30, 40, 0x8028_03fc>,
        ),
        (0x8028_0420, 2) => (0xd185_a53d_a3f8_8798, resume::<31, 0x801b_1180>),
        (0x8028_0428, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // ct
        (0x8028_0490, 5) => (0xc323_c1d8_ba18_4f06, voice::construct),
        // create
        (0x8028_0530, 14) => (0x1d5a_9575_fa63_4608, voice::create),
        (0x8028_058c, 9) => (0xd868_0418_d5fa_bdf7, voice::create_2),
        (0x8028_05b0, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x8028_05c0>),
        (0x8028_05c0, 7) => (0x85fa_882f_dc8f_1557, voice::create_3),
        (0x8028_05dc, 9) => (
            0x6c70_f82a_0e37_ae31,
            shared::inspect_return_8::<36, 28, 24, 20, 16, 32>,
        ),
        // thread_func
        (0x8028_0600, 6) => (0xd6e4_ca8d_78d5_d68c, voice::thread_func),
        (0x8028_0620, 3) => (
            0x4827_f2f4_c60f_bc59,
            shared::inspect_branch_9::<31, 0x31c, 0x8028_0640>,
        ),
        (0x8028_0634, 3) => (
            0x3096_38f1_458f_5a47,
            shared::inspect_branch_2::<31, 0x31c, 0x8028_0618>,
        ),
        // ct
        (0x8028_0660, 18) => (0xc452_8c8e_fccf_ecd0, voice::construct_2),
        (0x8028_06a8, 6) => (0x3201_0be9_b288_1cb1, voice::construct_3),
        (0x8028_06c0, 8) => (0xf680_45f6_fc5f_1e9e, voice::construct_4),
        (0x8028_06e0, 18) => (0xf4ae_8f71_cea6_5888, voice::construct_5),
        // stop_finished
        (0x8028_0870, 9) => (0xf3a6_c4f4_fd63_e9c9, voice::stop_finished),
        (0x8028_0894, 3) => (
            0x0be7_93a6_f403_67c1,
            shared::inspect_branch_2::<3, 158, 0x8028_08f4>,
        ),
        (0x8028_08a0, 4) => (0xd6bf_7b3e_35cd_a095, voice::stop_finished_2),
        (0x8028_08b4, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8028_08c0>),
        (0x8028_08bc, 3) => (
            0xe312_616a_b435_ce13,
            shared::test_branch_23::<31, 0x8028_08f4>,
        ),
        (0x8028_08c0, 2) => (
            0x1750_f332_2435_1267,
            shared::test_branch::<31, 0x8028_08f4>,
        ),
        (0x8028_08c8, 3) => (
            0xdc60_487e_9c45_b331,
            shared::inspect_branch_7::<30, 148, 12, 0x8028_08e8>,
        ),
        (0x8028_08d4, 5) => (0x4d5c_6965_9e49_7214, shared::inspect_call_2::<152>),
        (0x8028_08e8, 9) => (0x013c_f276_6505_3ceb, voice::stop_finished_3),
        (0x8028_08f4, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // calc
        (0x8028_0910, 7) => (
            0x027c_df18_e186_1814,
            shared::store_call_15::<64, 68, 48, 0x802d_cd6c>,
        ),
        (0x8028_092c, 4) => (
            0x89be_2873_244f_30bc,
            shared::inspect_branch_5::<3, 157, 31, 0x8028_0b78>,
        ),
        (0x8028_093c, 3) => (0xa48f_4fb2_9015_1c03, voice::calc),
        (0x8028_0948, 4) => (
            0x2b43_94bd_12cc_d88e,
            voice::calc_2::<25, 31, 26, 29, 0x8028_09b4>,
        ),
        (0x8028_0958, 4) => (0x33db_d7ab_9e82_26f3, voice::calc_3),
        (0x8028_0968, 5) => (0x9970_120d_914b_2c5d, voice::calc_4),
        (0x8028_0970, 3) => (0x761e_a242_0a2f_64d2, voice::calc_5),
        (0x8028_097c, 3) => (
            0x813f_55fa_0e8b_c6ba,
            shared::inspect_branch_7::<27, 12, 3, 0x8028_0994>,
        ),
        (0x8028_0988, 3) => (0xfb9b_4f12_976d_f06c, voice::calc_6),
        (0x8028_0994, 5) => (
            0xc177_8d51_c75a_9b44,
            shared::inspect_branch_18::<27, 16, 30, 31, 140, 0x8028_097c>,
        ),
        (0x8028_099c, 3) => (
            0x0dc4_2eaa_e71a_17ac,
            shared::inspect_branch_16::<31, 140, 30, 0, 0x8028_097c>,
        ),
        (0x8028_09a8, 6) => (0xb90f_cbed_3f92_afd3, voice::calc_7),
        (0x8028_09b4, 3) => (
            0xc4cf_f354_1643_2121,
            shared::inspect_branch_16::<31, 144, 29, 0, 0x8028_0958>,
        ),
        (0x8028_09c0, 6) => (0x0a7a_39fa_deaf_93e6, voice::calc_8),
        (0x8028_09cc, 3) => (0x65a1_6b20_f248_c8c1, voice::calc_9),
        (0x8028_09d8, 2) => (0x1ea0_f622_76d0_290d, resume::<31, 0x8028_1c90>),
        (0x8028_09e0, 6) => (0x192e_151b_c93d_5477, voice::calc_10),
        (0x8028_09f8, 2) => (0x1ea5_2222_76d4_5ca8, resume::<31, 0x8028_1d80>),
        (0x8028_0a00, 2) => (0xb0a3_28a9_23b2_567e, result::<false, 0x8028_0a14>),
        (0x8028_0a08, 6) => (0x87a5_cbd2_f0e6_db87, voice::calc_11),
        (0x8028_0a14, 3) => (0x35dc_145c_875e_7de4, voice::calc_12),
        (0x8028_0a20, 4) => (
            0xb154_92cb_ee56_bb8c,
            voice::calc_13::<26, 27, 31, 28, 0x8028_0a84>,
        ),
        (0x8028_0a30, 4) => (0xd0e9_3772_6ed8_c770, voice::calc_14),
        (0x8028_0a40, 4) => (0xa15d_5f19_5046_562f, voice::calc_15),
        (0x8028_0a50, 3) => (
            0x4d69_3d05_dfc7_3124,
            shared::inspect_branch_7::<25, 12, 3, 0x8028_0a64>,
        ),
        (0x8028_0a5c, 2) => (0x7022_c981_5869_bfa7, voice::calc_16),
        (0x8028_0a64, 5) => (
            0x57d0_e9d4_640a_744a,
            shared::inspect_branch_18::<25, 16, 29, 31, 140, 0x8028_0a50>,
        ),
        (0x8028_0a6c, 3) => (
            0x067f_3b0f_e72a_c855,
            shared::inspect_branch_16::<31, 140, 29, 0, 0x8028_0a50>,
        ),
        (0x8028_0a78, 6) => (0x6b0c_16e9_e7c4_e259, voice::calc_17),
        (0x8028_0a84, 3) => (
            0x40a1_3005_8efc_5fca,
            shared::inspect_branch_16::<31, 144, 28, 0, 0x8028_0a30>,
        ),
        (0x8028_0a90, 6) => (0xf269_d2d1_84fe_f7f9, voice::calc_18),
        (0x8028_0a9c, 3) => (0x6f94_17e2_29a0_4f3d, voice::calc_19),
        (0x8028_0b0c, 3) => (0x66d9_9e75_272d_435c, voice::calc_20),
        (0x8028_0b78, 4) => (
            0xaf82_296c_1e14_7dd1,
            shared::setup_call_21::<48, 0x802d_cdb8>,
        ),
        (0x8028_0b88, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // update
        (0x8028_0ba0, 7) => (
            0x0286_a318_e18e_06a5,
            shared::store_call_15::<64, 68, 48, 0x802d_cd6c>,
        ),
        (0x8028_0bbc, 2) => (
            0x7dc1_f49d_ccbc_da5c,
            shared::setup_call_11::<30, 3, 0x801b_1140>,
        ),
        (0x8028_0bc4, 4) => (
            0x3e18_a6c9_3b37_db9d,
            shared::inspect_branch_17::<30, 156, 29, 0x8028_0bdc>,
        ),
        (0x8028_0bdc, 4) => (0x60d0_ef26_def4_5cf3, voice::update),
        (0x8028_0c94, 3) => (
            0xf61e_3d09_827a_f056,
            shared::inspect_branch_2::<30, 158, 0x8028_0d3c>,
        ),
        (0x8028_0ca0, 3) => (0x1f89_9eb1_38da_6b7a, voice::update_2),
        (0x8028_0cec, 3) => (
            0x0d6f_f016_a87e_3068,
            voice::update_3::<26, 30, 27, 0x8028_0d30>,
        ),
        (0x8028_0cf8, 3) => (
            0xe5d9_03a7_0bd9_d379,
            voice::update_3::<25, 26, 28, 0x8028_0d1c>,
        ),
        (0x8028_0d04, 3) => (
            0x4d69_3905_dfc7_2a58,
            shared::inspect_branch_7::<25, 12, 3, 0x8028_0d14>,
        ),
        (0x8028_0d14, 5) => (
            0x08a6_1e5c_bc78_a4bd,
            shared::inspect_branch_18::<25, 4, 28, 30, 144, 0x8028_0d04>,
        ),
        (0x8028_0d1c, 3) => (
            0x7e35_4024_8896_d725,
            shared::inspect_branch_16::<30, 144, 28, 0, 0x8028_0d04>,
        ),
        (0x8028_0d28, 5) => (
            0x5f30_2fc2_cac5_57dc,
            shared::inspect_branch_18::<26, 16, 27, 30, 140, 0x8028_0cf8>,
        ),
        (0x8028_0d30, 3) => (
            0x7509_385c_9bfd_dc30,
            shared::inspect_branch_16::<30, 140, 27, 0, 0x8028_0cf8>,
        ),
        (0x8028_0d3c, 2) => (
            0xe6b4_5a20_da3a_84c8,
            shared::test_branch_11::<31, 0x8028_0d50>,
        ),
        (0x8028_0d44, 2) => (
            0x5354_e187_3274_47cd,
            shared::test_branch_12::<31, 0x8028_0db4>,
        ),
        (0x8028_0e30, 2) => (0xe26f_a942_b00b_c552, resume::<29, 0x801b_1180>),
        (0x8028_0e38, 4) => (
            0xb01a_d56c_1e95_fbe0,
            shared::setup_call_21::<48, 0x802d_cdb8>,
        ),
        (0x8028_0e48, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // free
        (0x8028_10a0, 5) => (0x71a7_4c07_4242_c688, enter::<48, 0x802d_cd68>),
        (0x8028_10b4, 2) => (
            0x76cd_50e2_084d_861b,
            shared::setup_call_11::<24, 3, 0x801b_1140>,
        ),
        (0x8028_10bc, 4) => (
            0x00d0_49c8_dfaf_6c11,
            shared::inspect_branch_17::<24, 156, 31, 0x8028_10d4>,
        ),
        (0x8028_10d4, 4) => (
            0x336b_638c_724b_2f92,
            voice::calc_13::<27, 29, 24, 30, 0x8028_1128>,
        ),
        (0x8028_10e4, 3) => (
            0x215e_69ac_a8d9_0c26,
            voice::free::<26, 28, 29, 0x8028_1114>,
        ),
        (0x8028_10f0, 3) => (
            0x66a2_e89a_a778_4b56,
            shared::inspect_branch_7::<28, 12, 25, 0x8028_110c>,
        ),
        (0x8028_1100, 2) => (
            0xf400_e341_2777_8f61,
            shared::setup_call_11::<4, 25, 0x8026_4f90>,
        ),
        (0x8028_1108, 6) => (0x45c8_7132_fd54_76bf, voice::free_2),
        (0x8028_1114, 3) => (
            0x5c15_b782_0f8c_d619,
            shared::inspect_branch_16::<24, 144, 26, 0, 0x8028_10f0>,
        ),
        (0x8028_1120, 5) => (
            0x211d_7dd4_d0e4_5ae3,
            shared::inspect_branch_19::<29, 16, 27, 24, 140, 0, 0x8028_10e4>,
        ),
        (0x8028_1128, 3) => (
            0x1176_19d0_4cc0_b32e,
            shared::inspect_branch_16::<24, 140, 27, 0, 0x8028_10e4>,
        ),
        (0x8028_1134, 3) => (0x3b8e_7ac2_52e5_1bb3, voice::free_3),
        (0x8028_1140, 2) => (
            0xef1d_568c_3868_6dfb,
            shared::setup_call_11::<4, 24, 0x8028_3260>,
        ),
        (0x8028_1148, 3) => (0x16c0_b7bc_15fc_f712, voice::free_4),
        (0x8028_1154, 2) => (0xc63a_38aa_6c9c_8363, leave::<48, 0x802d_cdb4>),
        (0x8028_115c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // stop
        (0x8028_1390, 5) => (0xc8da_7a0b_4fd1_384d, enter::<32, 0x802d_cd74>),
        (0x8028_13a4, 4) => (
            0x548c_1e4e_1f1c_dc7b,
            shared::inspect_branch_5::<3, 158, 27, 0x8028_1438>,
        ),
        (0x8028_13b4, 3) => (
            0x7b63_1463_0f83_1471,
            voice::update_3::<29, 27, 30, 0x8028_1424>,
        ),
        (0x8028_13c0, 3) => (
            0x1da2_a1b6_7326_3066,
            voice::update_3::<28, 29, 31, 0x8028_1410>,
        ),
        (0x8028_13cc, 3) => (
            0x8398_c800_4afb_58ff,
            shared::inspect_branch_7::<28, 12, 3, 0x8028_1408>,
        ),
        (0x8028_13d8, 4) => (0xcabf_6383_0251_ec72, voice::stop),
        (0x8028_13e8, 3) => (
            0x479f_cbd4_56ea_2525,
            shared::inspect_branch_20::<3, 0x8028_13f8>,
        ),
        (0x8028_13f4, 3) => (
            0x324e_5b8e_6641_d54d,
            shared::test_branch_23::<4, 0x8028_1408>,
        ),
        (0x8028_1400, 2) => (
            0xf46d_39c6_c4a4_81fe,
            shared::setup_call_14::<4, 0x801a_3130>,
        ),
        (0x8028_1408, 5) => (
            0xeb88_896f_2838_52c9,
            shared::inspect_branch_18::<28, 4, 31, 27, 144, 0x8028_13cc>,
        ),
        (0x8028_1410, 3) => (
            0x7a8a_fb1c_91ba_847f,
            shared::inspect_branch_16::<27, 144, 31, 0, 0x8028_13cc>,
        ),
        (0x8028_141c, 5) => (
            0x63ec_4587_4143_bea2,
            shared::inspect_branch_18::<29, 16, 30, 27, 140, 0x8028_13c0>,
        ),
        (0x8028_1424, 3) => (
            0xc62a_b44d_e556_0a9c,
            shared::inspect_branch_16::<27, 140, 30, 0, 0x8028_13c0>,
        ),
        (0x8028_1430, 8) => (0x79e8_9614_ced0_6762, voice::stop_2),
        (0x8028_1450, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // set_volume
        (0x8028_14a0, 3) => (
            0x8d31_867c_afc4_328a,
            shared::setup_branch_2::<0x4574, 1, 0, 0x8028_14b0>,
        ),
        (0x8028_14b0, 3) => (0xea44_2b98_88e6_3450, voice::set_volume::<3, 232>),
        (0x8028_14bc, 5) => (0x78fb_3d8f_8272_22da, voice::set_volume_2),
        // set_ve_volume
        (0x8028_14d0, 3) => (
            0x8d31_867c_afc4_328a,
            shared::setup_branch_2::<0x4574, 1, 0, 0x8028_14e0>,
        ),
        (0x8028_14e0, 3) => (
            0x787f_8c01_02c8_827f,
            shared::setup_branch_2::<0x4574, 2, 0, 0x8028_14f0>,
        ),
        (0x8028_14f0, 3) => (
            0x787f_b001_02c8_bfab,
            shared::setup_branch_2::<0x4574, 2, 0, 0x8028_151c>,
        ),
        (0x8028_151c, 3) => (0x4520_bdf9_c347_b19c, voice::set_ve_volume),
        (0x8028_1528, 3) => (0x7c09_85a8_6221_1e78, voice::set_volume::<3, 240>),
        (0x8028_1534, 6) => (0xdf36_c29d_4171_83f7, voice::set_ve_volume_2),
        // set_pitch
        (0x8028_1550, 3) => (0x247d_bc73_b2db_2dbc, voice::set_volume::<3, 228>),
        // set_pan_mode
        (0x8028_1570, 3) => (0x99b9_f8b7_3f89_994f, voice::set_pan_mode::<244>),
        // set_pan_curve
        (0x8028_1590, 3) => (0xdbb5_4caf_4822_76eb, voice::set_pan_mode::<248>),
        // set_pan
        (0x8028_15b0, 3) => (0x6131_f277_fa76_0324, voice::set_volume::<3, 172>),
        // set_surround_pan
        (0x8028_15d0, 3) => (0x7ad3_65c3_0360_a738, voice::set_volume::<3, 176>),
        // set_lpf_freq
        (0x8028_15f0, 3) => (0x97c9_13d8_2ab5_03ec, voice::set_volume::<3, 180>),
        // set_biquad_filter
        (0x8028_1610, 3) => (
            0x1d81_d4d1_9e12_7fe9,
            shared::setup_branch_4::<0x4578, 1, 2, 0x8028_1620>,
        ),
        (0x8028_1620, 3) => (
            0x6f53_25a2_d12d_f3da,
            shared::setup_branch_2::<0x4574, 1, 2, 0x8028_1630>,
        ),
        (0x8028_1630, 5) => (0xb80f_75db_f950_4f1c, voice::set_biquad_filter),
        (0x8028_164c, 3) => (0xaaa9_949a_5f2e_2f69, voice::set_biquad_filter_2),
        (0x8028_1660, 2) => (0x70a1_f9ce_0c07_f6bd, shared::test_branch_7::<5>),
        // set_remote_filter
        (0x8028_1680, 2) => (0x242f_a598_3fc7_5357, voice::set_remote_filter),
        (0x8028_1690, 5) => (0x50aa_bc42_d770_5db9, voice::set_remote_filter_2),
        // set_output_line
        (0x8028_16c0, 3) => (0xc66a_8d1d_73d4_78b7, voice::set_pan_mode::<188>),
        // set_main_out_volume
        (0x8028_16e0, 3) => (
            0x8d31_867c_afc4_328a,
            shared::setup_branch_2::<0x4574, 1, 0, 0x8028_16f0>,
        ),
        (0x8028_16f0, 3) => (0x38bd_b348_eb6e_6768, voice::set_volume::<3, 192>),
        // set_main_send
        (0x8028_1710, 5) => (0x6fc4_8637_7585_e023, voice::set_main_send),
        (0x8028_1728, 3) => (0x55b3_615e_12c2_c41c, voice::set_volume::<3, 196>),
        // set_fx_send
        (0x8028_1750, 3) => (
            0x8d31_867c_afc4_328a,
            shared::setup_branch_2::<0x4574, 1, 0, 0x8028_1760>,
        ),
        (0x8028_1760, 5) => (0x73b2_0931_d130_edf4, voice::set_fx_send::<200>),
        // set_remote_out_volume
        (0x8028_1790, 3) => (
            0x8d31_867c_afc4_328a,
            shared::setup_branch_2::<0x4574, 1, 0, 0x8028_17a0>,
        ),
        (0x8028_17a0, 5) => (0x0d45_af4d_15b9_9d68, voice::set_fx_send::<212>),
        (0x8028_17a8, 3) => (0x82fc_1a1d_0563_f6d9, voice::set_volume::<4, 212>),
        // set_voice_out_param
        (0x8028_17d0, 18) => (0x69f7_a5b4_ebf6_64a8, voice::set_voice_out_param),
        // set_priority
        (0x8028_1820, 5) => (0xc8b0_9a0b_4fac_b699, enter::<32, 0x802d_cd74>),
        (0x8028_1834, 3) => (
            0x376d_5a3e_2516_2293,
            shared::store_call_13::<3, 168, 4, 27, 3, 0x8028_2ef0>,
        ),
        (0x8028_1840, 2) => (
            0xd434_5ead_6f85_7c15,
            shared::setup_call_11::<4, 27, 0x8028_3420>,
        ),
        (0x8028_1848, 3) => (
            0x5975_ba91_1f16_daf9,
            shared::inspect_branch_22::<27, 168, 0x8028_18a8>,
        ),
        (0x8028_1854, 3) => (
            0x22ff_9815_a5d4_26c3,
            voice::free::<29, 31, 27, 0x8028_189c>,
        ),
        (0x8028_1860, 3) => (
            0xb592_884f_1898_7958,
            voice::free::<28, 30, 31, 0x8028_1888>,
        ),
        (0x8028_186c, 3) => (
            0xabb7_db65_f8cf_4241,
            shared::inspect_branch_7::<30, 12, 3, 0x8028_1880>,
        ),
        (0x8028_1878, 2) => (0xc04f_7cdd_f3d1_33f9, voice::set_priority),
        (0x8028_1880, 5) => (
            0x19f6_d90c_b0f0_a98f,
            shared::inspect_branch_19::<30, 4, 28, 27, 144, 0, 0x8028_186c>,
        ),
        (0x8028_1888, 3) => (
            0x19ba_b493_3585_4b6e,
            shared::inspect_branch_16::<27, 144, 28, 0, 0x8028_186c>,
        ),
        (0x8028_1894, 5) => (
            0x56f2_33fa_5064_01a8,
            shared::inspect_branch_19::<31, 16, 29, 27, 140, 0, 0x8028_1860>,
        ),
        (0x8028_189c, 3) => (
            0x6e6f_e88c_b568_de89,
            shared::inspect_branch_16::<27, 140, 29, 0, 0x8028_1860>,
        ),
        (0x8028_18a8, 2) => (0x945e_0327_272b_b996, leave::<32, 0x802d_cdc0>),
        (0x8028_18b0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // get_current_playing_sample
        (0x8028_19d0, 3) => (
            0x6624_d181_d117_af4a,
            shared::inspect_branch_7::<3, 12, 3, 0x8028_19e0>,
        ),
        // calc_ax_ve
        (0x8028_1c90, 11) => (
            0x7840_2d9d_97fc_2d14,
            shared::store_call_14::<80, 84, 32, 64, 48, 0x802d_cd70>,
        ),
        (0x8028_1cbc, 5) => (0xbf87_0cba_000e_c682, voice::calc_ax_ve),
        (0x8028_1cd4, 5) => (0x7587_82b4_2fc9_c10c, voice::calc_ax_ve_2),
        (0x8028_1ce8, 9) => (0x8e9a_1e4c_fe74_e7ab, voice::calc_ax_ve_3),
        (0x8028_1d0c, 3) => (
            0xdc5e_3e9d_1342_8344,
            shared::inspect_branch_7::<29, 12, 3, 0x8028_1d24>,
        ),
        (0x8028_1d18, 3) => (0x2bc4_aa8c_f352_ed5e, voice::calc_ax_ve_4),
        (0x8028_1d24, 5) => (
            0xd826_0380_dbdc_5905,
            shared::inspect_branch_19::<29, 16, 27, 26, 140, 0, 0x8028_1d0c>,
        ),
        (0x8028_1d2c, 3) => (
            0x7141_6fc0_9348_75dc,
            shared::inspect_branch_16::<26, 140, 27, 0, 0x8028_1d0c>,
        ),
        (0x8028_1d38, 6) => (0x3f02_e84a_e29a_e1fe, voice::calc_ax_ve_5),
        (0x8028_1d44, 3) => (
            0xc6da_a53b_dac7_89ad,
            shared::inspect_branch_16::<26, 144, 28, 0, 0x8028_1ce8>,
        ),
        (0x8028_1d50, 8) => (
            0x7c2f_f6f7_c9b3_7ccb,
            shared::setup_call_20::<32, 64, 48, 0x802d_cdbc>,
        ),
        (0x8028_1d70, 4) => (0x80c8_f543_e281_6d7a, finish::<80>),
        // calc_ax_mix
        (0x8028_1d80, 5) => (0xcd36_a72d_6e04_6e9f, enter::<80, 0x802d_cd6c>),
        (0x8028_1d94, 5) => (0xcc43_a7d1_137c_5fc4, voice::calc_ax_mix),
        (0x8028_1da8, 3) => (
            0xb1d7_8058_e2e6_e3d8,
            voice::free::<27, 30, 31, 0x8028_1e30>,
        ),
        (0x8028_1db4, 3) => (
            0xb29a_b1c9_26b2_8a85,
            shared::inspect_branch_7::<30, 12, 26, 0x8028_1e28>,
        ),
        (0x8028_1dc0, 6) => (0x80a8_905a_a0d6_df4c, voice::calc_ax_mix_2),
        (0x8028_1dd8, 3) => (
            0x6c38_f43e_bb6f_2d1d,
            shared::setup_call::<1, 24, 3, 26, 4, 0x8026_31f0>,
        ),
        (0x8028_1de4, 7) => (0x633e_6f88_3268_7fe6, voice::calc_ax_mix_3),
        (0x8028_1e00, 3) => (
            0x6c34_743b_4501_a0d0,
            shared::setup_call_22::<3, 26, 4, 0x8026_2840>,
        ),
        (0x8028_1e28, 5) => (
            0x611c_b672_0b95_847d,
            shared::inspect_branch_19::<30, 4, 27, 25, 144, 0, 0x8028_1db4>,
        ),
        (0x8028_1e30, 3) => (
            0xf179_08aa_0731_6ae9,
            shared::inspect_branch_16::<25, 144, 27, 0, 0x8028_1db4>,
        ),
        (0x8028_1e3c, 5) => (
            0xa4c5_94c3_0d9a_63de,
            shared::inspect_branch_19::<31, 16, 28, 25, 140, 0, 0x8028_1da8>,
        ),
        (0x8028_1e44, 3) => (
            0x59d6_e934_c540_313c,
            shared::inspect_branch_16::<25, 140, 28, 0, 0x8028_1da8>,
        ),
        (0x8028_1e50, 3) => (
            0x2a88_b100_22bb_ecc1,
            shared::setup_call::<1, 80, 3, 29, 11, 0x802d_cdb8>,
        ),
        (0x8028_1e5c, 4) => (0x80c8_f543_e281_6d7a, finish::<80>),
        // reset_delta
        (0x8028_1e70, 5) => (0xc8fe_5a0b_4fee_6b2a, enter::<32, 0x802d_cd74>),
        (0x8028_1e84, 4) => (
            0x886f_e1f9_3cf2_8c87,
            voice::calc_2::<27, 3, 29, 31, 0x8028_1ecc>,
        ),
        (0x8028_1e94, 3) => (0x6f7e_4db2_88c7_ab0e, voice::reset_delta),
        (0x8028_1ea0, 3) => (
            0xabb7_df65_f8cf_490d,
            shared::inspect_branch_7::<30, 12, 3, 0x8028_1eb0>,
        ),
        (0x8028_1eb0, 5) => (
            0x160a_eea4_0b57_1ec3,
            shared::inspect_branch_19::<30, 16, 28, 27, 140, 0, 0x8028_1ea0>,
        ),
        (0x8028_1eb8, 3) => (
            0x40c6_5139_4623_bcf6,
            shared::inspect_branch_16::<27, 140, 28, 0, 0x8028_1ea0>,
        ),
        (0x8028_1ec4, 5) => (
            0x1bc0_047e_d659_94b4,
            shared::inspect_branch_19::<31, 4, 29, 27, 144, 0, 0x8028_1e94>,
        ),
        (0x8028_1ecc, 3) => (
            0xf529_3807_f28c_acb9,
            shared::inspect_branch_16::<27, 144, 29, 0, 0x8028_1e94>,
        ),
        (0x8028_1ed8, 2) => (0x940e_f327_26e7_ca15, leave::<32, 0x802d_cdc0>),
        (0x8028_1ee0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // calc_mix_param
        (0x8028_21e0, 32) => (0x0b22_2658_64c3_30c2, voice::calc_mix_param::<false>),
        (0x8028_21e8, 32) => (0x1f2c_d44d_97a0_8eff, voice::calc_mix_param::<true>),
        (0x8028_2260, 19) => (0xfb97_897a_7b58_830d, voice::calc_mix_param_2::<false>),
        (0x8028_2268, 17) => (0x3b3f_c52f_5785_da41, voice::calc_mix_param_2::<true>),
        (0x8028_22ac, 9) => (0xcf5f_8a40_0053_3533, voice::calc_mix_param_3),
        (0x8028_22b0, 8) => (0x93d5_765c_793c_885c, voice::calc_mix_param_4),
        (0x8028_22d4, 5) => (0x5e04_50a8_b636_4ca7, voice::calc_mix_param_5),
        (0x8028_22ec, 3) => (
            0xb083_24a1_cbd3_1354,
            shared::setup_branch_2::<0x4574, 3, 0, 0x8028_22fc>,
        ),
        (0x8028_22fc, 5) => (
            0x8498_a73e_9c8a_6d09,
            voice::calc_mix_param_6::<3, 4, 31, 0x8028_2314>,
        ),
        (0x8028_2314, 3) => (
            0xa372_8833_42fc_ce11,
            shared::setup_branch_2::<0x4574, 4, 1, 0x8028_2324>,
        ),
        (0x8028_2324, 5) => (0x2230_90a7_c7c6_556e, voice::calc_mix_param_7),
        (0x8028_233c, 3) => (
            0xd116_9423_6597_f39e,
            shared::setup_branch_2::<0x4574, 5, 0, 0x8028_234c>,
        ),
        (0x8028_234c, 5) => (
            0x9ea3_e8df_d779_8123,
            voice::calc_mix_param_6::<5, 6, 29, 0x8028_2364>,
        ),
        (0x8028_2364, 3) => (
            0xe4dd_d022_6393_436b,
            shared::setup_branch_2::<0x4574, 6, 1, 0x8028_2374>,
        ),
        (0x8028_2374, 8) => (0xfa2c_178a_a483_e9c1, voice::calc_mix_param_8),
        (0x8028_23a0, 5) => (0xd57e_d173_96f6_a278, voice::calc_mix_param_9),
        (0x8028_23c0, 5) => (0x987e_4573_392d_7aad, voice::calc_mix_param_10),
        (0x8028_23e0, 5) => (0x4619_5481_3d72_7746, voice::calc_mix_param_11),
        (0x8028_2400, 8) => (0xb90b_dc8b_a436_e9a5, voice::calc_mix_param_12),
        (0x8028_2420, 6) => (0x6ae1_0041_9e35_ccf8, voice::calc_mix_param_13),
        (0x8028_2438, 2) => (
            0xd7c5_329c_a615_abc2,
            shared::store_next::<1, 40, 7, 0x8028_24d4>,
        ),
        (0x8028_24d4, 3) => (0x6a97_e2b0_f5d1_2e6e, voice::calc_mix_param_14),
        (0x8028_24e0, 3) => (
            0x6f50_44cc_6a51_4aa1,
            shared::inspect_branch_22::<3, 244, 0x8028_256c>,
        ),
        (0x8028_256c, 3) => (0x6c44_a256_16c7_261d, voice::calc_mix_param_15),
        (0x8028_2578, 2) => (
            0xf5e8_b146_31ff_0017,
            shared::test_branch_16::<4, 0x8028_2584>,
        ),
        (0x8028_2580, 3) => (0x87af_5f84_88b9_8e92, voice::calc_mix_param_16),
        (0x8028_2584, 2) => (
            0x900a_d24b_b78c_8934,
            shared::test_branch_24::<4, 0x8028_2590>,
        ),
        (0x8028_258c, 2) => (0xac2c_9d90_4b39_a0f6, voice::calc_mix_param_17),
        (0x8028_2598, 2) => (0x5380_1ad7_d7d1_c2ac, voice::calc_mix_param_18),
        (0x8028_25d8, 14) => (0x7dd6_fd07_ef04_bba8, voice::calc_mix_param_19),
        (0x8028_2610, 5) => (0xccf8_4a80_8409_e200, voice::calc_mix_param_20),
        (0x8028_2624, 4) => (0xb0fb_220c_17cb_940b, voice::calc_mix_param_21),
        (0x8028_2634, 6) => (0x8603_181d_40d0_d4ed, voice::calc_mix_param_22),
        (0x8028_264c, 3) => (0xecb3_d438_42c4_02a5, voice::calc_mix_param_23),
        (0x8028_2658, 5) => (0xe827_ebaa_9c79_0ffb, voice::calc_mix_param_24),
        (0x8028_2670, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x8028_2694>),
        (0x8028_2694, 16) => (0xc2a3_dafc_6b8a_7395, voice::calc_mix_param_25),
        (0x8028_27c0, 15) => (0x792c_46bc_4c75_d575, voice::calc_mix_param_26),
        (0x8028_2800, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2838>,
        ),
        (0x8028_2808, 3) => (0x28fc_8bdd_1ad6_26e6, shared::setup_call_2::<0x4548, 23>),
        (0x8028_2814, 2) => (
            0x6124_da23_fb2e_7796,
            voice::calc_mix_param_27::<0x8028_282c>,
        ),
        (0x8028_281c, 3) => (0x28fc_9fdd_1ad6_48e2, shared::setup_call_2::<0x4548, 23>),
        (0x8028_2834, 5) => (0x0b3d_0780_d34d_50f2, voice::calc_mix_param_28),
        (0x8028_2838, 4) => (0x8947_f2f0_ef47_6b1c, voice::calc_mix_param_29),
        (0x8028_284c, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2884>,
        ),
        (0x8028_2854, 3) => (0xffe2_f912_ac13_a415, shared::setup_call_2::<0x4548, 22>),
        (0x8028_2860, 2) => (
            0x6124_da23_fb2e_7796,
            voice::calc_mix_param_27::<0x8028_2878>,
        ),
        (0x8028_2868, 3) => (0xffe3_1d12_ac13_e141, shared::setup_call_2::<0x4548, 22>),
        (0x8028_2880, 6) => (0x1b37_02ec_bd71_4c0c, voice::calc_mix_param_30),
        (0x8028_2884, 5) => (0x317a_dd46_0c03_e7aa, shared::store_branch_9::<28, 2>),
        (0x8028_289c, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_28d4>,
        ),
        (0x8028_28d4, 4) => (0x239b_f084_b999_4815, shared::store_branch_10::<4, 21>),
        (0x8028_28e8, 2) => (
            0xb271_2991_9182_8799,
            shared::setup_next_2::<0, 0x8028_2920>,
        ),
        _ => return None,
    })
}
