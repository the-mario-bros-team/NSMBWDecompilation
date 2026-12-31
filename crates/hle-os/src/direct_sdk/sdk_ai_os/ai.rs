//! Audio Interface (AI) MMIO, DMA, sample-rate init, AID handler and ARCInitHandle blocks.
use super::*;

const AI_BUS: u32 = 0xcd00_0000;
const DSP_BUS: u32 = 0xcc00_0000;
const DISABLE_IRQ: u32 = 0x801b_1140;
const RESTORE_IRQ: u32 = 0x801b_1180;

fn check_ai_reg(m: &Mem, base: u32, off: u32) -> Option<()> {
    if base != AI_BUS {
        m.ram(base.wrapping_add(off), 4)?;
    }
    Some(())
}

pub(super) fn reg_cb_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cb = c.gpr[13].wrapping_sub(0x5190);
    m.ram(cb, 4)?;
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = word(m, cb).unwrap();
    call(c, DISABLE_IRQ, c.pc + 32)
}

pub(super) fn reg_cb_store(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x5190), c.gpr[30])?;
    call(c, RESTORE_IRQ, c.pc + 8)
}

pub(super) fn reg_cb_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ret = c.gpr[31];
    let next = pop::<16, 30>(c, m)?;
    c.gpr[3] = ret;
    Some(next)
}

pub(super) fn init_dma_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, DISABLE_IRQ, c.pc + 32)
}

pub(super) fn init_dma_mmio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[30];
    let len = c.gpr[31];
    let hi = addr >> 16;
    let lo = addr & 0xffff;
    let blocks = len.rotate_left(27) & 0xffff;

    let r6 = u32::from(m.read_u16(DSP_BUS + 0x5030).unwrap()) & 0xffff_e000;
    m.write_u16(DSP_BUS + 0x5030, (r6 | hi) as u16).unwrap();

    let r5 = u32::from(m.read_u16(DSP_BUS + 0x5032).unwrap()) & 0xffff_001f;
    m.write_u16(DSP_BUS + 0x5032, (r5 | lo) as u16).unwrap();

    let r4 = u32::from(m.read_u16(DSP_BUS + 0x5036).unwrap()) & 0xffff_8000;
    let r0 = r4 | blocks;
    m.write_u16(DSP_BUS + 0x5036, r0 as u16).unwrap();

    c.gpr[0] = r0;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = DSP_BUS;
    call(c, RESTORE_IRQ, c.pc + 68)
}

pub(super) fn start_dma(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(m.read_u16(DSP_BUS + 0x5036).unwrap()) | 0x8000;
    m.write_u16(DSP_BUS + 0x5036, v as u16).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = DSP_BUS;
    Some(c.lr & !3)
}

pub(super) fn dma_bytes_left(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = u32::from(m.read_u16(DSP_BUS + 0x503a).unwrap());
    c.gpr[0] = v;
    c.gpr[3] = v.rotate_left(5) & 0x000f_ffe0;
    Some(c.lr & !3)
}

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x51c8);
    m.ram(flag, 4)?;
    push::<32, 29>(c, m)?;
    c.gpr[31] = c.gpr[3];
    let v = word(m, flag).unwrap();
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&1), v == 1, 0x8019_f354, 40)
}

pub(super) fn init_version(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[13].wrapping_sub(0x61e0))?;
    call(c, 0x801a_b1c0, c.pc + 8)
}

pub(super) fn init_timers_a(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bus = word(m, 0x8000_00f8)?;
    let sda = c.gpr[13];
    let offs = [0x51a0u32, 0x51a8, 0x51b0, 0x51b8, 0x51c0, 0x519c];
    for off in offs {
        m.ram(sda.wrapping_sub(off), 4)?;
    }

    let r10 = mulhwu(0x431b_de83, bus >> 2) >> 15;
    let r9 = 0x1062_4dd3u32;
    let r6 = mulhwu(r9, r10.wrapping_mul(42_024)) >> 9;
    let r5 = mulhwu(r9, r10.wrapping_mul(42_000));
    let r4 = r10.wrapping_mul(63_000);
    let r8 = mulhwu(r9, r10.wrapping_mul(31_524)) >> 9;
    let r3 = r10.wrapping_mul(3_000);

    for &off in &offs[..5] {
        m.write_u32(sda.wrapping_sub(off), 0).unwrap();
    }
    m.write_u32(sda.wrapping_sub(0x519c), r8).unwrap();

    c.gpr[0] = (-22i32) as u32;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = 0;
    c.gpr[8] = r8;
    c.gpr[9] = r9;
    c.gpr[10] = r10;
    c.gpr[30] = AI_BUS;
    Some(c.pc + 128)
}

pub(super) fn init_timers_b(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13];
    let base = c.gpr[30];
    for off in [0x51a4u32, 0x51ac, 0x51b4, 0x51bc] {
        m.ram(sda.wrapping_sub(off), 4)?;
    }
    check_ai_reg(m, base, 0x6c00)?;
    check_ai_reg(m, base, 0x6c04)?;
    check_ai_reg(m, base, 0x6c0c)?;

    let r9 = c.gpr[9];
    let r5 = c.gpr[5] >> 9;
    let r4 = mulhwu(r9, c.gpr[4]) >> 9;
    let r3_scaled = mulhwu(r9, c.gpr[3]) >> 9;

    m.write_u32(sda.wrapping_sub(0x51a4), c.gpr[6]).unwrap();
    m.write_u32(sda.wrapping_sub(0x51ac), r5).unwrap();
    m.write_u32(sda.wrapping_sub(0x51b4), r4).unwrap();
    m.write_u32(sda.wrapping_sub(0x51bc), r3_scaled).unwrap();

    let a0 = base.wrapping_add(0x6c00);
    let a4 = base.wrapping_add(0x6c04);
    let ac = base.wrapping_add(0x6c0c);

    let v0 = m.read_u32(a0).unwrap();
    m.write_u32(a0, v0 & c.gpr[0]).unwrap();
    m.write_u32(a4, c.gpr[7]).unwrap();
    m.write_u32(ac, c.gpr[7]).unwrap();

    let v1 = m.read_u32(a0).unwrap();
    m.write_u32(a0, (v1 & !0x20) | 0x20).unwrap();

    let v2 = m.read_u32(a0).unwrap();
    let flag = ((v2 >> 6) & 1) ^ 1;

    c.gpr[0] = flag;
    c.gpr[3] = v0;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    branch(c, (flag as i32).cmp(&0), flag == 0, 0x8019_f328, 92)
}

pub(super) fn init_clear_rate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    check_ai_reg(m, base, 0x6c00)?;
    let a0 = base.wrapping_add(0x6c00);
    let v = m.read_u32(a0).unwrap() & !0x40;
    m.write_u32(a0, v).unwrap();
    c.gpr[0] = v;
    call(c, DISABLE_IRQ, c.pc + 16)
}

pub(super) fn init_set_rate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    check_ai_reg(m, base, 0x6c00)?;
    let a0 = base.wrapping_add(0x6c00);
    let v = m.read_u32(a0).unwrap() | 0x40;
    m.write_u32(a0, v).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = c.gpr[29];
    call(c, RESTORE_IRQ, c.pc + 20)
}

pub(super) fn init_irq_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13];
    let a0 = sda.wrapping_sub(0x5190);
    let a1 = sda.wrapping_sub(0x5194);
    m.ram(a0, 4)?;
    m.ram(a1, 4)?;
    m.write_u32(a0, 0).unwrap();
    m.write_u32(a1, c.gpr[31]).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = 5;
    c.gpr[4] = 0x8019_f370;
    call(c, 0x801b_11b0, c.pc + 28)
}

pub(super) fn init_unmask(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x0400_0000;
    call(c, 0x801b_1590, c.pc + 8)
}

pub(super) fn init_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x51c8);
    m.ram(flag, 4)?;
    m.ram(c.gpr[1], 40)?;
    m.write_u32(flag, 1).unwrap();
    pop::<32, 29>(c, m)
}

pub(super) fn aid_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<0x2e0, 31>(c, m)?;
    let v = u32::from(m.read_u16(DSP_BUS + 0x500a).unwrap());
    let w = (v & 0xffff_ff5f) | 8;
    m.write_u16(DSP_BUS + 0x500a, w as u16).unwrap();
    c.gpr[0] = w;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[5] = v;
    c.gpr[6] = DSP_BUS;
    c.gpr[31] = c.gpr[4];
    call(c, 0x801a_cf80, c.pc + 52)
}

pub(super) fn aid_set_ctx(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801a_cd40, c.pc + 8)
}

pub(super) fn aid_check_cb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(0x5190))?;
    c.gpr[3] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_f3f4, 12)
}

pub(super) fn aid_check_active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(0x51c4))?;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x8019_f3f4, 12)
}

pub(super) fn aid_check_stack(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13];
    let stack = word(m, sda.wrapping_sub(0x5194))?;
    store(m, sda.wrapping_sub(0x51c4), 1)?;
    c.gpr[0] = stack;
    c.gpr[4] = 1;
    branch(c, (stack as i32).cmp(&0), stack == 0, 0x8019_f3e0, 20)
}

pub(super) fn aid_invoke_cb(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let target = c.gpr[3];
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, c.pc + 12)
}

pub(super) fn aid_clear_active(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[13].wrapping_sub(0x51c4), 0)?;
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x801a_cf80, c.pc + 16)
}

pub(super) fn aid_restore_ctx(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    call(c, 0x801a_cd40, c.pc + 8)
}

pub(super) fn src_init_regs(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    c.gpr[29] = 0;
    c.gpr[30] = 0;
    c.gpr[31] = AI_BUS;
    Some(0x8019_f614)
}

pub(super) fn src_wait_a(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    check_ai_reg(m, base, 0x6c00)?;
    check_ai_reg(m, base, 0x6c08)?;
    let a0 = base.wrapping_add(0x6c00);
    let a8 = base.wrapping_add(0x6c08);

    let v = m.read_u32(a0).unwrap() | 0x20;
    m.write_u32(a0, v).unwrap();
    let v = m.read_u32(a0).unwrap() & !2;
    m.write_u32(a0, v).unwrap();
    let v = m.read_u32(a0).unwrap() | 1;
    m.write_u32(a0, v).unwrap();

    let r3 = m.read_u32(a8).unwrap() & 0x7fff_ffff;
    let r0 = m.read_u32(a8).unwrap() & 0x7fff_ffff;
    c.gpr[3] = r3;
    c.gpr[0] = r0;
    branch(c, r3.cmp(&r0), r3 == r0, 0x8019_f4f8, 72)
}

pub(super) fn src_poll(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    check_ai_reg(m, base, 0x6c08)?;
    let r0 = m.read_u32(base.wrapping_add(0x6c08)).unwrap() & 0x7fff_ffff;
    let r3 = c.gpr[3];
    c.gpr[0] = r0;
    branch(c, r3.cmp(&r0), r3 == r0, c.pc, 16)
}

pub(super) fn src_wait_b(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    check_ai_reg(m, base, 0x6c00)?;
    check_ai_reg(m, base, 0x6c08)?;
    let a0 = base.wrapping_add(0x6c00);
    let a8 = base.wrapping_add(0x6c08);

    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[3];

    let v = m.read_u32(a0).unwrap() | 2;
    m.write_u32(a0, v).unwrap();
    let v = m.read_u32(a0).unwrap() | 1;
    m.write_u32(a0, v).unwrap();

    let r3 = m.read_u32(a8).unwrap() & 0x7fff_ffff;
    let r0 = m.read_u32(a8).unwrap() & 0x7fff_ffff;
    c.gpr[3] = r3;
    c.gpr[0] = r0;
    branch(c, r3.cmp(&r0), r3 == r0, 0x8019_f540, 68)
}

pub(super) fn src_compare(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[31];
    let sda = c.gpr[13];
    check_ai_reg(m, base, 0x6c00)?;
    for off in [0x51bc, 0x519c, 0x51c0, 0x51a0] {
        m.ram(sda.wrapping_sub(off), 4)?;
    }

    let a0 = base.wrapping_add(0x6c00);
    let v = m.read_u32(a0).unwrap() & !2;
    m.write_u32(a0, v).unwrap();
    let v = m.read_u32(a0).unwrap() & !1;
    m.write_u32(a0, v).unwrap();

    let (r8, ca) = add3(!c.gpr[27], c.gpr[4], 1);
    let (r5_a, _) = add3(!c.gpr[28], c.gpr[3], u32::from(ca));
    let r7 = r5_a ^ 0x8000_0000;

    let r10 = word(m, sda.wrapping_sub(0x51bc)).unwrap();
    let r12 = word(m, sda.wrapping_sub(0x519c)).unwrap();
    let r9 = word(m, sda.wrapping_sub(0x51c0)).unwrap();
    let r11 = word(m, sda.wrapping_sub(0x51a0)).unwrap();

    let (r6, ca) = add3(!r10, r12, 1);
    let (r0_a, _) = add3(!r9, r11, u32::from(ca));
    let r5_b = r0_a ^ 0x8000_0000;

    let (r0, ca) = add3(!r6, r8, 1);
    let (_, ca) = add3(!r5_b, r7, u32::from(ca));
    let (r5_c, ca) = add3(!r7, r7, u32::from(ca));
    let r5 = r5_c.wrapping_neg();

    c.gpr[0] = r0;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = r7;
    c.gpr[8] = r8;
    c.gpr[9] = r9;
    c.gpr[10] = r10;
    c.gpr[11] = r11;
    c.gpr[12] = r12;
    set_ca(c, ca);
    branch(c, (r5 as i32).cmp(&0), r5 == 0, 0x8019_f5b8, 84)
}

pub(super) fn src_accept(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13];
    let r30 = word(m, sda.wrapping_sub(0x51b0))?;
    let r29 = word(m, sda.wrapping_sub(0x51ac))?;
    c.gpr[0] = 1;
    c.gpr[29] = r29;
    c.gpr[30] = r30;
    Some(0x8019_f614)
}

pub(super) fn src_loop_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[0] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8019_f4c0, 8)
}

pub(super) fn src_deadline(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (r31, ca) = add3(c.gpr[4], c.gpr[29], 0);
    let (r29, ca) = add3(c.gpr[3], c.gpr[30], u32::from(ca));
    c.gpr[31] = r31;
    c.gpr[29] = r29;
    set_ca(c, ca);
    call(c, 0x801b_5f80, c.pc + 12)
}

pub(super) fn src_spin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r0 = c.gpr[3] ^ 0x8000_0000;
    let r5_in = c.gpr[29] ^ 0x8000_0000;
    let (r3, ca) = add3(!c.gpr[31], c.gpr[4], 1);
    let (_, ca) = add3(!r5_in, r0, u32::from(ca));
    let (r5_a, ca) = add3(!r0, r0, u32::from(ca));
    let r5 = r5_a.wrapping_neg();
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    c.gpr[5] = r5;
    set_ca(c, ca);
    branch(c, (r5 as i32).cmp(&0), r5 != 0, 0x8019_f624, 28)
}

pub(super) fn arc_init_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    m.ram(base, 4)?;
    push::<16, 30>(c, m)?;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = base;
    let magic = word(m, base).unwrap();
    let shifted = magic.wrapping_add(0xaa56_0000);
    c.gpr[5] = magic;
    c.gpr[0] = shifted;
    branch(c, shifted.cmp(&0x382d), shifted == 0x382d, 0x8019_f6a4, 44)
}

pub(super) fn arc_init_fill(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let handle = c.gpr[31];
    m.ram(handle, 0x1c)?;
    m.ram(base.wrapping_add(4), 12)?;
    m.ram(c.gpr[1], 24)?;
    let fst_off = after_store(m, base.wrapping_add(4), handle, base)?;
    let fst = base.wrapping_add(fst_off);
    m.ram(fst.wrapping_add(8), 4)?;

    m.write_u32(handle, base).unwrap();
    let r5 = base.wrapping_add(word(m, base.wrapping_add(4)).unwrap());
    m.write_u32(handle.wrapping_add(4), r5).unwrap();
    let data = base.wrapping_add(word(m, base.wrapping_add(12)).unwrap());
    m.write_u32(handle.wrapping_add(8), data).unwrap();
    let count = word(m, r5.wrapping_add(8)).unwrap();
    m.write_u32(handle.wrapping_add(12), count).unwrap();
    let strtab = r5.wrapping_add(count.wrapping_mul(12));
    m.write_u32(handle.wrapping_add(16), strtab).unwrap();
    let fst_size = word(m, base.wrapping_add(8)).unwrap();
    m.write_u32(handle.wrapping_add(20), fst_size).unwrap();
    m.write_u32(handle.wrapping_add(24), 0).unwrap();

    c.gpr[3] = 1;
    c.gpr[4] = fst_size;
    c.gpr[5] = r5;
    pop::<16, 30>(c, m)
}
