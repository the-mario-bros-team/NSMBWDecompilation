//! Checked E1 nw4r::snd player channel lookups, constructor and selection sort blocks.
use super::*;
use guest_cpu::XER_CA;

pub(super) fn check_kind(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4].wrapping_sub(0x1_0000);
    c.gpr[0] = v;
    branch(c, v.cmp(&1), v != 1, 0x8025_8bac, 12)
}

pub(super) fn get_channel_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let idx = c.gpr[4] as i32;
    c.gpr[5] = c.gpr[3];
    branch(c, idx.cmp(&0), idx < 0, 0x8025_8c0c, 24)
}

pub(super) fn get_channel_limit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let idx = c.gpr[4] as i32;
    branch(c, idx.cmp(&32), idx >= 32, 0x8025_8c0c, 8)
}

pub(super) fn get_channel_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let off = c.gpr[4].wrapping_mul(268);
    c.gpr[0] = off;
    c.gpr[3] = c.gpr[1].wrapping_add(12);
    c.gpr[4] = c.gpr[5].wrapping_add(off).wrapping_add(248);
    call(c, 0x8025_37d0, c.pc + 20)
}

pub(super) fn get_channel_deref(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3])?;
    Some(0x8025_8c1c)
}

pub(super) fn vcall_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let vtbl = word(m, c.gpr[3])?;
    let target = word(m, vtbl.wrapping_add(12))?;
    c.gpr[4] = 2;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[12] = target;
    c.ctr = target;
    Some(target & !3)
}

pub(super) fn ctor_args(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    let w29 = word(m, sp.wrapping_add(0x38))?;
    let w30 = word(m, sp.wrapping_add(0x3c))?;
    let (r3, r5, r6, r7, r8, r9, r10) = (
        c.gpr[3], c.gpr[5], c.gpr[6], c.gpr[7], c.gpr[8], c.gpr[9], c.gpr[10],
    );
    c.gpr[24] = r3;
    c.gpr[25] = r5;
    c.gpr[5] = r6;
    c.gpr[6] = r7;
    c.gpr[26] = r8;
    c.gpr[27] = r9;
    c.gpr[28] = r10;
    c.gpr[29] = w29;
    c.gpr[30] = w30;
    call(c, 0x8025_8710, c.pc + 40)
}

pub(super) fn ctor_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[24];
    m.ram(base, 4)?;
    m.ram(base.wrapping_add(0xe8), 13)?;
    m.write_u32(base, 0x8034_e858).unwrap();
    m.write_u32(base.wrapping_add(0xe8), c.gpr[25]).unwrap();
    m.write_u32(base.wrapping_add(0xec), 2).unwrap();
    m.write_u32(base.wrapping_add(0xf0), 0).unwrap();
    m.write_u8(base.wrapping_add(0xf4), 0).unwrap();
    c.gpr[0] = 2;
    c.gpr[3] = base.wrapping_add(10360);
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = c.gpr[26];
    c.gpr[7] = c.gpr[30];
    c.gpr[8] = c.gpr[27];
    c.gpr[31] = 0;
    call(c, 0x8025_f6d0, c.pc + 64)
}

pub(super) fn ctor_loop1_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[24];
    store(m, base.wrapping_add(0x2888), c.gpr[31])?;
    c.gpr[30] = 0;
    c.gpr[31] = 0;
    c.gpr[3] = c.gpr[1].wrapping_add(12);
    c.gpr[4] = base.wrapping_add(248);
    call(c, 0x8025_37d0, c.pc + 28)
}

pub(super) fn ctor_loop2_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0;
    c.gpr[31] = 0;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    c.gpr[4] = c.gpr[24].wrapping_add(8824);
    call(c, 0x8025_f2b0, c.pc + 24)
}

pub(super) fn ctor_loop_call<const STACK_OFF: u32, const OBJ_OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[1].wrapping_add(STACK_OFF);
    c.gpr[4] = c.gpr[24].wrapping_add(c.gpr[31]).wrapping_add(OBJ_OFF);
    call(c, TARGET, c.pc + 16)
}

pub(super) fn ctor_loop_step<const STEP: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let next30 = c.gpr[30].wrapping_add(1);
    c.gpr[30] = next30;
    c.gpr[31] = c.gpr[31].wrapping_add(STEP);
    branch(c, next30.cmp(&32), next30 < 32, TARGET, 16)
}

pub(super) fn sort_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (r3, r4, r5) = (c.gpr[3], c.gpr[4], c.gpr[5]);
    let diff = r4.wrapping_sub(r3);
    let shifted = ((diff as i32) >> 2) as u32;
    let ca1 = (diff as i32) < 0 && (diff & 3) != 0;
    let (count, ca2) = shifted.overflowing_add(u32::from(ca1));
    c.gpr[6] = 0x6666_0000;
    c.gpr[27] = r3;
    c.gpr[28] = r4;
    c.gpr[29] = r5;
    c.gpr[31] = 0x6666_6667;
    c.gpr[0] = shifted;
    c.gpr[7] = count;
    c.xer = if ca2 { c.xer | XER_CA } else { c.xer & !XER_CA };
    let signed = count as i32;
    branch(c, signed.cmp(&1), signed <= 1, 0x8025_9e48, 40)
}

pub(super) fn sort_size_check(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[7] as i32;
    branch(c, v.cmp(&20), v > 20, 0x8025_9b9c, 8)
}

pub(super) fn cmpl_regs<const A: usize, const B: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let (a, b) = (c.gpr[A], c.gpr[B]);
    branch(c, a.cmp(&b), (a == b) == EQ, TARGET, 8)
}

pub(super) fn sort_last(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = c.gpr[28].wrapping_sub(4);
    Some(0x8025_9b90)
}

pub(super) fn sort_outer_head(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (a, b) = (c.gpr[27], c.gpr[28]);
    c.gpr[31] = a;
    branch(c, a.cmp(&b), a == b, 0x8025_9b74, 12)
}

pub(super) fn sort_inner_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = c.gpr[27].wrapping_add(4);
    Some(0x8025_9b6c)
}

pub(super) fn sort_compare_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let fn_ptr = word(m, c.gpr[29])?;
    let a = word(m, c.gpr[26])?;
    let b = word(m, c.gpr[31])?;
    c.gpr[12] = fn_ptr;
    c.gpr[3] = a;
    c.gpr[4] = b;
    c.ctr = fn_ptr;
    call(c, fn_ptr & !3, c.pc + 20)
}

pub(super) fn sort_inner_step<const UPDATE_MIN: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if UPDATE_MIN {
        c.gpr[31] = c.gpr[26];
    }
    let next26 = c.gpr[26].wrapping_add(4);
    c.gpr[26] = next26;
    let next_pc = if UPDATE_MIN { 16 } else { 12 };
    branch(
        c,
        next26.cmp(&c.gpr[28]),
        next26 != c.gpr[28],
        0x8025_9b48,
        next_pc,
    )
}

pub(super) fn sort_swap_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (p31, p27) = (c.gpr[31], c.gpr[27]);
    let v3 = word(m, p31)?;
    let v0 = word(m, p27)?;
    m.write_u32(p31, v0).unwrap();
    m.write_u32(p27, v3).unwrap();
    let next27 = p27.wrapping_add(4);
    c.gpr[3] = v3;
    c.gpr[0] = v0;
    c.gpr[27] = next27;
    branch(
        c,
        next27.cmp(&c.gpr[30]),
        next27 != c.gpr[30],
        0x8025_9b34,
        28,
    )
}

pub(super) fn sort_outer_step(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next27 = c.gpr[27].wrapping_add(4);
    c.gpr[27] = next27;
    branch(
        c,
        next27.cmp(&c.gpr[30]),
        next27 != c.gpr[30],
        0x8025_9b34,
        12,
    )
}
