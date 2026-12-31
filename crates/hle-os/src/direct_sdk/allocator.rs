//! E1 expandable and frame heap operations. Keep the original call
//! boundaries: a lock, allocator or list callback can change the records.
use super::transport::{enter, finish, half};
use super::wpad::call;
use super::{compare, store, word, Cpu, Mem, Native};

mod expand;
mod frame;
mod list;
mod scan;
#[cfg(test)]
mod tests;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_4060, 19) => (0xabc0_e2f1_a268_d721, scan::begin::<false>),
        (0x801d_40ac, 9) => (0xe769_8c3e_476f_2512, scan::head),
        (0x801d_40d0, 2) => (0x2ea8_94b3_a59e_e3cc, scan::better::<false>),
        (0x801d_40d8, 5) => (0x0537_8ce3_210c_344d, scan::choose::<false>),
        (0x801d_40f4, 3) => (0xf0d8_634c_4c7f_6a95, scan::advance),
        (0x801d_40f8, 2) => (0x761a_02f8_8c78_0de0, nonzero::<12, 0x801d_40ac>),
        (0x801d_4100, 2) => (0x1750_cb32_2434_ce6f, zero::<31, 0x801d_411c>),
        (0x801d_4108, 4) => (0xe91c_13b7_3ca3_0b02, scan::split::<false>),
        (0x801d_411c, 8) => (0x697d_3ee0_8bdb_aa06, restore::<32, 29, 0>),
        (0x801d_4120, 7) => (0xedb9_05a6_9974_103e, restore::<32, 29, 3>),
        (0x801d_4140, 18) => (0xac05_36b9_2aa8_f088, scan::begin::<true>),
        (0x801d_4188, 7) => (0x4a48_a554_7ba0_38e1, scan::tail),
        (0x801d_41a4, 2) => (0x03bd_8607_c32f_d5cf, scan::better::<true>),
        (0x801d_41ac, 5) => (0xfc36_a75b_6275_5df7, scan::choose::<true>),
        (0x801d_41cc, 2) => (0x8965_f22b_7ac7_9ad9, nonzero::<11, 0x801d_4188>),
        (0x801d_41d4, 2) => (0x4dff_f8eb_60ca_77c6, zero::<12, 0x801d_41ec>),
        (0x801d_41dc, 3) => (0x55d7_c572_2d36_ae71, scan::split::<true>),
        (0x801d_41f0, 6) => (0x0280_b9c9_e958_a81e, restore::<16, 30, 3>),
        (0x801d_4380, 10) => (0xb244_b399_05e2_a3d8, create),
        (0x801d_43a8, 3) => (0xa8d9_5bab_4c9b_9a2c, size::<100>),
        (0x801d_43bc, 6) => (0xa8e6_9a5b_34b3_d8da, register::<false>),
        (0x801d_43d4, 23) => (0x76ba_b3be_81fc_02e3, expand::init),
        (0x801d_4460, 11) => (0xcb50_81f5_8e8a_b707, allocate::<false>),
        (0x801d_448c, 6) => (0x534f_cb92_94bb_4ab6, round_size::<true, 0x801d_44ac>),
        (0x801d_4490, 5) => (0x8efa_db61_9d99_ed3a, round_size::<false, 0x801d_44ac>),
        (0x801d_44a4, 2) => (0x10bb_7113_412a_233e, lock),
        (0x801d_44ac, 2) => (0x28a3_a132_2e04_9565, direction::<31, 0x801d_44c8>),
        (0x801d_44b4, 4) => (0xd3e0_8e15_d47f_d3bd, expand::find::<false>),
        (0x801d_44c8, 4) => (0x8420_e389_ac75_3b04, expand::find::<true>),
        (0x801d_44d8, 4) => (0xacdd_91d1_0de8_a0c1, expand::result),
        (0x801d_44e8, 2) => (0xd2b2_76fe_86a7_37d3, unlock::<29>),
        (0x801d_44f0, 8) => (0x1703_74d5_1a8b_802f, restore::<32, 29, 31>),
        (0x801d_4510, 5) => (0xbbce_0706_db46_d1b3, enter::<48, 0x802d_cd70>),
        (0x801d_4524, 9) => (0xec5c_ca89_d03b_eb6b, expand::resize),
        (0x801d_4550, 3) => (0xf05c_f6b4_b063_ac8d, check_lock::<3, 0x801d_4564>),
        (0x801d_455c, 2) => (0x10bb_1913_4129_8db6, lock),
        (0x801d_4564, 3) => (0x3b95_33ef_c031_a2d9, expand::current),
        (0x801d_46ac, 9) => (0xdf2f_f94e_61ee_2878, expand::shrink),
        (0x801d_46d0, 2) => (0xb0a3_30a9_23b2_6416, nonzero::<3, 0x801d_46dc>),
        (0x801d_46dc, 3) => (0xee81_0a83_e888_e5f5, check_lock::<27, 0x801d_46f0>),
        (0x801d_46e8, 2) => (0x59a1_0e92_7553_9d67, unlock::<27>),
        (0x801d_46f0, 3) => (0xdbec_ca80_5c27_48b8, expand::resized),
        (0x801d_46fc, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        (0x801d_4710, 9) => (0xc4ce_1963_6ffe_2f7a, expand::free),
        (0x801d_4734, 3) => (0xf05c_f6b4_b063_ac8d, check_lock::<3, 0x801d_4748>),
        (0x801d_4740, 2) => (0x10ea_9113_4151_ca60, lock),
        (0x801d_4748, 14) => (0x772d_81da_17e0_4657, expand::range),
        (0x801d_4780, 2) => (0x606c_87ee_faa8_69b2, expand::unlink),
        (0x801d_478c, 2) => (0x220e_dd42_d767_c736, zero::<4, 0x801d_479c>),
        (0x801d_479c, 3) => (0x2797_5945_0cc4_aab8, expand::recycle),
        (0x801d_47a8, 3) => (0x6326_ec3e_4ae8_0902, check_lock::<30, 0x801d_47bc>),
        (0x801d_47b4, 2) => (0xf6f5_0549_c819_89a3, unlock::<30>),
        (0x801d_47bc, 6) => (0x88f2_a3d6_20a4_1c5e, restore::<32, 30, 3>),
        (0x801d_47e0, 10) => (0xda8c_e48f_b915_6cd8, scan::total),
        (0x801d_4808, 2) => (0x10e7_9d13_414f_a8ed, lock),
        (0x801d_4810, 2) => (0x8bc0_4a2d_18fb_94a7, scan::first),
        (0x801d_4818, 5) => (0x13f7_bd4d_1356_d1e1, scan::sum),
        (0x801d_4824, 2) => (0xad46_faa9_20d7_33d9, nonzero::<3, 0x801d_4818>),
        (0x801d_482c, 3) => (0x6326_ec3e_4ae8_0902, check_lock::<30, 0x801d_4840>),
        (0x801d_4838, 2) => (0xf6f5_9149_c81a_7787, unlock::<30>),
        (0x801d_4840, 7) => (0x9ecc_a547_0f01_542b, restore::<16, 30, 31>),
        (0x801d_4860, 13) => (0xd016_bd12_c66b_fd01, scan::maximum),
        (0x801d_4894, 2) => (0x10e3_2913_414a_fafa, lock),
        (0x801d_489c, 6) => (0x0b62_21f6_6b39_d855, scan::prepare),
        (0x801d_48b4, 8) => (0x1bf7_6858_bef2_1b43, scan::capacity),
        (0x801d_48d4, 4) => (0xdefa_f4ab_e84d_b8c9, scan::compare_size),
        (0x801d_48f0, 5) => (0xe301_3861_1bb2_459a, scan::best),
        (0x801d_48fc, 2) => (0x8e67_e831_a263_0a46, nonzero::<6, 0x801d_48b4>),
        (0x801d_4904, 3) => (0x6326_ec3e_4ae8_0902, check_lock::<30, 0x801d_4918>),
        (0x801d_4910, 2) => (0xf6f9_0d49_c81d_8012, unlock::<30>),
        (0x801d_4918, 8) => (0x00dd_ed31_9938_4a73, restore::<32, 29, 29>),
        (0x801d_4940, 9) => (0x55e0_9907_0967_4c37, expand::disable),
        (0x801d_4964, 5) => (0x1fe0_ddc4_cbf0_af88, expand::mode),
        (0x801d_4978, 8) => (0x1703_74d5_1a8b_802f, restore::<32, 29, 31>),
        (0x801d_4a90, 2) => (0xa0ee_8a2a_4bb9_1e21, expand::block_size),
        (0x801d_4b80, 10) => (0xb244_b399_05e2_a3d8, create),
        (0x801d_4ba8, 3) => (0x36c6_71ac_c572_06d8, size::<72>),
        (0x801d_4bbc, 6) => (0x3378_a5e5_4f54_0ec6, register::<true>),
        (0x801d_4bd4, 12) => (0x4fdb_f254_f22f_a32a, frame::init),
        (0x801d_4c40, 11) => (0xb788_1d24_7d49_a747, allocate::<true>),
        (0x801d_4c70, 5) => (0x8efa_db61_9d99_ed3a, round_size::<false, 0x801d_4c8c>),
        (0x801d_4c84, 2) => (0x10d7_1113_4141_fad6, lock),
        (0x801d_4c8c, 2) => (0x0c77_e016_cecf_c8bf, direction::<29, 0x801d_4ce4>),
        (0x801d_4c94, 10) => (0x7dda_01d3_4753_2fc1, frame::align),
        (0x801d_4cc4, 4) => (0xd345_a53d_3a66_c72c, frame::clear::<31, 3, 0x801d_4cdc>),
        (0x801d_4cdc, 2) => (0xc271_e226_5119_a607, frame::advance),
        (0x801d_4d2c, 3) => (0x9f7d_de0a_d34f_c701, check_lock::<31, 0x801d_4d40>),
        (0x801d_4d38, 2) => (0x4c58_5d67_c378_707d, unlock::<31>),
        (0x801d_4d40, 8) => (0x00dd_ed31_9938_4a73, restore::<32, 29, 29>),
        (0x801d_4e80, 5) => (0x2948_fd0b_86c1_eb45, enter::<32, 0x802d_cd74>),
        (0x801d_4e94, 5) => (0x4c72_ace1_f77d_e31c, frame::record),
        (0x801d_4eb0, 7) => (0x4b0f_8b6d_fd31_8960, frame::reserve),
        (0x801d_4ed4, 4) => (0x3bce_f400_2aec_7a56, frame::clear::<27, 29, 0x801d_4ef0>),
        (0x801d_4ef0, 3) => (0xea41_d46b_7583_72e0, frame::commit),
        (0x801d_4f04, 11) => (0x4417_ef41_0013_4ff7, frame::push),
        (0x801d_4f38, 3) => (0x187c_59ce_6b7a_9adf, frame::result),
        (0x801d_4f44, 4) => (0x14e4_0812_7a44_b65a, finish::<32>),
        (0x801d_5020, 9) => (0xed28_80a0_9e4b_c7cb, frame::adjust),
        (0x801d_504c, 4) => (0x34d7_f1a0_caec_4ccc, frame::gap),
        (0x801d_5064, 7) => (0x9637_40f5_3467_0761, frame::trim),
        (0x801d_5088, 7) => (0x9ecc_a547_0f01_542b, restore::<16, 30, 31>),
        (0x801d_54a0, 9) => (0xe924_9b9d_efeb_acf9, list::unit_size),
        (0x801d_54d0, 4) => (0x0735_7180_108e_db5e, list::forward),
        (0x801d_5540, 4) => (0xeb18_557e_bb17_4357, list::invoke),
        (0x801d_5560, 7) => (0xda8c_9e96_b5c1_8d2b, list::allocator::<0x4db8>),
        (0x801d_5580, 7) => (0x3342_79db_7ead_7b43, list::allocator::<0x4db0>),
        (0x801d_55c0, 6) => (0xe1a9_41e5_f6f5_b315, list::init),
        (0x801d_55e0, 3) => (0x67f5_1a0e_dee2_251e, list::append),
        (0x801d_55ec, 11) => (0xcf90_7f89_97c0_b636, list::first),
        (0x801d_5618, 14) => (0x6202_e1e5_73db_0c73, list::tail),
        (0x801d_56c0, 2) => (0xf5e8_ad46_31fe_f94b, nonzero::<4, 0x801d_56d0>),
        (0x801d_56c8, 2) => (0x95b2_4313_8e7b_e6da, list::head),
        (0x801d_56d0, 4) => (0x13b8_466e_5c14_8357, list::next),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

const FLAGS: u32 = 56;
const LIST: u32 = 60;

struct Bounds {
    start: u32,
    end: u32,
}

impl Bounds {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        Some(Self {
            start: word(m, addr)?,
            end: word(m, addr.wrapping_add(4))?,
        })
    }
}

fn save<const SIZE: u32, const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<()> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(SIZE);
    m.ram(sp, SIZE as usize + 8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    for r in (FIRST..32).rev() {
        m.write_u32(top - 4 * (32 - r) as u32, c.gpr[r]).unwrap();
    }
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    Some(())
}

// RESULT is the register holding the return value, or zero for a failed search.
// Read the saved frame only after all overlapping heap stores have completed.
fn restore<const SIZE: u32, const FIRST: usize, const RESULT: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp, SIZE as usize + 8)?;
    let top = sp + SIZE;
    let lr = word(m, top + 4).unwrap();
    c.gpr[3] = if RESULT == 0 { 0 } else { c.gpr[RESULT] };
    for r in FIRST..32 {
        c.gpr[r] = word(m, top - 4 * (32 - r) as u32).unwrap();
    }
    c.gpr[0] = lr;
    c.gpr[1] = top;
    c.lr = lr;
    Some(lr & !3)
}

fn zero<const R: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[R] as i32).cmp(&0));
    Some(if c.gpr[R] == 0 { TARGET } else { c.pc + 8 })
}

fn nonzero<const R: usize, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[R] as i32).cmp(&0));
    Some(if c.gpr[R] != 0 { TARGET } else { c.pc + 8 })
}

fn flag(c: &mut Cpu, bits: u32, skip: u32) -> Option<u32> {
    c.gpr[0] = bits;
    compare(c, bits.cmp(&0));
    Some(if bits == 0 { skip } else { skip - 8 })
}

fn check_lock<const R: usize, const SKIP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = word(m, c.gpr[R].wrapping_add(FLAGS))?;
    flag(c, bits & 4, SKIP)
}

fn lock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(32);
    call(c, 0x801b_2e60, c.pc + 8)
}

fn unlock<const R: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[R].wrapping_add(32);
    call(c, 0x801b_2f40, c.pc + 8)
}

fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<16, 31>(c, m)?;
    let base = c.gpr[3];
    c.gpr[0] = base.wrapping_add(3);
    c.gpr[4] = base.wrapping_add(c.gpr[4]);
    c.gpr[6] = c.gpr[4] & !3;
    c.gpr[31] = c.gpr[0] & !3;
    let order = c.gpr[31].cmp(&c.gpr[6]);
    compare(c, order);
    Some(c.pc + if order.is_gt() { 52 } else { 40 })
}

fn size<const MIN: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[6].wrapping_sub(c.gpr[31]);
    c.gpr[0] = len;
    compare(c, len.cmp(&MIN));
    Some(c.pc + if len >= MIN { 20 } else { 12 })
}

fn register<const FRAME: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = c.gpr[5];
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = if FRAME { 0x4652_4d48 } else { 0x4558_5048 };
    c.gpr[5] = c.gpr[3].wrapping_add(if FRAME { 72 } else { 80 });
    call(c, 0x801d_39c0, c.pc + 24)
}

fn allocate<const FRAME: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<32, 29>(c, m)?;
    let (heap, alignment) = if FRAME { (31, 29) } else { (29, 31) };
    c.gpr[heap] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[alignment] = c.gpr[5];
    compare(c, (c.gpr[4] as i32).cmp(&0));
    Some(c.pc + if c.gpr[4] != 0 { 48 } else { 44 })
}

fn round_size<const EMPTY: bool, const SKIP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bits = word(m, c.gpr[3].wrapping_add(FLAGS))?;
    c.gpr[4] = if EMPTY { 4 } else { c.gpr[30].wrapping_add(3) };
    c.gpr[30] = c.gpr[4] & !3;
    flag(c, bits & 4, SKIP)
}

fn direction<const R: usize, const TAIL: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let alignment = c.gpr[R] as i32;
    compare(c, alignment.cmp(&0));
    Some(if alignment < 0 { TAIL } else { c.pc + 8 })
}
