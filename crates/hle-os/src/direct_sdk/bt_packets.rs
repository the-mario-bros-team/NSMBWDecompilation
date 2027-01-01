//! Checked E1 L2CAP send scheduling, ACL receive and command handling.
use super::bt_l2cap::native;
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, word, Cpu, Mem, Native};
mod command;
mod receive;
mod schedule;
#[cfg(test)]
mod tests;
const BASE: u32 = 0x803d_0000;
const CONTEXT: u32 = BASE + 0x4c40;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8021_4f04, 5) => (0x24c9_0307_1708_3561, enter::<48, 0x802d_cd70>),
        (0x8021_4f18, 6) => (0xbd63_0dd4_9983_c367, schedule::begin),
        (0x8021_4f30, 4) => (0x4866_1f9a_e208_cd86, schedule::queue_limit::<true>),
        (0x8021_4fd0, 4) => (0x0175_3294_07c2_a1a0, schedule::queue_limit::<false>),
        (0x8021_4fe0, 5) => (0x45d7_aeb8_dba8_74ae, schedule::enqueue),
        (0x8021_5020, 3) => (0x5325_37a8_5430_e545, flag::<29, 64, 0, false, 0x8021_51b8>),
        (0x8021_502c, 3) => (0xe86c_0147_21f2_a9e0, schedule::power),
        (0x8021_5038, 2) => (0x1fb5_e102_a378_2818, status::<false, 0x8021_5084>),
        (0x8021_5040, 3) => (0xe241_367d_ced8_72f1, flag::<1, 8, 3, false, 0x8021_5084>),
        (0x8021_5084, 3) => (0x77a5_dfb9_46d3_868a, schedule::context),
        (0x8021_5090, 3) => (0x5379_1507_1180_e268, schedule::front),
        (0x8021_509c, 3) => (0x865d_5eb7_9950_195c, test_half::<3, 6, false, 0x8021_50f4>),
        (0x8021_50a8, 3) => (0x5325_cfa8_5431_e78d, flag::<29, 64, 0, false, 0x8021_51b8>),
        (0x8021_50b4, 2) => (0x4ac5_4290_a8f1_729c, schedule::dequeue),
        (0x8021_50bc, 3) => (0x7867_5a51_c86c_4702, schedule::packet),
        (0x8021_50c8, 3) => (0x2597_7448_142e_0d54, schedule::send),
        (0x8021_50d4, 2) => (0x38db_b506_254f_9a49, status::<true, 0x8021_50f4>),
        (0x8021_50dc, 3) => (0x11f1_4da0_ad3d_6a96, test_half::<28, 4, true, 0x8021_50f4>),
        (0x8021_50e8, 3) => (
            0x74f3_0fac_97b1_1641,
            test_half::<29, 54, false, 0x8021_5090>,
        ),
        (0x8021_50f4, 3) => (0x5323_15a8_5430_28a8, flag::<29, 64, 0, false, 0x8021_51b8>),
        (0x8021_5100, 3) => (
            0xf46e_14c6_1a3d_523d,
            test_half::<29, 76, true, 0x8021_5128>,
        ),
        (0x8021_5128, 3) => (0xf78c_2c06_af80_f8aa, flag::<29, 65, 0, true, 0x8021_51b8>),
        (0x8021_51b8, 2) => (0x8b81_75aa_4be4_b654, leave::<48, 0x802d_cdbc>),
        (0x8021_51c0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8021_51d0, 5) => (0x24da_a707_1717_bf40, enter::<48, 0x802d_cd64>),
        (0x8021_51e4, 6) => (0x8a45_93c3_103b_90b0, schedule::active),
        (0x8021_51fc, 3) => (0x3d45_6c6f_8b73_89af, flag::<3, 8, 0, true, 0x8021_5218>),
        (0x8021_5208, 3) => (0xa56b_a275_e9e5_159f, flag::<3, 98, 1, false, 0x8021_5218>),
        (0x8021_5218, 3) => (0x3d7a_9f71_8dc5_365b, flag::<3, 100, 0, true, 0x8021_5234>),
        (0x8021_5224, 3) => (0xa4ae_9d12_8548_d31b, flag::<3, 190, 1, false, 0x8021_5234>),
        (0x8021_5234, 3) => (0x8354_94de_f00d_3d07, flag::<3, 192, 0, true, 0x8021_5250>),
        (0x8021_5240, 3) => (0x5a4c_a157_8036_c05a, flag::<3, 282, 1, false, 0x8021_5250>),
        (0x8021_5250, 3) => (0x5d65_8b9f_ee05_2916, flag::<3, 284, 0, true, 0x8021_526c>),
        (0x8021_525c, 3) => (0x0405_e541_f594_59e6, flag::<3, 374, 1, false, 0x8021_526c>),
        (0x8021_526c, 15) => (0x66ab_5f37_f21e_e6b4, schedule::share),
        (0x8021_529c, 3) => (0xc112_3932_f806_61e6, flag::<28, 0, 0, true, 0x8021_5340>),
        (0x8021_52a8, 2) => (0xdde9_087d_9a4f_3f54, schedule::priority),
        (0x8021_52bc, 3) => (0x7850_61bc_c787_e4e3, schedule::window),
        (0x8021_52d0, 19) => (0xff42_7cc7_b50e_69ef, schedule::thresholds),
        (0x8021_5340, 4) => (0xc8e9_a4ed_ab00_8ff0, schedule::next),
        (0x8021_5350, 2) => (0x8b6d_5daa_4bd3_e482, leave::<48, 0x802d_cdb0>),
        (0x8021_5358, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8021_5368, 5) => (0x7bfb_e50b_2496_2602, enter::<32, 0x802d_cd70>),
        (0x8021_537c, 7) => (0x941c_2d2d_5e29_1d35, schedule::count),
        (0x8021_5398, 12) => (0xdec9_9528_91da_5bbc, schedule::completion),
        (0x8021_53c8, 2) => (0xd773_50b6_4e47_741b, result::<true, 0x8021_5424>),
        (0x8021_53d0, 7) => (0xa91a_c232_d59a_6337, schedule::restore),
        (0x8021_53f0, 3) => (0x6303_3037_de75_849b, schedule::outstanding),
        (0x8021_53fc, 3) => (0xcacc_7dfe_3a78_577e, schedule::subtract),
        (0x8021_5408, 7) => (0xb307_9da8_4277_fe6a, schedule::resume::<true>),
        (0x8021_540c, 6) => (0xf3d8_48b5_6101_0cfc, schedule::resume::<false>),
        (0x8021_5424, 4) => (0xaa89_3185_74f0_f916, schedule::advance::<true>),
        (0x8021_5428, 3) => (0x3923_c481_0035_6a7c, schedule::advance::<false>),
        (0x8021_5434, 2) => (0x5b28_e427_07bd_73f1, leave::<32, 0x802d_cdbc>),
        (0x8021_543c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8021_544c, 5) => (0x6840_cc12_0e1b_a616, schedule::buffers),
        (0x8021_5460, 5) => (0x24d0_a307_170f_63ef, enter::<48, 0x802d_cd68>),
        (0x8021_5474, 20) => (0x07e4_1d13_b4ef_29e6, receive::start),
        (0x8021_54c4, 3) => (0xd2e4_3839_3b93_3817, found::<26, 0x8021_54d8>),
        (0x8021_54d8, 2) => (0xa4d7_7ea9_74f0_9184, receive::fragment),
        (0x8021_54e0, 3) => (0x9bc6_be0b_ed38_5fe7, receive::prior),
        (0x8021_5514, 6) => (0xe2f7_a514_5c6b_8ae9, receive::publish),
        (0x8021_5604, 2) => (0x61f8_6e89_1894_74e9, receive::available),
        (0x8021_5614, 3) => (0x7766_f909_64c6_35a6, receive::restore),
        (0x8021_5620, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8021_5630, 5) => (0x22b5_2702_bf89_e350, receive::current),
        (0x8021_5644, 3) => (0x6e6c_38f5_5e7f_883d, receive::pending),
        (0x8021_5658, 11) => (0x5554_94aa_1875_50ff, receive::complete),
        (0x8021_568c, 4) => (0x3323_3a65_e499_0b5e, receive::release),
        (0x8021_569c, 7) => (0x1538_ebe8_0228_626b, receive::lookup),
        (0x8021_56b8, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8021_56c4>),
        (0x8021_56c0, 8) => (0xff8f_1f94_9ab1_e106, receive::role),
        (0x8021_56d4, 3) => (0x4c35_135b_2d52_62b7, flag::<31, 0, 0, true, 0x8021_56f4>),
        (0x8021_56e0, 3) => (0x7aef_e48e_b76b_1b34, receive::connecting),
        (0x8021_56f4, 4) => (0x996b_2123_497d_f911, receive::next),
        (0x8021_5704, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8021_58a8, 9) => (0x3dd9_b9d1_9b9e_f667, receive::clear),
        (0x8021_58cc, 32) => (0x904a_c8ce_5cab_cd0f, receive::first_links),
        (0x8021_594c, 28) => (0xc23e_cd66_15c9_2bae, receive::last_links),
        (0x8021_59bc, 5) => (0x24f4_bf07_172c_fcc0, enter::<48, 0x802d_cd68>),
        (0x8021_59d0, 14) => (0xd1fd_c484_0442_e848, receive::inspect),
        (0x8021_5a34, 2) => (0x22bf_5e6e_f690_4d43, receive::find_link),
        (0x8021_5a3c, 3) => (0x7473_bb91_888b_5736, found::<29, 0x8021_5b14>),
        (0x8021_5b14, 20) => (0xa219_3d92_b8d7_ee70, receive::unpack),
        (0x8021_5b64, 2) => (0xed55_8e2d_5c5c_9ace, receive::channel),
        (0x8021_5b6c, 3) => (0x02c0_9fe6_17e3_350d, found::<28, 0x8021_5ba8>),
        (0x8021_5ba8, 2) => (0xe88b_aced_bba0_e0bb, receive::short),
        (0x8021_5bb0, 6) => (0xf858_2e5f_667e_5393, receive::consume),
        (0x8021_5bf4, 3) => (0xf487_2911_f521_308a, receive::validate),
        (0x8021_5c30, 2) => (0x66c2_ecb4_6275_97f2, receive::route::<1, 0x8021_5c54>),
        (0x8021_5c38, 4) => (0x0326_7a95_c925_3ad1, receive::commands),
        (0x8021_5c48, 2) => (0x4a6a_374c_8b72_d3d3, receive::free),
        (0x8021_5c54, 2) => (0x677f_865e_e1a1_e0f7, receive::route::<2, 0x8021_5cb0>),
        (0x8021_5cb0, 2) => (0xc74d_99c8_c37a_9807, receive::known),
        (0x8021_5cc4, 4) => (0xaaad_002d_e6f8_10d6, receive::dispatch),
        (0x8021_5cd4, 2) => (0x8b57_d9aa_4bc0_a82c, leave::<48, 0x802d_cdb4>),
        (0x8021_5cdc, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8021_5cec, 5) => (0xa307_bd07_96e0_7443, enter::<160, 0x802d_cd40>),
        (0x8021_5d00, 17) => (0x7ed8_f329_1906_90c4, command::begin),
        (0x8021_5d38, 3) => (0x8bba_a1cb_7d05_7b5f, command::next),
        (0x8021_5d44, 11) => (0x9b62_d2c3_efa6_f414, command::decode),
        (0x8021_5d9c, 2) => (0xa660_6048_dca0_0db2, command::known),
        (0x8021_5da4, 5) => (0x5512_70bf_7313_c64c, command::dispatch),
        (0x8021_5e8c, 12) => (0x8580_c0ed_ae6e_47bf, command::service),
        (0x8021_5ebc, 3) => (0x9e00_9be1_0548_ebed, found::<16, 0x8021_5efc>),
        (0x8021_5efc, 2) => (0x17e7_f29e_a6d6_6c04, command::allocate),
        (0x8021_5f04, 2) => (0xb0a3_4ca9_23b2_93aa, result::<false, 0x8021_5f3c>),
        (0x8021_5f3c, 6) => (0x9c4a_1bdc_f869_ff79, command::connect),
        (0x8021_6050, 19) => (0xc9ec_7734_915f_6b8f, command::request),
        (0x8021_609c, 6) => (0x25f2_0b61_efa3_7394, command::option),
        (0x8021_60b8, 2) => (0x400b_57ff_bf34_7625, command::code::<1, 0x8021_60d4>),
        (0x8021_60d4, 8) => (0xaf51_a109_cfc9_2a67, command::mtu),
        (0x8021_6298, 2) => (0x44ac_2a0f_c0c7_f98e, command::more::<0x8021_609c>),
        (0x8021_62a0, 2) => (0x17e3_ba9e_a6d2_2405, command::channel),
        (0x8021_62a8, 2) => (0xd772_f0b6_4e46_d0fb, result::<true, 0x8021_62e4>),
        (0x8021_62b0, 3) => (0xdec1_b0ef_1949_cd9b, command::identifier),
        (0x8021_62d4, 3) => (0xfb94_9e89_ba3d_e196, command::event::<14>),
        (0x8021_6300, 21) => (0xdc93_a308_5055_06f4, command::response),
        (0x8021_651c, 2) => (0x44ab_fe0f_c0c7_aeca, command::more::<0x8021_6354>),
        (0x8021_6524, 3) => (0x570d_4fe6_4219_c7aa, command::lookup),
        (0x8021_6530, 2) => (0xd773_54b6_4e47_7ae7, result::<true, 0x8021_6590>),
        (0x8021_6538, 3) => (0xaafe_17b8_bd73_a847, command::matches),
        (0x8021_6564, 3) => (
            0xa6b1_2766_83f5_7e14,
            test_half::<1, 24, false, 0x8021_6580>,
        ),
        (0x8021_6570, 3) => (0x3ee1_9d52_88ec_722e, command::event::<15>),
        (0x8021_6744, 2) => (0xb252_d965_af35_92ee, leave::<160, 0x802d_cd8c>),
        (0x8021_674c, 4) => (0x4bca_5265_6cc3_d35a, finish::<160>),
        (0x8021_675c, 3) => (0x4caa_c40c_9ab0_3977, command::timeout),
        (0x8021_676c, 2) => (0xce17_44ef_9cb7_fba4, command::code::<2, 0x8021_6788>),
        (0x8021_6788, 2) => (0x98f8_0b6e_1544_d20e, command::owner),
        (0x8021_67ac, 5) => (0x7bd1_9d0b_2470_f396, enter::<32, 0x802d_cd74>),
        (0x8021_67c0, 7) => (0xe384_95aa_682d_f542, command::held),
        (0x8021_68c0, 2) => (0x5ae8_c827_0787_6068, leave::<32, 0x802d_cdc0>),
        (0x8021_68c8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8021_68d8, 14) => (0x5065_1230_c91b_efee, command::first),
        (0x8021_6904, 3) => (0x2564_ff4e_02bd_6716, flag::<31, 0, 0, false, 0x8021_6988>),
        (0x8021_6910, 4) => (0x5a9c_785c_4166_c33b, command::clear),
        (0x8021_6920, 6) => (0x7670_5ee8_7a14_25ee, command::copy_address),
        (0x8021_6938, 18) => (0xd135_2ef0_e29d_8432, command::initialize),
        (0x8021_6980, 2) => (0x1ed0_c522_76f8_f98c, command::selected),
        (0x8021_6988, 2) => (0xc1d1_1976_f499_858e, command::advance),
        (0x8021_6994, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn little(m: &Mem, p: u32) -> Option<u16> {
    Some(u16::from_le_bytes(m.ram(p, 2)?.try_into().ok()?))
}

fn flag<const REG: usize, const OFF: u32, const VALUE: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = match (REG, OFF) {
        (29, 65) => native::congested(m, c.gpr[29])?,
        (28 | 31, 0) => native::link_active(m, c.gpr[REG])?,
        (3, 8 | 100 | 192 | 284) => native::link_active(m, c.gpr[3].wrapping_add(OFF))?,
        _ => byte(m, c.gpr[REG].wrapping_add(OFF))?,
    };
    c.gpr[0] = v;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, TARGET, 12)
}

fn test_half<const REG: usize, const OFF: u32, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let n = match (REG, OFF) {
        (3, 6) => crate::direct_sdk::bt_commands::packet::report_layer(m, c.gpr[3])?,
        (28, 4) => native::available(m, c.gpr[28])?,
        (29, 54) => native::remaining(m, c.gpr[29])?,
        _ => half(m, c.gpr[REG].wrapping_add(OFF))?,
    };
    c.gpr[0] = n.into();
    branch(c, n.cmp(&0), (n == 0) == ZERO, TARGET, 12)
}

fn status<const ZERO: bool, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let code = c.gpr[3] & 255;
    c.gpr[0] = code;
    branch(c, code.cmp(&0), (code == 0) == ZERO, TARGET, 8)
}

fn found<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    c.gpr[REG] = p;
    branch(c, (p as i32).cmp(&0), p != 0, TARGET, 12)
}
