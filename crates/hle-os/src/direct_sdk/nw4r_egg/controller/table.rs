//! E1 controller block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // update_pad_state_802bcde0
        (0x802b_d014, 6) => (0xf44d_0961_7e17_ea6f, controller::update_pad_state),
        (0x802b_d02c, 4) => (0x8430_9c4c_d83e_1795, controller::update_pad_state_2),
        (0x802b_d03c, 3) => (
            0x14e1_06a0_fcc0_68e0,
            shared::inspect_branch_2::<31, 0xb3c, 0x802b_d0b8>,
        ),
        (0x802b_d0b8, 3) => (
            0x9053_c9da_a416_d551,
            shared::inspect_branch_7::<31, 0xb48, 3, 0x802b_d0c8>,
        ),
        (0x802b_d0c8, 4) => (0xdb2a_5d08_b141_fddf, controller::update_pad_state_3),
        (0x802b_d0dc, 2) => (
            0x1dca_4616_d89e_d165,
            shared::test_branch::<29, 0x802b_d144>,
        ),
        (0x802b_d0e4, 23) => (0xc927_ec19_c7e2_80bd, controller::update_pad_state_4),
        (0x802b_d144, 2) => (
            0x1dca_6e16_d89f_155d,
            shared::test_branch::<29, 0x802b_d194>,
        ),
        (0x802b_d14c, 3) => (
            0x4d04_a74c_7de0_6f24,
            shared::setup_call_9::<1, 16, 4, 31, 0x802b_c8c0>,
        ),
        (0x802b_d158, 14) => (0x6c8f_a1db_7f9a_5fb8, controller::update_pad_state_5),
        (0x802b_d194, 2) => (
            0x1dca_8616_d89f_3e25,
            shared::test_branch::<29, 0x802b_d1bc>,
        ),
        (0x802b_d19c, 5) => (0xc7b4_21ae_ed95_4b34, controller::update_pad_state_6),
        (0x802b_d1b0, 3) => (0x84ca_c02c_b0f1_f274, controller::update_pad_state_7),
        (0x802b_d1c4, 7) => (0x6ce6_5e59_e9db_58fe, pop::<96, 29>),
        // end_frame
        (0x802b_d1e0, 17) => (0x0db3_c269_46e4_edd0, controller::end_frame),
        (0x802b_d1f8, 11) => (0x6928_4bff_2a5c_d9fd, controller::end_frame_2),
        (0x802b_d224, 9) => (0x1ce5_c9ea_9b38_7ea6, controller::end_frame_3),
        // create_instance
        (0x802b_d310, 6) => (0x92fb_7d40_c0f7_f6e4, controller::create_instance),
        (0x802b_d328, 2) => (0x154d_adf6_9893_8e0c, controller::create_instance_2),
        (0x802b_d330, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x802b_d33c>),
        (0x802b_d33c, 7) => (0x5faf_70f2_8300_8832, controller::create_instance_3),
        // get_nth_controller
        (0x802b_d370, 10) => (0xca32_8d7d_9e0a_2794, controller::get_nth_controller),
        (0x802b_d398, 3) => (
            0xaf2a_cbb0_01ae_3114,
            shared::inspect_branch_10::<3, 24, 4, 0, 0x802b_d3a8>,
        ),
        (0x802b_d3a4, 3) => (
            0x0d88_1c2c_147c_3bab,
            shared::test_branch_10::<5, 0x802b_d3c0>,
        ),
        (0x802b_d3c0, 9) => (0x4cab_429b_4951_80ca, controller::get_nth_controller_2),
        // controller_alloc_802bd400
        (0x802b_d400, 6) => (0x2705_0c47_14af_fe25, controller::controller_alloc),
        // ct
        (0x802b_d4a0, 5) => (0x4e6c_a407_2e25_1b74, enter::<48, 0x802d_cd74>),
        (0x802b_d4b4, 5) => (0xea86_151b_04d9_9691, controller::construct),
        (0x802b_d4c8, 26) => (0x2e34_da14_3b92_e530, controller::construct_2),
        (0x802b_d530, 5) => (0x804e_b342_047c_c681, controller::construct_3),
        (0x802b_d544, 6) => (0x5802_ec88_be19_30f2, controller::construct_4),
        (0x802b_d55c, 3) => (
            0x2e75_21a6_6d16_8054,
            shared::test_branch_3::<3, 0, 3, 0x802b_d578>,
        ),
        (0x802b_d568, 3) => (
            0x412d_429e_fbf0_335d,
            shared::setup_call_26::<28, 0x802b_8a70>,
        ),
        (0x802b_d574, 7) => (0x4993_f8b8_9be6_d9a3, controller::construct_5),
        (0x802b_d590, 3) => (0x6fad_8bc3_3259_1390, controller::construct_6),
        (0x802b_d59c, 5) => (0xbea9_6987_6b22_8d0b, controller::construct_7::<8>),
        (0x802b_d5b0, 5) => (0x774c_a39d_2eab_b6ff, controller::construct_7::<12>),
        (0x802b_d5c8, 6) => (0x4daa_f303_5838_5aa8, controller::construct_8),
        (0x802b_d5d4, 3) => (0xdec0_e62f_e5cb_40bc, controller::construct_9),
        (0x802b_d5e0, 4) => (0x01d8_eb6a_2cd7_0b1c, controller::construct_10),
        (0x802b_d5f0, 7) => (0xfd1f_38e6_694d_aa77, controller::construct_11::<20>),
        (0x802b_d60c, 5) => (0xa529_560c_73a0_7816, controller::construct_12),
        (0x802b_d614, 3) => (
            0xa2d0_fa1e_ccf8_59a6,
            shared::inspect_branch_26::<0x4808, 0, 0x802b_d670>,
        ),
        (0x802b_d670, 3) => (
            0xb8ae_f6ca_7530_fc57,
            controller::construct_13::<29, 3, 0x802b_d68c>,
        ),
        (0x802b_d67c, 3) => (
            0xcdb5_0f0e_83a1_9983,
            shared::inspect_branch_10::<31, 24, 29, 0, 0x802b_d68c>,
        ),
        (0x802b_d688, 3) => (
            0x5910_c8fb_9053_8a09,
            shared::test_branch_10::<3, 0x802b_d6a8>,
        ),
        (0x802b_d6a8, 3) => (0x093c_7dd7_3360_4076, controller::construct_14),
        (0x802b_d6b4, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x802b_d6c0>),
        (0x802b_d6c0, 5) => (0x9f7c_fdb2_b0b1_439d, controller::construct_15),
        (0x802b_d6d4, 7) => (0x5ef3_89f2_31b9_f36b, controller::construct_11::<0xe24>),
        (0x802b_d6f0, 7) => (0x4f62_7f03_6785_7be9, controller::construct_16),
        (0x802b_d700, 3) => (
            0x3fb7_e865_393e_efb5,
            controller::construct_13::<27, 3, 0x802b_d71c>,
        ),
        (0x802b_d70c, 3) => (
            0x171e_f451_5697_35a5,
            shared::inspect_branch_10::<31, 24, 27, 0, 0x802b_d71c>,
        ),
        (0x802b_d718, 3) => (
            0x5910_c8fb_9053_8a09,
            shared::test_branch_10::<3, 0x802b_d738>,
        ),
        (0x802b_d738, 7) => (0x6b6d_daff_ed1b_ed0d, controller::construct_17),
        (0x802b_d754, 3) => (
            0xd623_f961_6ffa_bb1f,
            shared::inspect_branch_10::<31, 0xe28, 27, 0, 0x802b_d764>,
        ),
        (0x802b_d760, 3) => (
            0x5910_c8fb_9053_8a09,
            shared::test_branch_10::<3, 0x802b_d780>,
        ),
        (0x802b_d780, 7) => (0x6ec7_2b95_9c24_337e, controller::construct_18),
        (0x802b_d79c, 5) => (
            0xd428_931d_e15d_0263,
            shared::store_call_16::<31, 0xe20, 1, 48, 3, 31, 11, 0x802d_cdc0>,
        ),
        (0x802b_d7b0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // begin_frame
        (0x802b_d8c0, 10) => (0xb6e0_e005_f17c_786e, controller::begin_frame),
        (0x802b_d8e8, 3) => (
            0xe536_6ae0_6edb_565e,
            controller::construct_13::<30, 0, 0x802b_d900>,
        ),
        (0x802b_d8f4, 2) => (
            0xa69a_e94b_f066_d327,
            shared::test_branch_2::<30, 3, 0x802b_d900>,
        ),
        (0x802b_d8fc, 3) => (
            0x005c_e121_051d_9908,
            shared::test_branch_10::<0, 0x802b_d91c>,
        ),
        (0x802b_d91c, 7) => (0xa346_8aae_ab02_b9aa, controller::begin_frame_2),
        (0x802b_d938, 5) => (
            0x60e5_64fb_fce6_94be,
            shared::inspect_branch_19::<31, 4, 30, 29, 24, 3, 0x802b_d8e8>,
        ),
        (0x802b_d940, 3) => (
            0xb24c_e5a8_4bbe_d856,
            shared::inspect_branch_16::<29, 24, 30, 3, 0x802b_d8e8>,
        ),
        (0x802b_d94c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // end_frame
        (0x802b_d970, 11) => (0xbb7f_b972_08cd_1a92, controller::end_frame_4),
        (0x802b_d99c, 3) => (
            0x7bf2_0f42_053f_fc45,
            controller::construct_13::<31, 0, 0x802b_d9b4>,
        ),
        (0x802b_d9a8, 2) => (
            0xca99_e41a_74cd_013c,
            shared::test_branch_2::<31, 3, 0x802b_d9b4>,
        ),
        (0x802b_d9b0, 3) => (
            0x005c_e121_051d_9908,
            shared::test_branch_10::<0, 0x802b_d9d0>,
        ),
        (0x802b_d9d0, 6) => (0xd544_e929_0970_5463, controller::end_frame_5),
        (0x802b_d9e8, 3) => (
            0x814c_01f4_8d23_d014,
            shared::setup_call::<1, 8, 3, 31, 4, 0x801e_0f40>,
        ),
        (0x802b_d9f4, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802b_da04>),
        (0x802b_d9fc, 2) => (
            0x4d14_fcf2_d7b1_a631,
            shared::inspect_next_2::<1, 8, 28, 0x802b_da10>,
        ),
        (0x802b_da04, 2) => (0x66ef_4653_5b91_6d01, controller::end_frame_6),
        (0x802b_da0c, 4) => (0xc338_2148_c74f_b5ae, controller::end_frame_7),
        (0x802b_da10, 3) => (
            0x2aec_3b76_b1d9_27de,
            shared::inspect_branch_7::<30, 0xe20, 0, 0x802b_dac8>,
        ),
        (0x802b_dac8, 3) => (
            0x2641_7c8c_3fba_50d9,
            controller::construct_13::<31, 3, 0x802b_dae4>,
        ),
        (0x802b_dad4, 3) => (
            0x2582_84bf_dc35_6a8c,
            shared::inspect_branch_10::<30, 0xe28, 31, 0, 0x802b_dae4>,
        ),
        (0x802b_dae0, 3) => (
            0x5910_c8fb_9053_8a09,
            shared::test_branch_10::<3, 0x802b_db00>,
        ),
        (0x802b_db00, 7) => (0x8d11_fe2d_c652_6615, controller::end_frame_8),
        (0x802b_db10, 3) => (
            0x4a15_3a07_2f6d_243d,
            shared::inspect_branch_16::<30, 24, 31, 3, 0x802b_d99c>,
        ),
        (0x802b_db1c, 8) => (0xc299_8ff8_0d74_9b7a, pop::<48, 28>),
        // init
        (0x802b_db40, 9) => (0xa4f3_3779_8148_a615, controller::init),
        // ct
        (0x802b_dd00, 13) => (0xd677_283d_26f7_25cf, controller::construct_19),
        (0x802b_dd34, 3) => (0x4cae_47ba_6a68_9542, controller::construct_20),
        (0x802b_dd40, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // create_unit
        (0x802b_dd60, 5) => (0x4ea6_6c07_2e56_3493, enter::<48, 0x802d_cd6c>),
        (0x802b_dd74, 8) => (0xcee6_0768_092f_bdd8, controller::create_unit),
        (0x802b_dd94, 2) => (0xb557_065a_59e3_e658, shared::setup_call_12::<0x802b_9210>),
        (0x802b_dd9c, 3) => (
            0xf1c7_bb99_cb1f_d2db,
            shared::test_branch_3::<3, 29, 3, 0x802b_ddb4>,
        ),
        (0x802b_dda8, 3) => (0x39c4_451d_290e_f799, controller::create_unit_2),
        (0x802b_ddb4, 3) => (
            0xc443_dcb8_89bd_1878,
            shared::setup_call_9::<25, 16, 4, 29, 0x8022_8df0>,
        ),
        (0x802b_ddc0, 4) => (0x7a1a_7e7a_f2e2_7ff4, controller::create_unit_3),
        (0x802b_ddc4, 3) => (0xde34_5bdd_acd0_3ea4, controller::create_unit_4),
        (0x802b_ddd0, 3) => (
            0xa882_fbfc_d7a7_bbb8,
            shared::store_call_12::<25, 28, 27, 1, 48, 11, 0x802d_cdb8>,
        ),
        (0x802b_dddc, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // calc
        (0x802b_de60, 16) => (0x9ee6_18d6_c112_f54c, controller::calc),
        (0x802b_df30, 13) => (0xf78c_674d_0e13_8ea6, controller::calc_2),
        // construct_and_set_vtable_802be3d0
        (0x802b_e3d0, 7) => (0xc8c6_ff84_101f_34c0, controller::construct_and_set_vtable),
        (0x802b_e3ec, 11) => (
            0x5bb6_6fa3_4476_1905,
            controller::construct_and_set_vtable_2,
        ),
        // make_identity
        (0x802b_e540, 16) => (0xdd27_a0f3_dc36_e0ba, controller::make_identity),
        // ct
        (0x802b_e580, 17) => (0xd620_08ab_c33c_1c66, controller::construct_21),
        // store_matrix_constants_802be5e0
        (0x802b_e5e0, 18) => (0x1031_d9c6_22a9_76cf, controller::store_matrix_constants),
        (0x802b_e628, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // store_float_rows_802be740
        (0x802b_e740, 30) => (0xd045_d5da_cdbc_04a4, controller::store_float_rows),
        // set_global_sda_47e0_c236_802bf050
        (0x802b_f050, 3) => (0xa171_7f16_4fc2_0ada, controller::set_global_sda_47e0_c236),
        _ => return None,
    })
}
