//! Audio PLL configuration and DSP reset/boot MMIO sequences (`0x801a_bf60..0x801a_c350`).

use super::*;

const HOLLYWOOD: u32 = 0xcd80_0000;
const DSP: u32 = 0xcc00_0000;

pub(super) fn pll_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = c.gpr[3];
    push::<32, 28>(c, m)?;
    let r5 = (m.read_u32(HOLLYWOOD + 0x180).ok()? & !0x100) | (mode << 8);
    m.write_u32(HOLLYWOOD + 0x180, r5 & !0x80).ok()?;
    let r0 = m.read_u32(HOLLYWOOD + 0x1d0).ok()? & 0x3fff_ffff;
    m.write_u32(HOLLYWOOD + 0x1d0, r0).ok()?;
    c.gpr[4] = HOLLYWOOD;
    c.gpr[31] = mode;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    call(c, 0x801b_5fa0, c.pc + 76)
}

pub(super) fn delay_start<const START: usize, const BASE: usize>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[4] = 0x431c_0000;
    c.gpr[START] = c.gpr[3];
    c.gpr[30] = 0x431b_de83;
    c.gpr[BASE] = 0x8000_0000;
    call(c, 0x801b_5fa0, c.pc + 20)
}

pub(super) fn delay_wait<const START: usize, const BASE: usize, const LIMIT: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let bus = word(m, c.gpr[BASE].wrapping_add(0xf8))?;
    let ticks = c.gpr[3].wrapping_sub(c.gpr[START]) << 3;
    let divisor = (((u64::from(c.gpr[30]) * u64::from(bus >> 2)) >> 32) as u32) >> 15;
    let elapsed = ticks.checked_div(divisor).unwrap_or(0);
    c.gpr[3] = ticks;
    c.gpr[0] = elapsed;
    branch(c, elapsed.cmp(&LIMIT), elapsed < LIMIT, c.pc - 4, 36)
}

pub(super) fn check_mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[31] as i32;
    branch(c, mode.cmp(&0), mode != 0, 0x801a_c014, 8)
}

pub(super) fn pll_reg<const OFF: u32, const AND: u32, const OR: u32, const BYTES: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let addr = HOLLYWOOD + OFF;
    let val = (m.read_u32(addr).ok()? & AND) | OR;
    m.write_u32(addr, val).ok()?;
    c.gpr[3] = HOLLYWOOD;
    c.gpr[0] = val;
    call(c, 0x801b_5fa0, c.pc + BYTES)
}

pub(super) fn init_audio_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x5048);
    m.ram(flag, 4)?;
    push::<16, 31>(c, m)?;
    let v = word(m, flag).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x801a_c1a4, 28)
}

pub(super) fn call_pll_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    call(c, 0x801a_bf60, c.pc + 8)
}

pub(super) fn save_dsp_stub(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x8100_0000;
    c.gpr[5] = 128;
    c.gpr[3] = c.gpr[3].wrapping_sub(128);
    call(c, 0x8000_4364, c.pc + 16)
}

pub(super) fn load_dsp_stub(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x8033_2770;
    c.gpr[3] = 0x8100_0000;
    c.gpr[5] = 128;
    call(c, 0x8000_4364, c.pc + 20)
}

pub(super) fn flush_dsp_stub(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8100_0000;
    c.gpr[4] = 128;
    call(c, 0x801a_c470, c.pc + 12)
}

pub(super) fn dsp_reset_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u16(DSP + 0x5012, 67).ok()?;
    m.write_u16(DSP + 0x500a, 2220).ok()?;
    let csr = m.read_u16(DSP + 0x500a).ok()? | 1;
    m.write_u16(DSP + 0x500a, csr).ok()?;
    let bit = u32::from(m.read_u16(DSP + 0x500a).ok()? & 1);
    c.gpr[3] = DSP;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801a_c1f8, 44)
}

pub(super) fn dsp_wait_mailbox(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u16(DSP + 0x5000, 0).ok()?;
    let hi = u32::from(m.read_u16(DSP + 0x5004).ok()?);
    let _lo = m.read_u16(DSP + 0x5006).ok()?;
    let bit = (hi << 16) & 0x8000_0000;
    c.gpr[4] = DSP;
    c.gpr[3] = hi;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801a_c210, 32)
}

pub(super) fn dsp_dma_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u32(DSP + 0x5020, 0x0100_0000).ok()?;
    m.write_u32(DSP + 0x5024, 0).ok()?;
    m.write_u32(DSP + 0x5028, 32).ok()?;
    let csr = u32::from(m.read_u16(DSP + 0x500a).ok()?);
    c.gpr[4] = DSP;
    c.gpr[3] = 0;
    c.gpr[0] = 32;
    c.gpr[5] = csr;
    Some(c.pc + 40)
}

pub(super) fn dsp_dma_poll(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[4].wrapping_add(0x500a);
    if m.ram(addr, 2).is_none() && addr != DSP + 0x500a {
        return None;
    }
    let csr = u32::from(m.read_u16(addr).ok()?);
    let bit = csr & 0x20;
    c.gpr[5] = csr;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, c.pc, 12)
}

pub(super) fn dsp_dma_test(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[5] & 0x20;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, c.pc - 4, 8)
}

pub(super) fn dsp_ack_and_tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u16(DSP + 0x500a, c.gpr[5] as u16).ok()?;
    c.gpr[3] = DSP;
    call(c, 0x801b_5fa0, c.pc + 12)
}

pub(super) fn dsp_tick_start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_5fa0, c.pc + 8)
}

pub(super) fn dsp_tick_wait(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let delta = c.gpr[3].wrapping_sub(c.gpr[31]);
    c.gpr[0] = delta;
    branch(
        c,
        (delta as i32).cmp(&2194),
        (delta as i32) < 2194,
        0x801a_c264,
        12,
    )
}

pub(super) fn dsp_halt_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.write_u16(DSP + 0x500a, c.gpr[5] as u16).ok()?;
    let csr = m.read_u16(DSP + 0x500a).ok()? & !0x800;
    m.write_u16(DSP + 0x500a, csr).ok()?;
    let bit = u32::from(m.read_u16(DSP + 0x500a).ok()? & 0x400);
    c.gpr[3] = DSP;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801a_c2b8, 32)
}

pub(super) fn dsp_halt_poll(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x500a);
    if m.ram(addr, 2).is_none() && addr != DSP + 0x500a {
        return None;
    }
    let bit = u32::from(m.read_u16(addr).ok()? & 0x400);
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801a_c2b8, 12)
}

pub(super) fn dsp_unhalt(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let csr = m.read_u16(DSP + 0x500a).ok()? & !4;
    m.write_u16(DSP + 0x500a, csr).ok()?;
    let mail = u32::from(m.read_u16(DSP + 0x5004).ok()?);
    c.gpr[3] = DSP;
    c.gpr[0] = mail;
    Some(0x801a_c2e4)
}

pub(super) fn dsp_wait_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[0] & 0x8000;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801a_c2e0, 8)
}

pub(super) fn dsp_finish_reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let _mail = m.read_u16(DSP + 0x5006).ok()?;
    let r3 = u32::from(m.read_u16(DSP + 0x500a).ok()?) | 4;
    m.write_u16(DSP + 0x500a, r3 as u16).ok()?;
    m.write_u16(DSP + 0x500a, 2220).ok()?;
    let csr = m.read_u16(DSP + 0x500a).ok()? | 1;
    m.write_u16(DSP + 0x500a, csr).ok()?;
    let bit = u32::from(m.read_u16(DSP + 0x500a).ok()? & 1);
    c.gpr[4] = DSP;
    c.gpr[3] = r3;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit != 0, 0x801a_c318, 56)
}

pub(super) fn restore_dsp_stub(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3].wrapping_sub(128);
    c.gpr[3] = 0x8100_0000;
    c.gpr[5] = 128;
    call(c, 0x8000_4364, c.pc + 20)
}
