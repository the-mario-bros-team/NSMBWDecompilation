//! E1 controller configuration, event delivery and discovery.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};
mod database;
mod features;
mod local;
mod modes;
mod records;
mod scan;
#[cfg(test)]
mod tests;
mod vendor;
const BTM: u32 = 0x803d_1b78;
const LEVEL: u32 = BTM + 0x27c0;
const COPY: u32 = 0x8000_4364;
const CLEAR: u32 = 0x8000_46b4;
const ALLOC: u32 = 0x801f_7150;

fn write_half(m: &mut Mem, p: u32, v: u32) -> Option<()> {
    m.ram(p, 2)?;
    m.write_u16(p, v as u16).ok()
}
fn masked(c: &mut Cpu, value: u32, set: bool, target: u32, next: u32) -> Option<u32> {
    c.gpr[0] = value;
    branch(c, value.cmp(&0), (value != 0) == set, target, next)
}
fn zero<const REG: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == EQ, TARGET, 8)
}
fn packet(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    call(c, ALLOC, c.pc + 8)
}
fn outcome<const VALUE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE;
    Some(TARGET)
}
fn success<const SIZE: u32, const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = pop::<SIZE, FIRST>(c, m)?;
    c.gpr[3] = 0;
    Some(next)
}
pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8020_3000, 5) => (0x82dd_720b_27fa_52b9, enter::<32, 0x802dcd74>),
        (0x8020_3014, 10) => (0xf6a8_ae15_b1f2_74ab, features::start),
        (0x8020_303c, 22) => (0x8f5b_5b65_3160_a77d, features::install),
        (0x8020_3094, 5) => (0x1e0e_771b_7e00_815e, features::multi_slot),
        (0x8020_30a8, 10) => (0x7cbd_50bf_ef40_6c60, features::version),
        (0x8020_30d0, 3) => (
            0x1a33_19b3_587d_627d,
            features::test::<3, 2, true, 0x802030e8>,
        ),
        (0x8020_30e8, 3) => (
            0x6159_bf3c_45ce_4fb3,
            features::test::<3, 4, true, 0x80203108>,
        ),
        (0x8020_3108, 3) => (
            0x81e5_08a2_0655_f589,
            features::test_saved::<3, 2, true, 0x8020311c>,
        ),
        (0x8020_311c, 3) => (
            0x4341_0bd4_c292_80d9,
            features::test::<4, 128, true, 0x8020313c>,
        ),
        (0x8020_313c, 3) => (
            0x1bd6_173c_4e42_4695,
            features::test::<5, 1, true, 0x8020315c>,
        ),
        (0x8020_315c, 5) => (0x312a_a06e_61fc_e214, features::trace::<0x80203184>),
        (0x8020_3184, 8) => (0xdde7_56b2_a600_9f13, features::reset_sco),
        (0x8020_31a4, 4) => (0xa7f8_242b_d82d_f6d6, features::first_sco),
        (0x8020_31b4, 5) => (0xfcd7_8793_64b1_cf3d, features::second_sco),
        (0x8020_31c8, 8) => (
            0xd874_2e18_e758_b6fc,
            features::extend_sco::<4, 3, 128, 0x802031fc>,
        ),
        (0x8020_31e8, 8) => (
            0x327e_b0df_8b0f_755e,
            features::extend_sco::<8, 4, 1, 0x8020321c>,
        ),
        (0x8020_3208, 8) => (
            0xd51e_f4c9_01a0_27a4,
            features::extend_sco::<16, 4, 2, 0x8020323c>,
        ),
        (0x8020_3228, 10) => (0xc5c1_eeef_b132_c2da, features::last_sco),
        (0x8020_3250, 5) => (0xac53_ed60_3177_d3e5, features::available),
        (0x8020_3264, 2) => (0x69aa_d366_4407_0ba2, features::high::<5, 0x80203280>),
        (0x8020_3280, 3) => (
            0xc230_1295_e195_3b35,
            features::test_saved::<5, 64, false, 0x802032ac>,
        ),
        (0x8020_328c, 2) => (0x17b6_14a6_b434_505a, features::high::<3, 0x802032c0>),
        (0x8020_32c0, 5) => (0x312a_a06e_61fc_e214, features::trace::<0x802032e8>),
        (0x8020_32e8, 3) => (
            0xc400_b0ef_1e04_4628,
            features::test::<0, 32, false, 0x8020330c>,
        ),
        (0x8020_32f4, 6) => (0x7421_a6ba_0238_46df, features::policy::<1, 0x80203320>),
        (0x8020_3320, 3) => (
            0x5e78_aa8d_755b_3cb6,
            features::test::<0, 64, false, 0x80203344>,
        ),
        (0x8020_332c, 6) => (0xf5f4_08f4_f3fc_90da, features::policy::<2, 0x80203358>),
        (0x8020_3358, 3) => (
            0xa75c_c6a7_b81a_201c,
            features::test::<0, 128, false, 0x8020337c>,
        ),
        (0x8020_3364, 6) => (0x4c1d_6246_85c7_2550, features::policy::<4, 0x80203390>),
        (0x8020_3390, 3) => (
            0x06c2_e13c_ecc3_2d48,
            features::test::<1, 1, false, 0x802033b4>,
        ),
        (0x8020_339c, 6) => (0x6cac_39de_bdf2_dc74, features::policy::<8, 0x802033c8>),
        (0x8020_33cc, 5) => (0x5af9_f4de_e4cf_4db2, features::channel),
        (0x8020_3488, 3) => (
            0x16ea_430f_7ef6_a06f,
            features::test::<3, 64, false, 0x8020349c>,
        ),
        (0x8020_3494, 2) => (0xfba9_f21c_d9e8_358d, features::enable::<0x80204520>),
        (0x8020_349c, 2) => (0xfb98_1a1c_d9d8_5352, features::enable::<0x80204470>),
        (0x8020_34a4, 2) => (0xfb98_621c_d9d8_cdaa, features::enable::<0x802043c0>),
        (0x8020_34ac, 5) => (0xf919_b896_aac5_8a96, features::listener),
        (0x8020_34cc, 2) => (0x49f8_d5c0_80e4_cf56, zero::<28, true, 0x802034e4>),
        (0x8020_34d4, 4) => (0x9a5a_7b36_dc3e_4493, features::notify),
        (0x8020_34e4, 2) => (0x5281_7b27_02d6_16b3, leave::<32, 0x802dcdc0>),
        (0x8020_34ec, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_34fc, 9) => (0xbd19_b6b9_4ad8_26c5, local::name),
        (0x8020_3528, 5) => (0x9ff1_c0df_9285_d5ec, local::ready),
        (0x8020_3544, 2) => (0x6826_828e_9486_8c2a, packet),
        (0x8020_354c, 3) => (0x524b_3447_c1f4_3e31, local::allocated),
        (0x8020_3558, 2) => (0x08d7_4024_9766_cd84, local::same),
        (0x8020_3560, 4) => (0x4a9b_482e_e48a_f929, local::clear),
        (0x8020_3570, 4) => (0xf6b0_8781_230c_1fed, local::copy),
        (0x8020_3580, 3) => (0x2c1b_8877_db3f_4ac3, local::send),
        (0x8020_358c, 2) => (0xfb73_111c_d9b9_27ca, outcome::<1, 0x80203598>),
        (0x8020_3598, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8020_3640, 5) => (0x55a8_faf3_bbba_e3b0, local::address),
        (0x8020_3654, 6) => (0x63b2_2726_3056_f93e, local::notify),
        (0x8020_366c, 5) => (0x5323_3d6a_ff84_eb62, success::<16, 32>),
        (0x8020_3680, 3) => (0xa224_e6e5_10e4_3a92, local::status),
        (0x8020_368c, 15) => (0x1a3e_013b_da77_3359, local::reverse),
        (0x8020_3714, 12) => (0x4ca6_7440_249e_8010, local::class),
        (0x8020_3744, 3) => (0x54fa_619f_4fd5_bf45, local::active),
        (0x8020_3758, 2) => (0x6815_328e_9477_9107, packet),
        (0x8020_3760, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x80203778>),
        (0x8020_3768, 2) => (0xea0f_ca47_09b4_cbc7, local::send_class),
        (0x8020_3770, 2) => (0x0577_f872_71e6_daad, outcome::<0, 0x8020377c>),
        (0x8020_377c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x8020_3794, 4) => (0x427b_117b_7c47_0cc5, local::get_class),
        (0x8020_37b4, 6) => (0xdb7f_4e79_56d5_bdc4, local::listener),
        (0x8020_37cc, 5) => (0x82f8_ae0b_2811_8065, enter::<32, 0x802dcd74>),
        (0x8020_37e0, 9) => (0x313c_13d1_dddf_517b, vendor::arguments),
        (0x8020_3820, 5) => (0x608a_1a1d_82a2_ab8c, vendor::busy),
        (0x8020_385c, 3) => (0xe7d6_f596_efdc_7fdd, vendor::allocate),
        (0x8020_3868, 2) => (0xd773_38b6_4e47_4b53, result::<true, 0x802038ac>),
        (0x8020_3870, 3) => (0xe6f5_889b_2d78_f7b8, vendor::register),
        (0x8020_387c, 6) => (0x4611_d6ba_3827_ff4a, vendor::send),
        (0x8020_3894, 2) => (0xf5dc_ee7b_c6c0_3b74, zero::<30, true, 0x802038a4>),
        (0x8020_389c, 2) => (0xfb73_191c_d9b9_3562, outcome::<1, 0x802038b0>),
        (0x8020_38b0, 2) => (0x5278_1327_02ce_c476, leave::<32, 0x802dcdc0>),
        (0x8020_38b8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_38c8, 14) => (0xeb35_a42b_fce0_95e1, vendor::complete),
        (0x8020_3900, 4) => (0x4b4c_053c_f0e2_f59e, vendor::header),
        (0x8020_3910, 4) => (0x5860_4e06_3f08_de88, vendor::notify),
        (0x8020_3920, 5) => (0x8ba8_0dc3_6552_971f, pop::<288, 31>),
        (0x8020_3934, 5) => (0x84cb_3502_a2ac_af03, vendor::listener),
        (0x8020_3958, 5) => (0x5ad3_e8f2_5043_a34e, vendor::install),
        (0x8020_3a04, 10) => (0xd4ea_0d5b_5dc5_58f6, local::timeout),
        (0x8020_3a44, 12) => (0x6fca_309c_42a6_5bf8, local::convert),
        (0x8020_3a74, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x80203a8c>),
        (0x8020_3a7c, 2) => (0xd413_a599_8015_d342, local::write),
        (0x8020_3a84, 2) => (0x0577_f872_71e6_daad, outcome::<0, 0x80203a90>),
        (0x8020_3a90, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8020_3aa4, 14) => (0x64f6_9e12_e8fc_8a7e, records::read),
        (0x8020_3ae4, 2) => (0xb0a3_34a9_23b2_6ae2, result::<false, 0x80203af4>),
        (0x8020_3aec, 7) => (0x63e2_06cd_dbbb_8d97, records::all),
        (0x8020_3b2c, 2) => (0x6811_f68e_9474_f53c, packet),
        (0x8020_3b34, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x80203b5c>),
        (0x8020_3b3c, 6) => (0x251e_cf8d_cfdf_6278, records::submit),
        (0x8020_3b54, 2) => (0x0577_f872_71e6_daad, outcome::<0, 0x80203b60>),
        (0x8020_3b60, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8020_3d1c, 10) => (0x001a_d6d9_fe85_e5d4, records::complete),
        (0x8020_3d44, 17) => (0xb2de_4147_c8da_07ba, records::reply),
        (0x8020_3d88, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8020_3e5c, 8) => (0xbdbe_8018_df76_3a60, records::event),
        (0x8020_3e7c, 3) => (0x83b8_f350_d708_e52f, records::begin),
        (0x8020_3e88, 32) => (0x4a3f_e8d3_fddd_c954, records::stage),
        (0x8020_3f08, 32) => (0xac27_568f_bf95_3bed, records::reverse),
        (0x8020_3f88, 18) => (0xd42c_5fba_e496_d173, records::tail),
        (0x8020_3fc0, 4) => (0x7b19_3c17_be4c_a824, records::count),
        (0x8020_3fd0, 2) => (0xffb2_1942_eb59_43fb, records::notify),
        (0x8020_3fd8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_4008, 12) => (0x2806_1afe_2247_cf96, database::start),
        (0x8020_4038, 13) => (0x24e4_90d5_c2f0_6d9b, database::register),
        (0x8020_406c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8020_4080, 8) => (0x3c4e_e1bb_78f2_9cf3, database::reset),
        (0x8020_40a0, 3) => (0xc330_280a_4c6e_4545, database::pending),
        (0x8020_40d0, 8) => (0x1c50_c586_5476_6f32, database::clear),
        (0x8020_40f0, 13) => (0x24e4_c8d5_c2f0_ccc3, database::register),
        (0x8020_4124, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8020_413c, 5) => (0x2fc2_1407_1de7_0a10, enter::<48, 0x802dcd74>),
        (0x8020_4150, 6) => (0x8dd5_3db1_49ff_cc37, modes::discover),
        (0x8020_4180, 5) => (0x5997_90ba_2cc7_c798, modes::state::<0x8020419c>),
        (0x8020_419c, 2) => (0xf5e8_b146_31ff_0017, zero::<4, false, 0x802041a8>),
        (0x8020_41a4, 3) => (0x7c8a_118c_db4d_34a1, modes::interval::<27, 0x802041b4>),
        (0x8020_41b0, 6) => (0xa55b_4f6c_16ba_053d, modes::window::<28, 0x802041e8>),
        (0x8020_41e8, 2) => (0x1750_ef32_2435_0b9b, zero::<31, true, 0x80204220>),
        (0x8020_4220, 2) => (0x1750_b332_2434_a5a7, zero::<31, true, 0x80204294>),
        (0x8020_4294, 5) => (0x3fd0_7a57_81c0_81b4, modes::saved_interval),
        (0x8020_42a8, 3) => (0x679b_6858_1453_127b, modes::saved_window),
        (0x8020_42ec, 2) => (0x67f6_c68e_945d_dbf4, packet),
        (0x8020_42f4, 2) => (0xd772_f0b6_4e46_d0fb, result::<true, 0x80204330>),
        (0x8020_42fc, 5) => (0x5b3c_ca03_63eb_c8c2, modes::connection),
        (0x8020_4310, 7) => (0x87cf_8fad_e2e7_7507, modes::publish::<true>),
        (0x8020_4318, 5) => (0xbd72_7ea1_2c22_636c, modes::publish::<false>),
        (0x8020_433c, 10) => (0xaff0_311a_9704_0ce1, modes::class),
        (0x8020_43a4, 3) => (0xe43b_e113_3303_2739, modes::done::<48>),
        (0x8020_43b0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8020_43c0, 8) => (0x7afa_d0ba_28bf_1959, scan::start::<30, 0x802043f0>),
        (0x8020_43e0, 2) => (0x769c_9bef_62e9_468c, scan::one::<0x802043f0>),
        (0x8020_43f0, 5) => (0xbc2c_4d8d_09fc_3c3f, scan::supported::<16, 31, 0x8020440c>),
        (0x8020_440c, 3) => (0xa2d3_280f_bc39_c3ec, scan::cached::<0x16a4, 0x80204454>),
        (0x8020_441c, 2) => (0x38db_c506_254f_b579, scan::low::<false, 0x8020444c>),
        (0x8020_4424, 2) => (0x67ec_de8e_9455_b037, packet),
        (0x8020_442c, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x80204444>),
        (0x8020_4434, 2) => (0xde26_cdc8_ab8b_3560, scan::send::<0x8020f1c4>),
        (0x8020_443c, 2) => (0x34d6_e819_c037_ab01, scan::save::<0x16a4, 0x80204454>),
        (0x8020_4454, 7) => (0x1aeb_5ca2_dd2c_e4c6, success::<16, 30>),
        (0x8020_4470, 8) => (0x7afa_d0ba_28bf_1959, scan::start::<30, 0x802044a0>),
        (0x8020_4490, 2) => (0x769c_9bef_62e9_468c, scan::one::<0x802044a0>),
        (0x8020_44a0, 5) => (0x9d52_39b1_43f8_5d65, scan::supported::<32, 31, 0x802044bc>),
        (0x8020_44bc, 3) => (0x4641_c953_86bd_f326, scan::cached::<0x16a6, 0x80204504>),
        (0x8020_44cc, 2) => (0x38db_c506_254f_b579, scan::low::<false, 0x802044fc>),
        (0x8020_44d4, 2) => (0x67ef_b28e_9457_9b4a, packet),
        (0x8020_44dc, 2) => (0xd773_0cb6_4e47_008f, result::<true, 0x802044f4>),
        (0x8020_44e4, 2) => (0xde27_3dc8_ab8b_f3b0, scan::send::<0x8020f224>),
        (0x8020_44ec, 2) => (0x1bce_413f_623c_d6cb, scan::save::<0x16a6, 0x80204504>),
        (0x8020_4504, 7) => (0x1aeb_5ca2_dd2c_e4c6, success::<16, 30>),
        (0x8020_4520, 7) => (0x245b_dc1c_a0ab_6692, scan::start::<31, 0x8020454c>),
        (0x8020_453c, 2) => (0x769c_9bef_62e9_468c, scan::one::<0x8020454c>),
        (0x8020_454c, 5) => (0x10c4_e313_1204_0823, scan::supported::<64, 3, 0x80204568>),
        (0x8020_456c, 2) => (0x1fb6_2502_a378_9ba4, scan::low::<true, 0x8020457c>),
        (0x8020_457c, 2) => (0x67e5_1a8e_944e_447d, packet),
        (0x8020_4584, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x80204598>),
        (0x8020_458c, 2) => (0xd413_0d99_8014_d0fa, scan::inquiry),
        (0x8020_45a0, 6) => (0xeb1a_87b7_0148_4682, success::<16, 31>),
        (0x8020_45b8, 5) => (0x8327_360b_2838_253f, enter::<32, 0x802dcd74>),
        (0x8020_45cc, 8) => (0xb644_e8c9_fcc2_9fa8, modes::connect),
        (0x8020_45ec, 2) => (0x769c_9bef_62e9_468c, scan::one::<0x802045fc>),
        (0x8020_45fc, 5) => (0x5997_90ba_2cc7_c798, modes::state::<0x80204618>),
        (0x8020_4618, 2) => (0xf5e8_b146_31ff_0017, zero::<4, false, 0x80204624>),
        (0x8020_4620, 3) => (0x2165_98f6_8cb5_c401, modes::interval::<28, 0x80204630>),
        (0x8020_462c, 6) => (0xf5bd_09b5_2669_b09d, modes::window::<29, 0x80204664>),
        (0x8020_4664, 2) => (0x0ea9_83a5_3e20_b1b5, modes::enabled),
        (0x8020_466c, 2) => (0x3cea_a33a_e94f_0ad6, modes::minimum::<28>),
        (0x8020_4674, 2) => (0x76c2_aa93_01e3_a3c7, modes::maximum::<28>),
        (0x8020_467c, 2) => (0xcb2c_3276_81f8_3885, modes::minimum::<29>),
        (0x8020_4684, 2) => (0xdd68_6d44_6d89_5140, modes::maximum::<29>),
        (0x8020_468c, 2) => (0x9e94_a033_4c30_30f6, modes::range),
        (0x8020_469c, 4) => (0xeb81_0f64_b722_75cb, modes::conn_interval::<true>),
        (0x8020_46a0, 3) => (0x7d0d_d839_9cfb_40f4, modes::conn_interval::<false>),
        (0x8020_46ac, 3) => (0x5f8d_de60_edce_435c, modes::conn_window),
        (0x8020_46e8, 2) => (0x67e9_b28e_9453_2f9c, packet),
        (0x8020_46f0, 2) => (0xd772_e0b6_4e46_b5cb, result::<true, 0x8020471c>),
        (0x8020_46f8, 3) => (0xc0df_ac35_10a1_f70d, modes::discovery),
        (0x8020_470c, 3) => (0xf0ff_f934_d15b_d42f, modes::send),
        (0x8020_4724, 3) => (0x16cd_2296_790e_8ced, modes::done::<32>),
        (0x8020_4730, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_4b6c, 13) => (0x836a_a262_4bcc_780c, database::find),
        (0x8020_4bcc, 4) => (0xe83e_5f45_c948_61d9, database::slot::<true>),
        (0x8020_4bd0, 3) => (0xdacd_5da1_e903_d456, database::slot::<false>),
        (0x8020_4bfc, 4) => (
            0x7b44_324f_86c6_b472,
            database::advance::<31, 30, 0x80204bd0>,
        ),
        (0x8020_4c0c, 8) => (0x697d_3ee0_8bdb_aa06, success::<32, 29>),
        (0x8020_4ef0, 5) => (0xce19_81d6_e195_f57b, enter::<288, 0x802dcd74>),
        (0x8020_4f04, 4) => (0x96ed_9914_4cf6_762e, database::cancel),
        (0x8020_4f14, 3) => (0x3576_855e_d5ce_f3e8, database::status),
        (0x8020_4f54, 3) => (0xd8d7_97dd_c5ab_c137, database::remote),
        (0x8020_4fa4, 3) => (0x576f_b6a6_17b4_7cc1, database::active),
        (0x8020_4fd8, 11) => (0xc82b_ce0b_f9a0_1048, database::clear_flags),
        (0x8020_4ff8, 3) => (0x3cc3_2d44_3fc0_8149, database::empty),
        (0x8020_5024, 4) => (
            0x1ebe_7fec_0297_8099,
            database::advance::<28, 27, 0x80204ff8>,
        ),
        (0x8020_5034, 5) => (0x319a_1e35_9539_49f5, database::callback),
        (0x8020_5054, 9) => (0x4629_c641_690a_0ded, database::finish_reset),
        (0x8020_5078, 4) => (0xf64f_3a69_56b5_c6c2, finish::<288>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
