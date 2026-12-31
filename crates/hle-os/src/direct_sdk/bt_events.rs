//! Checked E1 Bluetooth task and event blocks. Each callback retains its
//! own dispatch boundary so shared records are reloaded after the call.
use super::transport::{enter, finish, half};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};

mod manager;
mod system;
mod task;
#[cfg(test)]
mod tests;

const HIGH: u32 = 0x803d_0000;
const FREE: u32 = 0x801f_7240;
const MAILBOX: u32 = 0x801f_75c0;
const REMOVE: u32 = 0x801f_83c0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_9e10, 7) => (0xc177_269b_56e3_8b97, task::init),
        (0x801f_9e34, 7) => (0xaf31_791c_2ea2_b539, task::transport),
        (0x801f_9e5c, 3) => (0x58a1_5896_a348_4d81, task::waiting),
        (0x801f_9e6c, 3) => (0x43c0_a9de_329f_04d3, task::alarm),
        (0x801f_9e7c, 14) => (0xc723_9e92_7cef_bec4, task::schedule),
        (0x801f_9eb4, 2) => (0xe8b8_e476_6708_062b, argument::<0, 0x801f_8630>),
        (0x801f_9ec0, 2) => (0xff4e_d2e0_fc86_8014, argument::<2000, 0x801f_8660>),
        (0x801f_9ecc, 2) => (0x3ad6_9f06_26fe_bf0a, low_byte::<3, 0x801f_9ec0>),
        (0x801f_9ed4, 6) => (0x155c_9ae4_e2b7_6fc2, task::done),
        (0x801f_9f60, 10) => (0x1d02_6dee_1281_eeb0, task::start),
        (0x801f_9f90, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_9fa0, 5) => (0x8d5c_4b0b_2e71_6c04, enter::<32, 0x802d_cd70>),
        (0x801f_9fb4, 2) => (0x9a2d_dd01_f067_e3d0, task::clock),
        (0x801f_9fbc, 4) => (0xecdc_2178_9723_2671, task::tick),
        (0x801f_9fcc, 3) => (0x6c37_3410_7e26_725f, task::pending),
        (0x801f_9fd8, 5) => (0x6a68_758f_e9c1_2132, task::consume),
        (0x801f_a004, 6) => (0x627f_b1c8_e6e8_d04e, task::deadline),
        (0x801f_a01c, 5) => (0xde87_25f5_dc04_3a38, task::timeout),
        (0x801f_a024, 3) => (0xb4a2_8d08_5cb1_fa24, task::state),
        (0x801f_a030, 3) => (0x07a4_6675_cc72_3e6a, task::primary),
        (0x801f_a040, 5) => (0xa91e_6712_15c1_ef17, task::message),
        (0x801f_a054, 2) => (0xfc83_8401_d431_4ba3, equals::<28, 0x1900, 0x801f_a084>),
        (0x801f_a05c, 2) => (0x19c3_2ecc_4f2d_4f18, equals::<28, 0x1200, 0x801f_a090>),
        (0x801f_a064, 2) => (0xd717_928c_b9c9_c0c6, equals::<28, 0x1000, 0x801f_a09c>),
        (0x801f_a078, 2) => (0x7fd6_5835_483b_99f9, forward::<27, 0x8021_59bc>),
        (0x801f_a09c, 2) => (0x7e64_0835_4701_147e, forward::<27, 0x8020_a6c0>),
        (0x801f_a0a4, 2) => (0x4227_7a4c_86e2_cb34, forward::<27, FREE>),
        (0x801f_a124, 2) => (0xe820_8476_6687_0940, argument::<0, MAILBOX>),
        (0x801f_a12c, 3) => (0xaad6_43b6_7bd8_d633, task::next),
        (0x801f_a138, 2) => (0x24c5_fe8c_fcdd_b687, task::test::<16, true, 0x801f_a2b4>),
        (0x801f_a140, 3) => (0x617a_62e0_ae4a_b5d8, task::update),
        (0x801f_a14c, 3) => (0x16c6_e0da_9397_cf8f, task::clear),
        (0x801f_a158, 4) => (0x3bd8_24d5_3257_4956, task::remove),
        (0x801f_a168, 3) => (0xe0a2_ac4e_6db1_ad10, task::event),
        (0x801f_a178, 2) => (0x701d_3cd4_cf50_f6ed, equals::<0, 5, 0x801f_a1f8>),
        (0x801f_a184, 2) => (0x400b_23ff_bf34_1dc9, equals::<0, 1, 0x801f_a1d4>),
        (0x801f_a1d4, 2) => (0x5279_93c0_e4f3_9fd7, forward::<28, 0x8020_2a20>),
        (0x801f_a1ec, 2) => (0x5bcf_fcc0_ea6e_35c1, forward::<28, 0x8021_675c>),
        (0x801f_a29c, 3) => (0x3de9_2310_e39e_8c82, task::head),
        (0x801f_a2a8, 3) => (0xb61d_2b54_f757_3928, task::expired),
        (0x801f_a2b4, 2) => (0xdd51_6bf5_1101_9907, task::test::<4, true, 0x801f_a2d8>),
        (0x801f_a2c0, 2) => (0xd0d8_4e08_5867_6d51, task::dispatch),
        (0x801f_a2c8, 2) => (0x66bf_328e_9356_0e34, argument::<2, MAILBOX>),
        (0x801f_a2d0, 2) => (0xad47_16a9_20d7_636d, result::<false, 0x801f_a2c0>),
        (0x801f_a2d8, 2) => (0xbfaf_ef6d_7fe2_deb4, task::test::<32, true, 0x801f_a2ec>),
        (0x801f_a2e0, 3) => (0x2817_c14b_93b2_acc7, task::advance),
        (0x801f_a2ec, 2) => (
            0x5241_f369_9946_d407,
            task::test::<0x8000, false, 0x801f_a2fc>,
        ),
        (0x801f_a2f4, 2) => (0xf565_c87b_c65a_d47d, equals::<30, 0, 0x801f_a030>),
        (0x801f_a2fc, 4) => (0x2e9c_e5b6_9805_2c56, task::exit),
        (0x801f_a30c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_a320, 15) => (0x2162_a112_2fa8_6ccc, task::restart),
        (0x801f_a35c, 5) => (0xabe2_17bc_e92e_96d2, task::add),
        (0x801f_a370, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801f_a390, 5) => (0xae85_adba_84bd_96d5, task::stop),
        (0x801f_a478, 4) => (0x963d_1b61_1fca_db0a, system::register::<0x80>),
        (0x801f_a488, 4) => (0x33c5_3d5c_b715_7662, system::register::<0x88>),
        (0x801f_a4a8, 14) => (0xe4f8_90c3_18f7_80d6, system::connection),
        (0x801f_a4e0, 6) => (0xf8db_1176_0cea_6c1a, system::notify),
        (0x801f_a4f8, 5) => (0x140c_edf6_ad7e_af3e, system::hook::<0x84, 0x801f_a524>),
        (0x801f_a524, 5) => (0x8176_5433_00e1_aa52, system::hook::<0x88, 0x801f_a550>),
        (0x801f_a538, 6) => (0xf8db_1176_0cea_6c1a, system::notify),
        (0x801f_a550, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_a664, 7) => (0xb699_7e5b_1abb_888c, system::activity),
        (0x801f_a698, 7) => (0xb699_7e5b_1abb_888c, system::activity),
        (0x801f_a6cc, 9) => (0xc737_4594_7f70_a38e, system::init),
        (0x801f_a6f0, 6) => (0x6e79_334d_6c82_64fd, system::timer),
        (0x801f_a70c, 9) => (0x2ea5_9cd9_005a_5e4e, system::configure),
        (0x801f_a730, 10) => (0x5942_2c54_9171_a670, system::begin),
        (0x801f_a76c, 7) => (0x4dc3_e326_f039_ccda, system::event),
        (0x801f_a7a0, 3) => (0x2ccf_592b_437c_d737, system::valid),
        (0x801f_a7ac, 4) => (0xbecf_bd77_cbfe_f197, system::handler),
        (0x801f_a7bc, 4) => (0x1298_e8df_9038_0306, system::invoke),
        (0x801f_a7cc, 2) => (0xb8b3_a108_ccf5_0103, system::consumed),
        (0x801f_a7f4, 2) => (0x954f_df2b_13f2_5c92, low_byte::<31, 0x801f_a804>),
        (0x801f_a7fc, 2) => (0x6839_9228_e87d_88e7, forward::<30, FREE>),
        (0x801f_a804, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_a81c, 5) => (0xc6bd_71db_16e1_f40a, system::paused),
        (0x801f_a830, 2) => (0x8773_3c32_0579_962d, system::update),
        (0x801f_a850, 7) => (0x5b35_fa5f_cb6a_3969, system::message),
        (0x801f_a908, 2) => (0x4f63_3a6a_9fc8_5155, system::level),
        (0x801f_a910, 10) => (0xd39f_9176_96c1_c328, system::list),
        (0x801f_a938, 9) => (0x4288_0cd4_fab3_c82a, system::save),
        (0x801f_a95c, 8) => (0xcb96_e20e_0bbb_30c7, system::advance),
        (0x801f_a9d0, 3) => (0xb023_34d7_30c2_b652, system::head),
        (0x801f_a9e8, 2) => (0x99fc_0729_e19f_05be, system::active),
        (0x801f_a9f0, 2) => (0xc377_9efa_53f7_9221, system::stop),
        (0x801f_a9f8, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_aaf0, 8) => (0xdcaf_f204_fe3d_474a, system::buffer),
        (0x801f_ab10, 2) => (0xdb69_782d_3dd6_fb29, forward::<0, FREE>),
        (0x801f_ab18, 7) => (0xc9df_8db3_2d51_fb27, system::released),
        (0x801f_ab34, 11) => (0xced2_80c6_bdd8_85dc, manager::enable),
        (0x801f_ab60, 5) => (0xfbbb_0a12_dde0_254b, manager::clear::<0x803d_1918, 46>),
        (0x801f_ab74, 5) => (0x9fce_6d6a_9217_3dea, manager::copy),
        (0x801f_ab88, 2) => (0xa6ab_cb10_ee53_70a6, manager::apply),
        (0x801f_ab90, 7) => (0x1297_cb7a_5f9e_4a4a, manager::register),
        (0x801f_abac, 3) => (0x286c_d024_65e7_cc6c, manager::params),
        (0x801f_abb8, 2) => (0xaf1f_5c4e_da19_bb7f, manager::field::<6, 0x8020_3a04>),
        (0x801f_abc0, 2) => (0x9792_9d49_6040_4c0e, manager::field::<4, 0x8020_0cc8>),
        (0x801f_abc8, 3) => (
            0x3986_a0f0_3bf3_f00d,
            manager::hook::<0x801f_c574, 0x8020_1710>,
        ),
        (0x801f_abd4, 3) => (
            0x50f5_567c_efd6_a789,
            manager::hook::<0x801f_c41c, 0x8020_3640>,
        ),
        (0x801f_abe0, 3) => (
            0x4757_80c2_43be_bd15,
            manager::hook::<0x801f_cc74, 0x801f_a478>,
        ),
        (0x801f_abec, 3) => (0x21ac_d2f8_c7c2_ab58, manager::compression),
        (0x801f_abfc, 5) => (0x16b4_1262_b5f7_cfb1, manager::clear::<0x803d_1768, 45>),
        (0x801f_ac10, 2) => (0x0ae0_6a39_6fee_0807, manager::reset),
        (0x801f_ac18, 4) => (0xf37e_8d61_be22_55b3, manager::ready),
        (0x801f_ac2c, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801f_adb0, 2) => (0x18eb_b9ac_c8cd_99db, manager::name),
        (0x801f_adb8, 9) => (0x23bb_1a72_3435_d485, manager::visible),
        (0x801f_addc, 4) => (0x675a_c949_06ac_7a07, manager::connectable),
        (0x801f_adec, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn argument<const VALUE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE;
    call(c, TARGET, c.pc + 8)
}
fn forward<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, TARGET, c.pc + 8)
}
fn low_byte<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[REG] & 255;
    c.gpr[0] = value;
    branch(c, value.cmp(&0), value == 0, TARGET, 8)
}
fn equals<const REG: usize, const VALUE: i32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG] as i32;
    branch(c, value.cmp(&VALUE), value == VALUE, TARGET, 8)
}
