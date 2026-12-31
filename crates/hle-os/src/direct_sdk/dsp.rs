//! E1 DSP mailboxes and initialization. Only fixed device addresses go
//! through MMIO. Every poll and callback returns to the dispatcher.
use super::transport::half;
use super::wpad::call;
use super::{compare, store, word, Cpu, Mem, Native};

mod interrupt;
mod task;
#[cfg(test)]
mod tests;

const DEVICE: u32 = 0xcc00_0000;
const OUTBOX: u32 = DEVICE + 0x5000;
const INBOX: u32 = DEVICE + 0x5004;
const CONTROL: u32 = DEVICE + 0x500a;
const SEND: u32 = 0x801d_5720;
const ACTIVE: u32 = 0x4c50;
const CURRENT: u32 = 0x4c4c;
const LATCH: u32 = 0x4c68;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_56e0, 4) => (0xc272_3636_8abf_dbba, check_mail::<OUTBOX>),
        (0x801d_56f0, 4) => (0x7424_44c7_e62e_105e, check_mail::<INBOX>),
        (0x801d_5700, 5) => (0xe186_09e1_9834_44de, receive),
        (0x801d_5720, 5) => (0x3346_d429_4872_614f, send),
        (0x801d_5740, 10) => (0x55b4_9e83_7083_5bc0, version),
        (0x801d_576c, 3) => (0x0f4e_6a5c_57b8_fe05, initialized),
        (0x801d_5778, 2) => (0xc9c0_9d28_6ab2_516c, register),
        (0x801d_5784, 5) => (0xfda1_8609_5c4b_3b61, install),
        (0x801d_5798, 2) => (0xf91d_f7f9_7800_5c2a, unmask),
        (0x801d_57a0, 19) => (0x8471_0720_8b5c_d106, initialize),
        (0x801d_57ec, 5) => (0x9c74_ea87_8186_0f2a, restore::<16>),
        (0x801d_5800, 2) => (0x2faf_6d92_8d6f_379b, check_init),
        (0x801d_5810, 7) => (0x866f_c92d_4f57_6759, task::add),
        (0x801d_582c, 3) => (0xf928_b907_316f_3f99, task::insert),
        (0x801d_5838, 6) => (0x0e1e_c63d_edab_b781, task::activate),
        (0x801d_5850, 3) => (0x33ba_b432_a724_c641, task::first),
        (0x801d_585c, 2) => (0x543e_1b0b_d1a7_e0a8, task::boot),
        (0x801d_5864, 7) => (0x89be_991e_ef30_2753, task::finish::<true>),
        (0x801d_5940, 2) => (0xd2e9_d9ea_c619_a66b, log_entry),
        (0x801d_5968, 10) => (0xd20d_8c12_b34e_76f9, log_args),
        (0x801d_5990, 13) => (0x77b7_aa85_8d87_a889, interrupt::begin),
        (0x801d_59c4, 2) => (0x8798_9806_0c65_c0d6, interrupt::switch),
        (0x801d_59d0, 2) => (0xd86a_b6b6_4f19_0fbc, poll::<true>),
        (0x801d_59dc, 4) => (0x7d81_7a55_5f01_fba2, interrupt::flags),
        (0x801d_5a00, 3) => (0xb4ff_3ecc_3c63_4631, interrupt::message),
        (0x801d_5a0c, 2) => (0xb94c_544f_05cf_a9fd, interrupt::kind::<1, 0x801d_5a54>),
        (0x801d_5a14, 2) => (0x4cac_44e8_ad96_b2e0, interrupt::kind::<2, 0x801d_5a78>),
        (0x801d_5a1c, 2) => (0x7fee_b3ce_dcae_ce96, interrupt::kind::<3, 0x801d_5be0>),
        (0x801d_5a24, 2) => (0x5347_70be_e173_eed5, interrupt::kind::<4, 0x801d_5d80>),
        (0x801d_5a30, 6) => (0xa034_8a9d_7d1a_e5a2, interrupt::callback::<true>),
        (0x801d_5a48, 2) => (0xffb2_1942_eb59_43fb, interrupt::invoke::<false>),
        (0x801d_5a78, 3) => (0x93ca_43a5_9f5e_298e, interrupt::pending),
        (0x801d_5b18, 3) => (0xf0f0_3b8d_deca_7c47, interrupt::successor),
        (0x801d_5b24, 3) => (0x6d1e_c3c9_c8a8_38cf, interrupt::active),
        (0x801d_5b30, 3) => (0xde95_52f6_ebc5_da5d, interrupt::resume),
        (0x801d_5b40, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_5b48, 4) => (0x9667_2a2e_8a12_005c, interrupt::callback::<false>),
        (0x801d_5b58, 2) => (0xffb2_1942_eb59_43fb, interrupt::invoke::<false>),
        (0x801d_5d80, 3) => (0x2307_ac24_8d9d_e457, interrupt::request),
        (0x801d_5d8c, 3) => (0x992c_faf4_f0e8_a90d, interrupt::invoke::<true>),
        (0x801d_5d98, 2) => (0x87a0_2006_0c6c_c69c, interrupt::clear),
        (0x801d_5da0, 2) => (0x59c4_273d_6091_70f0, interrupt::restore_context),
        (0x801d_5da8, 5) => (0xb3d4_b164_66cb_f064, restore::<0x2e0>),
        (0x801d_5f70, 9) => (0x8979_ce9f_0ef4_6524, task::start),
        (0x801d_5f94, 2) => (0xd86a_b6b6_4f19_0fbc, poll::<true>),
        (0x801d_5fa0, 4) => (0xbf32_e672_996b_2162, task::initial_mail),
        (0x801d_5fb4, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_5fbc, 2) => (0x02ae_fe4b_8177_4351, task::load::<12>),
        (0x801d_5fc8, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_5fd0, 3) => (0x02dd_556c_2b87_6b18, task::command::<0x80f3_c002>),
        (0x801d_5fe0, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_5fe8, 3) => (0xc3c2_e174_948f_6472, task::address),
        (0x801d_5ff8, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_6000, 3) => (0x36db_fcb4_2e56_c6e8, task::command::<0x80f3_a002>),
        (0x801d_6010, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_6018, 2) => (0x7def_b19b_4f7e_b921, task::load::<16>),
        (0x801d_6024, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_602c, 3) => (0xc061_b3b6_190c_2429, task::command::<0x80f3_b002>),
        (0x801d_603c, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_6044, 2) => (0xe886_4876_66dd_567e, task::zero),
        (0x801d_6050, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_6058, 3) => (0xd7c3_cd01_43b0_c024, task::command::<0x80f3_d001>),
        (0x801d_6068, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_6070, 2) => (0x2e9e_0718_48a2_95f8, task::vector),
        (0x801d_607c, 2) => (0xad47_02a9_20d7_4171, poll::<false>),
        (0x801d_6084, 3) => (0x1e74_4304_477d_80f5, task::report::<0, 0>),
        (0x801d_6094, 3) => (0xd750_8ee7_002e_dcc3, task::report::<12, 32>),
        (0x801d_60a4, 3) => (0x7119_42f8_41f2_166b, task::report::<20, 80>),
        (0x801d_60b4, 3) => (0xdec5_4841_bd3f_4cf7, task::report::<16, 128>),
        (0x801d_60c4, 3) => (0x753e_6f45_6596_05c3, task::report::<28, 176>),
        (0x801d_60d4, 3) => (0x87eb_80b0_245e_20ab, task::report::<36, 224>),
        (0x801d_60e4, 6) => (0x88f2_a3d6_20a4_1c5e, task::finish::<false>),
        (0x801d_6100, 3) => (0x716a_336a_f69b_8c24, task::head),
        (0x801d_610c, 7) => (0x596f_5614_c32c_fe57, task::publish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

struct Mail {
    high: u16,
    low: u16,
}

impl Mail {
    fn receive(m: &mut Mem) -> Self {
        // Only the low half consumes the pending message.
        let high = m.read_u16(INBOX).unwrap();
        let low = m.read_u16(INBOX + 2).unwrap();
        Self { high, low }
    }

    fn send(self, m: &mut Mem) {
        // Writing the low half delivers the pair to the DSP.
        m.write_u16(OUTBOX, self.high).unwrap();
        m.write_u16(OUTBOX + 2, self.low).unwrap();
    }
}

fn check_mail<const ADDR: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let high = u32::from(m.read_u16(ADDR).ok()?);
    c.gpr[0] = high;
    c.gpr[3] = high >> 15;
    Some(c.lr & !3)
}

fn receive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mail = Mail::receive(m);
    c.gpr[0] = mail.high.into();
    c.gpr[3] = (u32::from(mail.high) << 16) | u32::from(mail.low);
    Some(c.lr & !3)
}

fn send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mail = Mail {
        high: (c.gpr[3] >> 16) as u16,
        low: c.gpr[3] as u16,
    };
    c.gpr[4] = DEVICE;
    c.gpr[0] = mail.high.into();
    mail.send(m);
    Some(c.lr & !3)
}

fn poll<const RECEIVING: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = c.gpr[3] as i32;
    compare(c, status.cmp(&0));
    Some(if (status == 0) == RECEIVING {
        c.pc - 4
    } else {
        c.pc + 8
    })
}

fn save<const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(SIZE);
    m.ram(sp, SIZE as usize + 8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    m.write_u32(top - 4, c.gpr[31]).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    Some(sp)
}

fn restore<const SIZE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1].wrapping_add(SIZE);
    let link = word(m, top.wrapping_add(4))?;
    let saved = word(m, top.wrapping_sub(4))?;
    c.gpr[0] = link;
    c.gpr[31] = saved;
    c.gpr[1] = top;
    c.lr = link;
    Some(link & !3)
}

fn version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    save::<16>(c, m)?;
    let messages = 0x8034_33d8;
    c.gpr[3..6].copy_from_slice(&[messages + 72, messages + 104, messages + 116]);
    c.cr &= !(1 << 25);
    Some(c.pc + 40)
}

fn initialized(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = word(m, c.gpr[13].wrapping_sub(LATCH))?;
    c.gpr[0] = state;
    compare(c, (state as i32).cmp(&1));
    Some(if state == 1 { 0x801d_57ec } else { c.pc + 12 })
}

fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x6028))?;
    call(c, 0x801a_b1c0, c.pc + 8)
}

fn install(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = 7;
    c.gpr[4] = 0x801d_5990;
    call(c, 0x801b_11b0, c.pc + 20)
}

fn unmask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x0100_0000;
    call(c, 0x801b_1590, c.pc + 8)
}

fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = c.gpr[13].wrapping_sub(LATCH);
    // No RAM check can fail after the first device access. CONTROL can
    // change on write, so the second mask uses a fresh read.
    m.ram(state, 32)?;
    let old = m.read_u16(CONTROL).unwrap();
    m.write_u16(CONTROL, (old & 0xff57) | 0x0800).unwrap();
    let current = m.read_u16(CONTROL).unwrap();
    let ready = current & 0xff53;
    m.write_u16(CONTROL, ready).unwrap();
    for offset in [16, 28, 20, 24] {
        m.write_u32(state + offset, 0).unwrap();
    }
    m.write_u32(state, 1).unwrap();
    c.gpr[7] = DEVICE;
    c.gpr[3] = c.gpr[31];
    c.gpr[6] = current.into();
    c.gpr[5] = ready.into();
    c.gpr[4] = 0;
    c.gpr[0] = 1;
    call(c, 0x801b_1180, c.pc + 76)
}

fn check_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(LATCH))?;
    Some(c.lr & !3)
}

fn log_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(112);
    store(m, sp, top)?;
    c.gpr[1] = sp;
    Some(if c.cr_bit(6) { c.pc + 8 } else { 0x801d_5968 })
}

fn log_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = c.gpr[1].wrapping_add(8);
    m.ram(start, 32)?;
    for (i, v) in c.gpr[3..11].iter().enumerate() {
        m.write_u32(start + i as u32 * 4, *v).unwrap();
    }
    c.gpr[1] = c.gpr[1].wrapping_add(112);
    Some(c.lr & !3)
}
