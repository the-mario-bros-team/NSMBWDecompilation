//! E1 heap block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // become_current_heap
        (0x802b_9170, 10) => (0x70d9_d457_e833_da87, heap::become_current_heap),
        (0x802b_9198, 4) => (0x5b1b_eaa0_754d_c320, heap::become_current_heap_2),
        (0x802b_91a8, 8) => (
            0xf5bc_f4c2_d6e3_c7d7,
            shared::inspect_return_9::<28, 24, 20, 36, 32, 30>,
        ),
        // become_current_heap_without_lock
        (0x802b_91d0, 9) => (
            0x8c07_825a_256f_37b6,
            heap::become_current_heap_without_lock,
        ),
        (0x802b_91f4, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        // nw
        (0x802b_9210, 3) => (0x1856_ecb8_efc6_24e1, heap::nw),
        (0x802b_9220, 2) => (0x13e3_44af_1c5e_06f5, shared::setup_return_3::<4>),
        (0x802b_9230, 2) => (
            0xe5ba_8110_058b_1401,
            shared::setup_next_2::<5, 0x802b_8cc0>,
        ),
        (0x802b_9240, 4) => (0x8384_c9b1_2d03_3a79, heap::nw_2),
        // nwa
        (0x802b_9250, 3) => (0x1857_acb8_efc7_6b21, heap::nw),
        (0x802b_9270, 4) => (0x8384_b9b1_2d03_1f49, heap::nw_2),
        // ct
        (0x802b_92a0, 6) => (0x613a_22a2_e477_f595, shared::store_call_2::<0x802b_8b80>),
        (0x802b_92b8, 9) => (0xfc61_d9eb_455c_da64, heap::construct),
        // create
        (0x802b_9360, 5) => (0xaf7c_eb0b_419f_81cb, enter::<32, 0x802d_cd74>),
        (0x802b_9374, 8) => (0xc897_af56_5c7a_8c0a, heap::create::<0x802b_93a0>),
        (0x802b_9394, 3) => (0x5d4c_d3c3_c7d9_433c, heap::create_2::<0x802b_93a8>),
        (0x802b_93a8, 3) => (0xacdd_eb91_ffbd_3be3, heap::create_3::<0x801d_4380>),
        (0x802b_93b4, 3) => (
            0x4020_07dd_ae0d_7dd0,
            shared::test_branch_3::<3, 28, 3, 0x802b_9408>,
        ),
        (0x802b_93c0, 2) => (0x42a7_aa4c_874e_e4ae, resume::<27, 0x802b_8f30>),
        (0x802b_93c8, 3) => (
            0x77d3_cc21_fd35_9f25,
            shared::test_branch_3::<27, 31, 3, 0x802b_93e4>,
        ),
        (0x802b_93d4, 3) => (
            0xf6e7_6429_7826_0aa7,
            shared::setup_call_5::<3, 27, 4, 28, 0x802b_92a0>,
        ),
        (0x802b_93e0, 7) => (0x1b78_cffd_6957_261f, heap::create_4),
        (0x802b_9408, 3) => (
            0x7878_2061_7258_2bba,
            shared::setup_call::<1, 32, 3, 30, 11, 0x802d_cdc0>,
        ),
        (0x802b_9414, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x802b_9430, 5) => (0xaf87_0b0b_41a8_0cb0, enter::<32, 0x802d_cd74>),
        (0x802b_9444, 6) => (0xa0c5_e4db_8802_8c31, heap::create_5),
        (0x802b_9460, 3) => (0x67aa_aea2_5243_3133, heap::create_6::<0x802b_9488>),
        (0x802b_9488, 7) => (0x404d_54f0_d23e_08fe, heap::create_7::<28, 27>),
        (0x802b_94a4, 3) => (
            0x7867_5651_c86c_4036,
            shared::test_branch_3::<3, 30, 3, 0x802b_94e0>,
        ),
        (0x802b_94b0, 3) => (
            0x71e7_4bd4_f80f_489d,
            shared::setup_call_5::<4, 27, 5, 29, 0x802b_9360>,
        ),
        (0x802b_94bc, 3) => (
            0xe62f_c03a_7020_1920,
            shared::test_branch_17::<3, 31, 0x802b_94e0>,
        ),
        (0x802b_94e0, 3) => (
            0x8032_928c_2222_0457,
            shared::setup_call::<1, 32, 3, 31, 11, 0x802d_cdc0>,
        ),
        (0x802b_94ec, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // expanded_heap_alloc_checked_802b9590
        (0x802b_9590, 12) => (0x3892_403b_4e22_bce9, heap::expanded_heap_alloc_checked),
        (0x802b_95dc, 4) => (0x2b86_df32_9af7_cf40, heap::expanded_heap_alloc_checked_2),
        (0x802b_95ec, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // forward_to_memfreetoexpheap_802b9610
        (0x802b_9610, 2) => (
            0xf0b3_a16e_4746_2320,
            shared::inspect_next_2::<3, 16, 3, 0x801d_4710>,
        ),
        // expanded_heap_resize_block_802b9620
        (0x802b_9620, 2) => (
            0xf091_b56e_4729_5eb6,
            shared::inspect_next_2::<3, 16, 3, 0x801d_4510>,
        ),
        // forward_to_sum_heap_free_size_802b9630
        (0x802b_9630, 2) => (
            0xf0b7_d76e_474a_67b9,
            shared::inspect_next_2::<3, 16, 3, 0x801d_47e0>,
        ),
        // update
        (0x802b_9640, 2) => (
            0xf0ba_c56e_474c_7efa,
            shared::inspect_next_2::<3, 16, 3, 0x801d_4860>,
        ),
        // set_alloc_mode
        (0x802b_9650, 2) => (
            0xf0bb_956e_474d_e06a,
            shared::inspect_next_2::<3, 16, 3, 0x801d_4940>,
        ),
        // expanded_heap_init_allocator_802b9710
        (0x802b_9710, 4) => (
            0x42e4_6f5f_7098_ab32,
            heap::expanded_heap_init_allocator::<0x801d_5560>,
        ),
        // ct
        (0x802b_9780, 6) => (0x611c_22a2_e45e_f806, shared::store_call_2::<0x802b_8b80>),
        (0x802b_9798, 9) => (0x2e3b_5cd6_9381_9f34, heap::construct_2),
        // create
        (0x802b_9840, 5) => (0xaf94_9b0b_41b3_8bbc, enter::<32, 0x802d_cd74>),
        (0x802b_9854, 8) => (0xc897_af56_5c7a_8c0a, heap::create::<0x802b_9880>),
        (0x802b_9874, 3) => (0x5d4c_d3c3_c7d9_433c, heap::create_2::<0x802b_9888>),
        (0x802b_9888, 3) => (0xad42_1792_0013_b702, heap::create_3::<0x801d_4b80>),
        (0x802b_9894, 3) => (
            0x4020_07dd_ae0d_7dd0,
            shared::test_branch_3::<3, 28, 3, 0x802b_98e8>,
        ),
        (0x802b_98a0, 2) => (0x427b_664c_8729_3637, resume::<27, 0x802b_8f30>),
        (0x802b_98a8, 4) => (0x429e_42a6_a479_7467, heap::create_8),
        (0x802b_98b8, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x802b_98c8>),
        (0x802b_98c0, 2) => (
            0x99e3_bc06_2f72_0f02,
            shared::setup_call_11::<4, 28, 0x802b_9780>,
        ),
        (0x802b_98c8, 6) => (0x3c06_4ecd_bd47_f03e, heap::create_9::<0x802b_98e8>),
        (0x802b_98e8, 3) => (
            0x7883_b461_7263_2ebb,
            shared::setup_call::<1, 32, 3, 30, 11, 0x802d_cdc0>,
        ),
        (0x802b_98f4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // forward_to_memallocfromfrmheapex_802b99a0
        (0x802b_99a0, 2) => (
            0xf0bb_456e_474d_587a,
            shared::inspect_next_2::<3, 16, 3, 0x801d_4c40>,
        ),
        // forward_window_to_sink_802b9a10
        (0x802b_9a10, 8) => (0x69ea_1ff6_0c46_57c0, heap::forward_window_to_sink),
        (0x802b_9a30, 3) => (0x45b5_6b79_5f3b_a795, heap::forward_window_to_sink_2),
        (0x802b_9a3c, 3) => (
            0x2307_a8d1_f95e_e81d,
            shared::inspect_branch_7::<30, 24, 3, 0x802b_9a68>,
        ),
        (0x802b_9a48, 6) => (0x8865_9d58_d5b2_6507, heap::forward_window_to_sink_3),
        (0x802b_9a60, 2) => (
            0x1ed0_dd22_76f9_2254,
            shared::setup_next_6::<3, 31, 0x802b_9a6c>,
        ),
        (0x802b_9a6c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // forward_to_801d5580_802b9a90
        (0x802b_9a90, 4) => (
            0x42d7_2f5f_708d_b416,
            heap::expanded_heap_init_allocator::<0x801d_5580>,
        ),
        // calc_heap_size
        (0x802b_9df0, 4) => (0x39a8_79f1_f227_cf47, heap::calc_heap_size),
        (0x802b_9e00, 5) => (0x5778_79ba_a5a0_33ab, heap::calc_heap_size_2),
        // ct
        (0x802b_9e70, 6) => (0x60f6_32a2_e43e_43f9, shared::store_call_2::<0x802b_8b80>),
        (0x802b_9e88, 9) => (0x30eb_ff4c_8035_3314, heap::construct_3),
        // create
        (0x802b_9f30, 5) => (0xafa5_8b0b_41c1_e3bf, enter::<32, 0x802d_cd74>),
        (0x802b_9f44, 8) => (0xc897_af56_5c7a_8c0a, heap::create::<0x802b_9f70>),
        (0x802b_9f64, 3) => (0x5d4c_d3c3_c7d9_433c, heap::create_2::<0x802b_9f78>),
        (0x802b_9f78, 4) => (0x5c33_61da_4449_88bb, heap::create_10),
        (0x802b_9f88, 3) => (
            0x4020_07dd_ae0d_7dd0,
            shared::test_branch_3::<3, 28, 3, 0x802b_9fdc>,
        ),
        (0x802b_9f94, 2) => (0x42d1_364c_8772_d7a6, resume::<27, 0x802b_8f30>),
        (0x802b_9f9c, 4) => (0x42c3_2ea6_a498_6ea8, heap::create_8),
        (0x802b_9fac, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x802b_9fbc>),
        (0x802b_9fb4, 2) => (
            0x99e3_b806_2f72_0836,
            shared::setup_call_11::<4, 28, 0x802b_9e70>,
        ),
        (0x802b_9fbc, 6) => (0x3c06_4ecd_bd47_f03e, heap::create_9::<0x802b_9fdc>),
        (0x802b_9fdc, 3) => (
            0x7833_f461_721e_142a,
            shared::setup_call::<1, 32, 3, 30, 11, 0x802d_cdc0>,
        ),
        (0x802b_9fe8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x802b_a000, 12) => (0x5020_0cec_b84c_5d28, heap::create_11),
        (0x802b_a034, 3) => (0x67aa_b2a2_5243_37ff, heap::create_6::<0x802b_a060>),
        (0x802b_a060, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x802b_a070>),
        (0x802b_a070, 7) => (0x52aa_09d4_7846_f5dd, heap::create_7::<29, 28>),
        (0x802b_a08c, 3) => (
            0x7867_5a51_c86c_4702,
            shared::test_branch_3::<3, 30, 3, 0x802b_a0c4>,
        ),
        (0x802b_a098, 2) => (
            0x99e3_a406_2f71_e63a,
            shared::setup_call_11::<4, 28, 0x802b_9f30>,
        ),
        (0x802b_a0a0, 3) => (
            0xe62f_c03a_7020_1920,
            shared::test_branch_17::<3, 31, 0x802b_a0c4>,
        ),
        (0x802b_a0c4, 9) => (0x61b9_99af_16db_fd67, shared::inspect_return_5::<31>),
        // get_min_size_for_create
        (0x802b_a2b0, 2) => (0x71b1_cda2_e130_1153, heap::get_min_size_for_create),
        // ct
        (0x802b_a2d0, 9) => (0xe40f_a596_bdf4_7ad5, heap::construct_4),
        (0x802b_a2f4, 3) => (
            0x498e_886c_abde_35e6,
            heap::construct_5::<4, 3, 3, 0x802b_a30c>,
        ),
        (0x802b_a300, 3) => (
            0xb2e7_36a8_62e8_5dd8,
            shared::setup_call_9::<3, 40, 4, 31, 0x8022_8df0>,
        ),
        (0x802b_a30c, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        (0x802b_a3b0, 14) => (0x36de_3cea_24d2_305f, heap::construct_6),
        (0x802b_a3e8, 8) => (0xa31a_60ba_c879_f68e, heap::construct_7),
        (0x802b_a408, 5) => (0x8c86_c18c_4ea3_05d3, heap::construct_8),
        (0x802b_a41c, 10) => (0x78ee_85ec_4762_ad4c, heap::construct_9),
        (0x802b_a444, 7) => (0x4188_ce2b_4c33_c0d7, heap::construct_10),
        (0x802b_a460, 8) => (
            0x00dd_ed31_9938_4a73,
            shared::inspect_return_9::<28, 24, 20, 36, 32, 29>,
        ),
        // find_thread
        (0x802b_a5c0, 9) => (0xcb12_a440_9fc7_ec12, heap::find_thread),
        (0x802b_a5e4, 3) => (
            0x266c_6f9d_5f98_35be,
            shared::inspect_branch_15::<3, 8, 30, 0, 0x802b_a5f4>,
        ),
        (0x802b_a5f4, 3) => (
            0x85be_63ea_0f84_17c0,
            shared::setup_call::<31, 0x38a8, 4, 3, 3, 0x8022_8ff0>,
        ),
        (0x802b_a600, 2) => (0xad47_0aa9_20d7_4f09, result::<false, 0x802b_a5e4>),
        (0x802b_a608, 7) => (0x1aeb_5ca2_dd2c_e4c6, heap::find_thread_2),
        (0x802b_a60c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        // set_thread_current_heap
        (0x802b_a670, 9) => (0xdb60_4f06_c3ab_af12, shared::store_call_9::<0x801b_4b70>),
        (0x802b_a694, 2) => (
            0xecf3_6958_04fe_dbf0,
            shared::inspect_call::<29, 8, 31, 0x801b_4b30>,
        ),
        (0x802b_a69c, 2) => (
            0x1cca_1e56_8bdd_7ebf,
            shared::test_branch_21::<31, 0x802b_a6ac>,
        ),
        (0x802b_a6a4, 2) => (
            0xb93b_651e_e3fb_5d81,
            shared::store_next::<29, 64, 30, 0x802b_a6ec>,
        ),
        (0x802b_a6f0, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        // switch_thread_callback
        (0x802b_a710, 5) => (0xafc1_3b0b_41d9_d687, enter::<32, 0x802d_cd74>),
        (0x802b_a724, 4) => (0x5c73_26a4_82e3_576a, shared::test_branch_26::<0x802b_a740>),
        (0x802b_a738, 2) => (
            0xb8b3_8d08_ccf4_df07,
            shared::setup_next_6::<31, 3, 0x802b_a744>,
        ),
        (0x802b_a740, 3) => (
            0x844e_30af_1aac_5d19,
            shared::test_branch_15::<28, 31, 0x802b_a75c>,
        ),
        (0x802b_a744, 2) => (
            0x49f8_d5c0_80e4_cf56,
            shared::test_branch::<28, 0x802b_a75c>,
        ),
        (0x802b_a74c, 2) => (0x50e2_b2dd_5e75_02f3, resume::<28, 0x802b_a5c0>),
        (0x802b_a754, 2) => (
            0x5f3d_c086_eaa5_6e9c,
            shared::setup_next_6::<30, 3, 0x802b_a760>,
        ),
        (0x802b_a75c, 3) => (
            0x5e56_31da_5a41_ee1c,
            shared::test_branch_15::<31, 30, 0x802b_a794>,
        ),
        (0x802b_a760, 2) => (
            0x1750_f332_2435_1267,
            shared::test_branch::<31, 0x802b_a794>,
        ),
        (0x802b_a768, 5) => (0x14e9_400e_6a1b_4f67, callback::<31, 20>),
        (0x802b_a77c, 3) => (
            0xd56f_5a26_4e79_5af2,
            shared::inspect_branch_7::<31, 64, 3, 0x802b_a794>,
        ),
        (0x802b_a788, 2) => (
            0x59eb_76bc_d09d_e88d,
            shared::inspect_call_8::<0x4870, 29, 0x802b_91d0>,
        ),
        (0x802b_a790, 3) => (
            0x4453_ae60_51f9_6f02,
            heap::construct_5::<64, 29, 30, 0x802b_a7c8>,
        ),
        (0x802b_a794, 2) => (
            0xf5dc_b27b_c6bf_d580,
            shared::test_branch::<30, 0x802b_a7c8>,
        ),
        (0x802b_a79c, 3) => (
            0xd2a9_c42d_52a8_9599,
            shared::inspect_branch_7::<30, 64, 3, 0x802b_a7b4>,
        ),
        (0x802b_a7a8, 2) => (
            0x59eb_96bc_d09e_1eed,
            shared::inspect_call_8::<0x4870, 29, 0x802b_91d0>,
        ),
        (0x802b_a7b0, 6) => (0x3db6_ceb6_c606_be95, heap::switch_thread_callback),
        (0x802b_a7b4, 5) => (0x5435_f712_0bdb_e04c, callback::<30, 16>),
        (0x802b_a7c8, 3) => (
            0x2869_7651_ee61_0a1b,
            shared::inspect_branch_26::<0x4840, 12, 0x802b_a7e4>,
        ),
        (0x802b_a7e4, 2) => (0xd335_2227_4b64_0953, leave::<32, 0x802d_cdc0>),
        (0x802b_a7ec, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // set_common_mesg_queue
        (0x802b_a800, 9) => (0x784f_319d_2c14_a31b, heap::set_common_mesg_queue),
        (0x802b_a824, 5) => (0x4de7_17ff_58ce_6395, heap::set_common_mesg_queue_2),
        (0x802b_a838, 4) => (0xf6c6_c8d6_4789_d7a5, heap::set_common_mesg_queue_3),
        (0x802b_a848, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        // thread_start_802ba860
        (0x802b_a860, 4) => (0xe9c2_87d8_e551_c891, heap::thread_start),
        // init_memory
        (0x802b_a870, 5) => (0xafc6_e30b_41dd_acad, enter::<32, 0x802d_cd70>),
        (0x802b_a884, 4) => (0x1a81_7ca6_72b1_e89c, heap::init_memory),
        (0x802b_a894, 2) => (
            0xf670_ba5b_280d_33aa,
            shared::setup_call_11::<28, 3, 0x801a_be60>,
        ),
        (0x802b_a89c, 2) => (
            0x7844_5e40_4f08_9f32,
            shared::setup_call_11::<29, 3, 0x801a_bea0>,
        ),
        (0x802b_a8a4, 2) => (
            0x2b1b_089e_2ef4_5358,
            shared::setup_call_11::<30, 3, 0x801a_be70>,
        ),
        (0x802b_a8ac, 17) => (0xa7fc_910a_8ff0_a287, heap::init_memory_2),
        (0x802b_a8f0, 2) => (0xc597_9edd_0f5d_4cd4, resume::<28, 0x801a_bec0>),
        (0x802b_a8f8, 2) => (0x04ce_0142_c36e_c1df, resume::<29, 0x801a_bf00>),
        (0x802b_a900, 2) => (0x04d8_e942_c378_a09c, resume::<29, 0x801a_bed0>),
        (0x802b_a90c, 9) => (0x7db6_8f39_2d22_87ca, heap::init_memory_3),
        (0x802b_a940, 4) => (0xf357_34ca_54bc_7460, heap::init_memory_4),
        (0x802b_a950, 7) => (0x08a8_c215_38b3_3939, heap::init_memory_5),
        (0x802b_a96c, 5) => (0x2b35_ae2e_bc3f_244d, heap::init_memory_6),
        (0x802b_a9a0, 6) => (0x81f7_c2b5_e72a_9e2b, heap::init_memory_7),
        (0x802b_a9b8, 5) => (0xc753_2abd_6edc_21cf, heap::init_memory_8),
        (0x802b_a9cc, 2) => (0xd348_fa27_4b74_6e65, leave::<32, 0x802d_cdbc>),
        (0x802b_a9d4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        // pre_retrace_callback
        (0x802b_ac30, 8) => (0xb732_3ca8_8859_8931, heap::pre_retrace_callback),
        (0x802b_ac50, 4) => (0xfd5c_ad4d_3228_5f52, heap::pre_retrace_callback_2),
        (0x802b_ac60, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        // ct
        (0x802b_ac70, 23) => (0xaba5_ee10_a263_7f5e, heap::construct_11),
        (0x802b_accc, 3) => (0xb3df_c1b2_5342_2deb, heap::construct_12),
        (0x802b_acd8, 6) => (0xf5bc_5a1d_146c_bc8b, shared::inspect_return_6),
        _ => return None,
    })
}
