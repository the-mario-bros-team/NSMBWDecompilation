//! PowerPC MSR, SPR, DEC and FPSCR accessor blocks (`PPC*`).
use super::*;

fn fp_available(c: &Cpu) -> Option<()> {
    (c.msr & (MSR_FP | MSR_FP_FORCE) != 0).then_some(())
}

pub(super) fn mfmsr(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.msr & !MSR_FP_FORCE;
    Some(c.lr & !3)
}

pub(super) fn mtmsr(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.msr = c.gpr[3];
    Some(c.lr & !3)
}

pub(super) fn mfspr<const SPR: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.spr[SPR];
    Some(c.lr & !3)
}

pub(super) fn mtspr<const SPR: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[SPR] = c.gpr[3];
    Some(c.lr & !3)
}

pub(super) fn mtdec(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    // Match `Cpu::step`, which increments cycles before `mtspr dec` samples timebase.
    c.cycles = c.cycles.checked_add(1)?;
    c.write_dec(c.gpr[3]);
    c.cycles -= 1;
    Some(c.lr & !3)
}

pub(super) fn mffpscr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    fp_available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    m.ram(sp, 32)?;
    m.write_u32(sp, top).unwrap();
    m.write_u64(sp.wrapping_add(0x18), c.fpr[31][0].to_bits())
        .unwrap();
    m.write_u64(
        sp.wrapping_add(8),
        0xfff8_0000_0000_0000 | u64::from(c.fpscr),
    )
    .unwrap();
    c.gpr[3] = c.fpscr;
    Some(c.lr & !3)
}

pub(super) fn mtfpscr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    fp_available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    m.ram(sp, 32)?;
    m.write_u32(sp, top).unwrap();
    m.write_u64(sp.wrapping_add(0x18), c.fpr[31][0].to_bits())
        .unwrap();
    m.write_u32(sp.wrapping_add(8), 0).unwrap();
    m.write_u32(sp.wrapping_add(12), c.gpr[3]).unwrap();
    c.gpr[4] = 0;
    c.fpscr = c.gpr[3];
    Some(c.lr & !3)
}

pub(super) fn enable_spec(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] |= 0x200;
    call(c, 0x801a_9b50, c.pc + 8)
}

pub(super) fn enable_ni(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    fp_available(c)?;
    c.fpscr |= 1 << (31 - 29);
    Some(c.lr & !3)
}

pub(super) fn mthid4_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 31>(c, m)?;
    let v = c.gpr[3];
    let msb = v & 0x8000_0000;
    c.gpr[0] = msb;
    c.gpr[31] = v;
    branch(c, (msb as i32).cmp(&0), msb == 0, 0x801a_9d14, 28)
}

pub(super) fn mthid4_store(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.spr[1011] = c.gpr[3];
    Some(0x801a_9d2c)
}
