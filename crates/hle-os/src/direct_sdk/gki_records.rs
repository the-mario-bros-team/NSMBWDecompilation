//! E1 GKI buffer pools, queues, and relative timer lists.
use super::transport::{enter, finish, half, leave};
use super::wpad::call;
use super::{after_store, branch, byte, pop, push, put, result, store, word, Cpu, Mem, Native};
mod create;
mod pools;
mod queue;
mod tables;
#[cfg(test)]
mod tests;
pub(super) mod timers;
const GKI: u32 = 0x803a_52c8;
const HIGH: u32 = 0x30000;
const ARENA: u32 = GKI + 84;
const CONTROL: u32 = ARENA + HIGH;
const MARKER: u32 = 0xddba_ddba;
const ENABLE: u32 = 0x801f_8730;
const DISABLE: u32 = 0x801f_8760;
const INIT_POOL: u32 = 0x801f_6ac0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_6ac0, 5) => (0x696f_aa13_4150_cb63, enter::<64, 0x802d_cd50>),
        (0x801f_6ad4, 29) => (0xbf43_ae00_5754_d82e, pools::configure),
        (0x801f_6b48, 4) => (0x2800_23c2_6a63_1d42, pools::large),
        (0x801f_6b58, 10) => (0xd20f_753e_ddb7_7a56, pools::groups),
        (0x801f_6b80, 32) => (0xf76f_a7db_1fae_a266, pools::first),
        (0x801f_6c00, 26) => (0xdabe_8122_686c_398f, pools::last),
        (0x801f_6c68, 9) => (0x0d17_fd0d_3c5b_3d17, pools::remainder),
        (0x801f_6c8c, 10) => (0xed13_c1d2_291f_7d66, pools::single),
        (0x801f_6cb4, 7) => (0x674c_65e6_0aab_c14a, pools::end),
        (0x801f_6cd0, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        (0x801f_6ce0, 32) => (0x66d1_2d6b_e56e_6ace, tables::start),
        (0x801f_6d0c, 32) => (0xa979_3a99_2a91_e88a, tables::next),
        (0x801f_6d60, 28) => (0xa56d_e385_3610_dab7, tables::finish::<true>),
        (0x801f_6d8c, 17) => (0x36bf_80ef_de4d_1263, tables::finish::<false>),
        (0x801f_6dd0, 32) => (0x687a_b814_fe56_2181, tables::begin::<true>),
        (0x801f_6de0, 32) => (0xfdfd_f2fc_f018_5cbe, tables::begin::<false>),
        (0x801f_6e50, 30) => (0x90ab_d42e_75f6_8caa, tables::remaining::<true>),
        (0x801f_6e60, 26) => (0x78e5_4dbe_9428_5fcf, tables::remaining::<false>),
        (0x801f_6ec8, 9) => (0x080c_af45_acef_05a6, tables::small),
        (0x801f_6eec, 5) => (0x4dae_0ff9_0d84_81dd, tables::pool::<1, 0xe40, 128, 26>),
        (0x801f_6f00, 5) => (0xe6a1_285c_34dd_f5f1, tables::pool::<2, 0x1c78, 660, 45>),
        (0x801f_6f14, 6) => (0x6354_d47c_6f5b_3da5, tables::pool::<3, 0x9298, 1800, 30>),
        (0x801f_6f2c, 6) => (0x5d15_ac2c_f91d_565a, tables::pool::<4, 0x166f0, 8192, 9>),
        (0x801f_6f44, 18) => (0x3a5a_7b65_2abb_188e, tables::order),
        (0x801f_6f90, 5) => (0xda6b_b569_05a5_e8c6, queue::init),
        (0x801f_73b0, 3) => (0xc0bb_4723_5b44_1b76, queue::align),
        (0x801f_73c4, 3) => (0x2a12_e5bc_4a89_0d83, queue::owner::<3, 0x801f_73ec>),
        (0x801f_73d0, 7) => (0xd082_4146_57e3_c57e, queue::size),
        (0x801f_7670, 11) => (0x48ca_dfaa_4a12_1f09, queue::enqueue),
        (0x801f_76a4, 3) => (0x08fe_a9c6_d750_1ec7, queue::owner::<31, 0x801f_76cc>),
        (0x801f_76b0, 7) => (0xd3b2_5d54_e9c8_a3c0, queue::length),
        (0x801f_76d0, 3) => (0x939b_b76d_4ff8_3f5e, queue::check_end),
        (0x801f_76e4, 9) => (0xa752_3f94_8a1c_1091, queue::trailer),
        (0x801f_7724, 3) => (0x36d1_5257_46dc_794a, queue::available),
        (0x801f_7750, 3) => (0xd3cd_7526_929f_7e71, queue::head),
        (0x801f_775c, 3) => (0xe280_c98a_54ec_051f, queue::append),
        (0x801f_7768, 10) => (0xb90d_f2df_72ff_ed82, queue::publish::<true>),
        (0x801f_776c, 9) => (0xa500_5286_711f_dbf2, queue::publish::<false>),
        (0x801f_7790, 7) => (0xedb9_05a6_9974_103e, pop::<32, 29>),
        (0x801f_78f0, 7) => (0xa838_8e47_988e_54c2, queue::dequeue),
        (0x801f_790c, 2) => (0xf5dc_d27b_c6c0_0be0, queue::null),
        (0x801f_7914, 3) => (0xf5d0_c25e_d326_ca65, queue::count),
        (0x801f_7924, 2) => (0x0578_2072_71e7_1ea5, queue::empty),
        (0x801f_792c, 4) => (0xe8c5_009c_dd10_c8d0, queue::inspect),
        (0x801f_793c, 3) => (0x174b_f012_834c_ad4e, queue::advance),
        (0x801f_7948, 11) => (0x1a5d_0e4c_0de1_ae04, queue::take::<true>),
        (0x801f_7954, 8) => (0xc783_9a63_2b25_a690, queue::take::<false>),
        (0x801f_7974, 7) => (0x64cf_3692_4d5c_2f4b, queue::done),
        (0x801f_7978, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801f_7a90, 4) => (0xae85_8579_5995_3177, queue::is_empty),
        (0x801f_7aa0, 5) => (0x8e38_370b_2f2b_709f, enter::<32, 0x802d_cd74>),
        (0x801f_7ab4, 8) => (0xcee2_82bb_32e6_bf4f, create::args),
        (0x801f_7adc, 9) => (0xa8a9_6bae_239a_82d6, create::probe::<0>),
        (0x801f_7ae8, 6) => (0xc2ea_d4d6_1d5a_348e, create::probe::<1>),
        (0x801f_7b00, 7) => (0xb198_b49e_5414_71df, create::probe::<2>),
        (0x801f_7b1c, 7) => (0xb198_909e_5414_34b3, create::probe::<2>),
        (0x801f_7b38, 2) => (0x27a1_308e_466d_00e5, create::advance),
        (0x801f_7b40, 3) => (0xcd2b_9ce7_2bf8_3197, create::available),
        (0x801f_7b54, 6) => (0x84c4_9b04_8755_da28, create::size),
        (0x801f_7b70, 3) => (0x50c6_8479_a77f_c49f, create::allocated),
        (0x801f_7b7c, 4) => (0x821c_b4f4_ab85_b9d2, create::init),
        (0x801f_7b8c, 13) => (0x0db6_a9a0_1362_a648, create::begin),
        (0x801f_7bc0, 9) => (0x1daf_9938_0a6b_80ca, create::compare),
        (0x801f_7be4, 2) => (0xf5be_afc3_d5ee_a623, create::next),
        (0x801f_7bec, 2) => (0x328a_921d_1abc_7380, create::position),
        (0x801f_7bf4, 4) => (0xb617_8e9e_dcdf_ae4a, create::distance),
        (0x801f_7d2c, 4) => (0x90e4_ff99_873f_4a17, create::prepare),
        (0x801f_7d3c, 6) => (0x48c4_f9f5_b8c1_7ee4, create::shift),
        (0x801f_7d54, 9) => (0xd580_730c_560a_bab0, create::place),
        (0x801f_7d78, 2) => (0x0d83_546a_53f8_f97b, create::access),
        (0x801f_7d80, 7) => (0x4100_9d37_f2df_a039, create::restrict),
        (0x801f_7db4, 6) => (0x15e4_fbf5_4c57_68ec, create::done),
        (0x801f_7dd0, 2) => (0x6a03_2e27_0f73_70cd, leave::<32, 0x802d_cdc0>),
        (0x801f_7dd8, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801f_7f60, 32) => (0x07e4_f381_ca7b_8748, timers::first),
        (0x801f_7fe0, 15) => (0xa910_c778_7bd1_84d7, timers::last),
        (0x801f_8190, 6) => (0xd6da_a38d_78cd_3fc2, timers::stop),
        (0x801f_81a8, 2) => (0x1750_d332_2434_dc07, timers::index::<0, 0x801f_81bc>),
        (0x801f_81b0, 2) => (0xe6b4_6620_da3a_992c, timers::index::<1, 0x801f_81e0>),
        (0x801f_81e0, 13) => (0x591e_0389_6adb_5153, timers::clear),
        (0x801f_8220, 5) => (0x35eb_400a_65e8_42a6, timers::init),
        (0x801f_82d0, 3) => (0xbecf_9276_e387_0b4f, timers::valid),
        (0x801f_82dc, 3) => (0x1698_79ac_153e_d1f2, timers::position),
        (0x801f_82e8, 3) => (0x67f5_060e_dee2_0322, timers::head::<0x801f_82fc>),
        (0x801f_82f4, 2) => (0x1b23_2bd8_ae6c_3108, timers::start),
        (0x801f_82fc, 3) => (0x426c_7700_4be6_8d84, timers::tail),
        (0x801f_8308, 12) => (0x337e_0393_7022_c83a, timers::append::<true>),
        (0x801f_8314, 9) => (0x24df_94fb_3e51_47f4, timers::append::<false>),
        (0x801f_8338, 2) => (0x2953_4305_5e55_7cd8, timers::cursor),
        (0x801f_8358, 4) => (0x4119_1419_6478_3eae, timers::due),
        (0x801f_8368, 3) => (0x0b26_edd9_f797_148c, timers::front),
        (0x801f_8374, 5) => (0x36ed_ef07_cf0c_3f3a, timers::prepend),
        (0x801f_83a0, 7) => (0x689a_2888_9dc4_e4e7, timers::adjust),
        (0x801f_83b0, 3) => (0x57ed_9c33_b2c0_e782, timers::active),
        (0x801f_83c0, 2) => (0xa1f9_7964_303e_977e, timers::present),
        (0x801f_83c8, 3) => (0xfc46_9d84_4462_67a0, timers::linked),
        (0x801f_83d4, 3) => (0x67f5_020e_dee1_fc56, timers::head::<0x801f_83e4>),
        (0x801f_83e4, 3) => (0x2065_2ace_2fd5_20e4, timers::successor),
        (0x801f_83f0, 5) => (0x1419_6294_f3fe_1e50, timers::transfer),
        (0x801f_8404, 7) => (0xa6a8_9e90_0ab1_79fd, timers::reduce),
        (0x801f_8414, 3) => (0xcea1_5c33_9e2f_ecda, timers::endpoint::<0, 0x801f_8450>),
        (0x801f_8420, 4) => (0x8329_6e2f_7897_7a18, timers::move_end::<0, 0x801f_8438>),
        (0x801f_8430, 5) => (0x94a5_6c00_927c_3f95, timers::detach),
        (0x801f_8438, 3) => (0xbd9a_6f8b_6843_92f2, timers::endpoint::<4, 0x801f_84c8>),
        (0x801f_8444, 3) => (0x9329_37fc_c19c_b96c, timers::empty),
        (0x801f_8450, 3) => (0xbd9b_178b_6844_b06a, timers::endpoint::<4, 0x801f_8478>),
        (0x801f_845c, 4) => (0xdc47_897b_e53a_f00c, timers::move_end::<4, 0x801f_84c8>),
        (0x801f_846c, 3) => (0x3de9_5166_f853_a8da, timers::truncate),
        (0x801f_84c8, 7) => (0x3efd_e3e9_6f5b_61b9, timers::reset),
        (0x801f_84f0, 11) => (0x5f82_9d5a_277e_42aa, init),
        (0x801f_8524, 10) => (0xeb8a_86fc_2fd9_552d, control),
        (0x801f_854c, 13) => (0x4f7f_e4ce_2705_81b5, masks),
        (0x801f_8720, 2) => (0xd727_426e_6161_ca19, task),
        (0x801f_87c0, 4) => (0x07e0_e3f1_d695_31fc, allocate),
        (0x801f_87d0, 2) => (0xb0a3_30a9_23b2_6416, result::<false, 0x801f_87dc>),
        (0x801f_87dc, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn repeat(c: &mut Cpu, target: u32, size: u32) -> Option<u32> {
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { c.pc + size } else { target })
}
fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[5] = HIGH - 0x7520;
    c.gpr[4] = 0;
    c.gpr[30] = 0x803a_0000;
    c.gpr[3] = GKI;
    call(c, 0x8000_46b4, c.pc + 44)
}
fn control(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[30].wrapping_add(0x52c8);
    let base = state.wrapping_add(HIGH);
    let first = base.wrapping_sub(0x7818);
    m.ram(first, 100)?;
    m.ram(state, 1)?;
    m.write_u8(first + 26, 1).unwrap();
    m.write_u32(first, 0).unwrap();
    m.write_u32(first + 96, 0).unwrap();
    m.write_u16(first + 36, 0).unwrap();
    m.write_u8(state, 0).unwrap();
    c.gpr[31] = state;
    c.gpr[4] = 1;
    c.gpr[3] = base;
    c.gpr[0] = 0;
    call(c, 0x801b_1160, c.pc + 40)
}
fn masks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[30].wrapping_add(0x52c8);
    m.ram(c.gpr[1], 24)?;
    let (depth, base) = if state == GKI && c.gpr[31] == GKI {
        super::gki::save_mask(m, c.gpr[3])?
    } else {
        // A resumed block can alias the mask store with the depth byte.
        let base = c.gpr[31].wrapping_add(byte(m, state)? * 4);
        store(m, base.wrapping_add(4), c.gpr[3])?;
        let depth = byte(m, state).unwrap();
        m.write_u8(state, (depth + 1) as u8).unwrap();
        (depth, base)
    };
    c.gpr[4] = base;
    c.gpr[3] = depth;
    pop::<16, 30>(c, m)
}
fn task(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    Some(c.lr & !3)
}
fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801e_ff00, c.pc + 16)
}
