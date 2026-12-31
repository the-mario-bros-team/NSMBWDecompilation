//! E1 device database and controller initialization.
use super::transport::{enter, finish};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native};
mod devices;
mod replies;
mod reset;
#[cfg(test)]
mod tests;
const BTM: u32 = 0x803d_1b78;
const COPY: u32 = 0x8000_4364;
const ARM: u32 = 0x801f_a320;
struct Phase {
    state: u8,
    retries: u8,
}
impl Phase {
    // The caller validates both bytes before the first store in a block.
    fn write(self, m: &mut Mem, base: u32) {
        m.write_u8(base + 0x64e, self.state).unwrap();
        m.write_u8(base + 0x64f, self.retries).unwrap();
    }
}
fn timer<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG].wrapping_add(0x574);
    c.gpr[4] = 1;
    c.gpr[5] = 1;
    call(c, ARM, c.pc + 16)
}
pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8020_1fb4, 5) => (0x302b_f407_1e41_6fb9, enter::<48, 0x802dcd68>),
        (0x8020_1fc8, 13) => (0x7318_40da_b222_cd2a, devices::search),
        (0x8020_1ff0, 3) => (0xe01c_353b_b87c_cc8f, devices::check),
        (0x8020_1ffc, 4) => (0x7e8a_2890_8965_3205, devices::compare_peer),
        (0x8020_200c, 2) => (0xb0a3_30a9_23b2_6416, result::<false, 0x80202018>),
        (0x8020_2018, 4) => (0x86a7_892b_0204_cbca, devices::advance),
        (0x8020_2028, 3) => (0xb4d3_3a28_6f66_c3ce, devices::missing),
        (0x8020_2034, 2) => (0x24ba_76cd_d2c8_01f9, devices::allocate),
        (0x8020_203c, 3) => (0xf5bc_065a_0b01_e6eb, devices::allocated),
        (0x8020_2068, 2) => (0xb1fb_9ff2_794e_ab51, devices::absent::<25, 0x80202080>),
        (0x8020_2080, 4) => (0xf6a8_2ce9_64ac_071d, devices::clear::<30, 53, 65>),
        (0x8020_2090, 2) => (0xdde9_0c7d_9a4f_4620, devices::absent::<26, 0x802020c0>),
        (0x8020_20c0, 2) => (0x04b0_d8dd_c207_3a83, devices::absent::<27, 0x802020dc>),
        (0x8020_20dc, 4) => (0xc9e8_4937_fab3_655b, devices::clear::<30, 119, 8>),
        (0x8020_20ec, 6) => (0x1d41_e88b_eb9b_2cb9, devices::values),
        (0x8020_2104, 7) => (0xb768_4227_f16e_6382, devices::payload),
        (0x8020_2120, 3) => (0x3ab9_e6d6_af47_89d4, devices::done),
        (0x8020_212c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8020_2288, 15) => (0x4fc8_0b85_8890_61f8, devices::scan),
        (0x8020_22b8, 3) => (0x37e7_e22a_a4d3_452f, devices::busy),
        (0x8020_22c4, 6) => (0x9474_b028_445c_3cab, devices::slot),
        (0x8020_22dc, 3) => (0xf5a3_0bbd_b502_1a32, devices::next),
        (0x8020_22e8, 2) => (0x99fc_0729_e19f_05be, devices::present),
        (0x8020_22f8, 4) => (0x7d9c_2147_a627_856f, devices::clear::<31, 0, 136>),
        (0x8020_2308, 6) => (0x9f66_377d_2e43_34f2, devices::inquiry),
        (0x8020_2320, 3) => (0x2ab2_79b9_535a_2244, devices::response),
        (0x8020_2340, 6) => (0x5786_33cc_4269_cf42, devices::class),
        (0x8020_2358, 4) => (0x7b5b_716c_4e9f_a90a, devices::address),
        (0x8020_2368, 2) => (0x6898_5628_e8cd_b777, devices::handle),
        (0x8020_2370, 14) => (0xbfd2_6be1_6ece_a24f, devices::publish),
        (0x8020_2680, 10) => (0x7b0b_893d_070c_4440, reset::init),
        (0x8020_26a8, 24) => (0xb288_26dc_1f2f_1f2c, reset::defaults),
        (0x8020_270c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8020_2720, 6) => (0x2672_0854_35ce_f8ad, reset::database),
        (0x8020_273c, 5) => (
            0x1bda_715c_9ee6_62ba,
            reset::pending::<0x5a8, 0x80202768, 3>,
        ),
        (0x8020_2768, 5) => (
            0x44db_b357_306e_ef36,
            reset::pending::<0x5c4, 0x80202794, 3>,
        ),
        (0x8020_2794, 5) => (
            0xe2c7_9c31_8a26_82e2,
            reset::pending::<0x5e0, 0x802027c0, 3>,
        ),
        (0x8020_27c0, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8020_27d0, 11) => (0xd07b_eb66_c706_2f85, reset::request),
        (0x8020_280c, 11) => (0x3930_4873_7a17_1de3, reset::arm),
        (0x8020_283c, 3) => (0xefcd_689b_bffb_6ca7, reset::notify),
        (0x8020_2854, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8020_2914, 7) => (0xb488_71e4_5b28_aab9, reset::up),
        (0x8020_2930, 12) => (0x4295_7c5c_1534_5822, reset::channels),
        (0x8020_2984, 5) => (0x6cfe_5678_185c_15f2, reset::supported),
        (0x8020_29b4, 5) => (0x4e0c_b117_6c1b_569f, reset::first),
        (0x8020_29c8, 3) => (0xf68b_696e_6898_aaba, reset::last),
        (0x8020_2a04, 7) => (0x1aeb_5ca2_dd2c_e4c6, reset::done),
        (0x8020_2a20, 8) => (0xcc32_ae4f_cd54_c188, reset::timeout),
        (0x8020_2a40, 5) => (0x3c03_9a68_1ee5_817d, reset::phase),
        (0x8020_2a68, 2) => (0xce2f_15cb_d1c1_d3ab, reset::retry),
        (0x8020_2ca0, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8020_2cb8, 10) => (0xb95d_9e19_bb99_01c4, reset::complete),
        (0x8020_2cf4, 5) => (
            0x77b9_6c40_cdf8_ccf5,
            reset::pending::<0x620, 0x80202d20, 31>,
        ),
        (0x8020_2d20, 3) => (0x7507_c759_01e9_86cb, reset::state::<false, 0x80202e64>),
        (0x8020_2d30, 14) => (0x077d_c711_eb95_2af0, reset::scan_defaults),
        (0x8020_2d7c, 4) => (0xe3ac_1995_ef95_6f59, timer::<31>),
        (0x8020_2d8c, 2) => (0x6837_3a8e_9494_8505, reset::packet),
        (0x8020_2d94, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x80202da0>),
        (0x8020_2da0, 6) => (0x24aa_dcf8_b39c_914c, reset::copy),
        (0x8020_2db8, 3) => (0x9bd4_7166_2c7b_9877, reset::state::<true, 0x80202de4>),
        (0x8020_2dc4, 2) => (0xb94c_9c4f_05d0_2455, reset::starting::<0x80202de4>),
        (0x8020_2dcc, 2) => (0x6836_fa8e_9494_1845, reset::packet),
        (0x8020_2dd4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x80202de4>),
        (0x8020_2ddc, 2) => (0x0e8f_91ad_a1d0_d66e, reset::write_class),
        (0x8020_2de4, 3) => (0xd454_2f5e_91cc_9b6d, reset::name),
        (0x8020_2df0, 3) => (0x9bd4_a166_2c7b_ea07, reset::state::<true, 0x80202e4c>),
        (0x8020_2dfc, 2) => (0xb94c_4c4f_05cf_9c65, reset::starting::<0x80202e4c>),
        (0x8020_2e04, 2) => (0x6837_c28e_9495_6c1d, reset::packet),
        (0x8020_2e0c, 3) => (0x7867_6251_c86c_549a, reset::allocated),
        (0x8020_2e18, 2) => (0x09ca_2cc6_cf06_6d83, reset::same),
        (0x8020_2e40, 3) => (0xbb2f_7a16_c0be_a14c, reset::write_name),
        (0x8020_2e4c, 6) => (0x8214_7f3f_c4bd_5746, reset::parameters),
        (0x8020_2e64, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8020_2e7c, 6) => (0xbd68_bf97_dc62_9f41, replies::start::<false>),
        (0x8020_2e94, 16) => (0x0f09_0da3_e25d_6138, replies::buffers),
        (0x8020_2ed4, 5) => (0xebf4_fcc8_a825_26d7, replies::host),
        (0x8020_2ee8, 7) => (0x74ed_fe5c_3f13_9822, replies::advance),
        (0x8020_2f18, 4) => (0xb5ef_206a_34e7_9833, timer::<3>),
        (0x8020_2f34, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8020_2f44, 8) => (0x3062_35c9_5394_c666, replies::start::<true>),
        (0x8020_2f64, 25) => (0xde47_8682_41c8_6179, replies::version),
        (0x8020_2fdc, 4) => (0xb5ee_e46a_34e7_323f, timer::<3>),
        (0x8020_2ff0, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
