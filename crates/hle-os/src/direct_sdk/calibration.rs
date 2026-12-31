//! E1 WPAD device configuration and register reports. Each handler stops
//! at the original call, branch or block limit, even inside corner math.
use super::transport::{enter, finish, half, leave};
use super::wpad::{call, TABLE};
use super::{compare, word, Cpu, Mem, Native};

mod angles;
mod checksum;
mod corners;
mod defaults;
#[cfg(test)]
mod tests;
mod user;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801e_55d0, 9) => (0xce72_442a_e1ae_67bc, angles::save),
        (0x801e_55f4, 32) => (0x68b1_5b64_d4e6_b8ec, defaults::first),
        (0x801e_5674, 32) => (0x01d1_c77e_37b8_aa1b, defaults::rest),
        (0x801e_56f8, 3) => (0xa751_cf2e_b8c9_32cc, defaults::firmware),
        (0x801e_5704, 9) => (0xe5c3_dcca_3de2_dc92, checksum::start::<true>),
        (0x801e_570c, 7) => (0xd518_7fab_0561_cee1, checksum::start::<false>),
        (0x801e_5728, 6) => (0xec70_2e56_c256_fd60, checksum::range::<16, 2>),
        (0x801e_5740, 3) => (0x1283_688f_c114_cb01, checksum::bound::<5, 20>),
        (0x801e_574c, 3) => (0x5db9_6b1e_87c0_ea22, checksum::flag::<10>),
        (0x801e_5758, 3) => (0xbadc_984c_954e_8aa6, checksum::bound::<16, 20>),
        (0x801e_5764, 3) => (0x0158_5f23_1716_88e7, checksum::flag::<9>),
        (0x801e_5770, 3) => (0x6752_9a8d_0577_618e, checksum::edge::<16>),
        (0x801e_577c, 3) => (0x2e3a_d9db_5308_debc, checksum::flag::<8>),
        (0x801e_5788, 7) => (0xc1b3_a45e_ffb0_80ca, checksum::sign::<16, 10>),
        (0x801e_57a4, 2) => (0x38b6_26c2_197b_5bee, checksum::sign_test),
        (0x801e_57b0, 2) => (0xf08c_c1ef_64df_11c9, checksum::positive),
        (0x801e_57b8, 3) => (0xb48f_b706_d00d_e318, checksum::flag::<7>),
        (0x801e_57c4, 6) => (0x1272_59e4_92df_6b22, checksum::groups::<16>),
        (0x801e_57dc, 19) => (0xe379_70db_6c8c_4e56, checksum::eight),
        (0x801e_5828, 6) => (0xd363_00f9_b1a3_0f96, checksum::tail::<16, 10>),
        (0x801e_5840, 5) => (0x0733_8329_8a46_099f, checksum::byte),
        (0x801e_5854, 6) => (
            0xc89b_ae6a_8863_6628,
            checksum::verify::<16, 21, 10, 0x801e_5a4c>,
        ),
        (0x801e_5a4c, 2) => (0x8c7c_86e1_86a0_37ad, message::<0xc0>),
        (0x801e_5a58, 3) => (0x6d53_734b_05e3_2b94, checksum::retry),
        (0x801e_5a74, 32) => (0x7413_ad84_e308_c0af, corners::measure::<true>),
        (0x801e_5a94, 32) => (0x9fc9_1c0e_a42a_d7c5, corners::measure::<false>),
        (0x801e_5af4, 10) => (0x085f_9cc2_bce7_e0d6, corners::finish),
        (0x801e_5b14, 2) => (0xe853_c0e6_59a7_dd56, corners::reload),
        (0x801e_5b20, 3) => (0x71c7_9672_4618_7559, corners::next),
        (0x801e_5b2c, 5) => (0x2709_1068_3310_2e71, angles::averages),
        (0x801e_5b40, 6) => (0x9b59_4e79_b32f_6b96, angles::angle::<true>),
        (0x801e_5b58, 4) => (0x4777_8c91_7e75_05c9, angles::delta_x),
        (0x801e_5b68, 6) => (0xc2de_f090_6da3_da46, angles::angle::<false>),
        (0x801e_5b80, 6) => (0xd426_3681_590f_a831, angles::delta_y),
        (0x801e_5b98, 9) => (0xca8b_2b3a_8fd3_e122, angles::offset_x),
        (0x801e_5bbc, 10) => (0x4ac0_98d6_e369_d2f9, angles::offset_y),
        (0x801e_5be8, 4) => (0xc104_fd3f_e78a_08bb, angles::delta_report),
        (0x801e_5bfc, 4) => (0x80e7_2d2b_9d4e_5d05, angles::offset_report),
        (0x801e_5c10, 32) => (0x19fa_6c6b_9b2a_7a8c, corners::center),
        (0x801e_5c90, 32) => (0x8903_41e9_c71a_bfbe, corners::scale),
        (0x801e_5d18, 22) => (0x2d27_9a2f_3cf1_57cf, angles::slope::<true>),
        (0x801e_5d4c, 9) => (0x95d2_8887_cea4_97b1, angles::slope::<false>),
        (0x801e_5d70, 17) => (0x67ff_993e_ab05_ddaf, angles::reference),
        (0x801e_5db4, 10) => (0x3fce_6497_e5da_733d, angles::accumulate),
        (0x801e_5ddc, 7) => (0xd4cd_32f6_1755_5a4d, angles::roll),
        (0x801e_5dfc, 8) => (0xf058_d902_ce75_05ab, checksum::axes),
        (0x801e_5e1c, 5) => (0x6812_d3d8_c9e1_1a57, checksum::axis_start),
        (0x801e_5e30, 6) => (0x65ef_ac28_526f_448c, checksum::range::<15, 1>),
        (0x801e_5e48, 3) => (0xe98a_4a7a_b95e_b897, checksum::bound::<5, 26>),
        (0x801e_5e54, 3) => (0x5db9_6b1e_87c0_ea22, checksum::flag::<10>),
        (0x801e_5e60, 3) => (0x31a7_6b3e_a1f6_a959, checksum::bound::<15, 26>),
        (0x801e_5e6c, 3) => (0x0158_5f23_1716_88e7, checksum::flag::<9>),
        (0x801e_5e78, 3) => (0xdd9d_8005_33bf_c3e7, checksum::edge::<15>),
        (0x801e_5e84, 3) => (0x2e3a_d9db_5308_debc, checksum::flag::<8>),
        (0x801e_5e90, 7) => (0x7dde_adcd_01d8_53d7, checksum::sign::<15, 9>),
        (0x801e_5eb8, 2) => (0xf08c_c1ef_64df_11c9, checksum::positive),
        (0x801e_5ec0, 3) => (0xb48f_b706_d00d_e318, checksum::flag::<7>),
        (0x801e_5ecc, 6) => (0x995e_2667_ff86_8bf6, checksum::groups::<15>),
        (0x801e_5ee4, 19) => (0xe379_70db_6c8c_4e56, checksum::eight),
        (0x801e_5f30, 6) => (0xeebc_750d_4b6d_acea, checksum::tail::<15, 9>),
        (0x801e_5f48, 5) => (0x0733_8329_8a46_099f, checksum::byte),
        (0x801e_5f5c, 6) => (
            0x119e_83ed_b57b_3908,
            checksum::verify::<15, 17, 9, 0x801e_6014>,
        ),
        (0x801e_5f74, 2) => (0xe248_373e_89e5_9848, message::<0x1d4>),
        (0x801e_5f80, 32) => (0xd974_8629_8043_384c, defaults::axes),
        (0x801e_6000, 5) => (0x4e98_700d_05c7_4943, defaults::volume),
        (0x801e_602c, 5) => (0xc0e2_a027_edd0_bafa, defaults::report::<0x874, 0x1f0>),
        (0x801e_6044, 5) => (0xc35c_0efb_4e40_2e5b, defaults::report::<0x87a, 0x218>),
        (0x801e_605c, 4) => (0x5824_a196_95d1_7384, defaults::volume_report),
        (0x801e_6070, 10) => (0xedc8_4e7e_4fdd_a17d, angles::restore),
        (0x801e_6098, 4) => (0x00c9_6259_ea0b_a142, finish::<0x110>),
        (0x801e_7050, 5) => (0x73a9_2f13_478b_d626, enter::<0x40, 0x802d_cd58>),
        (0x801e_7064, 10) => (0x7746_6184_092b_e581, user::begin),
        (0x801e_708c, 4) => (0xf8b5_db03_90c7_be43, user::status),
        (0x801e_709c, 2) => (0x6650_802f_2a18_d4b3, user::error),
        (0x801e_70a8, 5) => (0x3e6f_5108_6021_0ec4, user::failed),
        (0x801e_70bc, 3) => (0xc3c1_bf9d_ba8c_8e87, user::extension),
        (0x801e_70d0, 4) => (0x5ede_be0f_660f_19df, user::invoke::<true>),
        (0x801e_70e0, 18) => (0xffc6_b7f3_5848_61cd, user::header::<true>),
        (0x801e_70f0, 14) => (0x2cda_0055_8da4_29cd, user::header::<false>),
        (0x801e_7128, 5) => (0x96a8_df90_165a_02f1, user::limit),
        (0x801e_713c, 5) => (0xff67_6a68_68cb_2b91, user::copy),
        (0x801e_7150, 6) => (0x95ad_437f_4f84_8966, user::complete),
        (0x801e_7168, 3) => (0x9fe9_93e9_798a_373b, user::log_base),
        (0x801e_7178, 3) => (0x67b2_6e1a_9a46_4f87, user::log_size),
        (0x801e_7188, 7) => (0x6970_44b9_fd13_8079, user::result),
        (0x801e_71a8, 3) => (0x0674_d735_e163_3010, user::log_mode),
        (0x801e_71b8, 2) => (0x199c_6101_8dad_612e, user::bank),
        (0x801e_7214, 3) => (0x98e0_47d5_62e5_1cde, user::base),
        (0x801e_7220, 3) => (0x9551_5012_60ef_4a4b, user::firmware),
        (0x801e_722c, 2) => (0x88e7_d219_b82c_f119, user::version),
        (0x801e_7240, 3) => (0x29c1_6a12_392c_15f7, user::calibrate),
        (0x801e_724c, 4) => (0x940f_988b_dad6_22ed, user::register::<32>),
        (0x801e_7268, 4) => (0x1939_0830_7de0_b1ff, user::register::<250>),
        (0x801e_7284, 3) => (0xcb4c_d727_52ac_f629, user::address::<0x2a>),
        (0x801e_7290, 4) => (0x3c09_0afa_518f_e53f, user::read::<0>),
        (0x801e_72a0, 3) => (0x050b_25db_e94d_b081, user::address::<0x62>),
        (0x801e_72ac, 4) => (0xf299_cb94_9d55_1030, user::read::<1>),
        (0x801e_72bc, 3) => (0xe7f3_94fc_e29e_82a2, user::callback),
        (0x801e_72c8, 4) => (0xe743_7418_a361_f40b, user::invoke::<false>),
        (0x801e_72d8, 5) => (0xff6f_6999_37fd_efed, user::clear::<true>),
        (0x801e_72e0, 3) => (0xa7d1_b9f9_22ae_30e0, user::clear::<false>),
        (0x801e_72f8, 10) => (0x282c_04ef_6a82_9ce7, user::snapshot),
        (0x801e_7320, 11) => (0xa925_bac9_aaa2_80b2, user::buttons),
        (0x801e_7358, 2) => (0x5d3b_5085_e90f_81fe, user::unlock),
        (0x801e_7360, 2) => (0x22d6_ed16_083e_d65f, leave::<0x40, 0x802d_cda4>),
        (0x801e_7368, 4) => (0x5d54_2790_333b_3dda, finish::<0x40>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn message<const OFFSET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(OFFSET);
    c.cr &= !(1 << 25);
    Some(c.pc + 8)
}

fn signed(m: &Mem, addr: u32) -> Option<u32> {
    Some(half(m, addr)? as i16 as i32 as u32)
}

fn byte(m: &Mem, addr: u32) -> Option<u32> {
    Some(u32::from(m.ram(addr, 1)?[0]))
}
