//! E1 lighting block identities and native handlers.
use super::*;
pub(in super::super) fn lookup(pc: u32, len: usize) -> Option<(u64, Native)> {
    Some(match (pc, len) {
        // initialize
        (0x802c_b930, 5) => (0x50b4_c007_3015_037c, enter::<48, 0x802d_cd68>),
        (0x802c_b944, 3) => (
            0xdf36_a812_e6e5_a0fd,
            shared::test_branch_17::<4, 31, 0x802c_b954>,
        ),
        (0x802c_b954, 11) => (0x36b4_da2d_a407_5096, lighting::initialize),
        (0x802c_b970, 4) => (0x0925_a412_c883_d1b7, lighting::initialize_2),
        (0x802c_b980, 3) => (
            0x558f_5430_f8fd_3906,
            shared::test_branch_3::<3, 26, 3, 0x802c_b9a0>,
        ),
        (0x802c_b98c, 4) => (0x9bc8_4bfb_ca36_220b, lighting::initialize_3),
        (0x802c_b99c, 7) => (0xa48d_d003_f752_8a6d, lighting::initialize_4),
        (0x802c_b9b8, 6) => (0x618d_1ad4_5ef0_e1b7, lighting::initialize_5),
        (0x802c_b9d0, 2) => (
            0x9739_5b2d_e847_0d65,
            shared::test_branch_12::<27, 0x802c_b9fc>,
        ),
        (0x802c_b9d8, 2) => (0x96ae_72f1_ae68_a832, lighting::initialize_6),
        (0x802c_b9e0, 2) => (0x677d_da5c_c760_a687, lighting::initialize_7),
        (0x802c_b9e8, 2) => (0x8abc_6971_b045_f394, lighting::initialize_8),
        (0x802c_b9f4, 2) => (
            0x2472_a37b_7cd5_f53a,
            shared::setup_next_2::<25, 0x802c_ba24>,
        ),
        (0x802c_b9fc, 2) => (0xf20b_09f8_36ee_b212, lighting::initialize_9),
        (0x802c_ba04, 3) => (0x96fc_49d4_381e_597d, lighting::initialize_10),
        (0x802c_ba10, 3) => (0x7698_4b96_f25e_4575, lighting::initialize_11),
        (0x802c_ba1c, 5) => (0x7861_d2de_b077_db2d, lighting::initialize_12),
        (0x802c_ba24, 3) => (
            0x68c9_dcb2_a4f7_852d,
            shared::setup_call_5::<3, 26, 4, 31, 0x802c_1270>,
        ),
        (0x802c_ba30, 12) => (0x5e22_5945_5c25_ab2c, lighting::initialize_13),
        (0x802c_ba60, 5) => (0x8a31_fb92_cda9_20be, lighting::initialize_14),
        (0x802c_ba74, 3) => (0xca07_be68_553d_c191, lighting::initialize_15),
        (0x802c_ba8c, 2) => (0x0518_5202_6eb7_b947, lighting::initialize_16),
        (0x802c_baa0, 2) => (0x2f13_b610_6d24_7707, lighting::initialize_17),
        (0x802c_bab4, 2) => (0x7028_81f6_547e_4967, lighting::initialize_18),
        (0x802c_babc, 3) => (0x393d_15a9_dfb7_d80d, lighting::initialize_19),
        (0x802c_bb00, 4) => (0x0921_4412_c87f_45c0, lighting::initialize_2),
        (0x802c_bb10, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x802c_bb28>),
        (0x802c_bb18, 4) => (0xa4fb_54ee_3f88_b0fe, lighting::initialize_20),
        (0x802c_bb28, 5) => (0xdf55_16e5_f04c_579d, lighting::initialize_21),
        (0x802c_bb3c, 3) => (
            0xe82a_e7ac_4aba_ad10,
            shared::inspect_call_11::<0x4790, 31, 0x802c_1270>,
        ),
        (0x802c_bb48, 2) => (
            0x0243_fc2c_7217_ecb2,
            shared::inspect_call_8::<0x4790, 3, 0x802c_0c70>,
        ),
        (0x802c_bb50, 10) => (0xb456_362f_e9a7_3cf2, lighting::initialize_22),
        (0x802c_bb78, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // draw_light_textures_802cd4b0
        (0x802c_d4b0, 13) => (0x6e12_504f_90f1_732b, lighting::draw_light_textures),
        (0x802c_d4e4, 17) => (0xe4ab_4e2f_69ef_95b1, lighting::draw_light_textures_2),
        (0x802c_d528, 3) => (0x2d45_7d44_03b1_e045, lighting::draw_light_textures_3),
        (0x802c_d534, 3) => (0x865d_96b7_9950_7884, lighting::draw_light_textures_4),
        (0x802c_d548, 3) => (0x8abf_c6a8_8c1d_4f82, lighting::draw_light_textures_5),
        (0x802c_d554, 21) => (0x6d07_2dad_fffd_38eb, lighting::draw_light_textures_6),
        (0x802c_d5a8, 3) => (
            0x6024_d26e_4388_4614,
            shared::setup_call_22::<28, 3, 3, 0x802d_2f80>,
        ),
        (0x802c_d5b4, 32) => (0x9f13_3dd7_6631_518a, lighting::draw_light_textures_7),
        (0x802c_d634, 5) => (0x5502_6fbc_2725_fb19, lighting::draw_light_textures_8),
        (0x802c_d648, 7) => (0xfdd3_05e3_1d25_c6db, lighting::draw_light_textures_9),
        (0x802c_d664, 11) => (0xc709_31ee_f248_7bc5, lighting::draw_light_textures_10),
        (0x802c_d6c0, 2) => (
            0x1750_d332_2434_dc07,
            shared::test_branch::<31, 0x802c_d6d4>,
        ),
        (0x802c_d6c8, 3) => (0x10f1_c4bd_fecf_7e45, lighting::draw_light_textures_11),
        (0x802c_d6d4, 4) => (0x5189_b847_96eb_732f, lighting::draw_light_textures_12),
        (0x802c_d6e4, 3) => (0x8958_d787_3038_ad8b, lighting::draw_light_textures_13),
        (0x802c_d6f0, 14) => (0x986e_a534_9503_96bb, lighting::draw_light_textures_14),
        (0x802c_d728, 4) => (0x9256_a4d4_abe5_8d29, lighting::draw_light_textures_15),
        (0x802c_d738, 5) => (
            0x564e_7a14_0c6b_25cf,
            lighting::draw_light_textures_16::<0x802c_d728>,
        ),
        (0x802c_d740, 3) => (
            0xa54f_bce3_8d8e_98c5,
            lighting::draw_light_textures_17::<0x802c_d728>,
        ),
        (0x802c_d74c, 3) => (
            0x0b1f_9176_92d7_9025,
            shared::setup_next_5::<25, 26, 0x802c_d78c>,
        ),
        (0x802c_d758, 6) => (0xb8dc_d3ac_bbbd_3cdc, lighting::draw_light_textures_18),
        (0x802c_d770, 3) => (
            0x2732_c0d8_5c8a_4b35,
            shared::inspect_branch_27::<29, 4, 0x802c_d780>,
        ),
        (0x802c_d77c, 2) => (
            0x96d5_e900_86f0_f7b9,
            shared::setup_call_24::<5, 0x802c_c9f0>,
        ),
        (0x802c_d784, 5) => (
            0x564e_5614_0c6a_e8a3,
            lighting::draw_light_textures_16::<0x802c_d758>,
        ),
        (0x802c_d78c, 3) => (
            0xa54f_98e3_8d8e_5b99,
            lighting::draw_light_textures_17::<0x802c_d758>,
        ),
        (0x802c_d798, 2) => (
            0x1750_d332_2434_dc07,
            shared::test_branch::<31, 0x802c_d7ac>,
        ),
        (0x802c_d7a0, 3) => (0x1a45_cf9a_f2db_fd74, lighting::draw_light_textures_19),
        (0x802c_d7ac, 3) => (0x0811_0cb0_ceb0_0c42, lighting::draw_light_textures_20),
        (0x802c_d8e8, 3) => (0xce4f_8719_0498_19fc, lighting::draw_light_textures_21),
        (0x802c_d928, 2) => (
            0x9eb3_1979_c398_33da,
            lighting::draw_light_textures_22::<27, 0x802d_2f80>,
        ),
        (0x802c_d930, 2) => (
            0x76e2_d5a5_f313_3089,
            lighting::draw_light_textures_22::<28, 0x802d_2f20>,
        ),
        (0x802c_d938, 10) => (0x4de5_b099_0a48_4a20, lighting::draw_light_textures_23),
        (0x802c_d960, 4) => (0x2298_3829_4173_aac2, finish::<304>),
        _ => return None,
    })
}
