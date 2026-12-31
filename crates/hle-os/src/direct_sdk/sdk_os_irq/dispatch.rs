//! Checked E1 `__OSDispatchInterrupt` hardware/call blocks and
//! `ExternalInterruptHandler` (`0x801b_1610..0x801b_1910`).

use super::super::wpad::call;
use super::super::{branch, push, word, Cpu, Mem};

pub(super) fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    let cause = m.read_u32(0xcc00_3000).unwrap() & !0x0001_0000;
    let mask = m.read_u32(0xcc00_3004).unwrap();
    c.gpr[3] = 0xcc00_0000;
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = cause;
    c.gpr[0] = mask;
    branch(c, (cause as i32).cmp(&0), cause == 0, 0x801b_1648, 48)
}

pub(super) fn dsp_status(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let status = u32::from(m.read_u16(0xcc00_500a).unwrap());
    let bit = status & 8;
    c.gpr[4] = status;
    c.gpr[3] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x801b_16bc, 16)
}

pub(super) fn record_irq(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4fb4);
    m.ram(addr, 2)?;
    m.write_u16(addr, c.gpr[29] as u16).unwrap();
    call(c, 0x801b_5f80, 0x801b_185c)
}

pub(super) fn record_time(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a0 = c.gpr[13].wrapping_sub(0x4fac);
    let a1 = c.gpr[13].wrapping_sub(0x4fb0);
    let src = c.gpr[30].wrapping_add(0x198);
    let a2 = c.gpr[13].wrapping_sub(0x4fb8);
    m.ram(a0, 4)?;
    m.ram(a1, 4)?;
    m.ram(src, 4)?;
    m.ram(a2, 4)?;
    m.write_u32(a0, c.gpr[4]).unwrap();
    m.write_u32(a1, c.gpr[3]).unwrap();
    // Read after the first two stores so mirrored/overlapping addresses match.
    let saved = word(m, src).unwrap();
    m.write_u32(a2, saved).unwrap();
    c.gpr[0] = saved;
    call(c, 0x801b_4b70, 0x801b_1870)
}

pub(super) fn invoke_handler(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[31];
    c.gpr[12] = target;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    c.ctr = target;
    call(c, target & !3, 0x801b_1884)
}

pub(super) fn load_context(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    call(c, 0x801a_ce30, 0x801b_1894)
}

pub(super) fn external_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctx = c.gpr[4];
    let sp = c.gpr[1].wrapping_sub(8);
    m.ram(ctx, 12)?;
    m.ram(ctx.wrapping_add(0x18), 26 * 4)?;
    m.ram(ctx.wrapping_add(0x1a8), 7 * 4)?;
    m.ram(sp, 4)?;

    m.write_u32(ctx, c.gpr[0]).unwrap();
    m.write_u32(ctx.wrapping_add(4), c.gpr[1]).unwrap();
    m.write_u32(ctx.wrapping_add(8), c.gpr[2]).unwrap();
    for r in 6..32 {
        m.write_u32(ctx.wrapping_add((r as u32) * 4), c.gpr[r])
            .unwrap();
    }
    for i in 1..8 {
        m.write_u32(ctx.wrapping_add(0x1a4 + (i as u32) * 4), c.gqr(i))
            .unwrap();
    }
    m.write_u32(sp, c.gpr[1]).unwrap();
    c.gpr[0] = c.gqr(7);
    c.gpr[1] = sp;
    Some(0x801b_1610)
}
