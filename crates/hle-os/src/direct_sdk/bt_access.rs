//! E1 Bluetooth service access, connection and completion records.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, compare, pop, push, put, result, store, word, Cpu, Mem, Native};
mod access;
mod complete;
mod procedure;
pub(super) mod records;
mod request;
#[cfg(test)]
mod tests;
const BTM: u32 = 0x803d_1b78;
const LEVEL: u32 = BTM + 0x27c0;
const NAMES: u32 = 0x8034_8e10;
const FIND: u32 = 0x8020_2460;
const COPY: u32 = 0x8000_4364;
const EXECUTE: u32 = 0x8020_a0b0;
fn test(c: &mut Cpu, v: u32, set: bool, target: u32, next: u32) -> Option<u32> {
    c.gpr[0] = v;
    branch(c, v.cmp(&0), (v != 0) == set, target, next)
}
fn zero<const REG: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == EQ, TARGET, 8)
}
fn trace<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, LEVEL)?;
    c.gpr[3] = BTM;
    c.gpr[0] = v;
    branch(c, v.cmp(&4), v < 4, TARGET, 20)
}
fn execute<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, EXECUTE, c.pc + 8)
}
fn pending<const REG: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[3] & 255;
    c.gpr[0] = status;
    c.gpr[REG] = c.gpr[3];
    branch(c, status.cmp(&1), status == 1, TARGET, 16)
}
fn listener<const OFFSET: u32, const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = records::listener(m, BTM + OFFSET)?;
    c.gpr[3] = BTM;
    c.gpr[12] = cb;
    branch(c, (cb as i32).cmp(&0), cb == 0, TARGET, 20)
}
fn device<const OFFSET: u32, const VALUE: u32, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = match OFFSET {
        0x7f => records::state(m, c.gpr[31])?,
        0x80 => records::origin(m, c.gpr[31])?,
        0x82 => records::pending(m, c.gpr[31])?,
        _ => return None,
    };
    c.gpr[0] = v;
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, TARGET, 12)
}
fn service_flag<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = records::required(m, c.gpr[31])?;
    c.gpr[3] = flags;
    test(c, flags & 64, false, TARGET, 12)
}
pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8020_815c, 5) => (0x2eeb_c807_1d30_ce03, enter::<48, 0x802dcd68>),
        (0x8020_8170, 8) => (0x1a32_559b_e874_5719, access::lookup::<false>),
        (0x8020_8190, 3) => (0xf5bb_c25a_0b01_735f, access::found::<30, 0x80208200>),
        (0x8020_8200, 10) => (0xb0a9_6dcd_41fc_d77f, access::begin),
        (0x8020_8228, 3) => (0xde30_a854_4bba_0d4b, access::port::<4, 0x80208238>),
        (0x8020_8238, 4) => (0x9dbd_1f5c_1e74_9a29, access::advance::<4, 0x80208258>),
        (0x8020_8248, 3) => (0xde30_a854_4bba_0d4b, access::port::<4, 0x80208258>),
        (0x8020_8258, 4) => (0x9dbd_1f5c_1e74_9a29, access::advance::<4, 0x80208278>),
        (0x8020_8268, 3) => (0xde30_a854_4bba_0d4b, access::port::<4, 0x80208278>),
        (0x8020_8278, 4) => (0x9dbd_1f5c_1e74_9a29, access::advance::<4, 0x80208298>),
        (0x8020_8288, 3) => (0xde30_a854_4bba_0d4b, access::port::<4, 0x80208298>),
        (0x8020_82e8, 2) => (0xf5e8_f546_31ff_73a3, zero::<4, false, 0x80208340>),
        (0x8020_8340, 2) => (0x04b0_e4dd_c207_4ee7, zero::<27, true, 0x80208358>),
        (0x8020_8358, 12) => (0xab02_3e9a_c1b8_e9a2, access::bind),
        (0x8020_837c, 3) => (0xb4cf_3091_99a3_5094, access::occupied),
        (0x8020_8388, 4) => (0x076f_4ffd_1e4f_7a83, access::different::<0x802083b4>),
        (0x8020_83b4, 4) => (0xf04d_fd45_3d6c_0d05, access::advance::<7, 0x802083f0>),
        (0x8020_83c4, 4) => (0x076f_4ffd_1e4f_7a83, access::different::<0x802083f0>),
        (0x8020_83d4, 2) => (0x8de9_fe31_a1f7_ea95, zero::<6, false, 0x80208478>),
        (0x8020_83dc, 2) => (0xee50_62de_2144_bd27, access::compare_slot::<0x802083f0>),
        (0x8020_83e4, 2) => (0xfa61_64fb_8928_39ea, access::seen::<0x802083f0>),
        (0x8020_83f0, 4) => (0xf04d_fd45_3d6c_0d05, access::advance::<7, 0x8020842c>),
        (0x8020_8400, 4) => (0x076f_4ffd_1e4f_7a83, access::different::<0x8020842c>),
        (0x8020_8410, 2) => (0x8de9_ba31_a1f7_7709, zero::<6, false, 0x80208478>),
        (0x8020_842c, 4) => (0xf04d_fd45_3d6c_0d05, access::advance::<7, 0x80208468>),
        (0x8020_843c, 4) => (0x076f_4ffd_1e4f_7a83, access::different::<0x80208468>),
        (0x8020_844c, 2) => (0x8de9_8631_a1f7_1ead, zero::<6, false, 0x80208478>),
        (0x8020_8454, 2) => (0xee50_62de_2144_bd27, access::compare_slot::<0x80208468>),
        (0x8020_845c, 2) => (0xfa61_64fb_8928_39ea, access::seen::<0x80208468>),
        (0x8020_8468, 3) => (0x9eed_cbc2_0a2b_396f, access::next_group),
        (0x8020_8474, 3) => (0x5bf9_d913_2df4_c73b, access::missing),
        (0x8020_8478, 2) => (0x45ec_2eaf_92b9_b7a3, zero::<7, true, 0x802084d0>),
        (0x8020_8480, 5) => (0xeeee_f376_44e8_a1bf, trace::<0x802084a8>),
        (0x8020_84a8, 2) => (0x49f8_ddc0_80e4_dcee, zero::<28, true, 0x802084c8>),
        (0x8020_84b0, 6) => (0xf39f_8287_bb0f_aff6, access::notify),
        (0x8020_84c8, 2) => (0x0578_a472_71e7_fef1, access::done),
        (0x8020_84d0, 10) => (0x3184_261b_868d_bdbb, access::request),
        (0x8020_851c, 2) => (0xdde0_d8d0_9772_60de, zero::<27, false, 0x80208568>),
        (0x8020_8524, 2) => (0x55f6_dcb6_a6cf_025b, access::flags),
        (0x8020_8568, 2) => (0x5430_2f0b_d19b_c548, execute::<30>),
        (0x8020_8570, 4) => (0xf362_e65c_9142_64a1, access::status),
        (0x8020_8580, 2) => (0x49f8_e9c0_80e4_f152, zero::<28, true, 0x802085a4>),
        (0x8020_8588, 5) => (0x648c_f697_0d65_35cc, access::callback),
        (0x8020_859c, 5) => (0xe166_3b99_f353_24ac, access::clear),
        (0x8020_85a8, 2) => (0x8446_fcaa_4834_82c3, leave::<48, 0x802dcdb4>),
        (0x8020_85b0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8020_85c0, 5) => (0x2ef9_e407_1d3d_3af3, enter::<48, 0x802dcd68>),
        (0x8020_85d4, 8) => (0xac8d_be8e_66a8_06e4, access::lookup::<true>),
        (0x8020_85f4, 3) => (0xe62f_a03a_701f_e2c0, access::found::<31, 0x80208638>),
        (0x8020_8638, 9) => (0x0155_b4d8_2362_fb49, access::first),
        (0x8020_865c, 3) => (0x2050_5717_121d_1c44, access::port::<5, 0x802086a0>),
        (0x8020_86a0, 4) => (0x859f_1c0b_b1d7_750d, access::advance::<5, 0x802086f4>),
        (0x8020_86b0, 3) => (0x2050_5717_121d_1c44, access::port::<5, 0x802086f4>),
        (0x8020_86bc, 3) => (0xf72e_8df5_3d63_b294, access::identity::<0, 27>),
        (0x8020_86c8, 2) => (0xdde9_087d_9a4f_3f54, zero::<26, true, 0x802086dc>),
        (0x8020_86dc, 2) => (0xa089_8486_0424_c6fd, zero::<26, false, 0x802086f4>),
        (0x8020_86e4, 3) => (0xe240_17a2_acf5_d2ac, access::identity::<8, 28>),
        (0x8020_8758, 2) => (0x2deb_f9e6_fb09_08fc, zero::<5, false, 0x802087b4>),
        (0x8020_87b4, 11) => (0xe0f4_200d_876d_872d, access::link),
        (0x8020_87e0, 4) => (0x3ca5_3aeb_70c1_6069, pending::<5, 0x80208844>),
        (0x8020_8844, 2) => (0x843d_24aa_482c_7236, leave::<48, 0x802dcdb4>),
        (0x8020_884c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x8020_885c, 13) => (0x9a02_d75a_00c5_9d67, request::begin),
        (0x8020_88f0, 5) => (0xaacd_22d0_07ff_6832, listener::<0x1934, 0x8020893c>),
        (0x8020_893c, 6) => (0x56d4_3710_dfef_3287, request::address),
        (0x8020_8954, 4) => (0x16cf_7035_e691_733b, request::class),
        (0x8020_8964, 2) => (0x43ae_5628_1eff_eb02, request::forward),
        (0x8020_896c, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x8020_8988, 7) => (0xcf5a_dad5_f03f_13cf, request::init),
        (0x8020_89a4, 8) => (0xa86b_67e8_54da_529c, request::reset),
        (0x8020_89d4, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x8020_8a98, 5) => (0x8413_1a0b_2901_bf9e, enter::<32, 0x802dcd74>),
        (0x8020_8aac, 5) => (0xce8d_11e7_dc52_0bb7, request::name),
        (0x8020_8ac4, 2) => (0xb8b4_2908_ccf5_e81b, request::record),
        (0x8020_8b74, 5) => (0xeeef_1b76_44e8_e5b7, trace::<0x80208bb4>),
        (0x8020_8bb4, 2) => (0x174c_ed32_2431_1f5e, zero::<31, true, 0x80208d68>),
        (0x8020_8bbc, 2) => (0x61f8_1e89_1893_ecf9, zero::<30, false, 0x80208c1c>),
        (0x8020_8bc4, 4) => (0x5942_7d68_c0cf_2e25, request::copy_name),
        (0x8020_8bd4, 9) => (0x75e6_2f29_5455_4e79, request::publish),
        (0x8020_8bec, 3) => (0xd9cd_b311_d4fb_9f65, request::next),
        (0x8020_8c0c, 4) => (0x138b_d160_1698_c4f9, request::advance),
        (0x8020_8c1c, 3) => (0x11b6_82db_1bfc_9a21, device::<0x82, 0, true, 0x80208cbc>),
        (0x8020_8cbc, 3) => (0x79d9_d943_58ec_3a7f, service_flag::<0x80208cf0>),
        (0x8020_8cf0, 3) => (0xebcc_64b0_fa4b_835a, device::<0x7f, 3, false, 0x80208d68>),
        (0x8020_8cfc, 4) => (0x95b8_9f17_d456_cfd0, request::clear),
        (0x8020_8d34, 2) => (0x1ea4_ae22_76d3_978c, execute::<31>),
        (0x8020_8d3c, 3) => (0xb521_b3e2_9d20_30c5, request::result),
        (0x8020_8d48, 3) => (0xb726_0fd6_3479_6412, request::callback),
        (0x8020_8d68, 2) => (0x5011_3727_00c4_989f, leave::<32, 0x802dcdc0>),
        (0x8020_8d70, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_8d80, 5) => (0x841c_ea0b_2909_c293, enter::<32, 0x802dcd70>),
        (0x8020_8d94, 3) => (0x4124_c0a6_48a4_c3d3, complete::lookup),
        (0x8020_8da0, 6) => (0x347f_d00b_293c_c755, complete::found::<0x80208de4>),
        (0x8020_8de4, 5) => (
            0xcef0_3afd_6df0_8b52,
            complete::global::<0x197b, 0x80208e4c>,
        ),
        (0x8020_8e4c, 5) => (
            0x8a7d_8bf8_28fe_0df7,
            complete::global::<0x197c, 0x80208e70>,
        ),
        (0x8020_8e70, 2) => (0x1751_5332_2435_b587, zero::<31, true, 0x80208f04>),
        (0x8020_8e78, 3) => (0x79da_8143_58ed_57f7, service_flag::<0x80208f04>),
        (0x8020_8f04, 2) => (0x174d_0132_2431_415a, zero::<31, true, 0x802090ac>),
        (0x8020_8f0c, 3) => (0xa524_f30e_4b20_4445, device::<0x7f, 1, true, 0x80208f50>),
        (0x8020_8f50, 2) => (0xf65a_8fb3_782e_c125, complete::status),
        (0x8020_8f6c, 5) => (0x5d5b_d2fb_0397_770a, listener::<0x191c, 0x80208f98>),
        (0x8020_8f80, 6) => (0x25e0_5e72_b00d_c539, complete::notify),
        (0x8020_8f98, 5) => (0x4714_aece_55df_5ab3, complete::reset),
        (0x8020_8fc8, 2) => (0xf5dd_0a7b_c6c0_6b08, zero::<30, true, 0x80209034>),
        (0x8020_9034, 5) => (0xaac8_77b4_9d0f_bba1, complete::resume),
        (0x8020_9048, 4) => (0xf409_a2cc_d123_360a, pending::<4, 0x802090ac>),
        (0x8020_9058, 3) => (0xab07_7a46_fb00_260f, complete::callback::<0x802090ac>),
        (0x8020_9064, 3) => (0x57e4_aa20_92ce_986f, device::<0x80, 0, true, 0x8020908c>),
        (0x8020_908c, 6) => (0x1e66_4f08_6f0e_2f58, complete::deliver),
        (0x8020_90a4, 4) => (0x71cd_1e6f_8b25_c2d3, complete::clear),
        (0x8020_90b4, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_933c, 5) => (0x842d_5e0b_2917_47e2, enter::<32, 0x802dcd74>),
        (0x8020_9350, 5) => (0xbc0a_2651_db2f_9821, complete::connection),
        (0x8020_9364, 6) => (0x347f_bc0b_293c_a559, complete::found::<0x8020939c>),
        (0x8020_939c, 2) => (0x99fc_2b29_e19f_42ea, zero::<31, false, 0x802093c8>),
        (0x8020_93c8, 11) => (0x5cc0_d9df_a8a6_5d51, complete::assign),
        (0x8020_9480, 2) => (0x1dc7_6816_d89c_d554, zero::<29, true, 0x802095f0>),
        (0x8020_95f0, 3) => (0x2c38_44db_87fe_bc43, complete::service),
        (0x8020_96d0, 6) => (0x3070_1076_bb9d_0764, complete::handle),
        (0x8020_96f4, 5) => (0xc3ea_8be5_0503_ca37, complete::mode),
        (0x8020_9714, 5) => (0x48e3_011c_34ee_bd90, complete::name),
        (0x8020_9734, 2) => (0x1eb8_b222_76e4_4762, execute::<31>),
        (0x8020_973c, 4) => (0xf409_9ecc_d123_2f3e, pending::<4, 0x802097a4>),
        (0x8020_974c, 3) => (0xab07_6e46_fb00_11ab, complete::callback::<0x802097a4>),
        (0x8020_97a4, 2) => (0x5135_3f27_01bc_8271, leave::<32, 0x802dcdc0>),
        (0x8020_97ac, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x8020_a060, 6) => (0x1b74_6e40_200d_5b96, complete::clock),
        (0x8020_a078, 2) => (0xd772_d8b6_4e46_a833, result::<true, 0x8020a09c>),
        (0x8020_a080, 4) => (0xd18f_a5fe_5bef_230d, complete::offset),
        (0x8020_a090, 2) => (0xd773_00b6_4e46_ec2b, result::<true, 0x8020a09c>),
        (0x8020_a09c, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x8020_a0b0, 14) => (0x5cba_00af_d44f_0aad, procedure::begin),
        (0x8020_a104, 3) => (0x7ab4_ad5c_f60e_ab89, procedure::state),
        (0x8020_a118, 3) => (0x69ec_1654_5e54_ee37, procedure::handle),
        (0x8020_a180, 3) => (0x7eea_d8dc_f568_c54b, procedure::named),
        (0x8020_a190, 5) => (0xeeee_f776_44e8_a88b, trace::<0x8020a1b4>),
        (0x8020_a1b4, 9) => (0x02c2_81f4_0e35_175b, procedure::get_name),
        (0x8020_a1d8, 3) => (0x59a6_26d6_d0e7_ad95, procedure::requested),
        (0x8020_a1e4, 3) => (0xc317_0173_5219_58f9, procedure::restore),
        (0x8020_a1f0, 3) => (0x1982_5524_86f4_6819, procedure::started),
        (0x8020_a1f4, 2) => (0x609f_fb3f_c2f8_26e2, zero::<0, true, 0x8020a204>),
        (0x8020_a1fc, 2) => (0xfb6c_711c_d9b3_ac3c, procedure::wait),
        (0x8020_a204, 6) => (0x3b4a_ac5f_4404_44ef, procedure::flags::<true>),
        (0x8020_a210, 3) => (0xa6c2_9960_97bb_5857, procedure::flags::<false>),
        (0x8020_a21c, 3) => (0x71c4_b7aa_5e87_0441, procedure::origin::<0x8020a234>),
        (0x8020_a234, 2) => (0xb0a3_90a9_23b3_0736, result::<false, 0x8020a2a0>),
        (0x8020_a23c, 3) => (0xd088_d10a_5348_22d3, procedure::required::<2, 0x8020a2a0>),
        (0x8020_a248, 3) => (0x2de7_4209_b0d7_0e76, procedure::unassigned),
        (0x8020_a254, 5) => (0xeeee_f776_44e8_a88b, trace::<0x8020a278>),
        (0x8020_a278, 4) => (0xb4d7_f66b_4be2_519f, procedure::submit),
        (0x8020_a288, 2) => (0x1fb6_2502_a378_9ba4, procedure::submitted),
        (0x8020_a298, 2) => (0xfb76_171c_d9bb_67d3, procedure::wait),
        (0x8020_a2a0, 2) => (0x9000_4206_df7d_ae99, procedure::done::<4, 0x8020a344>),
        (0x8020_a2a8, 3) => (0x71c4_b7aa_5e87_0441, procedure::origin::<0x8020a2c0>),
        (0x8020_a2c0, 2) => (0xb0a2_b8a9_23b1_982e, result::<false, 0x8020a344>),
        (0x8020_a2c8, 3) => (0x56a5_fed7_70b8_7c31, procedure::required::<4, 0x8020a344>),
        (0x8020_a344, 2) => (0x1cd7_43c4_6192_1191, procedure::done::<1, 0x8020a414>),
        (0x8020_a34c, 3) => (0x71c4_b7aa_5e87_0441, procedure::origin::<0x8020a364>),
        (0x8020_a364, 2) => (0xb0a2_d4a9_23b1_c7c2, result::<false, 0x8020a414>),
        (0x8020_a36c, 3) => (0xde2a_38eb_288b_74b9, procedure::required::<1, 0x8020a414>),
        (0x8020_a414, 8) => (0x411b_485d_8895_5d47, procedure::complete),
        (0x8020_a44c, 5) => (0xeeee_f776_44e8_a88b, trace::<0x8020a470>),
        (0x8020_a470, 8) => (0x697d_3ee0_8bdb_aa06, procedure::success),
        (0x8020_a474, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}
