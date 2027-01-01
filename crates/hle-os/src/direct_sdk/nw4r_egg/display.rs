//! Checked E1 display handlers.
use super::*;

pub(super) fn scale_bus_clock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, 0x8000_00f8u32)?;
    let value = field.rotate_left(30) & 0x3fff_ffff;
    let value2 = ((u64::from(0x431b_de83u32) * u64::from(value)) >> 32) as u32;
    let value3 = value2.rotate_left(17) & 0x0001_ffff;
    let value4 = value3.wrapping_mul(0x12c);
    let value5 = value4.rotate_left(29) & 0x1fff_ffff;
    fields.stage(m, c.gpr[13].wrapping_sub(0x4830), 4, value5)?;
    fields.commit(m);
    c.gpr[0] = value5;
    c.gpr[3] = 0x431b_de83u32;
    c.gpr[4] = 0x8000_0000u32;
    Some(c.lr & !3)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<14>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    let sample = fadds(c.fpr[1][0], c.fpr[3][0]);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    let sample2 = fadds(c.fpr[2][0], c.fpr[4][0]);
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_fed8u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(10), 2, 20u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 2, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0xffff_ffffu32)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(20),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(24),
        4,
        fp::double_to_single(c.fpr[2][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(28),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(32),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[4])?);
    let value2 = value.wrapping_add(8);
    fields.stage(m, value.wrapping_add(8), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[4] = value2;
    c.gpr[6] = 20;
    c.gpr[7] = 0;
    c.gpr[8] = 0x8034_fed8u32;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[5];
    c.fpr[0] = [sample2; 2];
    c.fpr[3] = [sample; 2];
    call(c, 0x802b_b0f0, c.pc + 108)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = byte(m, c.gpr[30].wrapping_add(8))?;
    let value = field | 2;
    fields.stage(m, c.gpr[30].wrapping_add(8), 1, value)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let value2 = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value2;
    c.gpr[3] = c.gpr[30];
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn set_color(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = byte(m, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(1))?));
    fields.stage(m, c.gpr[3].wrapping_add(17), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(2))?));
    fields.stage(m, c.gpr[3].wrapping_add(18), 1, field3)?;
    fields.commit(m);
    c.gpr[0] = field3;
    Some(c.lr & !3)
}

pub(super) fn set_status(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[4] as i32).cmp(&1i32));
    Some(if !c.cr_bit(2) { c.lr & !3 } else { c.pc + 8 })
}

pub(super) fn set_status_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(19), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = 1;
    Some(c.lr & !3)
}

pub(super) fn step_fade_state<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&1i32));
    c.gpr[0] = field;
    c.gpr[REG2] = 0;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn step_fade_state_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(19), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(0x802b_b28c)
}

pub(super) fn emit_quad_corners(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<9>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(160), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(160);
    fields.stage(m, value.wrapping_add(164), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(144))?;
    fields.stage(m, value.wrapping_add(140), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(136), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(132), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(128), 4, c.gpr[28])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(19))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802b_b514 } else { c.pc + 52 })
}

pub(super) fn pump_state_and_wait(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4838))?);
    let field2 = u32::from_be_bytes(fields.read(m, field)?);
    let field3 = u32::from_be_bytes(fields.read(m, field2.wrapping_add(20))?);
    fields.commit(m);
    c.ctr = field3;
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[12] = field3;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = field;
    call(c, c.ctr & !3, c.pc + 44)
}

pub(super) fn pump_state_and_wait_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[31])?;
    let value = field & 2;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802b_b6a4 } else { c.pc + 12 })
}

pub(super) fn pump_state_and_wait_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4838))?;
    let field2 = word(m, field)?;
    let field3 = word(m, field2.wrapping_add(20))?;
    c.ctr = field3;
    c.gpr[3] = field;
    c.gpr[12] = field3;
    c.gpr[30] = 0;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn pump_state_and_wait_4<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(12))?;
    compare(c, field.cmp(&1u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn pump_state_and_wait_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(172))?;
    let field2 = byte(m, c.gpr[3].wrapping_add(12))?;
    let value = field2.wrapping_sub(field);
    compare(c, (value as i32).cmp(&1i32));
    c.gpr[0] = value;
    c.gpr[4] = field;
    Some(if !c.cr_bit(1) { 0x802b_b70c } else { c.pc + 20 })
}

pub(super) fn pump_state_and_wait_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[31].wrapping_add(172))?;
    let field2 = word(m, c.gpr[31].wrapping_add(16))?;
    let value = field.wrapping_add(1);
    fields.stage(m, c.gpr[31].wrapping_add(172), 4, value)?;
    let value2 = field2.wrapping_add(1);
    fields.stage(m, c.gpr[31].wrapping_add(16), 4, value2)?;
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = field2;
    c.gpr[5] = field;
    call(c, 0x802b_af70, c.pc + 32)
}

pub(super) fn set_flag_bit20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(9))?;
    let value = field & 16;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn update_flag_bits(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(9))?;
    let value = field & 32;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn pre_vretrace(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31].wrapping_add(152))?;
    fields.stage(m, c.gpr[31].wrapping_add(32), 4, c.gpr[3])?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x802b_b8c8 } else { c.pc + 16 })
}

pub(super) fn pre_vretrace_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31].wrapping_add(168))?;
    let field2 = word(m, c.gpr[31].wrapping_add(164))?;
    let value = field.wrapping_add(1);
    let field3 = byte(m, c.gpr[31].wrapping_add(8))?;
    let value2 = value.wrapping_sub(field2);
    fields.stage(m, c.gpr[31].wrapping_add(168), 4, value)?;
    fields.commit(m);
    compare(c, value2.cmp(&field3));
    c.gpr[0] = field3;
    c.gpr[3] = value2;
    c.gpr[4] = value;
    Some(if c.cr_bit(0) { 0x802b_b8c0 } else { c.pc + 32 })
}

pub(super) fn pre_vretrace_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = byte(m, c.gpr[31].wrapping_add(9))?;
    let value = c.gpr[31].wrapping_add(104);
    fields.stage(m, c.gpr[31].wrapping_add(164), 4, c.gpr[4])?;
    let value2 = c.gpr[31].wrapping_add(136);
    let value3 = field | 8;
    fields.stage(m, c.gpr[31].wrapping_add(9), 1, value3)?;
    fields.commit(m);
    c.gpr[0] = value3;
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = 0;
    call(c, 0x801b_23f0, c.pc + 32)
}

pub(super) fn pre_vretrace_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_sub(1);
    fields.stage(m, c.gpr[31].wrapping_add(172), 4, value)?;
    let value2 = c.gpr[31].wrapping_add(96);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    call(c, 0x801b_5d80, c.pc + 16)
}

pub(super) fn pre_vretrace_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(12))?;
    let field2 = byte(m, c.gpr[31].wrapping_add(8))?;
    let value = c.gpr[3].wrapping_sub(field);
    compare(c, value.cmp(&field2));
    c.gpr[0] = field2;
    c.gpr[3] = value;
    c.gpr[4] = field;
    Some(if c.cr_bit(0) { 0x802b_b984 } else { c.pc + 20 })
}

pub(super) fn pre_vretrace_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[31].wrapping_add(9))?;
    let value = field & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802b_b958 } else { c.pc + 12 })
}

pub(super) fn pre_vretrace_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(4))?;
    let value = field & 1;
    let value2 = value.leading_zeros();
    let value3 = value2.rotate_left(27) & 0x07ff_ffff;
    c.gpr[0] = value2;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value3;
    call(c, 0x801b_de50, c.pc + 24)
}

pub(super) fn pre_vretrace_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = byte(m, c.gpr[30].wrapping_add(4))?;
    let value = field & 254;
    fields.stage(m, c.gpr[30].wrapping_add(4), 1, value)?;
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(9))?,
    ));
    let value2 = field2 & 254;
    fields.stage(m, c.gpr[31].wrapping_add(9), 1, value2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4838))?);
    let field4 = u32::from_be_bytes(fields.read(m, field3)?);
    let field5 = u32::from_be_bytes(fields.read(m, field4.wrapping_add(20))?);
    fields.commit(m);
    c.ctr = field5;
    c.gpr[0] = value2;
    c.gpr[3] = field3;
    c.gpr[12] = field5;
    call(c, c.ctr & !3, c.pc + 44)
}

pub(super) fn pre_vretrace_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = byte(m, c.gpr[31].wrapping_add(9))?;
    fields.stage(m, c.gpr[31].wrapping_add(12), 4, c.gpr[3])?;
    let value = field & 247;
    fields.stage(m, c.gpr[31].wrapping_add(9), 1, value)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?);
    let value2 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value2;
    c.gpr[30] = field4;
    c.gpr[31] = field3;
    Some(c.lr & !3)
}

pub(super) fn clear_efb(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_add(80), 4, 0x4330_0000u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(88), 4, 0x4330_0000u32)?;
    fields.commit(m);
    c.gpr[0] = 0x4330_0000u32;
    c.gpr[3] = 0x8042_38b8u32;
    c.gpr[24] = c.gpr[4];
    c.gpr[4] = 0x8034_ff00u32;
    c.gpr[25] = c.gpr[5];
    c.gpr[5] = 4;
    c.gpr[26] = c.gpr[6];
    c.gpr[6] = 4;
    c.gpr[27] = c.gpr[7];
    c.gpr[7] = 22;
    c.gpr[28] = c.gpr[8];
    c.gpr[8] = 1;
    c.gpr[29] = c.gpr[9];
    c.gpr[9] = 1;
    c.gpr[30] = c.gpr[10];
    c.gpr[10] = 0;
    c.gpr[31] = 0x8042_0000u32;
    call(c, 0x801c_6d90, c.pc + 84)
}

pub(super) fn clear_efb_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_add(84), 4, c.gpr[25])?;
    let value = c.gpr[1].wrapping_add(16);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f38))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(92), 4, c.gpr[24])?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f40))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(80))?,
    ));
    let sample4 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(88))?,
    ));
    let sample5 = fsubs(sample3, sample2);
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f48))?,
    ));
    let sample7 = fsubs(sample4, sample2);
    fields.commit(m);
    c.gpr[3] = value;
    c.fpr[0][0] = sample4;
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample5; 2];
    c.fpr[3][0] = sample;
    c.fpr[4] = [sample7; 2];
    c.fpr[5][0] = sample;
    c.fpr[6] = [sample6; 2];
    call(c, 0x801c_1350, c.pc + 52)
}

pub(super) fn clear_efb_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_add(84), 4, c.gpr[24])?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f38))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(92), 4, c.gpr[25])?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f40))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(80))?,
    ));
    let sample4 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(88))?,
    ));
    let sample5 = fsubs(sample3, sample2);
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f48))?,
    ));
    let sample7 = fsubs(sample4, sample2);
    fields.commit(m);
    c.fpr[0][0] = sample4;
    c.fpr[1] = [sample; 2];
    c.fpr[2][0] = sample;
    c.fpr[3] = [sample5; 2];
    c.fpr[4] = [sample7; 2];
    c.fpr[5][0] = sample;
    c.fpr[6] = [sample6; 2];
    call(c, 0x801c_9c10, c.pc + 48)
}

pub(super) fn clear_efb_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    c.gpr[5] = c.gpr[24];
    c.gpr[6] = c.gpr[25];
    call(c, 0x801c_9c60, c.pc + 20)
}

pub(super) fn clear_efb_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_4558u32;
    c.gpr[4] = 0;
    call(c, 0x802b_e5d0, c.pc + 16)
}

pub(super) fn clear_efb_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 9;
    c.gpr[4] = 1;
    call(c, 0x801c_37c0, c.pc + 12)
}

pub(super) fn clear_efb_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 13;
    c.gpr[4] = 1;
    call(c, 0x801c_37c0, c.pc + 12)
}

pub(super) fn clear_efb_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 9;
    c.gpr[5] = 0;
    c.gpr[6] = 2;
    c.gpr[7] = 0;
    call(c, 0x801c_40b0, c.pc + 24)
}

pub(super) fn clear_efb_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 13;
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, 0x801c_40b0, c.pc + 24)
}

pub(super) fn clear_efb_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 4;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    c.gpr[8] = 0;
    c.gpr[9] = 2;
    call(c, 0x801c_6af0, c.pc + 32)
}

pub(super) fn clear_efb_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 5;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    c.gpr[8] = 0;
    c.gpr[9] = 2;
    call(c, 0x801c_6af0, c.pc + 32)
}

pub(super) fn clear_efb_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 1;
    c.gpr[5] = 4;
    c.gpr[6] = 60;
    c.gpr[7] = 0;
    c.gpr[8] = 125;
    call(c, 0x801c_47d0, c.pc + 28)
}

pub(super) fn clear_efb_13(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(0x38b8);
    c.gpr[3] = value;
    c.gpr[4] = 0;
    call(c, 0x801c_74c0, c.pc + 12)
}

pub(super) fn clear_efb_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[30])?;
    let value = c.gpr[1].wrapping_add(8);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = 1;
    c.gpr[4] = value;
    call(c, 0x801c_8430, c.pc + 20)
}

pub(super) fn clear_efb_15(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 255;
    call(c, 0x801c_8790, c.pc + 20)
}

pub(super) fn clear_efb_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 15;
    c.gpr[5] = 15;
    c.gpr[6] = 15;
    c.gpr[7] = 2;
    call(c, 0x801c_82f0, c.pc + 24)
}

pub(super) fn clear_efb_17<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 1;
    c.gpr[8] = 0;
    call(c, TARGET, c.pc + 28)
}

pub(super) fn clear_efb_18(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 7;
    c.gpr[5] = 7;
    c.gpr[6] = 7;
    c.gpr[7] = 1;
    call(c, 0x801c_8330, c.pc + 24)
}

pub(super) fn clear_efb_19(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 7;
    c.gpr[4] = 0;
    c.gpr[5] = 1;
    c.gpr[6] = 7;
    c.gpr[7] = 0;
    call(c, 0x801c_86c0, c.pc + 24)
}

pub(super) fn clear_efb_20(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    c.gpr[4] = 22;
    c.gpr[5] = 0;
    call(c, 0x801c_8700, c.pc + 16)
}

pub(super) fn clear_efb_21(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 5;
    call(c, 0x801c_8dc0, c.pc + 20)
}

pub(super) fn clear_efb_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(3))?;
    c.gpr[3] = 1;
    c.gpr[4] = field;
    call(c, 0x801c_8fc0, c.pc + 12)
}

pub(super) fn clear_efb_23(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[4] = 7;
    c.gpr[5] = 1;
    call(c, 0x801c_8e70, c.pc + 16)
}

pub(super) fn emit_clear_quad(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let left = c.gpr[26];
    let top = c.gpr[27];
    let right = left.wrapping_add(c.gpr[28]);
    let bottom = top.wrapping_add(c.gpr[29]);
    for (x, y, u, v) in [
        (left, top, 0, 0),
        (right, top, 1, 0),
        (right, bottom, 1, 1),
        (left, bottom, 0, 1),
    ] {
        m.write_u16(0xcc00_8000, x as u16).unwrap();
        m.write_u16(0xcc00_8000, y as u16).unwrap();
        m.write_u8(0xcc00_8000, u).unwrap();
        m.write_u8(0xcc00_8000, v).unwrap();
    }
    c.gpr[0] = bottom;
    c.gpr[3] = 0;
    c.gpr[4] = 22;
    c.gpr[5] = 0;
    c.gpr[6] = 1;
    c.gpr[7] = 0;
    c.gpr[8] = 0xcc01_0000u32;
    call(c, 0x801c_8700, c.pc + 100)
}

pub(super) fn clear_efb_24(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(3))?;
    c.gpr[3] = 0;
    c.gpr[4] = field;
    call(c, 0x801c_8fc0, c.pc + 12)
}

pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(24), 8, c.fpr[31][0].to_bits())?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[28])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    fields.commit(m);
    compare(c, (c.gpr[5] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    c.gpr[30] = field;
    c.gpr[31] = c.gpr[4];
    Some(if !c.cr_bit(2) { 0x802b_be6c } else { c.pc + 52 })
}

pub(super) fn configure_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[5] = 0x802f_cf48u32;
    Some(if !c.cr_bit(2) { 0x802b_be80 } else { c.pc + 16 })
}

pub(super) fn configure_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[28])?;
    compare(c, field.cmp(&c.gpr[3]));
    c.gpr[0] = field;
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802b_bf0c } else { c.pc + 16 })
}

pub(super) fn configure_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[28], 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[3] = 1;
    call(c, 0x801b_de50, c.pc + 12)
}

pub(super) fn configure_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = byte(m, c.gpr[28].wrapping_add(4))?;
    fields.stage(m, c.gpr[28].wrapping_add(8), 4, c.gpr[3])?;
    let value = field | 1;
    fields.stage(m, c.gpr[28].wrapping_add(4), 1, value)?;
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(6))?,
    ));
    let field3 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(4))?,
    ));
    let field4 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(8))?,
    ));
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = field2;
    c.gpr[4] = field4;
    c.gpr[28] = field2;
    c.gpr[29] = field3;
    call(c, 0x801c_5bc0, c.pc + 36)
}

pub(super) fn configure_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = c.gpr[28];
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = 0;
    call(c, 0x801c_5920, c.pc + 24)
}

pub(super) fn configure_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31] & 0xffff;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = value;
    call(c, 0x801c_59a0, c.pc + 12)
}

pub(super) fn configure_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1][0] = c.fpr[31][0];
    call(c, 0x801c_5df0, c.pc + 8)
}

pub(super) fn configure_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = double(m, c.gpr[1].wrapping_add(24))?;
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let field2 = word(m, c.gpr[1].wrapping_add(16))?;
    let field3 = word(m, c.gpr[1].wrapping_add(12))?;
    let field4 = word(m, c.gpr[1].wrapping_add(8))?;
    let field5 = word(m, c.gpr[1].wrapping_add(36))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field5;
    c.gpr[0] = field5;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[30];
    c.gpr[28] = field4;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    c.fpr[31][0] = sample;
    Some(c.lr & !3)
}

pub(super) fn get_standard_render_mode_obj<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[3] & 255;
    let value2 = value.wrapping_sub(1);
    let value3 = value2.leading_zeros();
    let value4 = value3.rotate_left(27) & 0x07ff_ffff;
    c.gpr[0] = value3;
    c.gpr[3] = value;
    c.gpr[REG] = value4;
    call(c, TARGET, c.pc + 20)
}

pub(super) fn get_standard_render_mode_obj_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] & 255;
    let value2 = value.leading_zeros();
    let value3 = value2.rotate_left(27) & 0x07ff_ffff;
    c.gpr[0] = value2;
    c.gpr[29] = value3;
    call(c, 0x801b_e070, c.pc + 16)
}

pub(super) fn get_standard_render_mode_obj_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_sub(1);
    let value2 = value.leading_zeros();
    let value3 = value2.rotate_left(27) & 0x07ff_ffff;
    c.gpr[0] = value2;
    c.gpr[28] = value3;
    call(c, 0x801b_e010, c.pc + 16)
}

pub(super) fn is_registerd(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[3] = field;
    Some(if c.cr_bit(2) { 0x802b_c25c } else { c.pc + 16 })
}

pub(super) fn set_next_frame_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[5] = field;
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802b_c524 } else { c.pc + 32 })
}

pub(super) fn set_next_frame_buffer_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(13))?;
    compare(c, field.cmp(&2u32));
    c.gpr[4] = field;
    Some(if !c.cr_bit(1) { 0x802b_c478 } else { c.pc + 12 })
}

pub(super) fn set_next_frame_buffer_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(8))?;
    let field2 = word(m, field.wrapping_add(4))?;
    let field3 = u32::from(half(m, field)?);
    let field4 = u32::from(half(m, field.wrapping_add(2))?);
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = field4;
    call(c, 0x8023_3420, c.pc + 20)
}

pub(super) fn set_next_frame_buffer_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[31].wrapping_add(12))?;
    compare(c, field.cmp(&1u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(1) { 0x802b_c4f8 } else { c.pc + 12 })
}

pub(super) fn set_next_frame_buffer_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, field.wrapping_add(8), 4, 0u32)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(4))?);
    fields.commit(m);
    compare(c, (field2 as i32).cmp(&0));
    c.gpr[0] = field2;
    c.gpr[3] = field;
    Some(if !c.cr_bit(2) { 0x802b_c4c4 } else { c.pc + 24 })
}

pub(super) fn set_next_frame_buffer_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, field)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(8))?);
    fields.stage(m, field2.wrapping_add(8), 4, 2u32)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(8))?);
    fields.stage(m, c.gpr[31], 4, field3)?;
    let field4 = u32::from_be_bytes(fields.read(m, field3.wrapping_add(12))?);
    let field5 = u32::from_be_bytes(fields.read(m, field4.wrapping_add(8))?);
    fields.commit(m);
    compare(c, (field5 as i32).cmp(&1i32));
    c.gpr[0] = field5;
    c.gpr[3] = field4;
    Some(if !c.cr_bit(2) { 0x802b_c4ec } else { c.pc + 44 })
}

pub(super) fn set_next_frame_buffer_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[31].wrapping_add(8))?;
    fields.stage(m, field.wrapping_add(8), 4, 2u32)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(8))?);
    fields.stage(m, c.gpr[31], 4, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, field2.wrapping_add(12))?);
    let field4 = u32::from_be_bytes(fields.read(m, field3.wrapping_add(8))?);
    fields.commit(m);
    compare(c, (field4 as i32).cmp(&1i32));
    c.gpr[0] = field4;
    c.gpr[3] = field3;
    Some(if !c.cr_bit(2) { 0x802b_c4ec } else { c.pc + 36 })
}

pub(super) fn set_next_frame_buffer_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(8), 4, 0u32)?;
    fields.commit(m);
    c.gpr[3] = 0;
    Some(0x802b_c54c)
}

pub(super) fn create(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 16;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = 4;
    call(c, 0x802b_9240, c.pc + 16)
}

pub(super) fn create_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4820), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field3;
    c.gpr[0] = field3;
    c.gpr[1] = value;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let value2 = c.gpr[4].wrapping_add(31);
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_ff60u32)?;
    let value3 = value2 & 0xffff_ffe0;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, value3)?;
    let value4 = value3.wrapping_add(160);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[1] = value;
    c.gpr[4] = 32;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value4;
    call(c, 0x802b_8cc0, c.pc + 56)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_add(31);
    let field = word(m, c.gpr[31].wrapping_add(12))?;
    let value2 = value & 0xffff_ffe0;
    fields.stage(m, c.gpr[31].wrapping_add(8), 4, value2)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    c.gpr[4] = field;
    call(c, 0x801c_1db0, c.pc + 20)
}

pub(super) fn construct_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn construct_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<10>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[3], 4, 0x8035_0030u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(0xb1c), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(0xb48), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = 0x8035_0030u32;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = 0;
    call(c, 0x802b_c800, c.pc + 64)
}

pub(super) fn construct_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[30].wrapping_add(0xb1c), 1, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field3;
    c.gpr[0] = field3;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[30];
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn scene_reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<10>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f10))?,
    ));
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb20),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb24),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb28),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb2c),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb30),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(0xb34), 4, 0u32)?;
    let value2 = c.gpr[3].wrapping_add(0xb7c);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value2;
    c.gpr[31] = 0;
    c.fpr[0] = [sample; 2];
    call(c, 0x802b_e540, c.pc + 64)
}

pub(super) fn scene_reset_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<14>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3f10))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3f0c))?);
    fields.stage(m, c.gpr[30].wrapping_add(0xbb0), 4, 10u32)?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(0xbc0),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(0xbc4),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(0xbc8),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(0xbcc),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(m, c.gpr[30].wrapping_add(0xbac), 1, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xbbc), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xbb8), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xbb4), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xb38), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xb40), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xb3c), 1, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(0xb44), 1, 32u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(0xb45), 1, 31u32)?;
    fields.commit(m);
    c.gpr[0] = 31;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 32;
    c.fpr[0] = [sample; 2];
    c.fpr[1] = [sample2; 2];
    call(c, 0x802b_c9c0, c.pc + 84)
}

pub(super) fn get_dpd_raw_pos(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[4].wrapping_add(60))?);
    let sample2 = single(word(m, c.gpr[4].wrapping_add(56))?);
    fields.stage(m, c.gpr[3], 4, fp::double_to_single(sample2.to_bits()))?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.commit(m);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn create_rumble_mgr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 32;
    c.gpr[31] = c.gpr[4];
    call(c, 0x802b_9210, c.pc + 36)
}

pub(super) fn stop_rumble_mgr(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(0xb48))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[3] = field;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn calc_posture_matrix(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(0xbac))?;
    let value = field & 7;
    compare(c, (value as i32).cmp(&7i32));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { 0x802b_cdbc } else { c.pc + 16 })
}

pub(super) fn update_pad_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(96), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(96);
    fields.stage(m, value.wrapping_add(100), 4, c.lr)?;
    let value2 = value.wrapping_add(12);
    fields.stage(m, value.wrapping_add(92), 4, c.gpr[31])?;
    let value3 = c.gpr[3].wrapping_add(24);
    fields.stage(m, value.wrapping_add(88), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(84), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = value3;
    c.gpr[5] = 16;
    c.gpr[6] = value2;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = field;
    call(c, 0x801e_d3b0, c.pc + 48)
}

pub(super) fn update_pad_state_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(12))?;
    compare(c, (field as i32).cmp(&(0xffff_ffffu32 as i32)));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x802b_ce30 } else { c.pc + 12 })
}

pub(super) fn update_pad_state_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(4))?;
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[3] = field;
    c.gpr[4] = value;
    call(c, 0x801e_0f40, c.pc + 12)
}

pub(super) fn update_pad_state_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = byte(m, c.gpr[31].wrapping_add(0xb1c))?;
    let value = field & 254;
    fields.stage(m, c.gpr[31].wrapping_add(0xb1c), 1, value)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(0xb18))?);
    fields.commit(m);
    compare(c, (field2 as i32).cmp(&0));
    c.gpr[0] = field2;
    Some(if !c.cr_bit(1) { 0x802b_cf04 } else { c.pc + 24 })
}

pub(super) fn update_pad_state_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(0xb4c))?);
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb7c),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let value = c.gpr[31].wrapping_add(0xb20);
    let value2 = c.gpr[1].wrapping_add(56);
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb50))?,
    ));
    let value3 = c.gpr[31].wrapping_add(0xbc4);
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb80),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb54))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb84),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb58))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb88),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb5c))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb8c),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb60))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb90),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let sample7 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb64))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb94),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb68))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb98),
        4,
        fp::double_to_single(sample8.to_bits()),
    )?;
    let sample9 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb6c))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb9c),
        4,
        fp::double_to_single(sample9.to_bits()),
    )?;
    let sample10 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb70))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xba0),
        4,
        fp::double_to_single(sample10.to_bits()),
    )?;
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb74))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xba4),
        4,
        fp::double_to_single(sample11.to_bits()),
    )?;
    let sample12 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xb78))?,
    ));
    fields.commit(m);
    c.gpr[0] = 3;
    c.gpr[3] = 1;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = value;
    c.gpr[7] = value2;
    c.gpr[8] = c.gpr[31];
    c.gpr[9] = value3;
    c.gpr[11] = 0;
    c.fpr[0] = [sample12; 2];
    Some(c.pc + 128)
}

pub(super) fn update_pad_state_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xba8),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(44))?,
    ));
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(40))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(36))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(0xbac), 1, c.gpr[4])?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(56),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(60),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(64),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample4 = single(u32::from_be_bytes(fields.read(m, c.gpr[7])?));
    let sample5 = single(u32::from_be_bytes(fields.read(m, c.gpr[6])?));
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(0xbc0))?,
    ));
    let sample7 = fsubs(sample4, sample5);
    fields.commit(m);
    float_order(c, sample7, sample6);
    c.ctr = c.gpr[0];
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample7; 2];
    c.fpr[2] = [sample4; 2];
    Some(if !c.cr_bit(0) { 0x802b_cff8 } else { c.pc + 60 })
}

pub(super) fn update_pad_state_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[7])?);
    let sample2 = single(word(m, c.gpr[6])?);
    let sample3 = single(word(m, c.gpr[31].wrapping_add(0xbc0))?);
    let sample4 = fsubs(sample, sample2);
    float_order(c, sample4, sample3);
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x802b_cff8 } else { c.pc + 24 })
}

pub(super) fn update_pad_state_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[8].wrapping_add(0xbb4))?;
    let field2 = word(m, c.gpr[31].wrapping_add(0xbb0))?;
    let value = field.wrapping_add(1);
    fields.stage(m, c.gpr[8].wrapping_add(0xbb4), 4, value)?;
    fields.commit(m);
    compare(c, (field2 as i32).cmp(&(value as i32)));
    c.gpr[0] = value;
    c.gpr[4] = field;
    c.gpr[10] = field2;
    Some(if c.cr_bit(1) { 0x802b_d014 } else { c.pc + 24 })
}

pub(super) mod table;
