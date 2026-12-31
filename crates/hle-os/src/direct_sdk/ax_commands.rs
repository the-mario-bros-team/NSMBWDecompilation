//! E1 AX command list construction, following ax_next_frame in src/audio/ax.rs.
//! Calls, polls and the two halves of the route record retire separately.
use super::{compare, store, word, Cpu, Mem, Native};
mod ring;
mod setup;
use ring::*;
use setup::*;
#[cfg(test)]
mod tests;

const CURSOR: u32 = 0x5114;
const MODE: u32 = 0x5118;
const COST: u32 = 0x511c;
const SCRATCH: u32 = 0x8037_bea0;
const FLUSH: u32 = 0x801a_c470;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801a_0e90, 14) => (0x8f3a_b5e5_3073_9879, begin),
        (0x801a_0ec8, 24) => (0xa4ac_7f1e_33c7_6d8c, address::<true>),
        (0x801a_0f3c, 18) => (0xae28_2bf6_3bfb_6b06, stereo),
        (0x801a_1014, 21) => (0x7bc1_155e_a758_b28d, address::<false>),
        (0x801a_138c, 2) => (0x73c6_5206_0076_40ac, get::<0x801a_06d0>),
        (0x801a_1394, 3) => (0x1c6b_675e_4210_e325, available::<0x801a_143c>),
        (0x801a_13a0, 24) => (0xccbc_70f3_1059_a18d, input::<5>),
        (0x801a_1400, 17) => (0x9f0b_226c_eb9f_78e2, output::<0>),
        (0x801a_143c, 2) => (0x73c6_4206_0076_257c, get::<0x801a_07b0>),
        (0x801a_1444, 3) => (0x1c6b_675e_4210_e325, available::<0x801a_14ec>),
        (0x801a_1450, 24) => (0x48e6_1f5f_a104_6e02, input::<6>),
        (0x801a_14b0, 17) => (0x9f0a_d26c_eb9e_f0f2, output::<1>),
        (0x801a_14ec, 2) => (0x73c5_f206_0075_9d8c, get::<0x801a_0890>),
        (0x801a_14f4, 3) => (0x1c6b_675e_4210_e325, available::<0x801a_159c>),
        (0x801a_1500, 24) => (0x079e_11a1_c350_dec3, input::<7>),
        (0x801a_1560, 18) => (0xf264_dc3b_1a8e_78d1, output::<2>),
        (0x801a_159c, 3) => (0xcab0_904b_e63d_09af, optional),
        (0x801a_15a8, 32) => (0x6128_ea10_c515_b808, extra),
        (0x801a_1628, 32) => (0xd2fd_b0e3_2a7d_c573, routes),
        (0x801a_16a8, 23) => (0xea11_a055_af64_1a4d, finish_routes),
        (0x801a_1784, 32) => (0x23e8_376f_f0ff_3ad9, mix),
        (0x801a_1804, 10) => (0xe5a2_2c66_5cd4_bff9, flush),
        (0x801a_182c, 8) => (0xf7c3_b1d8_64bf_511a, finish),
        (0x801a_1850, 20) => (0x619a_8a46_2865_e36d, initialize),
        (0x801a_18f0, 2) => (0x84d7_b030_1ec4_cd23, check_level),
        (0x801a_1900, 2) => (0x3b93_6d00_44b3_ffa4, set_level),
        (0x801a_1ce0, 32) => (0xdba9_8745_82f9_c7ca, task),
        (0x801a_1d60, 10) => (0xc0e2_0967_81fc_22f6, configure),
        (0x801a_1d8c, 2) => (0xb0a3_30a9_23b2_6416, ready),
        (0x801a_1d98, 3) => (0xd1ff_0e27_9af0_d811, schedule),
        (0x801a_1da4, 4) => (0x86c4_5eb1_0d50_66dd, started),
        (0x801a_1da8, 3) => (0xb4ab_f3fa_9bf9_ceed, started),
        (0x801a_1db4, 6) => (0x0280_b9c9_e958_a81e, task_return),
        (0x801a_1dd0, 25) => (0x55c1_8599_0ca1_b62a, start),
        (0x801a_1e08, 11) => (0x9494_4fbd_2590_b21c, clear::<9, 5, 0>),
        (0x801a_1e34, 3) => (0x5e52_8367_66fc_d1f9, sync::<0x8e0, 0x480>),
        (0x801a_1e40, 14) => (0x0d9c_7f69_c26d_0a4e, clear::<8, 4, 24>),
        (0x801a_1e50, 10) => (0xb923_5237_d939_70d0, clear::<8, 4, 0>),
        (0x801a_1e78, 3) => (0xd363_ce4c_c46c_dc90, sync::<0x5e0, 0x300>),
        (0x801a_1e84, 16) => (0xd49f_fc43_92b9_0f0b, clear::<10, 4, 36>),
        (0x801a_1e94, 12) => (0x9cdd_01e2_1e06_bedc, clear::<10, 4, 0>),
        (0x801a_1ec4, 3) => (0x73ec_ba7b_a095_9277, sync::<0x40, 0x5a0>),
        (0x801a_1ed4, 3) => (0x0527_5a66_5c3d_3705, register),
        (0x801a_1ee0, 16) => (0xa921_cd7e_e749_3b34, ring),
        (0x801a_1f38, 5) => (0x9de3_d8ae_e0da_f7b0, prime),
        (0x801a_1f4c, 7) => (0xbd26_0ed0_086d_c6a3, dma_mode),
        (0x801a_1f90, 6) => (0xb5e8_04c0_cc59_ce9b, dma),
        (0x801a_1fac, 7) => (0x6637_e006_ae74_4db7, exit),
        (0x801a_2020, 3) => (0xaf6e_118b_8353_c413, lead::<3>),
        (0x801a_202c, 5) => (0x2397_58dd_7959_d9e4, distance::<3, true>),
        (0x801a_2034, 3) => (0xede8_3a68_7949_86a7, distance::<3, false>),
        (0x801a_2040, 3) => (0x1890_0272_e0b6_5bd8, wrap),
        (0x801a_2120, 3) => (0x3eaf_cfbc_eb91_d82e, lead::<4>),
        (0x801a_212c, 5) => (0x6466_6cd7_63d2_6781, distance::<4, true>),
        (0x801a_2134, 3) => (0xfe92_cffc_d196_bf17, distance::<4, false>),
        (0x801a_2140, 4) => (0xc261_ad4b_6c36_0e9d, clamp::<true>),
        (0x801a_2148, 2) => (0xc635_6df3_b07a_9b4b, clamp::<false>),
        (0x801a_2154, 6) => (0xef5c_ac2b_2d6c_973a, commit),
        (0x801a_216c, 3) => (0xeac9_e83c_b646_3fa2, rewind),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

pub(super) fn sda(c: &Cpu, off: u32) -> u32 {
    c.gpr[13].wrapping_sub(off)
}

pub(super) fn call(c: &mut Cpu, target: u32, bytes: u32) -> Option<u32> {
    c.lr = c.pc + bytes;
    c.calls += 1;
    Some(target)
}

pub(super) fn half(m: &Mem, addr: u32) -> Option<u32> {
    let b = m.ram(addr, 2)?;
    Some(u16::from_be_bytes([b[0], b[1]]) as u32)
}

pub(super) fn save<const N: usize>(c: &mut Cpu, m: &mut Mem, size: u32) -> Option<()> {
    let sp = c.gpr[1].wrapping_sub(size);
    m.ram(sp, size as usize + 8)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + size + 4, c.lr).unwrap();
    for i in 0..N {
        m.write_u32(sp + size - 4 * (i as u32 + 1), c.gpr[31 - i])
            .unwrap();
    }
    c.gpr[1] = sp;
    Some(())
}

pub(super) fn restore<const N: usize>(c: &mut Cpu, m: &Mem, size: u32) -> Option<u32> {
    let top = c.gpr[1].wrapping_add(size);
    let first = top.wrapping_sub(4 * N as u32);
    m.ram(first, 4 * N + 8)?;
    let lr = word(m, top.wrapping_add(4))?;
    for i in 0..N {
        c.gpr[32 - N + i] = word(m, first + 4 * i as u32).unwrap();
    }
    c.gpr[0] = lr;
    c.gpr[1] = top;
    c.lr = lr;
    Some(lr & !3)
}

fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cost = sda(c, COST);
    let slot = sda(c, CURSOR);
    m.ram(cost, 4)?;
    m.ram(slot, 4)?;
    save::<4>(c, m, 32)?;
    m.write_u32(cost, 0x1e83).unwrap();
    c.gpr[0] = 0x1e83;
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = word(m, slot).unwrap();
    call(c, 0x801a_2180, 56)
}

// A register can already hold the first destination. All later addresses
// follow the live cursor. Refuse self-redirection through either RAM alias
// before committing any part of a command.
struct Writer {
    slot: u32,
    cursor: u32,
    dest: u32,
}

fn overlaps(m: &Mem, slot: u32, addr: u32, len: usize) -> Option<bool> {
    let a = m.ram(slot, 4)?.as_ptr().addr();
    let b = m.ram(addr, len)?.as_ptr().addr();
    Some(a < b + len && b < a + 4)
}

impl Writer {
    fn checked(m: &Mem, slot: u32, cursor: u32, dest: u32, count: usize) -> Option<Self> {
        if overlaps(m, slot, dest, 2)?
            || (count > 1 && overlaps(m, slot, cursor.wrapping_add(2), 2 * (count - 1))?)
        {
            return None;
        }
        Some(Self { slot, cursor, dest })
    }

    fn new(c: &Cpu, m: &Mem, first: Option<u32>, count: usize) -> Option<Self> {
        let slot = sda(c, CURSOR);
        let cursor = word(m, slot)?;
        Self::checked(m, slot, cursor, first.unwrap_or(cursor), count)
    }

    fn put(&self, m: &mut Mem, value: u32) {
        m.write_u16(self.dest, value as u16).unwrap();
    }

    // Some source loads fall between the halfword and cursor stores.
    fn advance(&mut self, m: &mut Mem) {
        self.cursor = self.cursor.wrapping_add(2);
        self.dest = self.cursor;
        m.write_u32(self.slot, self.cursor).unwrap();
    }

    fn push(&mut self, m: &mut Mem, value: u32) {
        self.put(m, value);
        self.advance(m);
    }

    fn publish(&self, c: &mut Cpu) {
        c.gpr[4] = self.cursor.wrapping_sub(2);
        c.gpr[5] = self.cursor;
    }
}

fn cost(c: &mut Cpu, m: &mut Mem, amount: u32) {
    let field = sda(c, COST);
    let old = word(m, field).unwrap();
    let total = old.wrapping_add(amount);
    m.write_u32(field, total).unwrap();
    c.gpr[0] = total;
    c.gpr[3] = old;
}

fn address<const STUDIO: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let local = c.gpr[1].wrapping_add(8);
    let mut w = Writer::new(c, m, None, 3)?;
    if overlaps(m, w.slot, local, 4)? {
        return None;
    }
    let mode = sda(c, MODE);
    m.ram(mode, 4)?;
    if STUDIO {
        m.ram(sda(c, COST), 4)?;
    }
    m.write_u32(local, c.gpr[3]).unwrap();
    w.put(m, if STUDIO { 0 } else { 4 });
    let high = word(m, local).unwrap() >> 16;
    w.advance(m);
    w.put(m, high);
    let low = word(m, local).unwrap();
    w.advance(m);
    w.put(m, low);
    let value = word(m, mode).unwrap();
    w.advance(m);
    if STUDIO {
        cost(c, m, 0x101e);
        c.gpr[4] = w.cursor;
        c.gpr[5] = value;
        compare(c, (value as i32).cmp(&0));
        Some(if value == 0 { 0x801a_0f3c } else { 0x801a_0f28 })
    } else {
        c.gpr[0] = value;
        c.gpr[3] = w.cursor.wrapping_sub(2);
        c.gpr[5] = w.cursor;
        compare(c, value.cmp(&2));
        Some(if value == 2 { 0x801a_1068 } else { 0x801a_138c })
    }
}

fn stereo(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut w = Writer::new(c, m, Some(c.gpr[4]), 3)?;
    m.ram(sda(c, COST), 4)?;
    w.push(m, 1);
    w.push(m, c.gpr[28] >> 16);
    w.push(m, c.gpr[28]);
    w.publish(c);
    cost(c, m, 0x2dd);
    Some(0x801a_1010)
}

fn get<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, TARGET, 8)
}

fn available<const SKIP: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let buffer = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = buffer;
    compare(c, (buffer as i32).cmp(&0));
    Some(if buffer == 0 { SKIP } else { c.pc + 12 })
}

fn input<const KIND: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut w = Writer::new(c, m, None, 4)?;
    let local = c.gpr[1].wrapping_add(8);
    let selector = sda(c, 0x512c + 2 * (KIND - 5));
    m.ram(selector, 2)?;
    m.ram(local, 4)?;
    w.put(m, KIND);
    let level = half(m, selector).unwrap();
    w.advance(m);
    w.put(m, level);
    let high = word(m, local).unwrap() >> 16;
    w.advance(m);
    w.put(m, high);
    let value = word(m, local).unwrap();
    w.advance(m);
    w.push(m, value);
    w.publish(c);
    c.gpr[0] = value;
    c.gpr[3] = local;
    call(c, 0x801a_0710 + 0xe0 * (KIND - 5), 96)
}

fn output<const BUS: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut w = Writer::new(c, m, None, 2)?;
    let local = c.gpr[1].wrapping_add(8);
    let high = word(m, local)? >> 16;
    m.ram(sda(c, COST), 4)?;
    if BUS == 2 {
        m.ram(sda(c, 0x5120), 4)?;
    }
    w.put(m, high);
    let low = word(m, local).unwrap();
    w.advance(m);
    w.push(m, low);
    w.publish(c);
    cost(c, m, 0x8bb);
    if BUS == 2 {
        optional(c, m)
    } else {
        c.gpr[3] = local;
        call(c, if BUS == 0 { 0x801a_07b0 } else { 0x801a_0890 }, 68)
    }
}

fn optional(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, sda(c, 0x5120))?;
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&0));
    Some(if flag == 0 { 0x801a_1624 } else { 0x801a_15a8 })
}

fn extra(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut w = Writer::new(c, m, None, 5)?;
    let level = sda(c, 0x5128);
    let arg = sda(c, 0x5124);
    m.ram(level, 2)?;
    m.ram(arg, 4)?;
    m.ram(sda(c, COST), 4)?;
    w.push(m, 10);
    w.put(m, 0x8000);
    let select = half(m, level).unwrap();
    w.advance(m);
    w.put(m, select);
    let high = word(m, arg).unwrap() >> 16;
    w.advance(m);
    w.put(m, high);
    let low = word(m, arg).unwrap();
    w.advance(m);
    w.push(m, low);
    w.publish(c);
    cost(c, m, 0x73a);
    c.gpr[3] = w.cursor;
    Some(0x801a_1628)
}

// Route words may be modified by the output, so sample them separately
// for each half. The first block stops before publishing its last cursor.
fn routes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    m.ram(base, 12)?;
    let mut w = Writer::new(c, m, Some(c.gpr[3]), 6)?;
    w.push(m, 13);
    for addr in [base, base + 4] {
        let high = word(m, addr).unwrap() >> 16;
        w.push(m, high);
        let low = word(m, addr).unwrap();
        w.push(m, low);
    }
    let high = word(m, base + 8).unwrap() >> 16;
    w.put(m, high);
    c.gpr[0] = high;
    c.gpr[3] = w.cursor.wrapping_add(2);
    Some(0x801a_16a8)
}

fn finish_routes(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30].wrapping_add(8);
    let ptr = c.gpr[3];
    let mut w = Writer::checked(m, sda(c, CURSOR), ptr, ptr, 3)?;
    m.ram(base, 8)?;
    m.ram(sda(c, MODE), 4)?;
    m.ram(sda(c, COST), 4)?;
    m.write_u32(w.slot, ptr).unwrap();
    let low = word(m, base).unwrap();
    w.push(m, low);
    let high = word(m, base + 4).unwrap() >> 16;
    w.push(m, high);
    let low = word(m, base + 4).unwrap();
    w.push(m, low);
    let mode = word(m, sda(c, MODE)).unwrap();
    c.gpr[4] = w.cursor;
    cost(c, m, 0x199);
    compare(c, mode.cmp(&2));
    Some(if mode == 2 { 0x801a_1704 } else { 0x801a_1784 })
}

fn mix(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut w = Writer::new(c, m, Some(c.gpr[4]), 6)?;
    let select = sda(c, 0x512a);
    m.ram(select, 2)?;
    m.ram(sda(c, COST), 4)?;
    w.put(m, 11);
    let level = half(m, select).unwrap();
    w.advance(m);
    for value in [
        level,
        c.gpr[28] >> 16,
        c.gpr[28],
        c.gpr[29] >> 16,
        c.gpr[29],
    ] {
        w.push(m, value);
    }
    w.publish(c);
    cost(c, m, 0x494);
    c.gpr[0] = 14;
    Some(0x801a_1804)
}

fn flush(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut w = Writer::new(c, m, Some(c.gpr[5]), 1)?;
    m.ram(sda(c, COST), 4)?;
    w.push(m, c.gpr[0]);
    cost(c, m, 30);
    c.gpr[6] = c.gpr[3];
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 128;
    c.gpr[5] = w.cursor;
    call(c, FLUSH, 40)
}

fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    restore::<4>(c, m, 32)
}
