//! E1 nandMove, nandGetRelativeName, NANDGetHomeDir and NANDInitBanner.
//! Keep the path buffers in RAM while the existing string and ISFS helpers
//! run. The SDK's banner layout is independent of the host wchar_t width.
use super::*;
use guest_cpu::XER_CA;

const STRCAT: u32 = 0x802e_1a3c;
const STRCMP: u32 = 0x802e_1ab4;
const WCSCMP: u32 = 0x802e_4498;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_8e20, 32) => (0x061c_5b12_d860_49e2, move_paths),
        (0x801d_8ea0, 19) => (0x59a9_10dc_b2a7_56b1, clear_destination),
        (0x801d_8eec, 3) => (0x4c91_ee2a_7bef_07dd, relative_name),
        (0x801d_8ef8, 3) => (0xcc3b_bcf1_ae6d_0272, destination),
        (0x801d_8f04, 3) => (0xcf43_30be_e56b_406a, slash::<STRCMP>),
        (0x801d_8f10, 2) => (0xb0a3_24a9_23b2_4fb2, result::<false, 0x801d_8f30>),
        (0x801d_8f18, 4) => (0x8dc2_fbc6_1560_9050, root),
        (0x801d_8f30, 3) => (0xcf42_84be_e56a_1c26, slash::<STRCAT>),
        (0x801d_8f3c, 3) => (0x19b3_be0f_5143_3c0c, append),
        (0x801d_8f48, 2) => (0x99fc_2729_e19f_3c1e, test::<31, 0, false, 0x801d_8f78>),
        (0x801d_8f50, 2) => (0x0641_9733_8952_30a8, check_private::<88>),
        (0x801d_8f58, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801d_8f70>),
        (0x801d_8f60, 2) => (0xdd33_3869_1a9a_0db8, check_private::<24>),
        (0x801d_8f68, 2) => (0xd773_04b6_4e46_f2f7, result::<true, 0x801d_8f78>),
        (0x801d_8f70, 2) => (0x7c68_6bcb_ae19_7418, sync::error::<-102, 0x801d_8fa8>),
        (0x801d_8f78, 2) => (0xf5dc_c27b_c6bf_f0b0, test::<30, 0, true, 0x801d_8f9c>),
        (0x801d_8f80, 6) => (0x79ff_3a2c_7801_e653, rename::<true>),
        (0x801d_8f9c, 3) => (0x284c_341c_88cd_c432, rename::<false>),
        (0x801d_8fa8, 8) => (0x99a2_f15c_5d18_4e7a, pop::<176, 28>),
        (0x801d_8fd0, 8) => (0x8a8d_7f4b_2f45_ca7b, begin_move),
        (0x801d_8ff0, 2) => (0xd772_dcb6_4e46_aeff, result::<true, 0x801d_9018>),
        (0x801d_8ff8, 6) => (0xe76b_e311_9754_e5cf, move_sync),
        (0x801d_901c, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801d_a2d0, 9) => (0xa643_262c_ff8a_f9d2, relative),
        (0x801d_a2f4, 2) => (0xb0a3_2ca9_23b2_5d4a, result::<false, 0x801d_a30c>),
        (0x801d_a2fc, 3) => (0x3c97_0df3_5237_c946, empty),
        (0x801d_a30c, 2) => (0x93d7_0a22_2826_31d0, length),
        (0x801d_a314, 5) => (0x7445_43ee_ee2d_3a4d, start_scan),
        (0x801d_a328, 3) => (0xaacc_e4a6_5de3_4512, delimiter),
        (0x801d_a334, 3) => (0xcf53_5269_847c_0521, previous),
        (0x801d_a340, 4) => (0xa199_c6b0_6280_367e, copy_name),
        (0x801d_a350, 6) => (0x0280_b9c9_e958_a81e, pop::<16, 30>),
        (0x801d_aaf0, 6) => (0xa2cc_33d8_1af8_cdf2, home),
        (0x801d_ab08, 2) => (0xa318_8692_2f11_cbaa, ready),
        (0x801d_ab14, 2) => (0x876f_cb4c_ed8c_aef7, test::<0, 0, false, 0x801d_ab24>),
        (0x801d_ab1c, 2) => (0x304f_38cc_be3d_2c26, sync::error::<-128, 0x801d_ab34>),
        (0x801d_ab24, 3) => (0x79fb_2d59_4c97_48f2, copy_home),
        (0x801d_ab30, 5) => (0xcdfd_cc8f_c217_cda2, copied),
        (0x801d_ab34, 4) => (0xa871_f178_9ae4_82fa, finish::<16>),
        (0x801d_afa0, 15) => (0x5d03_d754_b29e_3bd4, clear_banner),
        (0x801d_afdc, 7) => (0xa1c0_89fd_e74c_c736, header),
        (0x801d_aff8, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x801d_b014>),
        (0x801d_b000, 4) => (0x3761_a46a_412e_3c4d, title::<false, true>),
        (0x801d_b014, 4) => (0x58f5_4e57_5517_4146, title::<false, false>),
        (0x801d_b024, 3) => (0x50d6_40d3_4e8b_ccb0, subtitle),
        (0x801d_b030, 2) => (0xb0a3_20a9_23b2_48e6, result::<false, 0x801d_b04c>),
        (0x801d_b038, 4) => (0x3860_b202_4176_be85, title::<true, true>),
        (0x801d_b04c, 4) => (0xf170_340d_16dd_3771, title::<true, false>),
        (0x801d_b05c, 8) => (0xf7c3_b1d8_64bf_511a, pop::<32, 28>),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn begin_move(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr.copy_within(3..5, 30);
    call(c, INITIALIZED, c.pc + 32)
}

fn move_sync(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(30..32, 3);
    c.gpr[5..8].fill(0);
    call(c, 0x801d_8e20, c.pc + 24)
}

fn move_paths(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<176, 28>(c, m)?;
    let sp = c.gpr[1];
    c.gpr.copy_within(4..8, 28);
    c.gpr[0] = 0;
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = sp + 88;
    zero_path(m, sp + 88).unwrap();
    m.write_u32(sp + 24, 0).unwrap();
    m.write_u32(sp + 28, 0).unwrap();
    Some(c.pc + 128)
}

fn clear_destination(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = c.gpr[1].wrapping_add(8);
    m.ram(start, 80)?;
    for offset in (24..80).step_by(4).chain([0, 4, 8]) {
        m.write_u32(start + offset, c.gpr[0]).unwrap();
    }
    m.write_u8(start + 12, c.gpr[0] as u8).unwrap();
    call(c, ABSOLUTE, c.pc + 76)
}

fn relative_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = c.gpr[1].wrapping_add(88);
    call(c, 0x801d_a2d0, c.pc + 12)
}

fn destination(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    c.gpr[4] = c.gpr[28];
    call(c, ABSOLUTE, c.pc + 12)
}

fn slash<const OP: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    c.gpr[4] = c.gpr[13].wrapping_sub(0x6010);
    call(c, OP, c.pc + 12)
}

fn root(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    c.gpr[4] = c.gpr[13].wrapping_sub(0x600c);
    c.gpr[5] = c.gpr[1].wrapping_add(8);
    c.cr &= !(1 << 25);
    Some(c.pc + 16)
}

fn append(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(24);
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    call(c, STRCAT, c.pc + 12)
}

fn check_private<const OFFSET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(OFFSET);
    call(c, PRIVATE, c.pc + 8)
}

fn rename<const ASYNC: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(88);
    c.gpr[4] = c.gpr[1].wrapping_add(24);
    if ASYNC {
        c.gpr[5] = 0x801d_ab50;
        c.gpr[6] = c.gpr[29];
        call(c, 0x8022_7150, c.pc + 24)
    } else {
        call(c, 0x8022_7040, c.pc + 12)
    }
}

fn relative(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr.copy_within(3..5, 30);
    c.gpr[3] = c.gpr[13].wrapping_sub(0x5ff4);
    call(c, STRCMP, c.pc + 36)
}

fn empty(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5ff0);
    call(c, STRCPY, c.pc + 12)
}

fn length(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, STRLEN, c.pc + 8)
}

fn start_scan(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let len = c.gpr[3];
    let last = len.wrapping_sub(1);
    c.xer = (c.xer & !XER_CA) | if len == 0 { 0 } else { XER_CA };
    c.gpr[4] = last;
    c.gpr[0] = len;
    c.gpr[3] = c.gpr[31].wrapping_add(last);
    c.ctr = len;
    let index = last as i32;
    branch(c, index.cmp(&0), index < 0, 0x801d_a340, 20)
}

fn delimiter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let b = byte(m, c.gpr[3])?;
    c.gpr[0] = b;
    branch(c, b.cmp(&47), b == 47, 0x801d_a340, 12)
}

fn previous(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[4].wrapping_sub(1);
    c.gpr[3] = c.gpr[3].wrapping_sub(1);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr == 0 { 0x801d_a340 } else { 0x801d_a328 })
}

fn copy_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[31].wrapping_add(c.gpr[4]).wrapping_add(1);
    c.gpr[3] = c.gpr[30];
    call(c, STRCPY, c.pc + 16)
}

fn home(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = c.gpr[13].wrapping_sub(STATUS);
    m.ram(status, 4)?;
    push::<16, 32>(c, m)?;
    // The status word can alias the just-written frame through a RAM mirror.
    let value = word(m, status).unwrap() as i32;
    c.gpr[0] = value as u32;
    branch(c, value.cmp(&2), value != 2, 0x801d_ab10, 24)
}

fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    Some(0x801d_ab14)
}

fn copy_home(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = service::HOME;
    call(c, STRCPY, c.pc + 12)
}

fn copied(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let target = finish::<16>(c, m)?;
    c.gpr[3] = 0;
    Some(target)
}

#[repr(C)]
pub struct Banner {
    pub size: u32,
    pub magic: u32,
    pub flags: u32,
    pub title: u32,
    pub subtitle: u32,
    pub count: u32,
}

unsafe extern "C" {
    fn ogws_banner(flags: u32) -> Banner;
}

/// Return the banner size, header and both text fields.
///
/// # Original
/// E1 0x801DAFA0, NANDInitBanner.
/// # Confidence
/// The ogws layout uses the same title and subtitle offsets as E1.
pub fn banner(flags: u32) -> Banner {
    // SAFETY: both sides use a u32 parameter and six u32 fields by value.
    unsafe { ogws_banner(flags) }
}

fn clear_banner(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr.copy_within(3..7, 28);
    c.gpr[7] = 0x10000;
    c.gpr[4] = 0;
    c.gpr[5] = banner(c.gpr[29]).size;
    call(c, 0x8000_46b4, c.pc + 60)
}

pub(super) fn header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let b = banner(c.gpr[29]);
    let dst = c.gpr[28];
    m.ram(dst, 8)?;
    m.write_u32(dst + 4, b.flags).unwrap();
    m.write_u32(dst, b.magic).unwrap();
    c.gpr[0] = b.magic;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5fd8);
    call(c, WCSCMP, c.pc + 28)
}

fn subtitle(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[13].wrapping_sub(0x5fd8);
    call(c, WCSCMP, c.pc + 12)
}

fn title<const SUB: bool, const BLANK: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let b = banner(c.gpr[29]);
    c.gpr[3] = c.gpr[28].wrapping_add(if SUB { b.subtitle } else { b.title });
    c.gpr[4] = if BLANK {
        c.gpr[13].wrapping_sub(0x5fd4)
    } else {
        c.gpr[if SUB { 31 } else { 30 }]
    };
    c.gpr[5] = b.count;
    call(c, 0x802e_4454, c.pc + 16)
}
