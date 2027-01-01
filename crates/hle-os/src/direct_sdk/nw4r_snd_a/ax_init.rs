//! Checked E1 nw4r::snd AxManager constructor, singleton and initialization blocks.
use super::*;

pub(super) fn ctor_part1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    let base = c.gpr[3];
    let fsrc = c.gpr[2].wrapping_sub(0x48a8);
    m.ram(sp, 24)?;
    m.ram(fsrc, 4)?;
    m.ram(base, 0x4c)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top.wrapping_add(4), c.lr).unwrap();
    let fval = single(word(m, fsrc).unwrap());
    m.write_u32(sp.wrapping_add(12), c.gpr[31]).unwrap();
    let r8 = base.wrapping_add(12);
    let r7 = base.wrapping_add(100);
    let r4 = base.wrapping_add(132);
    for off in [0u32, 4, 8, 0x24, 0x28, 0x34, 0x38, 0x44, 0x48] {
        m.write_u32(base.wrapping_add(off), 0).unwrap();
    }
    m.write_u32(base.wrapping_add(0x0c), r8).unwrap();
    m.write_u32(base.wrapping_add(0x10), r8).unwrap();
    m.write_u8(base.wrapping_add(0x18), 0).unwrap();
    m.write_u8(base.wrapping_add(0x19), 1).unwrap();
    for off in [0x1cu32, 0x20, 0x2c, 0x30, 0x3c, 0x40] {
        emit(m, base.wrapping_add(off), fval);
    }
    c.gpr[0] = u32::MAX;
    c.gpr[1] = sp;
    c.gpr[4] = r4;
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    c.gpr[7] = r7;
    c.gpr[8] = r8;
    c.gpr[31] = base;
    c.fpr[0] = [fval, fval];
    compare(c, r7.cmp(&r4));
    Some(c.pc + 128)
}

pub(super) fn ctor_part2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[3];
    m.ram(base.wrapping_add(0x4c), 24)?;
    m.write_u32(base.wrapping_add(0x4c), c.gpr[6]).unwrap();
    m.write_u32(base.wrapping_add(0x50), c.gpr[0]).unwrap();
    emit(m, base.wrapping_add(0x54), c.fpr[0][0]);
    emit(m, base.wrapping_add(0x58), c.fpr[0][0]);
    m.write_u32(base.wrapping_add(0x5c), c.gpr[6]).unwrap();
    m.write_u32(base.wrapping_add(0x60), c.gpr[6]).unwrap();
    Some(if !c.cr_bit(0) { 0x8026_0698 } else { c.pc + 28 })
}

pub(super) fn ramp_loop_setup<const PTR: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let count = c.gpr[4].wrapping_add(15).wrapping_sub(c.gpr[PTR]) >> 4;
    c.gpr[0] = count;
    c.ctr = count;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 20 })
}

pub(super) fn ramp_loop_body<const PTR: usize, const ZERO: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let ptr = c.gpr[PTR];
    m.ram(ptr, 16)?;
    emit(m, ptr, c.fpr[0][0]);
    emit(m, ptr.wrapping_add(4), c.fpr[0][0]);
    m.write_u32(ptr.wrapping_add(8), c.gpr[ZERO]).unwrap();
    m.write_u32(ptr.wrapping_add(12), c.gpr[ZERO]).unwrap();
    c.gpr[PTR] = ptr.wrapping_add(16);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { TARGET } else { c.pc + 24 })
}

pub(super) fn ctor_ramp2_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[3];
    let fval = single(word(m, c.gpr[2].wrapping_sub(0x48a8))?);
    m.ram(base.wrapping_add(0x84), 16)?;
    emit(m, base.wrapping_add(0x84), fval);
    emit(m, base.wrapping_add(0x88), fval);
    m.write_u32(base.wrapping_add(0x8c), 0).unwrap();
    m.write_u32(base.wrapping_add(0x90), 0).unwrap();
    let r6 = base.wrapping_add(148);
    let r4 = base.wrapping_add(180);
    c.gpr[4] = r4;
    c.gpr[5] = 0;
    c.gpr[6] = r6;
    c.fpr[0] = [fval, fval];
    branch(c, r6.cmp(&r4), r6 >= r4, 0x8026_06ec, 40)
}

pub(super) fn ctor_array_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(180);
    c.gpr[4] = 0x8026_07e0;
    c.gpr[5] = 0x8026_0800;
    c.gpr[6] = 12;
    c.gpr[7] = 3;
    call(c, 0x802d_c9a0, c.pc + 32)
}

pub(super) fn ctor_part3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[31];
    let fval = single(word(m, c.gpr[2].wrapping_sub(0x48a4))?);
    m.ram(base.wrapping_add(0x1c), 48)?;
    m.ram(base.wrapping_add(0x54), 32)?;
    m.ram(base.wrapping_add(0x84), 24)?;
    for off in [0xd8u32, 0xe4, 0xf4] {
        m.ram(base.wrapping_add(off), 4)?;
    }
    for off in [
        0x34u32, 0x38, 0x24, 0x28, 0x44, 0x48, 0x5c, 0x60, 0x8c, 0x90, 0xd8, 0xe4, 0xf4, 0x6c, 0x70,
    ] {
        m.write_u32(base.wrapping_add(off), 0).unwrap();
    }
    for off in [
        0x2cu32, 0x30, 0x1c, 0x20, 0x3c, 0x40, 0x54, 0x58, 0x84, 0x88, 0x64, 0x68, 0x94, 0x98,
    ] {
        emit(m, base.wrapping_add(off), fval);
    }
    c.fpr[0] = [fval, fval];
    c.gpr[0] = 0;
    c.gpr[3] = base;
    Some(c.pc + 128)
}

pub(super) fn ctor_part4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[31];
    let sp = c.gpr[1];
    m.ram(base.wrapping_add(0x74), 16)?;
    m.ram(base.wrapping_add(0x9c), 24)?;
    m.ram(base.wrapping_add(0xdc), 8)?;
    m.ram(base.wrapping_add(0xe8), 8)?;
    m.ram(base.wrapping_add(0xf8), 8)?;
    m.ram(sp, 24)?;
    let v0 = c.gpr[0];
    let f0 = c.fpr[0][0];
    for off in [
        0x9cu32, 0xa0, 0xdc, 0xe8, 0xf8, 0x7c, 0x80, 0xac, 0xb0, 0xe0, 0xec, 0xfc,
    ] {
        m.write_u32(base.wrapping_add(off), v0).unwrap();
    }
    for off in [0x74u32, 0x78, 0xa4, 0xa8] {
        emit(m, base.wrapping_add(off), f0);
    }
    pop::<16, 31>(c, m)
}

pub(super) fn list_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    m.ram(base, 12)?;
    let node = base.wrapping_add(4);
    m.write_u32(base, 0).unwrap();
    m.write_u32(node, node).unwrap();
    m.write_u32(base.wrapping_add(8), node).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = node;
    Some(c.lr & !3)
}

pub(super) fn singleton_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(0x4994);
    m.ram(flag, 1)?;
    push::<16, 31>(c, m)?;
    let v = byte(m, flag).unwrap() as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8026_08a8, 28)
}

pub(super) fn singleton_construct(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8040_0000;
    c.gpr[3] = 0x803f_c810;
    call(c, 0x8026_05d0, c.pc + 12)
}

pub(super) fn singleton_dtor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_sub(14320);
    c.gpr[4] = 0x8026_08d0;
    c.gpr[5] = 0x803f_c800;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn singleton_exit<const MARK: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if MARK {
        let flag = c.gpr[13].wrapping_sub(0x4994);
        m.ram(flag, 1)?;
        m.ram(c.gpr[1], 24)?;
        m.write_u8(flag, 1).unwrap();
    }
    let next = pop::<16, 31>(c, m)?;
    c.gpr[3] = 0x803f_c810;
    Some(next)
}

pub(super) fn init_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[3].wrapping_add(0x18);
    m.ram(flag, 1)?;
    push::<32, 29>(c, m)?;
    let v = byte(m, flag).unwrap();
    c.gpr[29] = c.gpr[3];
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x8026_0a5c, 40)
}

pub(super) fn init_zero_buf(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = 0x8040_0000;
    c.gpr[3] = 0x803f_c500;
    c.gpr[4] = 0;
    c.gpr[5] = 256;
    call(c, 0x8000_46b4, c.pc + 20)
}

pub(super) fn init_flush_buf(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_sub(15104);
    c.gpr[4] = 256;
    call(c, 0x801a_c470, c.pc + 12)
}

pub(super) fn init_disable_irq(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let val = c.gpr[31].wrapping_sub(15104);
    store(m, c.gpr[29].wrapping_add(4), val)?;
    c.gpr[0] = val;
    c.gpr[30] = c.gpr[1].wrapping_add(8);
    call(c, 0x801b_1140, c.pc + 16)
}

pub(super) fn init_save_irq_aux0(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[1].wrapping_add(8), c.gpr[3])?;
    c.gpr[3] = c.gpr[29].wrapping_add(216);
    c.gpr[4] = c.gpr[29].wrapping_add(228);
    call(c, 0x801a_0df0, c.pc + 16)
}

pub(super) fn aux_pair_call<const OFF_A: u32, const OFF_B: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[29].wrapping_add(OFF_A);
    c.gpr[4] = c.gpr[29].wrapping_add(OFF_B);
    call(c, TARGET, c.pc + 12)
}

pub(super) fn zero_pair_call<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn init_register_cb(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8026_1190;
    call(c, 0x801a_1fd0, c.pc + 12)
}

pub(super) fn init_clear_table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[29].wrapping_add(0x14), c.gpr[3])?;
    c.gpr[31] = 0x8040_0000;
    c.gpr[3] = 0x803f_c600;
    c.gpr[4] = 0;
    c.gpr[5] = 512;
    call(c, 0x8000_46b4, c.pc + 24)
}

pub(super) fn init_fill_table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r7 = c.gpr[31].wrapping_sub(14848);
    let r13 = c.gpr[13];
    let a0 = r13.wrapping_sub(18856);
    let r6 = r13.wrapping_sub(18852);
    let r5 = r13.wrapping_sub(18848);
    let r4 = r13.wrapping_sub(18844);
    let r3 = r13.wrapping_sub(18840);
    let flag = c.gpr[29].wrapping_add(0x18);
    m.ram(r7.wrapping_add(4), 20)?;
    m.ram(flag, 1)?;
    m.write_u32(r7.wrapping_add(4), a0).unwrap();
    m.write_u32(r7.wrapping_add(8), r6).unwrap();
    m.write_u32(r7.wrapping_add(12), r5).unwrap();
    m.write_u32(r7.wrapping_add(16), r4).unwrap();
    m.write_u32(r7.wrapping_add(20), r3).unwrap();
    m.write_u8(flag, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = r7;
    let v = c.gpr[30] as i32;
    branch(c, v.cmp(&0), v == 0, 0x8026_0a5c, 60)
}

pub(super) fn init_restore_irq(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[1].wrapping_add(8))?;
    call(c, 0x801b_1180, c.pc + 8)
}
