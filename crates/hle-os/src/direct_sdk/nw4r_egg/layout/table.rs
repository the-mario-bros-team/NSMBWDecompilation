//! E1 layout block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // sinit_ef_resource_cpp
        (0x8029_5780, 8) => (0xff6f_b9cd_8114_d766, layout::sinit_ef_resource_cpp),
        (0x8029_57a0, 4) => (0xe4c3_e6d9_17ab_ebb6, layout::sinit_ef_resource_cpp_2),
        (0x8029_57b0, 8) => (0x105f_766b_36fc_b4c2, shared::store_return_7::<12, 28>),
        // ct
        (0x8029_6750, 4) => (0x1410_f730_3d2f_8c2f, shared::store_return_5),
        // as
        (0x8029_6760, 5) => (0xd10e_ba14_069b_8ecb, layout::convert),
        // ct
        (0x8029_6dc0, 3) => (0xddab_fbe8_0033_e302, shared::store_return_6),
        // store_seven_table_ptrs_80297290
        (0x8029_7290, 22) => (0x2978_e251_68de_5988, layout::store_seven_table_ptrs),
        // write_float_matrices_8029d230
        (0x8029_d230, 32) => (0x6f46_840f_4563_0740, layout::write_float_matrices),
        (0x8029_d2b0, 2) => (0xc026_3c26_5bc5_080e, shared::store_return_4::<44, 0>),
        // lyt_init
        (0x802a_b4f0, 5) => (0x3844_b429_e69c_1ac8, layout::lyt_init),
        (0x802a_b504, 16) => (0x7e4c_b362_239e_728e, layout::lyt_init_2),
        // dt
        (0x802a_b680, 5) => (0x627a_c607_3a46_5990, enter::<48, 0x802d_cd74>),
        (0x802a_b694, 4) => (0x5c76_9ca4_82e6_55c3, shared::test_branch_26::<0x802a_b7a0>),
        (0x802a_b6a4, 6) => (0x59dc_85c4_2c8e_4754, layout::destroy),
        (0x802a_b6bc, 6) => (0xf576_4555_ee0e_1da6, layout::destroy_2),
        (0x802a_b6d4, 4) => (0xc811_ad82_7ed8_c48d, layout::destroy_3),
        (0x802a_b6e4, 2) => (
            0x1dca_8a16_d89f_44f1,
            shared::test_branch::<29, 0x802a_b710>,
        ),
        (0x802a_b6ec, 6) => (0xe332_3568_e273_06c7, shared::inspect_call_10),
        (0x802a_b704, 3) => (
            0x285b_cd17_aa4c_4371,
            shared::inspect_call_11::<0x48b8, 29, 0x801d_5550>,
        ),
        (0x802a_b710, 2) => (
            0x72d5_42e7_515e_c9bd,
            shared::test_branch_4::<31, 30, 0x802a_b6bc>,
        ),
        (0x802a_b718, 6) => (0x52f0_99c7_c6b0_1d27, layout::destroy_4),
        (0x802a_b730, 3) => (0x6b18_fa91_2913_7c47, layout::destroy_5),
        (0x802a_b770, 2) => (0x526c_a6c5_d7f9_7de3, layout::destroy_6),
        (0x802a_b778, 2) => (
            0x2195_8ac6_debe_b9b0,
            shared::setup_call_14::<4, 0x8022_9030>,
        ),
        (0x802a_b780, 2) => (0x87d2_4744_b259_07b7, layout::destroy_7),
        (0x802a_b788, 2) => (
            0x2195_7ac6_debe_9e80,
            shared::setup_call_14::<4, 0x8022_9030>,
        ),
        (0x802a_b790, 2) => (
            0xcff7_08c8_c862_824e,
            shared::test_branch_18::<28, 0x802a_b7a0>,
        ),
        (0x802a_b7a0, 3) => (
            0x12ae_a4d2_5764_66ae,
            shared::setup_call::<1, 48, 3, 27, 11, 0x802d_cdc0>,
        ),
        (0x802a_b7ac, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // find_descendant_pane_802ab8f0
        (0x802a_b8f0, 12) => (0xb265_d0e0_01ce_e650, layout::find_descendant_pane),
        (0x802a_b920, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x802a_b930>),
        (0x802a_b928, 2) => (
            0x5441_260b_d1aa_2930,
            shared::setup_next_6::<3, 30, 0x802a_b978>,
        ),
        (0x802a_b930, 2) => (
            0x1dca_6216_d89f_00f9,
            shared::test_branch::<29, 0x802a_b974>,
        ),
        (0x802a_b938, 2) => (
            0x0e44_178f_4ea9_af1c,
            shared::inspect_next_3::<30, 20, 30, 31, 0x802a_b96c>,
        ),
        (0x802a_b940, 7) => (0x873c_8630_4c17_4888, layout::find_descendant_pane_2),
        (0x802a_b95c, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x802a_b968>),
        (0x802a_b968, 3) => (
            0x2a3c_c285_ebf2_b1fb,
            shared::inspect_branch_24::<31, 30, 0x802a_b940>,
        ),
        (0x802a_b96c, 2) => (
            0x72d5_2ae7_515e_a0f5,
            shared::test_branch_4::<31, 30, 0x802a_b940>,
        ),
        (0x802a_b974, 9) => (0x70f4_6f1f_cd04_31a2, layout::find_descendant_pane_3),
        (0x802a_b978, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        // recompute_pane_matrices_802aba60
        (0x802a_ba60, 7) => (
            0x96dd_5fc4_467a_d61c,
            shared::store_call_15::<224, 228, 208, 0x802d_cd74>,
        ),
        (0x802a_ba7c, 5) => (0xc948_7a6a_3aae_ae4e, layout::recompute_pane_matrices),
        (0x802a_ba90, 3) => (0xa4e5_62e2_0643_cbfe, layout::recompute_pane_matrices_2),
        (0x802a_ba9c, 7) => (0x9f93_57d0_e86b_bda4, layout::recompute_pane_matrices_3),
        (0x802a_bab8, 2) => (0x2594_d9ab_5f71_ce90, layout::recompute_pane_matrices_4),
        (0x802a_bac0, 13) => (0x842f_b4b5_7e6e_662f, layout::recompute_pane_matrices_5),
        (0x802a_bae0, 5) => (0x8f55_a386_9717_062d, layout::recompute_pane_matrices_6),
        (0x802a_baf4, 6) => (0xf35f_b0b5_4a1e_4a2d, layout::recompute_pane_matrices_7),
        (0x802a_bb0c, 4) => (
            0x298c_ba1c_a68f_94df,
            layout::recompute_pane_matrices_8::<1, 16, 1, 64, 112>,
        ),
        (0x802a_bb1c, 6) => (0xacc4_62f0_0a1d_19e2, layout::recompute_pane_matrices_9),
        (0x802a_bb34, 4) => (
            0x300d_5a90_ec64_04d7,
            layout::recompute_pane_matrices_8::<1, 16, 1, 112, 64>,
        ),
        (0x802a_bb44, 6) => (0xe905_7fb8_8c6c_a273, layout::recompute_pane_matrices_10),
        (0x802a_bb5c, 4) => (
            0x2997_aa1c_a699_8134,
            layout::recompute_pane_matrices_8::<1, 16, 1, 64, 112>,
        ),
        (0x802a_bb6c, 6) => (0xa1ac_54c1_a724_9d95, layout::recompute_pane_matrices_11),
        (0x802a_bb84, 3) => (
            0xabb7_cf65_f8cf_2ddd,
            shared::inspect_branch_7::<30, 12, 3, 0x802a_bba4>,
        ),
        (0x802a_bb90, 4) => (
            0x92e2_a0bb_5341_06fa,
            layout::recompute_pane_matrices_8::<3, 132, 30, 84, 132>,
        ),
        (0x802a_bc24, 3) => (0x16a4_c049_c9e2_41b9, layout::recompute_pane_matrices_12),
        (0x802a_bc30, 3) => (
            0x59a8_0d11_c80a_aa08,
            shared::inspect_branch_7::<30, 12, 0, 0x802a_bc74>,
        ),
        (0x802a_bc3c, 14) => (0xf729_34a0_c55b_ab42, layout::recompute_pane_matrices_13),
        (0x802a_bc74, 12) => (0x6e94_32b1_df94_a0e0, layout::recompute_pane_matrices_14),
        (0x802a_bc7c, 10) => (0x6614_7193_8f3c_0e8f, layout::recompute_pane_matrices_15),
        (0x802a_bc8c, 6) => (0x5498_58ec_99f5_6322, layout::recompute_pane_matrices_16),
        (0x802a_bca4, 3) => (0xdeda_dc53_874a_3c09, layout::recompute_pane_matrices_17),
        (0x802a_bcb0, 3) => (
            0x9c8d_3ec2_c4eb_c6e2,
            shared::test_branch_23::<28, 0x802a_bcf4>,
        ),
        (0x802a_bcb4, 2) => (
            0x49f8_fdc0_80e5_134e,
            shared::test_branch::<28, 0x802a_bcf4>,
        ),
        (0x802a_bcbc, 16) => (0xf19f_35a2_f38e_9d69, layout::recompute_pane_matrices_18),
        (0x802a_bcf4, 2) => (
            0x658c_e5f8_a8c0_022c,
            shared::inspect_next_4::<30, 20, 29, 30, 0x802a_bd18>,
        ),
        (0x802a_bcfc, 6) => (
            0x2123_bfa4_dbf8_d527,
            layout::recompute_pane_matrices_19::<29, 16, 31>,
        ),
        (0x802a_bd14, 3) => (
            0xd76a_2941_4bf0_d2fb,
            shared::inspect_branch_24::<29, 30, 0x802a_bcfc>,
        ),
        (0x802a_bd18, 2) => (
            0x3162_b6aa_57d9_e53b,
            shared::test_branch_4::<29, 30, 0x802a_bcfc>,
        ),
        (0x802a_bd20, 2) => (
            0x49f8_d5c0_80e4_cf56,
            shared::test_branch::<28, 0x802a_bd38>,
        ),
        (0x802a_bd28, 8) => (0x254a_1147_54c9_621c, layout::recompute_pane_matrices_20),
        (0x802a_bd38, 4) => (
            0x3238_4f40_ec12_f1f9,
            shared::setup_call_21::<208, 0x802d_cdc0>,
        ),
        (0x802a_bd3c, 3) => (0x0ea2_d40a_b7dd_a353, layout::recompute_pane_matrices_21),
        (0x802a_bd48, 4) => (0xc392_20ff_0206_7bda, finish::<224>),
        // update_window_and_children_802abd60
        (0x802a_bd60, 11) => (0x0fbc_9669_8fdc_fd56, layout::update_window_and_children),
        (0x802a_bd8c, 4) => (0x01e5_f567_a566_3652, shared::inspect_call_4::<24>),
        (0x802a_bd9c, 2) => (
            0x0e44_078f_4ea9_93ec,
            shared::inspect_next_3::<30, 20, 30, 31, 0x802a_bdc0>,
        ),
        (0x802a_bda4, 6) => (
            0xdd1a_1465_3599_e9e7,
            layout::recompute_pane_matrices_19::<31, 20, 29>,
        ),
        (0x802a_bdbc, 3) => (
            0x2a3c_d285_ebf2_cd2b,
            shared::inspect_branch_24::<31, 30, 0x802a_bda4>,
        ),
        (0x802a_bdc0, 2) => (
            0x72d4_fae7_515e_4f65,
            shared::test_branch_4::<31, 30, 0x802a_bda4>,
        ),
        (0x802a_bdc8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // draw_pane_and_children_802abe00
        (0x802a_be00, 12) => (0xcb94_86c9_0225_9df4, layout::draw_pane_and_children),
        (0x802a_be30, 3) => (
            0xa81a_f475_0606_abb2,
            shared::inspect_branch_25::<187, 0x802a_be44>,
        ),
        (0x802a_be3c, 2) => (0x821d_2cb3_4c38_06a6, layout::draw_pane_and_children_2),
        (0x802a_be44, 2) => (
            0x0e44_078f_4ea9_93ec,
            shared::inspect_next_3::<30, 20, 30, 31, 0x802a_be68>,
        ),
        (0x802a_be4c, 6) => (
            0x170d_b9fb_0c75_eedf,
            layout::recompute_pane_matrices_19::<31, 28, 29>,
        ),
        (0x802a_be64, 3) => (
            0x2a3c_d285_ebf2_cd2b,
            shared::inspect_branch_24::<31, 30, 0x802a_be4c>,
        ),
        (0x802a_be68, 2) => (
            0x72d4_fae7_515e_4f65,
            shared::test_branch_4::<31, 30, 0x802a_be4c>,
        ),
        (0x802a_be70, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // clear_global_sda_48c0_b236_802ac540
        (0x802a_c540, 3) => (0x2e9c_c141_ac90_6aaf, shared::store_return::<0x48c0>),
        // ct
        (0x802a_cb40, 14) => (0xb304_ef24_99a2_1c64, layout::construct),
        // color_ctor_802ad910
        (0x802a_d910, 3) => (0x539c_d30f_5522_f660, layout::color_ctor),
        // set_global_sda_48b0_b236_802ade90
        (0x802a_de90, 3) => (
            0x1047_1726_ffd6_327b,
            shared::store_return_3::<0x48c0, 0x48b0>,
        ),
        // set_global_sda_48a8_b236_802af6e0
        (0x802a_f6e0, 3) => (
            0x7613_aff5_86f6_2943,
            shared::store_return_3::<0x48c0, 0x48a8>,
        ),
        _ => return None,
    })
}
