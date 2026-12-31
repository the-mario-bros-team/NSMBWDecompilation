//! Checked E1 host USB transport blocks. Device calls remain separate.
//! Packet data stays in guest RAM across asynchronous completion.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};

mod host;
mod read;
mod setup;
#[cfg(test)]
mod tests;
mod write;

const HIGH: u32 = 0x803d_0000;
const STATE: u32 = HIGH - 0x2220;
const GET: u32 = 0x801f_7150;
const ENABLE: u32 = 0x801f_8730;
const COPY: u32 = 0x8000_4364;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_8bc0, 5) => (0x8e78_670b_2f61_a624, enter::<32, 0x802d_cd74>),
        (0x801f_8bd4, 7) => (0xc298_8134_1f48_e5c8, host::packet),
        (0x801f_8bf0, 2) => (0x0c26_7d47_d2c7_f9f0, host::acl),
        (0x801f_8bf8, 2) => (0x27ae_0b8a_5b3d_7d46, host::kind::<0x2200, 0x801f_8c08>),
        (0x801f_8c08, 2) => (0xbb8b_001b_3e5f_7988, host::kind::<0x2000, 0x801f_8c14>),
        (0x801f_8c10, 3) => (0xb7c5_4bee_e394_d523, host::control),
        (0x801f_8c14, 2) => (0xbd6d_be23_250f_cacc, host::kind::<0x2100, 0x801f_8d38>),
        (0x801f_8c1c, 6) => (0xe9cc_3ce8_0ecc_d482, host::threshold),
        (0x801f_8d38, 5) => (0x6f91_0a7d_0ff6_5d03, host::send),
        (0x801f_8d4c, 2) => (0x42b9_164c_875e_0f65, release::<27>),
        (0x801f_8d54, 2) => (0x6a0d_8a27_0f7c_61a6, leave::<32, 0x802d_cdc0>),
        (0x801f_8d5c, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_8d70, 11) => (0x93dd_ca0e_f2d5_4d23, host::reset),
        (0x801f_8da0, 17) => (0x5900_8501_18fe_2201, host::register),
        (0x801f_8de4, 4) => (0xd71f_5b66_c196_2aad, host::open),
        (0x801f_8df4, 5) => (0xcdc3_5d71_7df5_c781, host::success::<32>),
        (0x801f_8e50, 7) => (0xb7e2_7353_6c98_27f4, host::forward),
        (0x801f_8e6c, 5) => (0x72d7_0d8a_a9d0_d2a1, host::success::<16>),
        (0x801f_8ec0, 3) => (0xa244_a800_712d_748f, host::allocated),
        (0x801f_8f70, 16) => (0x16c6_253a_0985_c36b, read::begin::<false>),
        (0x801f_8fcc, 3) => (0x8d03_682c_191f_74e6, read::buffer),
        (0x801f_8fd8, 2) => (0xe01c_83b6_532e_f86e, read::positive::<0x801f_8fec>),
        (0x801f_8fec, 2) => (0x66ea_8e8e_937a_3273, read::allocate),
        (0x801f_8ff4, 3) => (0x02c0_7be6_17e2_f7e1, remember::<28, false, 0x801f_900c>),
        (0x801f_900c, 11) => (0x7766_2a7a_9850_8dd6, read::copy::<false>),
        (0x801f_9038, 10) => (0xca58_1544_9e5e_a62a, read::complete::<0x803c_ee40>),
        (0x801f_9060, 2) => (0x7bca_0942_7645_40c8, release::<29>),
        (0x801f_9068, 4) => (0xe868_fc4f_a507_1e9d, read::pool::<28>),
        (0x801f_9078, 3) => (0x4147_4ddd_af08_06d3, remember::<28, true, 0x801f_9070>),
        (0x801f_9084, 10) => (0x4854_7c55_0a06_e10a, read::prepare::<false, 29>),
        (0x801f_90ac, 11) => (0x5063_6cc1_86f0_e187, read::submit::<false, 28, 30>),
        (0x801f_90d8, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801f_90e8>),
        (0x801f_90e8, 12) => (0x9cde_2b12_42f1_32d6, read::armed),
        (0x801f_9120, 13) => (0xc9c0_cf19_e6a1_2796, read::begin::<true>),
        (0x801f_9170, 2) => (0xe01c_83b6_532e_f86e, read::positive::<0x801f_9184>),
        (0x801f_9184, 3) => (0x72db_100f_db31_cff8, read::bulk),
        (0x801f_9190, 3) => (0x02c0_7be6_17e2_f7e1, remember::<28, false, 0x801f_91a8>),
        (0x801f_91a8, 8) => (0xf435_7095_dd47_69ba, read::copy::<true>),
        (0x801f_91c8, 2) => (0x5bd9_d4c0_ea76_464e, read::parser),
        (0x801f_91d0, 4) => (0x082f_0d90_912d_adb8, read::parsed),
        (0x801f_91e4, 2) => (0x38db_c506_254f_b579, read::ready),
        (0x801f_91ec, 10) => (0x7e12_e5d8_2cd6_f06d, read::complete::<0x803c_fe40>),
        (0x801f_9214, 2) => (0x7bc7_7942_7643_c941, release::<29>),
        (0x801f_921c, 4) => (0xcfd2_2748_7446_5c59, read::pool::<29>),
        (0x801f_922c, 3) => (0x4147_4ddd_af08_06d3, remember::<28, true, 0x801f_9224>),
        (0x801f_9238, 10) => (0x65c9_ddfd_12ba_7045, read::prepare::<true, 29>),
        (0x801f_9260, 11) => (0x915a_d6bd_baed_629a, read::submit::<true, 28, 30>),
        (0x801f_928c, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801f_929c>),
        (0x801f_929c, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801f_92c0, 8) => (0xe858_5ae7_5caa_950d, write::finish::<0x801f_9304>),
        (0x801f_92e0, 2) => (0x4476_8080_82a2_c731, release::<4>),
        (0x801f_92ec, 6) => (0xf7bd_d3cd_38a4_6895, write::decrement::<72>),
        (0x801f_9304, 5) => (0xada6_3bcd_c12a_be0b, write::capacity::<72, 0x801f_9390>),
        (0x801f_9318, 3) => (0xbfd5_808e_d6ab_536b, write::empty::<68, 0x801f_9390>),
        (0x801f_9390, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_93b0, 8) => (0xe858_5ae7_5caa_950d, write::finish::<0x801f_93f4>),
        (0x801f_93d0, 2) => (0x447a_8c80_82a6_c46c, release::<4>),
        (0x801f_93dc, 6) => (0xadf0_74f6_98c6_775a, write::decrement::<56>),
        (0x801f_93f4, 5) => (0xa700_06f9_78a1_d20f, write::capacity::<56, 0x801f_9474>),
        (0x801f_9408, 3) => (0x63c5_161a_b3b8_bf77, write::empty::<52, 0x801f_9474>),
        (0x801f_9474, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_9490, 11) => (0x8ce0_5251_fe3b_00fe, setup::begin),
        (0x801f_94c0, 4) => (0xb193_3c21_7beb_4d20, setup::registering),
        (0x801f_94d0, 3) => (0xfc3e_3586_b818_57ef, setup::flag),
        (0x801f_94dc, 5) => (0xd7b0_11e1_9e7b_07b3, setup::reset),
        (0x801f_94f0, 2) => (0xb0a7_12a9_23b6_19f3, result::<false, 0x801f_9680>),
        (0x801f_94fc, 2) => (0xb0a7_1ea9_23b6_2e57, result::<false, 0x801f_9680>),
        (0x801f_9504, 6) => (0x8acf_267a_f23f_aa46, setup::lengths),
        (0x801f_9530, 16) => (0x4a4b_1668_abd2_927c, setup::defaults),
        (0x801f_95b4, 4) => (0x55d9_ecbb_30ac_4159, setup::endpoints),
        (0x801f_95c4, 3) => (0x9233_15dc_0c39_1793, setup::handle),
        (0x801f_95d0, 3) => (0xeae7_9732_eb6f_52e8, setup::publish),
        (0x801f_95dc, 12) => (0xb3f0_819b_de5c_8298, setup::queues),
        (0x801f_960c, 3) => (0x14f7_512d_4b8f_0506, setup::second),
        (0x801f_9618, 6) => (0x1a39_12bc_f2e5_986b, setup::create::<72, 660, 45, 31>),
        (0x801f_9630, 6) => (0xd294_b499_eb9b_ad7c, setup::create::<28, 1800, 30, 3>),
        (0x801f_9648, 4) => (0xc6a2_a51f_3372_13a8, setup::pools),
        (0x801f_9658, 3) => (0x2324_5130_cc4c_d1aa, setup::valid),
        (0x801f_966c, 3) => (0x765a_b78e_6698_3c05, setup::registered),
        (0x801f_9678, 8) => (0x2a0f_5f98_3a6a_0c78, setup::finish::<16, 30, 1>),
        (0x801f_96a0, 13) => (0xb7a5_def9_3f09_4714, setup::open),
        (0x801f_96d4, 3) => (0xbd16_3d7c_cf38_18ec, setup::check::<28, true, 0x801f_980c>),
        (0x801f_96e0, 3) => (
            0x02e3_a0dd_9418_8de3,
            setup::check::<29, false, 0x801f_96f0>,
        ),
        (0x801f_96f4, 4) => (0xc483_a106_cd00_2716, setup::bind),
        (0x801f_9704, 2) => (0x59bc_6128_f80f_2888, pool::<28>),
        (0x801f_970c, 3) => (0x4147_4ddd_af08_06d3, remember::<28, true, 0x801f_9704>),
        (0x801f_9718, 10) => (0x4865_6055_0a15_24a9, read::prepare::<false, 29>),
        (0x801f_9740, 11) => (0x19ff_ab0c_d300_00d2, read::submit::<false, 28, 31>),
        (0x801f_976c, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801f_977c>),
        (0x801f_977c, 6) => (0x7cdd_4a1c_0935_6aa4, setup::arm),
        (0x801f_9794, 3) => (0xf06a_5199_c9f7_7d3c, remember::<29, true, 0x801f_978c>),
        (0x801f_97a0, 10) => (0x53c0_00cf_c3b5_8190, read::prepare::<true, 28>),
        (0x801f_97c8, 11) => (0x0853_306c_739a_ae56, read::submit::<true, 29, 30>),
        (0x801f_97f4, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801f_9804>),
        (0x801f_9804, 10) => (0x7d90_6f6a_7899_5447, setup::finish::<32, 28, 0>),
        (0x801f_9840, 5) => (0x3795_5107_2218_e478, enter::<48, 0x802d_cd6c>),
        (0x801f_9854, 8) => (0x0389_6acf_00f2_b285, write::begin),
        (0x801f_987c, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x801f_9890>),
        (0x801f_9884, 2) => (0x161f_c6e0_41a5_e8e5, write::channel),
        (0x801f_9890, 2) => (0x59b4_b928_f807_ec62, pool::<28>),
        (0x801f_9898, 3) => (0xd2e4_3839_3b93_3817, remember::<26, false, 0x801f_98ac>),
        (0x801f_98ac, 10) => (0xe5a4_14d8_90d1_9904, write::copy::<27>),
        (0x801f_98d4, 3) => (0x5925_642d_cc61_c210, write::busy::<72, 0x801f_9920>),
        (0x801f_98e0, 3) => (0xd6c2_dc1c_6d81_c369, write::queued::<68, 0x801f_9920>),
        (0x801f_98ec, 11) => (0xd39e_2ea6_beca_aa78, write::control),
        (0x801f_9918, 2) => (0xf92e_c65f_2e1f_374e, write::status::<0x801f_993c>),
        (0x801f_993c, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x801f_9950>),
        (0x801f_9954, 4) => (0x80e8_36b1_4de9_bf87, write::increment::<72>),
        (0x801f_9968, 2) => (0x72f0_4230_2955_f4d2, pool::<29>),
        (0x801f_9970, 3) => (0xa926_c1b6_7a6a_4da4, remember::<27, false, 0x801f_9984>),
        (0x801f_9984, 10) => (0x4e41_55b1_d820_6502, write::copy::<28>),
        (0x801f_99ac, 3) => (0x6a60_8d6c_3ccf_7ab4, write::busy::<56, 0x801f_99ec>),
        (0x801f_99b8, 3) => (0xe16b_7800_67ff_58d5, write::queued::<52, 0x801f_99ec>),
        (0x801f_99c4, 8) => (0xb94b_d581_df4f_11c9, write::bulk),
        (0x801f_99e4, 2) => (0xf92e_c65f_2e1f_374e, write::status::<0x801f_9a08>),
        (0x801f_9a08, 2) => (0xd773_08b6_4e46_f9c3, result::<true, 0x801f_9a1c>),
        (0x801f_9a20, 4) => (0xedc6_27e2_cc62_0c6b, write::increment::<56>),
        (0x801f_9a30, 3) => (0x46ac_80d1_f9cc_3e75, write::leave),
        (0x801f_9a3c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801f_9b50, 4) => (0xb35d_1df8_5516_2245, host::message),
        (0x801f_9b60, 3) => (0xa110_60d4_81d6_da29, host::dispatch),
        (0x801f_9b70, 6) => (0x5483_a54b_7050_ba6e, host::start),
        (0x801f_9b88, 3) => (0x826a_3828_3349_8aea, host::entry),
        (0x801f_9b94, 5) => (0x52e6_91fc_c777_3d56, host::initialize),
        (0x801f_9ba8, 4) => (0x940f_4a0f_2cf0_0874, host::task),
        (0x801f_9bb8, 3) => (0x4d86_6f39_b6a2_cce9, host::launch),
        (0x801f_9bc4, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_9c10, 4) => (0xa11f_5f85_492c_f3ee, host::enqueue),
        (0x801f_9c20, 4) => (0x37e5_f1f8_cb4b_58c9, host::stack),
        (0x801f_9c3c, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801f_9df0, 6) => (0x90e3_1918_015a_4291, host::fiber),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Payloads start at the first 32-byte boundary after the eight-byte header.
struct Buffer {
    base: u32,
    data: u32,
    offset: u32,
}
impl Buffer {
    fn at(base: u32) -> Self {
        let data = base.wrapping_add(39) & !31;
        Self {
            base,
            data,
            offset: data.wrapping_sub(base.wrapping_add(8)),
        }
    }
    fn initialize(&self, m: &mut Mem, kind: Option<u16>, length: u16) -> Option<()> {
        let len = self.base.wrapping_add(2);
        m.ram(len, 4)?;
        if let Some(kind) = kind {
            m.ram(self.base, 2)?;
            m.write_u16(self.base, kind).unwrap();
        }
        m.write_u16(len, length).unwrap();
        m.write_u16(len + 2, self.offset as u16).unwrap();
        Some(())
    }
}
fn pool<const FIELD: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = byte(m, c.gpr[30].wrapping_add(FIELD))?;
    call(c, GET, c.pc + 8)
}
fn release<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    call(c, 0x801f_7240, c.pc + 8)
}
fn remember<const REG: usize, const ZERO: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let ptr = c.gpr[3] as i32;
    c.gpr[REG] = ptr as u32;
    branch(c, ptr.cmp(&0), (ptr == 0) == ZERO, TARGET, 12)
}
