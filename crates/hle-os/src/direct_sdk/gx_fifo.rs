//! E1 graphics command buffers. Keep CPU and GPU records separate until
//! the link check succeeds. Device writes retain their original widths.
use super::transport::{enter, finish, leave};
use super::wpad::call;
use super::{branch, byte, pop, push, put, store, word, Cpu, Mem, Native};

mod cursor;
mod link;
mod setup;
#[cfg(test)]
mod tests;

const BASE: u32 = 0x8039_0000;
const GPU: u32 = BASE + 0x200;
const CPU: u32 = BASE + 0x224;
const CP: u32 = 0xcc00_0000;
const PI: u32 = 0xcc00_3000;
const WRITE_MASK: u32 = 0x1fff_ffe0;
const CPU_SET: u32 = 0x4dc8;
const GPU_SET: u32 = 0x4dc7;
const LINK: u32 = 0x4db0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801c_2d70, 7) => (0x9408_4267_eb5b_c6d8, link::begin),
        (0x801c_2d8c, 3) => (0xf188_9cbe_9cde_b9e5, link::second),
        (0x801c_2d98, 2) => (0x0578_8472_71e7_c891, link::answer::<0>),
        (0x801c_2da0, 6) => (0x8113_30f9_cc90_905e, link::start),
        (0x801c_2db8, 9) => (0x731f_a880_17d1_4e77, link::end::<true>),
        (0x801c_2dbc, 8) => (0x45e0_689b_ec54_98c4, link::end::<false>),
        (0x801c_2ddc, 3) => (0x2dfc_2d2d_a732_9efe, link::matches::<true>),
        (0x801c_2de0, 2) => (0xb777_4cfd_d71d_e844, link::matches::<false>),
        (0x801c_2de8, 2) => (0xfb73_6d1c_d9b9_c41e, link::answer::<1>),
        (0x801c_2df0, 4) => (0x1b37_8e90_aaf7_dc53, link::distance),
        (0x801c_2e08, 2) => (0x9f50_52a9_19e2_8f88, link::nonnegative::<3, 0x801c_2e1c>),
        (0x801c_2e10, 2) => (0x7c96_b031_9827_57b7, link::nonnegative::<6, 0x801c_2e1c>),
        (0x801c_2e1c, 2) => (0x60a0_133f_c2f8_4faa, link::zero::<0, 0x801c_2e54>),
        (0x801c_2e54, 5) => (0xcdfd_cc8f_c217_cda2, link::failed),
        (0x801c_2e58, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801c_2e70, 5) => (0x3032_460b_8a2d_761e, enter::<32, 0x802d_cd74>),
        (0x801c_2e84, 2) => (0x2447_5722_20ed_1453, setup::lock),
        (0x801c_2e8c, 3) => (0x189a_7a5f_6121_4c67, setup::cpu_arg),
        (0x801c_2ebc, 24) => (0x67a3_949e_b3b1_19dc, setup::cpu_copy),
        (0x801c_2f1c, 2) => (0x38dc_2906_2550_5f65, setup::linked::<0x801c_2fa8>),
        (0x801c_2f24, 32) => (0x0751_8eec_1a0d_5622, setup::cpu_link),
        (0x801c_2fa8, 5) => (0x5144_0015_33c7_b168, setup::unlink),
        (0x801c_2fbc, 29) => (0x92c4_288a_9c28_02af, setup::cpu_detach::<true>),
        (0x801c_2fd8, 22) => (0x0698_9118_5e2b_774c, setup::cpu_detach::<false>),
        (0x801c_3030, 2) => (0x7321_6f28_ef4d_9207, setup::unlock),
        (0x801c_3038, 2) => (0x2cd9_7726_eca8_fa9a, leave::<32, 0x802d_cdc0>),
        (0x801c_3040, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_3050, 5) => (0x3035_d60b_8a30_a0a5, enter::<32, 0x802d_cd74>),
        (0x801c_3064, 2) => (0x244d_4322_20f1_5e05, setup::lock),
        (0x801c_306c, 14) => (0xd523_ca9b_7d27_8b34, setup::disable),
        (0x801c_30dc, 32) => (0xc671_f01e_5251_965a, setup::gpu_copy),
        (0x801c_315c, 32) => (0xeb39_875c_10b3_0b69, setup::pointers),
        (0x801c_31dc, 8) => (0x060b_48ff_975c_cc34, setup::limits),
        (0x801c_3200, 2) => (0x38db_d506_254f_d0a9, setup::linked::<0x801c_3240>),
        (0x801c_3208, 14) => (0x49cf_ebb9_0a0c_4104, setup::gpu_link),
        (0x801c_3274, 21) => (0x058a_6a8d_be56_85a2, setup::enable),
        (0x801c_32c8, 2) => (0x2ce9_0726_ecb4_fc7d, leave::<32, 0x802d_cdc0>),
        (0x801c_32d0, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801c_32e0, 4) => (0x105e_70f1_db58_1452, cursor::begin),
        (0x801c_32f0, 3) => (0xfb1d_7c7b_b0c9_1759, cursor::active),
        (0x801c_32fc, 12) => (0x80f5_f48e_7b1b_cc6a, cursor::producer),
        (0x801c_332c, 15) => (0x1bc8_d7d3_7a64_084c, cursor::consumer),
        (0x801c_3368, 13) => (0x8a26_499b_cc1e_f503, cursor::sync),
        (0x801c_339c, 2) => (0x74c3_e22e_201f_fe0c, link::zero::<6, 0x801c_33cc>),
        (0x801c_33a4, 7) => (0x0ac0_99f4_c9f6_2167, cursor::distance),
        (0x801c_33d0, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801c_3440, 8) => (0xc94c_8607_e76e_1b2b, cursor::get),
        (0x801c_346c, 25) => (0xe136_6d17_ed4f_63b6, cursor::copy),
        (0x801c_34d0, 2) => (0xdbe1_cab5_7378_d38e, cursor::count),
        (0x801c_34e0, 2) => (0xa60c_2ec7_48d9_b672, cursor::wrap),
        (0x801c_3540, 8) => (0xd5db_cbf3_3155_f81c, init),
        (0x801c_3560, 2) => (0x111c_5e92_3e2b_5813, unmask),
        (0x801c_356c, 8) => (0x3527_cd07_75a9_5df4, clear_cpu),
        (0x801c_358c, 5) => (0x39f0_f5b9_296b_f5d8, clear_gpu),
        (0x801c_35a0, 7) => (0xc1fb_73e3_c13b_c3ad, reset),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn sda(c: &Cpu, offset: u32) -> u32 {
    c.gpr[13].wrapping_sub(offset)
}

// Only the expected register window or a complete RAM mirror is safe
// to access after the first observable operation.
fn window(m: &Mem, addr: u32, device: u32) -> Option<u32> {
    if addr != device {
        m.ram(addr, if device == CP { 60 } else { 24 })?;
    }
    Some(addr)
}

fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    c.gpr[3] = 17;
    c.gpr[4] = 0x801c_2b80;
    call(c, 0x801b_11b0, c.pc + 32)
}

fn unmask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x4000;
    call(c, 0x801b_1590, c.pc + 8)
}

fn clear_cpu(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = sda(c, 0x4db8);
    m.ram(slot, 8)?;
    m.write_u32(slot + 4, c.gpr[3]).unwrap();
    m.write_u32(slot, 0).unwrap();
    c.gpr[31] = 0;
    c.gpr[3..6].copy_from_slice(&[CPU, 0, 36]);
    call(c, 0x8000_46b4, c.pc + 32)
}

fn clear_gpu(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3..6].copy_from_slice(&[GPU, 0, 36]);
    call(c, 0x8000_46b4, c.pc + 20)
}

fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = sda(c, CPU_SET);
    m.ram(flag, 2)?;
    m.ram(c.gpr[1], 24)?;
    put(m, flag, c.gpr[31]).unwrap();
    put(m, flag + 1, c.gpr[31]).unwrap();
    pop::<16, 31>(c, m)
}
