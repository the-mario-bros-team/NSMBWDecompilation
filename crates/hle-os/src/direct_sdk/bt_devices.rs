//! E1 device manager notifications and HID host records.
use super::bt_commands::packet::{self, hh};
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};
mod device;
pub(super) mod host;
mod links;
mod manager;
mod message;
mod slots;
#[cfg(test)]
mod tests;
const HIGH: u32 = 0x803d_0000;
const DM: u32 = HIGH + 0x1814;
pub(super) const HID: u32 = HIGH + 0x1948;
const ZERO: u32 = 0x8000_46b4;
const ALLOC: u32 = 0x801f_6fb0;
const SEND: u32 = 0x801f_a850;
const COPY: u32 = 0x801f_a3a4;
const COMPARE: u32 = 0x801f_a3d8;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_c398, 7) => (0xf526_08c5_debb_df9c, links::complete),
        (0x801f_c404, 6) => (0xbb14_d6cb_a268_501f, links::done),
        (0x801f_c41c, 5) => (0x275e_b0cd_cc82_c45c, links::local),
        (0x801f_c430, 4) => (0x7b0b_dc8c_d70a_58af, links::dispatch),
        (0x801f_c574, 10) => (0x520c_ad81_a164_9fa2, links::request),
        (0x801f_c59c, 3) => (0x524b_9847_c1f4_e81d, allocated::<0x801f_c5c8>),
        (0x801f_c5a8, 3) => (0x220e_1681_4df1_18f1, links::copy),
        (0x801f_c5b4, 5) => (0x2253_a947_d20d_3bcc, links::publish),
        (0x801f_c5c8, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_c5e4, 10) => (0x317c_59b4_b877_4f60, links::change),
        (0x801f_c60c, 4) => (0x14dd_ee71_01b7_a57f, links::start),
        (0x801f_c61c, 5) => (0xd630_b585_5af7_2507, links::compare),
        (0x801f_c630, 2) => (0xd773_10b6_4e47_075b, result::<true, 0x801f_c64c>),
        (0x801f_c638, 5) => (
            0x0c27_2ef4_ba14_301e,
            links::scan::<29, 30, true, 0x801f_c61c>,
        ),
        (0x801f_c63c, 4) => (
            0xbcc0_8a9e_ccb2_9719,
            links::scan::<29, 30, false, 0x801f_c61c>,
        ),
        (0x801f_c64c, 6) => (0x3ac0_2414_21cf_b164, links::match_slot),
        (0x801f_c664, 4) => (0xbecf_c44b_9a12_beb9, links::append),
        (0x801f_c674, 15) => (0x156a_deb9_8728_59ce, links::commit),
        (0x801f_c6b0, 5) => (0xd2d5_03d7_9948_9eb8, links::notify),
        (0x801f_c848, 7) => (0xcda9_a4e0_386e_4fff, pop::<304, 29>),
        (0x801f_ca3c, 8) => (0x94bb_35f3_4b4d_c568, links::compress),
        (0x801f_ca5c, 4) => (0xd76d_23fb_27b5_02bd, links::table),
        (0x801f_ca6c, 7) => (0x6d00_b8fe_0b54_eb33, links::entry::<false>),
        (0x801f_ca88, 2) => (0x73c7_cc81_9195_c27f, links::wildcard::<0x801f_cb9c>),
        (0x801f_ca90, 3) => (0x560b_5b1e_1595_5982, links::id),
        (0x801f_cb9c, 4) => (0x84c0_2d3f_32a7_362a, links::walk::<9, true, 0x801f_ca6c>),
        (0x801f_cba0, 3) => (0xf257_e08a_b63f_d060, links::walk::<9, false, 0x801f_ca6c>),
        (0x801f_cc58, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_cc74, 5) => (0x8d9c_430b_2ea7_4261, enter::<32, 0x802d_cd70>),
        (0x801f_cc88, 5) => (0xb5d7_509e_2839_1100, links::remove),
        (0x801f_cc9c, 4) => (0x4813_4991_7ac1_4e37, links::first),
        (0x801f_ccac, 5) => (0x6f31_2c87_f477_698f, links::search),
        (0x801f_ccc0, 2) => (0xb0a2_b4a9_23b1_9162, result::<false, 0x801f_cd50>),
        (0x801f_ccc8, 7) => (0x9cab_8d55_d8c3_458f, links::mark),
        (0x801f_cce4, 7) => (0xc44c_99dd_dc8b_fffa, links::entry::<true>),
        (0x801f_cd00, 2) => (0x73c4_6e81_9192_ecee, links::wildcard::<0x801f_cd3c>),
        (0x801f_cd3c, 4) => (0x768b_4d2e_823f_c89b, links::walk::<4, true, 0x801f_cce4>),
        (0x801f_cd40, 3) => (0x9646_c32e_27d3_4ad9, links::walk::<4, false, 0x801f_cce4>),
        (0x801f_cd50, 5) => (
            0x3d73_b93f_f088_4565,
            links::scan::<27, 29, true, 0x801f_ccac>,
        ),
        (0x801f_cd54, 4) => (
            0x82b3_87d2_a465_f5fc,
            links::scan::<27, 29, false, 0x801f_ccac>,
        ),
        (0x801f_cd64, 2) => (0x6ae6_c627_1034_b85a, leave::<32, 0x802d_cdbc>),
        (0x801f_cd6c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_ce70, 10) => (0x4b14_4629_7492_b736, manager::enable),
        (0x801f_ce9c, 3) => (0xbf72_acf3_af85_3a93, manager::register::<1, 0x4ca0>),
        (0x801f_cea8, 3) => (0x6928_63c8_2f3d_5e1a, manager::register::<2, 0x4c98>),
        (0x801f_ceb8, 2) => (0x483e_ea81_9267_535c, allocate::<12>),
        (0x801f_cec0, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x801f_cee0>),
        (0x801f_cec8, 4) => (0x60d7_c206_72e5_8ccb, manager::publish),
        (0x801f_ced8, 2) => (0x0577_f872_71e6_daad, manager::ok),
        (0x801f_cee4, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801f_cf30, 5) => (0x9a06_4102_7391_ea58, manager::lock),
        (0x801f_cf48, 2) => (0xf275_f0f2_ad3d_1eb5, manager::unlock),
        (0x801f_cf50, 6) => (0xf5bc_5a1d_146c_bc8b, manager::status),
        (0x801f_cf68, 8) => (0x772b_b850_f3f6_969e, manager::name),
        (0x801f_cf88, 3) => (0x524b_9847_c1f4_e81d, allocated::<0x801f_cfb4>),
        (0x801f_cf94, 6) => (0x5281_8701_f1e8_807d, manager::copy),
        (0x801f_cfac, 2) => (0x6a5c_113d_69c2_66b1, manager::send),
        (0x801f_cfb4, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_cfcc, 9) => (0x3e68_27ca_f09b_1cde, manager::flags),
        (0x801f_cff0, 2) => (0xd773_10b6_4e47_075b, result::<true, 0x801f_d00c>),
        (0x801f_cff8, 5) => (0x0fee_49d9_4895_4bc2, manager::visibility),
        (0x801f_d00c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_d16c, 5) => (0x3141_cc07_1f2c_ca9f, enter::<48, 0x802d_cd74>),
        (0x801f_d180, 9) => (0xefdc_2297_5acf_b328, manager::new_device),
        (0x801f_d1a4, 2) => (0x04b0_68dd_c206_7c33, manager::optional),
        (0x801f_d214, 7) => (0xad9b_50d5_847b_d359, manager::add),
        (0x801f_d230, 2) => (0x6cae_f25a_da42_db1b, manager::added),
        (0x801f_d238, 5) => (0x2003_ff4c_da12_5af6, manager::convert),
        (0x801f_d24c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801f_d2dc, 21) => (0x4af8_bd4c_68b9_d80d, manager::begin),
        (0x801f_d310, 8) => (0x6943_2ce9_e7a1_40c9, manager::action),
        (0x801f_d330, 5) => (0xe946_4e78_885a_fd1b, manager::invoke),
        (0x801f_d344, 3) => (0xedbb_c48b_461c_2cd5, manager::next),
        (0x801f_d350, 9) => (0xf96a_43db_5b07_bd89, manager::handled),
        (0x801f_d43c, 8) => (0x0f14_c71c_0866_3ca9, manager::power),
        (0x801f_d45c, 4) => (0x2d4a_edca_25aa_1ba9, manager::profiles),
        (0x801f_d494, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_de58, 10) => (0x1d3b_35af_06db_4a14, slots::start),
        (0x801f_de80, 5) => (0x0587_ae18_c754_6583, slots::clear),
        (0x801f_de94, 3) => (0x43d6_6fa3_3a98_c13e, slots::config),
        (0x801f_dea0, 3) => (0x2f3c_1703_d753_4bac, slots::bind),
        (0x801f_deac, 2) => (0x1fb5_7d02_a377_7e2c, slots::enabled),
        (0x801f_deb4, 32) => (0x92da_f909_3eb4_14c8, slots::first),
        (0x801f_dee0, 32) => (0xb0a2_7d30_1aa7_460c, slots::second),
        (0x801f_df34, 24) => (0x414f_6d4a_21ea_9a4e, slots::tail::<9>),
        (0x801f_df60, 13) => (0x00bd_8cf2_2073_297d, slots::tail::<20>),
        (0x801f_df94, 7) => (0x78a5_6df6_0f81_f5e5, slots::notify),
        (0x801f_dfb0, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_e60c, 9) => (0x4ac6_456d_e605_15c9, device::complete),
        (0x801f_e630, 3) => (0x9cde_7258_e542_999d, device::handle::<30, 0x801f_e640>),
        (0x801f_e640, 4) => (0xc5c6_f393_7817_52de, device::clear),
        (0x801f_e650, 4) => (0xb1ac_aba8_5e13_20a4, device::address),
        (0x801f_e660, 10) => (0x4d47_ec63_8393_22ac, device::publish),
        (0x801f_e688, 4) => (0xacaa_ee54_e1d7_d530, activity::<0x801f_a4a8>),
        (0x801f_e698, 3) => (0xec22_24c5_2d0e_962f, device::mode),
        (0x801f_e6f4, 7) => (0xd1c2_dfad_e08e_a392, device::notify),
        (0x801f_e710, 9) => (0x3e7a_1fa5_ece1_5a8a, device::done),
        (0x801f_e734, 9) => (0xc4cd_7d63_6ffd_2666, device::open),
        (0x801f_e758, 3) => (0x92c4_116c_6150_48d0, device::handle::<5, 0x801f_e768>),
        (0x801f_e768, 3) => (0x1884_49b9_e9dd_b18a, device::trace),
        (0x801f_e784, 3) => (0xc763_998d_26f6_41d3, device::protocol),
        (0x801f_e790, 4) => (0xc0e6_9b16_0001_d187, device::route),
        (0x801f_e7d4, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801f_e7ec, 16) => (0x9a82_67d5_f08c_ecb0, device::data),
        (0x801f_e82c, 2) => (0x7465_8e06_00fd_1f19, device::release),
        (0x801f_e834, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_eec0, 14) => (0xb510_13ff_a645_b646, message::event),
        (0x801f_eefc, 2) => (0xd82d_1d21_69e9_9e40, message::kind),
        (0x801f_ef08, 3) => (0x7a19_1912_1d9e_c2a3, message::copy),
        (0x801f_ef14, 3) => (0xb7d3_8726_3ec5_26eb, message::available),
        (0x801f_ef20, 4) => (0x1c71_4447_5593_f76c, message::find),
        (0x801f_ef30, 2) => (0x1fb5_ed02_a378_3c7c, message::status),
        (0x801f_ef38, 10) => (0x39b0_fa89_ac9d_535b, message::install),
        (0x801f_ef60, 7) => (0x5ccc_0f92_487c_0859, message::index),
        (0x801f_eff0, 7) => (0xa64b_2d32_1ec2_4114, message::notify),
        (0x801f_f00c, 6) => (0x88f2_a3d6_20a4_1c5e, pop::<32, 30>),
        (0x801f_f140, 20) => (0xa8e9_7cc3_1c59_c4e3, message::write),
        (0x801f_f190, 2) => (0xd51e_4d5e_b64d_2916, message::success),
        (0x801f_f21c, 3) => (0x29f4_3563_5454_e5c1, message::report),
        (0x801f_f250, 3) => (0x89b3_4ccd_1ec6_5bd1, message::subtype),
        (0x801f_f284, 3) => (0xe62c_40ec_6249_4dd3, message::command),
        (0x801f_f290, 4) => (0xacb5_da54_e1e1_bab9, activity::<0x801f_a698>),
        (0x801f_f2a0, 4) => (0xacb5_9e54_e1e1_54c5, activity::<0x801f_a664>),
        (0x801f_f2ec, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_f308, 17) => (0xccdd_c638_1833_3abd, message::begin),
        (0x801f_f3c4, 2) => (0x97e0_911a_7a2f_955d, message::range),
        (0x801f_f3cc, 6) => (0x4812_d920_4ee0_c066, message::lookup),
        (0x801f_f3e4, 2) => (0x87ab_8999_5cba_5502, message::tag::<0x1702>),
        (0x801f_f3f4, 2) => (0xd66e_d86d_31b8_8ad4, message::tag::<0x1704>),
        (0x801f_f550, 2) => (0x4753_65db_c534_5844, message::supported),
        (0x801f_f558, 2) => (0x6e17_e4d6_7746_ffae, allocate::<24>),
        (0x801f_f560, 2) => (0xd773_14b6_4e47_0e27, result::<true, 0x801f_f580>),
        (0x801f_f568, 6) => (0xb100_5f65_d8d6_77a0, message::send),
        (0x801f_f580, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn allocated<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3] as i32;
    c.gpr[31] = addr as u32;
    branch(c, addr.cmp(&0), addr == 0, TARGET, 12)
}
fn allocate<const SIZE: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = SIZE;
    call(c, ALLOC, c.pc + 8)
}
fn activity<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[4] = host::application(m, c.gpr[29])?;
    c.gpr[5] = c.gpr[29].wrapping_add(8);
    c.gpr[3] = 23;
    call(c, TARGET, c.pc + 16)
}
fn after_byte(m: &Mem, source: u32, dest: u32, value: u8) -> Option<u32> {
    let field = m.ram(source, 4)?;
    let target = &m.ram(dest, 1)?[0];
    let mut bytes: [u8; 4] = field.try_into().ok()?;
    if let Some(i) = field.iter().position(|b| std::ptr::eq(b, target)) {
        bytes[i] = value;
    }
    Some(u32::from_be_bytes(bytes))
}
