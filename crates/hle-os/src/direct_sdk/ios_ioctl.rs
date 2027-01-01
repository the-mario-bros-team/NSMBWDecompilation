//! Checked E1 IOS read, write, seek, ioctl and ioctlv request builders.
use super::transport::{enter, finish};
use super::wpad::call;
use super::{branch, pop, push, store, word, Cpu, Mem, Native};

#[cfg(test)]
mod tests;
mod transfer;

const ALLOCATE: u32 = 0x8022_60b0;
const SUBMIT: u32 = 0x8022_4910;
const VECTORS: u32 = 0x8022_5770;
const INVALIDATE: u32 = 0x801a_c440;
const FLUSH: u32 = 0x801a_c470;
const HEAP_OFFSET: u32 = 0x5d14;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        // IOS_Read
        (0x8022_5010, 13) => (0x41cb_effa_fa5f_a289, read_entry),
        (0x8022_504c, 4) => (0x2cbb_7add_fda7_3d93, allocate),
        (0x8022_505c, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_5070, 11) => (0x1c26_9877_0585_0692, init::<3, false, 31, 30, 0x8022_50f4>),
        (0x8022_509c, 4) => (0xd83a_d437_dd58_1829, request::<31, 30>),
        (0x8022_50b4, 3) => (0x192e_7aa0_778b_2073, cache::<28, 29, INVALIDATE>),
        (0x8022_50c0, 2) => (0x49f8_cdc0_80e4_c1be, read_null),
        (0x8022_50c8, 2) => (0x1746_bc15_fa1c_686d, address::<28>),
        (0x8022_50d4, 4) => (0x8ab4_457b_e48e_561a, read_args),
        (0x8022_50e4, 3) => (0x85f6_7e99_b35a_29c3, submit::<false>),
        (0x8022_50f0, 10) => (0x9cee_b319_6d48_2e62, pop::<32, 28>),
        (0x8022_5220..=0x8022_5304 | 0x8022_5410..=0x8022_54d4, _) => {
            return transfer::select(pc, words)
        }
        // IOS_IoctlAsync
        (0x8022_5500, 5) => (0x5001_2713_3310_b612, enter::<64, 0x802d_cd64>),
        (0x8022_5514, 11) => (0x613f_22ea_4ada_1fc2, save_args::<8>),
        (0x8022_5548, 4) => (0x2ce1_7edd_fdc8_139c, allocate),
        (0x8022_5558, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_556c, 11) => (0xc16e_befb_18ff_331f, init::<6, true, 23, 31, 0x8022_561c>),
        (0x8022_5598, 4) => (0x2372_4bbe_73e5_ce2c, request::<5, 31>),
        (0x8022_55b0, 3) => (0xf920_9efa_216a_765f, ioctl_cmd::<24, 27>),
        (0x8022_55bc, 2) => (0xaf06_0ffe_3b8b_9ad0, address::<27>),
        (0x8022_55c4, 5) => (0x7203_4784_9751_65e2, ioctl_out::<true, 25, 28>),
        (0x8022_55c8, 4) => (0xe347_1496_dee5_f26a, ioctl_out::<false, 25, 28>),
        (0x8022_55d8, 2) => (0xa5f0_cff9_d28e_bf06, address::<25>),
        (0x8022_55e4, 5) => (0xb05d_73af_635b_ffc5, ioctl_in::<false, 25, 26>),
        (0x8022_55f8, 3) => (0x11be_1f29_8798_2826, cache::<27, 28, FLUSH>),
        (0x8022_5604, 2) => (0x99fc_0f29_e19f_1356, check_status),
        (0x8022_560c, 3) => (0x1642_1913_31e6_bf1d, submit::<true>),
        (0x8022_5618, 4) => (0xf427_f9d8_1fbe_3f45, done::<64, 0x802d_cdb0>),
        (0x8022_5628, 4) => (0x5d54_2790_333b_3dda, finish::<64>),
        // IOS_Ioctl
        (0x8022_5640, 5) => (0x1d98_da07_1360_de45, enter::<48, 0x802d_cd6c>),
        (0x8022_5654, 9) => (0xb287_cab3_d2fb_9217, save_args::<6>),
        (0x8022_5680, 4) => (0x2cdd_aadd_fdc4_7589, allocate),
        (0x8022_5690, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_56a4, 11) => (0x04de_3bdb_97be_ca52, init::<6, false, 25, 31, 0x8022_5754>),
        (0x8022_56d0, 4) => (0x2372_4bbe_73e5_ce2c, request::<5, 31>),
        (0x8022_56e8, 3) => (0x3d2d_0e8f_156e_8951, ioctl_cmd::<26, 29>),
        (0x8022_56f4, 2) => (0x4ef4_f53c_2682_8bf2, address::<29>),
        (0x8022_56fc, 5) => (0x0181_9b05_e671_319c, ioctl_out::<true, 27, 30>),
        (0x8022_5700, 4) => (0x37ae_9006_a765_4604, ioctl_out::<false, 27, 30>),
        (0x8022_5710, 2) => (0xaf06_0ffe_3b8b_9ad0, address::<27>),
        (0x8022_5718, 6) => (0xe6b0_2d01_7cf6_9d2e, ioctl_in::<true, 27, 28>),
        (0x8022_571c, 5) => (0xea63_9ecc_b1e0_a166, ioctl_in::<false, 27, 28>),
        (0x8022_5730, 3) => (0x4066_e748_2399_91cd, cache::<29, 30, FLUSH>),
        (0x8022_573c, 2) => (0x99fc_0f29_e19f_1356, check_status),
        (0x8022_5744, 3) => (0x85de_5299_b345_4d1e, submit::<false>),
        (0x8022_5750, 4) => (0x1f11_db06_0543_3ab0, done::<48, 0x802d_cdb8>),
        (0x8022_5760, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // IOS_IoctlvAsync
        (0x8022_58b0, 5) => (0x1d95_2e07_135d_842a, enter::<48, 0x802d_cd68>),
        (0x8022_58c4, 10) => (0xb49c_016a_320f_879d, save_args::<7>),
        (0x8022_58f4, 4) => (0x2d0a_aadd_fdeb_6374, allocate),
        (0x8022_5904, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_5918, 11) => (0xeef8_8814_140a_688d, init::<7, true, 24, 31, 0x8022_5978>),
        (0x8022_5944, 6) => (0x2b2d_9a36_9d20_8aa5, prepare_vectors::<25>),
        (0x8022_595c, 3) => (0xe62f_c83a_7020_26b8, vector_status),
        (0x8022_5968, 3) => (0x1688_3913_3221_4520, submit::<true>),
        (0x8022_5974, 4) => (0x1f0b_3706_053d_b856, done::<48, 0x802d_cdb4>),
        (0x8022_5984, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        // IOS_Ioctlv
        (0x8022_59a0, 5) => (0x1d8b_9607_1355_e05d, enter::<48, 0x802d_cd70>),
        (0x8022_59b4, 8) => (0x80e4_72da_d98e_e8ce, save_args::<5>),
        (0x8022_59dc, 4) => (0x2d06_cedd_fde7_b7c9, allocate),
        (0x8022_59ec, 3) => (0x0dad_9206_6fd2_3965, allocated),
        (0x8022_5a00, 11) => (0x6b55_c327_8acb_d6dd, init::<7, false, 26, 31, 0x8022_5a60>),
        (0x8022_5a2c, 6) => (0x7aa2_a01b_873a_3dae, prepare_vectors::<27>),
        (0x8022_5a44, 3) => (0xe62f_c83a_7020_26b8, vector_status),
        (0x8022_5a50, 3) => (0x85b8_7e99_b324_c8a5, submit::<false>),
        (0x8022_5a5c, 4) => (0x1f00_e706_0534_dbe1, done::<48, 0x802d_cdbc>),
        (0x8022_5a6c, 4) => (0xc36b_dfc5_aa92_96ba, finish::<48>),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn output(c: &mut Cpu, target: u32, len: u32) -> Option<u32> {
    let (p, carry) = c.gpr[1].overflowing_add(8);
    c.gpr[0] = p;
    c.xer = (c.xer & !guest_cpu::XER_CA) | if carry { guest_cpu::XER_CA } else { 0 };
    branch(c, (p as i32).cmp(&0), p != 0, target, len)
}

fn read_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 28>(c, m)?;
    c.gpr[31] = c.gpr[3];
    c.gpr[30] = 0;
    c.gpr[29] = c.gpr[5];
    c.gpr[28] = c.gpr[4];
    output(c, 0x8022_504c, 52)
}

fn save_args<const COUNT: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr.copy_within(3..3 + COUNT, 31 - COUNT);
    c.gpr[31] = 0;
    let len = (COUNT as u32 + 3) * 4;
    output(c, c.pc + len + 8, len)
}

fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(HEAP_OFFSET))?;
    c.gpr[4] = 64;
    c.gpr[5] = 32;
    call(c, ALLOCATE, c.pc + 16)
}

fn allocated(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = c.gpr[3];
    store(m, c.gpr[1].wrapping_add(8), p)?;
    branch(c, (p as i32).cmp(&0), p != 0, c.pc + 20, 12)
}

// Reload the stack pointer after each individual callback store. Simulate
// overlapping bytes first so a bad second destination leaves no partial request.
fn reload(m: &Mem, src: u32, bytes: &mut [u8; 4], dst: u32, value: u32) -> Option<u32> {
    let input = m.ram(src, 4)?;
    for (i, b) in m.ram(dst, 4)?.iter().enumerate() {
        if let Some(j) = input.iter().position(|v| std::ptr::eq(v, b)) {
            bytes[j] = value.to_be_bytes()[i];
        }
    }
    Some(u32::from_be_bytes(*bytes))
}

fn init<
    const CMD: u32,
    const ASYNC: bool,
    const FD: usize,
    const STATUS: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let p = c.gpr[3];
    let out = c.gpr[1].wrapping_add(8);
    let callback = if ASYNC { c.gpr[29] } else { 0 };
    let argument = if ASYNC { c.gpr[30] } else { 0 };
    m.ram(p, 36)?;
    let mut bytes = word(m, out)?.to_be_bytes();
    let first = reload(m, out, &mut bytes, p + 32, callback)?;
    let arg = first.wrapping_add(36);
    let second = reload(m, out, &mut bytes, arg, argument)?;
    let flags = second.wrapping_add(40);
    m.ram(flags, 4)?;
    m.write_u32(p + 32, callback).unwrap();
    m.write_u32(arg, argument).unwrap();
    m.write_u32(flags, 0).unwrap();
    m.write_u32(p, CMD).unwrap();
    m.write_u32(p + 8, c.gpr[FD]).unwrap();
    c.gpr[5] = 0;
    c.gpr[0] = CMD;
    c.gpr[4] = second;
    let status = c.gpr[STATUS] as i32;
    branch(c, status.cmp(&0), status != 0, TARGET, 44)
}

fn request<const DST: usize, const STATUS: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let p = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[DST] = p;
    c.gpr[STATUS] = 0;
    branch(c, (p as i32).cmp(&0), p != 0, c.pc + 24, 16)
}

fn cache<const PTR: usize, const LEN: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[PTR];
    c.gpr[4] = c.gpr[LEN];
    call(c, TARGET, c.pc + 12)
}

fn read_null(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let p = c.gpr[28] as i32;
    branch(c, p.cmp(&0), p == 0, 0x8022_50d0, 8)
}

fn address<const SRC: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[SRC] ^ 0x8000_0000;
    Some(c.pc + 12)
}

fn read_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31].wrapping_add(12);
    m.ram(dst, 8)?;
    m.write_u32(dst, c.gpr[0]).unwrap();
    m.write_u32(dst + 4, c.gpr[29]).unwrap();
    let status = c.gpr[30] as i32;
    branch(c, status.cmp(&0), status != 0, 0x8022_50f4, 16)
}

fn ioctl_cmd<const CMD: usize, const OUT: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[5].wrapping_add(12), c.gpr[CMD])?;
    let p = c.gpr[OUT] as i32;
    branch(c, p.cmp(&0), p == 0, c.pc + 20, 12)
}

fn ioctl_out<const CLEAR: bool, const IN: usize, const OUT_LEN: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let dst = c.gpr[5].wrapping_add(24);
    m.ram(dst, 8)?;
    let out = if CLEAR { 0 } else { c.gpr[0] };
    m.write_u32(dst, out).unwrap();
    m.write_u32(dst + 4, c.gpr[OUT_LEN]).unwrap();
    if CLEAR {
        c.gpr[0] = 0;
    }
    let p = c.gpr[IN] as i32;
    let len = if CLEAR { 20 } else { 16 };
    branch(c, p.cmp(&0), p == 0, c.pc + len + 8, len)
}

fn ioctl_in<const CLEAR: bool, const IN: usize, const IN_LEN: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let dst = c.gpr[5].wrapping_add(16);
    m.ram(dst, 8)?;
    let ptr = if CLEAR { 0 } else { c.gpr[0] };
    m.write_u32(dst, ptr).unwrap();
    m.write_u32(dst + 4, c.gpr[IN_LEN]).unwrap();
    if CLEAR {
        c.gpr[0] = 0;
    }
    c.gpr[3] = c.gpr[IN];
    c.gpr[4] = c.gpr[IN_LEN];
    call(c, FLUSH, c.pc + if CLEAR { 24 } else { 20 })
}

fn check_status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[31] as i32;
    branch(c, status.cmp(&0), status != 0, c.pc + 24, 8)
}

fn prepare_vectors<const FIRST: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr.copy_within(FIRST..FIRST + 4, 4);
    call(c, VECTORS, c.pc + 24)
}

fn vector_status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[3] as i32;
    c.gpr[31] = c.gpr[3];
    branch(c, status.cmp(&0), status != 0, c.pc + 28, 12)
}

fn submit<const ASYNC: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[4] = if ASYNC { c.gpr[29] } else { 0 };
    call(c, SUBMIT, c.pc + 12)
}

fn done<const SIZE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[11] = c.gpr[1].wrapping_add(SIZE);
    call(c, TARGET, c.pc + 16)
}
