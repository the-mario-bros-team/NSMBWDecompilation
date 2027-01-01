//! Checked E1 controller reads, command queues and incoming HID reports.
use super::speaker::{lock, Command};
use super::transport::{enter, finish, half, leave};
use super::wpad::{call, TABLE};
use super::{after_store, branch, byte, pop, push, put, store, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

mod accel;
mod ack;
mod channel;
mod info;
mod parser;
mod queue;
mod radio;
mod read;
mod sample;
#[cfg(test)]
mod tests;

const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const COPY: u32 = 0x8000_4364;
const ZERO: u32 = 0x8000_46b4;
const PARSERS: u32 = 0x8034_3e90;
const REPORT: u32 = 0xa0;
const STRIDE: u32 = 96;
const SELECTOR: u32 = 0x8c8;
const FORMAT: u32 = 0x8b8;
const DEVICE: u32 = 0x8c1;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_df00, 7) => (0xe29b_2788_96fd_0107, channel::quality),
        (0x801d_df1c, 19) => (0x64e6_29b6_f70e_9c57, radio::sensitivity),
        (0x801d_df68, 8) => (0xa1fe_ed5c_b073_fb2d, radio::publish::<false>),
        (0x801d_df6c, 7) => (0x7389_d0d2_410b_055e, radio::publish::<true>),
        (0x801d_df88, 2) => (0x4ff9_de1a_2ccf_2448, radio::improved),
        (0x801d_df90, 3) => (0xeb2e_5c18_7f89_7ed2, radio::quality::<true>),
        (0x801d_df9c, 2) => (0x0799_7d35_a408_a52b, radio::recover),
        (0x801d_dfa4, 6) => (0x6238_da54_3477_378a, radio::count::<20>),
        (0x801d_dfbc, 3) => (0xeb2e_5c18_7f89_7ed2, radio::quality::<true>),
        (0x801d_dfc8, 2) => (0xd521_f414_e105_93c1, radio::stable),
        (0x801d_dfd0, 4) => (0x27e7_5752_cca0_dd79, radio::quality::<false>),
        (0x801d_dfe0, 2) => (0xfeef_c235_9f20_39c0, radio::weaker),
        (0x801d_dfe8, 6) => (0x9aaa_6b7a_ccd3_3645, radio::count::<1>),
        (0x801d_e000, 4) => (0x27e7_5752_cca0_dd79, radio::quality::<false>),
        (0x801d_f550, 8) => (0xb58f_4c0b_7c07_06d3, channel::fiber),
        (0x801d_fbd0, 10) => (0xfa7f_2f12_e001_f25e, channel::accept),
        (0x801d_fbf8, 2) => (0x5d84_d62d_6fff_2acb, signed::<3, 3, false, 0x801d_fc1c>),
        (0x801d_fc1c, 7) => (0x89be_991e_ef30_2753, returned::<30>),
        (0x801d_fd10, 13) => (0x5b37_b1ae_ca4f_9969, channel::abort),
        (0x801d_fdd8, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        (0x801e_0700, 11) => (0xac52_3424_2aec_2bda, channel::begin),
        (0x801e_072c, 6) => (0xe64e_2c44_34b5_3d6a, channel::identify),
        (0x801e_0744, 2) => (0xb0a3_48a9_23b2_8cde, signed::<3, 0, false, 0x801e_0778>),
        (0x801e_0778, 5) => (0x004b_cc58_890f_62ec, channel::first),
        (0x801e_0780, 3) => (0x38d4_522f_9b77_ce8f, channel::lookup::<29>),
        (0x801e_078c, 2) => (0xd773_10b6_4e47_075b, signed::<3, 0, true, 0x801e_07a8>),
        (0x801e_0794, 3) => (0x2565_4f4e_02bd_ef06, channel::occupied::<0x801e_07a8>),
        (0x801e_07a0, 2) => (0x5cb3_6838_7518_e361, channel::select_slot),
        (0x801e_07a8, 3) => (0x2565_6b4e_02be_1e9a, channel::occupied::<0x801e_07c0>),
        (0x801e_07c0, 4) => (0x5eb5_3508_157d_cf1a, channel::advance),
        (0x801e_07d0, 3) => (0xe1b7_3269_ca4e_c217, channel::lookup::<28>),
        (0x801e_07dc, 2) => (0xb0a3_28a9_23b2_567e, signed::<3, 0, false, 0x801e_07f0>),
        (0x801e_07f0, 12) => (0x98ff_02a3_3715_83f9, channel::claim),
        (0x801e_0ce0, 8) => (0x7219_57f0_4c51_5b58, channel::receive),
        (0x801e_0d04, 3) => (0x2ab2_6db9_535a_0de0, channel::received),
        (0x801e_0d20, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801e_0f00, 6) => (0x51bc_10a2_dc36_4391, channel::sleep),
        (0x801e_0f18, 2) => (0xd08f_d26a_efda_b3ca, channel::publish),
        (0x801e_0f20, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801e_0f40, 11) => (0x4588_f4a4_2779_f647, read::probe),
        (0x801e_0f6c, 2) => (0xf5dc_ee7b_c6c0_3b74, signed::<30, 0, true, 0x801e_0f7c>),
        (0x801e_0f74, 5) => (0x376f_52b5_8818_b790, read::device),
        (0x801e_0f88, 3) => (0x952c_0c8c_402b_aace, read::extension),
        (0x801e_0f9c, 3) => (0xea53_0335_6d4f_640e, state::<31, 0x8dc, 0x801e_0fac>),
        (0x801e_0fb0, 7) => (0x89be_991e_ef30_2753, returned::<30>),
        (0x801e_1150, 9) => (0xe353_74fc_0812_f4cf, read::lock),
        (0x801e_1174, 2) => (0xd050_99ca_5bcd_b430, read::value::<0x8b8>),
        (0x801e_117c, 6) => (0xf5bc_5a1d_146c_bc8b, returned::<31>),
        (0x801e_1260, 11) => (0xa882_2635_1525_d9da, read::info),
        (0x801e_128c, 2) => (0xffb2_1942_eb59_43fb, invoke::<0>),
        (0x801e_1294, 8) => (0x443b_8d7a_0385_fb46, read::complete),
        (0x801e_18d0, 12) => (0x0431_e942_0999_aa4c, read::begin::<true>),
        (0x801e_1900, 11) => (0x3b56_a024_27b0_1785, read::sample::<0x801e_1974>),
        (0x801e_1974, 4) => (0xdb5e_4a59_3c87_a3df, read::length),
        (0x801e_1988, 2) => (0x7601_f243_03b8_38cf, read::copy),
        (0x801e_1990, 2) => (0x5dcb_bd28_e214_e99b, restore::<30>),
        (0x801e_1998, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801e_1b70, 9) => (0xe33f_90fc_0802_7b59, read::lock),
        (0x801e_1b94, 9) => (0xb91a_2f82_ab4c_e557, read::horizontal),
        (0x801e_1bc0, 4) => (0xe75b_635b_d715_07a4, read::vertical),
        (0x801e_1bd8, 4) => (0xd543_dc9c_f62e_9274, read::format),
        (0x801e_1be8, 2) => (0x0287_d27c_c5c6_9b2f, unsigned::<4, 11, true, 0x801e_1bf8>),
        (0x801e_1bf0, 2) => (0x111d_b6ee_7591_beea, unsigned::<4, 15, false, 0x801e_1c2c>),
        (0x801e_1c2c, 3) => (0xcc2b_2c4e_d861_2c08, read::mode),
        (0x801e_1c70, 5) => (0x9c74_ea87_8186_0f2a, pop::<16, 31>),
        (0x801e_1c90, 12) => (0x6c37_8d15_4f25_a908, read::begin::<false>),
        (0x801e_1cc0, 11) => (0x3b56_a024_27b0_1785, read::sample::<0x801e_1d34>),
        (0x801e_1d34, 4) => (0x8b8f_6571_4b56_c91d, read::ring),
        (0x801e_1d88, 3) => (0x0de4_4a6f_273b_8fae, read::callback),
        (0x801e_1d94, 3) => (0xa437_15f4_4fc9_6f7e, invoke::<29>),
        (0x801e_1da0, 5) => (0x25b5_a34e_1f69_da48, read::count),
        (0x801e_1db4, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801e_38d0, 9) => (0xe3bc_acfc_086c_3d00, read::lock),
        (0x801e_38f4, 2) => (0xc5eb_860d_e457_43e3, read::value::<0x838>),
        (0x801e_38fc, 6) => (0xf5bc_5a1d_146c_bc8b, returned::<31>),
        (0x801e_4c50, 20) => (0x57b4_85e2_0632_e914, queue::begin),
        (0x801e_4ca0, 6) => (0x1e69_6689_94f5_cd07, queue::dispatch),
        (0x801e_4cb8, 3) => (0x61c5_5cf4_49e7_faad, queue::id::<48>),
        (0x801e_4cc4, 3) => (0x47b4_8cc7_8e53_9466, queue::id::<49>),
        (0x801e_4d74, 25) => (0x54a4_b2da_b3b8_3222, queue::stage),
        (0x801e_4dd8, 2) => (0xd83b_f1f2_9e50_834c, lock::<31>),
        (0x801e_4de0, 5) => (0x6041_ad12_aca2_bdf1, queue::count),
        (0x801e_4e04, 4) => (0x89ee_37bb_c58d_2f9a, queue::room),
        (0x801e_4e24, 8) => (0x0614_481d_7b1e_dae1, queue::transfer::<false>),
        (0x801e_4e44, 8) => (0x9dc5_35d2_9915_5f0b, queue::transfer::<true>),
        (0x801e_4e64, 13) => (0x24b1_f709_437d_ea56, queue::advance),
        (0x801e_4e98, 8) => (0xfc3c_1197_955c_c3cd, queue::done),
        (0x801e_53f0, 7) => (0x7d52_c02d_4a0d_39d6, queue::reset),
        (0x801e_540c, 9) => (0xfd67_87e1_3a0f_fe1d, queue::clear),
        (0x801e_5430, 2) => (0x600a_a43d_6372_f2d5, restore::<31>),
        (0x801e_5438, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801e_6a30, 14) => (0xb7b6_bee4_49a4_c1ab, info::begin),
        (0x801e_6a68, 32) => (0xd448_0727_3596_ed17, info::pair::<true>),
        (0x801e_6a74, 32) => (0xaed1_b5f1_9f48_1cab, info::pair::<false>),
        (0x801e_6ae8, 20) => (0xc4ec_a044_1bf3_88c6, info::group::<true>),
        (0x801e_6af4, 17) => (0x870b_23b3_46cb_9b23, info::group::<false>),
        (0x801e_6b38, 16) => (0xa149_8fe6_8f34_7833, info::checksum),
        (0x801e_6b98, 5) => (0xbe40_954d_8584_0a7f, info::error),
        (0x801e_6bbc, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801e_6be0, 5) => (0x3e40_9e07_254f_14ff, enter::<48, 0x802d_cd68>),
        (0x801e_6bf4, 12) => (0xce82_5734_1c55_20a2, parser::begin),
        (0x801e_6c28, 9) => (0x3b59_b9f8_2790_49dd, parser::buffer),
        (0x801e_6c4c, 2) => (0x4959_49e0_b763_bfec, unsigned::<5, 63, true, 0x801e_6c64>),
        (0x801e_6c54, 4) => (0x4ea0_effd_bc69_8255, parser::clear),
        (0x801e_6c64, 11) => (0x8825_583f_366c_8667, parser::dispatch),
        (0x801e_6c90, 3) => (0x9ac3_343b_3920_f38c, state::<29, 0x8dc, 0x801e_6ca4>),
        (0x801e_6c9c, 5) => (0xb190_adab_b585_0402, parser::status::<true>),
        (0x801e_6ca4, 3) => (0x49eb_1365_495b_545e, parser::status::<false>),
        (0x801e_6cb0, 2) => (0x70ad_0d4f_5ae3_0043, unsigned::<0, 63, true, 0x801e_6ccc>),
        (0x801e_6cb8, 7) => (0x6983_4547_d9b6_bb17, parser::swap),
        (0x801e_6cd4, 2) => (0x2a08_1b00_fc2f_ee33, parser::notify::<0x801e_1b70>),
        (0x801e_6cdc, 2) => (0x2a0a_c700_fc31_954e, parser::notify::<0x801e_1c90>),
        (0x801e_6cec, 3) => (0xabe0_ccd2_1d7c_30e8, parser::leave),
        (0x801e_6cf8, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801e_7380, 5) => (0x3e91_fe07_2594_0f47, enter::<48, 0x802d_cd68>),
        (0x801e_7394, 10) => (0x849c_60d4_b2dd_54e4, ack::begin),
        (0x801e_73bc, 3) => (0x9b4a_403c_f4fa_f0a4, ack::message),
        (0x801e_73cc, 10) => (0x6a9d_ac22_3112_a368, ack::copy),
        (0x801e_73f4, 11) => (0xc79e_2629_2016_fd7f, ack::buttons),
        (0x801e_742c, 10) => (0x14ad_5ad5_75f9_021c, ack::result),
        (0x801e_7458, 3) => (0x1139_0443_7fc6_bcc9, ack::pending),
        (0x801e_7464, 3) => (0xdabb_bc40_b0ba_df2d, ack::callback),
        (0x801e_7470, 4) => (0xa08e_fbb8_51b7_146e, ack::invoke),
        (0x801e_7480, 5) => (0xeed9_74a3_abe7_030d, ack::clear::<true>),
        (0x801e_7488, 3) => (0x9975_6543_b0cd_8027, ack::clear::<false>),
        (0x801e_74a0, 2) => (0x7017_2042_6ec9_6fe0, restore::<29>),
        (0x801e_74a8, 2) => (0x95d3_b6aa_5235_926c, leave::<48, 0x802d_cdb4>),
        (0x801e_74b0, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801e_82d0, 14) => (0xe962_f080_3836_af5a, accel::begin),
        (0x801e_8308, 3) => (0x837c_afbf_7a3f_3665, accel::success),
        (0x801e_831c, 32) => (0xc0b7_491a_ab29_838c, accel::axes),
        (0x801e_839c, 14) => (0xe5e0_4668_3a6c_b601, accel::z),
        (0x801e_a7f0, 11) => (0x9d86_e4c8_efc5_03ab, parser::reset),
        (0x801e_a8f0, 2) => (0xd2e9_d9ea_c619_a66b, sample::frame),
        (0x801e_a918, 10) => (0xd20d_8c12_b34e_76f9, sample::save),
        (0x801e_a940, 7) => (0x5cfb_849f_59a5_3dc5, sample::scale),
        (0x801e_d3b0, 2) => (0xa4b0_d245_c3a2_8e7e, sample::extended),
        (0x801e_d3c0, 5) => (0xf1db_da1b_1d00_d498, enter::<240, 0x802d_cd58>),
        (0x801e_d3d4, 14) => (0x73d4_1d2e_92c1_5190, sample::read),
        (0x801e_d418, 2) => (0xe030_4225_2d69_b3aa, signed::<3, 3, true, 0x801e_d428>),
        (0x801e_d420, 2) => (0x1c94_439f_5d38_e3c1, sample::error),
        (0x801e_da54, 2) => (0x89e2_3f06_c211_3911, signed::<22, 0, false, 0x801e_dac4>),
        (0x801e_da5c, 2) => (0xc739_ff51_555f_8a76, signed::<23, 0, false, 0x801e_da9c>),
        (0x801e_da9c, 2) => (
            0x4050_f121_ad3d_5beb,
            signed::<23, 0xffff_fffe, false, 0x801e_dac4>,
        ),
        (0x801e_dac4, 2) => (0xf5dc_ea7b_c6c0_34a8, signed::<30, 0, true, 0x801e_dad0>),
        (0x801e_dacc, 4) => (0x03a3_0822_93c4_ca04, sample::publish),
        (0x801e_dadc, 4) => (0xeaf5_20b2_3f5b_37ba, finish::<240>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn signed<const REG: usize, const VALUE: u32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG];
    branch(
        c,
        (v as i32).cmp(&(VALUE as i32)),
        (v == VALUE) == EQ,
        DEST,
        8,
    )
}
fn unsigned<const REG: usize, const VALUE: u32, const EQ: bool, const DEST: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG];
    branch(c, v.cmp(&VALUE), (v == VALUE) == EQ, DEST, 8)
}
fn state<const R: usize, const OFF: u32, const DEST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[R].wrapping_add(OFF))? as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, DEST, 12)
}
fn restore<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R];
    call(c, RESTORE, c.pc + 8)
}
fn returned<const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[FIRST];
    let pc = pop::<16, FIRST>(c, m)?;
    c.gpr[3] = v;
    Some(pc)
}
fn invoke<const ARG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    if ARG != 0 {
        c.gpr[3] = c.gpr[ARG];
    }
    call(c, c.ctr & !3, c.pc + if ARG == 0 { 8 } else { 12 })
}
fn slot(c: &Cpu) -> u32 {
    TABLE.wrapping_add(c.gpr[3] << 2)
}

// When the frame could redirect a subsequent pointer read, defer before
// writing. Test byte identity because guest addresses may be mirrored.
fn stable_slot(c: &Cpu, m: &Mem, off: u32) -> Option<()> {
    let addr = slot(c);
    let frame = m.ram(c.gpr[1].wrapping_sub(16), 24)?;
    if m.ram(addr, 4)?
        .iter()
        .any(|b| frame.iter().any(|f| std::ptr::eq(b, f)))
    {
        return None;
    }
    m.ram(word(m, addr)?.wrapping_add(off), 4)?;
    Some(())
}

struct SampleBuffer {
    base: u32,
    offset: u32,
}
impl SampleBuffer {
    fn read(m: &Mem, control: u32, active: bool) -> Option<Self> {
        let index = byte(m, control.wrapping_add(SELECTOR))?;
        let offset = if active { index } else { u32::from(index == 0) } * STRIDE;
        Some(Self {
            base: control.wrapping_add(offset),
            offset,
        })
    }
    fn data(&self) -> u32 {
        self.base.wrapping_add(REPORT)
    }
}
fn buttons(m: &Mem, addr: u32) -> Option<u16> {
    let bytes = m.ram(addr.wrapping_add(1), 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]) & 0x9f1f)
}
