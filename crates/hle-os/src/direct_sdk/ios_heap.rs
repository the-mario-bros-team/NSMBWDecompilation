//! Checked E1 IOS heap management (`iosCreateHeap`, `__iosAlloc`, `iosFree`).
//! Keep guest heap descriptors and chunk lists in guest RAM; pre-validate all
//! reads and writes before mutating state so faults decline cleanly.

use super::wpad::call;
use super::{after_store, branch, push, store, word, Cpu, Mem, Native};

mod alloc;
mod create;
mod free;
#[cfg(test)]
mod tests;

const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const HEAPS: u32 = 0x803d_9f40;
const HEADER: u32 = 16;
const MAGIC_FREE: u32 = 0xbabe_0000;
const MAGIC_USED: u32 = 0xbabe_0001;
const MAGIC_ALIGNED: u32 = 0xbabe_0002;
const MAGIC_OFFSET: u32 = 0x4542_0000;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x8022_5d80, 10) => (0x556e_1c14_5ad0_ee60, enter_two_args),
        (0x8022_5da8, 2) => (0xe457_00c5_ce03_5f23, create::aligned),
        (0x8022_5db0, 5) => (0x8595_9f20_e20f_dd00, create::first_slot),
        (0x8022_5dc4, 4) => (0x1b7e_03a0_bf91_07a6, create::slot::<1>),
        (0x8022_5dd4, 4) => (0x1ed4_5392_accc_d933, create::slot::<2>),
        (0x8022_5e38, 2) => (0x55f8_1078_e41b_92a6, create::full),
        (0x8022_5e48, 18) => (0x8343_5f67_eb38_9b3c, create::init),
        (0x8022_5e90, 8) => (0x1703_74d5_1a8b_802f, epilogue::<29>),
        (0x8022_5eb0, 12) => (0x4d34_0f89_b389_6239, alloc::enter),
        (0x8022_5ee0, 2) => (0x1dc7_9c16_d89d_2db0, zero::<29, true, 0x8022_6084>),
        (0x8022_5ee8, 2) => (0xf5e0_e07b_c6c4_0c81, zero::<30, true, 0x8022_6084>),
        (0x8022_5ef0, 3) => (0x9993_0463_d47f_770e, alloc::power_of_two),
        (0x8022_5efc, 2) => (0x0ad3_b28c_1798_4eab, alloc::min_align),
        (0x8022_5f08, 4) => (0xf700_8377_4c03_f797, alloc::round_size),
        (0x8022_5f18, 6) => (0xd7b3_6167_35bf_ab65, alloc::heap),
        (0x8022_5f38, 4) => (0xfb02_942e_0b82_b1e4, alloc::start_search),
        (0x8022_5f48, 7) => (0xf21f_3347_539a_2b5e, alloc::inspect),
        (0x8022_5f74, 3) => (0x02d4_145f_b61e_7758, alloc::fits),
        (0x8022_5f80, 2) => (0xf08c_b9ef_64df_0431, zero::<5, true, 0x8022_5f94>),
        (0x8022_5f88, 3) => (0x4b88_54fe_fd06_cacf, alloc::better),
        (0x8022_5f94, 4) => (0x05f2_2f42_d5b0_cb10, alloc::advance::<true>),
        (0x8022_5f98, 3) => (0xc050_c9af_1f11_199d, alloc::advance::<false>),
        (0x8022_5f9c, 2) => (0x5dba_7ccf_4288_ee54, zero::<8, false, 0x8022_5f48>),
        (0x8022_5fa4, 2) => (0xf08c_75ef_64de_90a5, zero::<5, true, 0x8022_6084>),
        (0x8022_5fac, 10) => (0xb8ea_79c8_f4cd_28c4, alloc::can_split),
        (0x8022_5fd4, 14) => (0xc2cd_35bc_f76e_c401, alloc::split),
        (0x8022_600c, 9) => (0x9baa_89da_4755_c67b, alloc::claim::<true, true>),
        (0x8022_6010, 8) => (0x45b3_98e6_2fc8_8ed8, alloc::claim::<false, true>),
        (0x8022_6018, 6) => (0xcc38_bb41_0370_ebe5, alloc::claim::<false, false>),
        (0x8022_6030, 3) => (0x3c06_789a_6d9e_db98, alloc::unlink_prev),
        (0x8022_603c, 5) => (0xccd0_d2eb_67ee_c40e, alloc::next::<true>),
        (0x8022_6044, 3) => (0xd531_819b_c2f4_2b05, alloc::next::<false>),
        (0x8022_6050, 9) => (0xb3c6_42e4_947f_8b59, alloc::detach),
        (0x8022_6074, 5) => (0x20fa_9488_d1f0_6f8b, alloc::align_header),
        (0x8022_6088, 9) => (0x61b9_99af_16db_fd67, epilogue::<28>),
        (0x8022_60c0, 10) => (0x5564_dc14_5ac9_e01b, enter_two_args),
        (0x8022_60e8, 2) => (0xf5e0_e07b_c6c4_0c81, zero::<30, true, 0x8022_6284>),
        (0x8022_60f0, 2) => (0xf767_dfb2_1f1b_62b1, free::heap_id),
        (0x8022_60f8, 7) => (0x77d5_d5b4_d08d_fb57, free::heap),
        (0x8022_611c, 3) => (0xe787_a27b_ebc5_c10b, free::below_base),
        (0x8022_6128, 4) => (0x2b56_adb4_0c6b_1dcd, free::above_end),
        (0x8022_6138, 5) => (0x8919_0c15_99db_6d82, free::aligned_header),
        (0x8022_614c, 5) => (0xe2df_34d7_354a_df1a, free::used_header),
        (0x8022_6160, 5) => (0xf79d_fc6d_44c6_43d2, free::mark_free),
        (0x8022_6178, 3) => (0xe50e_842f_9b6e_56e3, free::scan_next),
        (0x8022_6184, 2) => (0x3a65_3718_e727_6413, free::past_node),
        (0x8022_618c, 3) => (0xe987_9446_41fe_34b7, free::step),
        (0x8022_6190, 2) => (0x7531_20ac_3ac9_4291, zero::<7, false, 0x8022_6178>),
        (0x8022_6198, 2) => (0x45ec_12af_92b9_880f, zero::<7, true, 0x8022_61cc>),
        (0x8022_61a0, 2) => (0x1022_353c_e530_1434, free::before_cursor),
        (0x8022_61a8, 7) => (0x4a80_01f3_297b_1740, free::insert_after),
        (0x8022_61c4, 2) => (0x0fe6_bc36_bc08_8335, free::link_next_after),
        (0x8022_61cc, 7) => (0x19bc_b7a2_5f74_8173, free::insert_head),
        (0x8022_61e8, 3) => (0xe43a_05fd_df91_e468, free::link_next_head),
        (0x8022_61ec, 2) => (0x74c3_ca2e_201f_d544, zero::<6, true, 0x8022_6234>),
        (0x8022_61f4, 6) => (0x0fad_0205_51d7_e218, free::adjacent::<6, 5, 0x8022_6234>),
        (0x8022_620c, 4) => (0xe506_5f89_8ec2_5467, free::bypass::<6, 5, 0x8022_6220>),
        (0x8022_621c, 9) => (0x3c2d_36d7_3b28_b316, free::merge_next::<true>),
        (0x8022_6220, 8) => (0x5fe3_03be_99ba_5902, free::merge_next::<false>),
        (0x8022_6234, 3) => (0x8fdb_2c34_2c9d_0167, free::load_prev),
        (0x8022_6240, 6) => (0x60ba_a382_e3a8_414c, free::adjacent::<5, 6, 0x8022_6280>),
        (0x8022_6258, 4) => (0x3673_cf54_1514_1767, free::bypass::<5, 6, 0x8022_626c>),
        (0x8022_6268, 8) => (0x2569_951d_6d7c_2bb0, free::merge_prev::<true>),
        (0x8022_626c, 7) => (0x7d94_e363_77dc_e3dc, free::merge_prev::<false>),
        (0x8022_6280, 2) => (0x8dd2_3688_fc22_3134, free::succeed),
        (0x8022_6288, 8) => (0x1703_74d5_1a8b_802f, epilogue::<29>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

#[derive(Clone, Copy)]
struct HeapSlot(u32);

impl HeapSlot {
    fn index(id: u32) -> Self {
        Self(HEAPS.wrapping_add(id.wrapping_shl(4)))
    }

    fn base(self) -> u32 {
        self.0
    }

    fn size(self) -> u32 {
        self.0.wrapping_add(8)
    }

    fn head(self) -> u32 {
        self.0.wrapping_add(12)
    }
}

#[derive(Clone, Copy)]
struct Chunk(u32);

impl Chunk {
    fn tag(self) -> u32 {
        self.0
    }

    fn size(self) -> u32 {
        self.0.wrapping_add(4)
    }

    fn prev(self) -> u32 {
        self.0.wrapping_add(8)
    }

    fn next(self) -> u32 {
        self.0.wrapping_add(12)
    }
}

// Predict a reload after a sequence of pending word stores without mutating RAM.
// Physical byte identity preserves mirrors and partial overlap.
fn predict(m: &Mem, addr: u32, writes: &[(u32, u32)]) -> Option<u32> {
    let src = m.ram(addr, 4)?;
    let mut bytes: [u8; 4] = src.try_into().ok()?;
    for &(dest, value) in writes {
        let dst = m.ram(dest, 4)?;
        let wb = value.to_be_bytes();
        for (i, b) in dst.iter().enumerate() {
            if let Some(j) = src.iter().position(|p| std::ptr::eq(p, b)) {
                bytes[j] = wb[i];
            }
        }
    }
    Some(u32::from_be_bytes(bytes))
}

fn enter_two_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[31] = (-4i32) as u32;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    call(c, DISABLE, c.pc + 40)
}

fn epilogue<const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let mut saved = [0u32; 4];
    for r in (FIRST..32).rev() {
        saved[r - 28] = word(m, sp.wrapping_add((r as u32 - 24) * 4))?;
    }
    let lr = word(m, sp.wrapping_add(0x24))?;
    c.gpr[3] = c.gpr[31];
    for r in (FIRST..32).rev() {
        c.gpr[r] = saved[r - 28];
    }
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(32);
    Some(lr & !3)
}

fn zero<const REG: usize, const EQUAL: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let v = c.gpr[REG] as i32;
    branch(c, v.cmp(&0), (v == 0) == EQUAL, TARGET, 8)
}
