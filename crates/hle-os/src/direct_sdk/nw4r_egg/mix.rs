//! Checked E1 mix handlers.
use super::*;

pub(super) fn calc_mix_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(52))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    MixLevel {
        volume: c.gpr[0] as u16,
        delta: 0,
    }
    .stage(&mut fields, m, c.gpr[31])?;
    fields.commit(m);
    float_order(c, sample, sample2);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.gpr[3] = 0;
    c.fpr[0] = [sample2; 2];
    c.fpr[17] = [sample; 2];
    Some(c.pc + 28)
}

pub(super) fn calc_mix_param_2<
    const OFFSET: u32,
    const REG: usize,
    const OFFSET2: u32,
    const REG2: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(OFFSET))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    MixLevel {
        volume: c.gpr[REG] as u16,
        delta: 0,
    }
    .stage(&mut fields, m, c.gpr[31].wrapping_add(OFFSET2))?;
    fields.commit(m);
    float_order(c, sample, sample2);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.gpr[REG2] = 0;
    c.fpr[0] = [sample2; 2];
    c.fpr[17] = [sample; 2];
    Some(c.pc + 28)
}

pub(super) fn calc_mix_param_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    paired(c, true, false)?;
    MixLevel {
        volume: c.gpr[3] as u16,
        delta: 0,
    }
    .stage(&mut fields, m, c.gpr[31].wrapping_add(12))?;
    let restored31 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(0x150))?;
    let restored30 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(0x140))?;
    let restored29 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(0x130))?;
    let restored28 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(0x120))?;
    let restored27 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(0x110))?;
    let restored26 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(0x100))?;
    let restored25 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(240))?;
    let restored24 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(224))?;
    let restored23 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(208))?;
    let restored22 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(192))?;
    let restored21 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(176))?;
    let restored20 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(160))?;
    let restored19 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(144))?;
    let restored18 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(128))?;
    let sample43 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(120))?,
    ));
    let sample44 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(124))?,
    ));
    fields.commit(m);
    c.gpr[0] = 0;
    c.fpr[17][0] = sample43;
    c.fpr[17][1] = sample44;
    c.fpr[18] = restored18.0;
    c.fpr[19] = restored19.0;
    c.fpr[20] = restored20.0;
    c.fpr[21] = restored21.0;
    c.fpr[22] = restored22.0;
    c.fpr[23] = restored23.0;
    c.fpr[24] = restored24.0;
    c.fpr[25] = restored25.0;
    c.fpr[26] = restored26.0;
    c.fpr[27] = restored27.0;
    c.fpr[28] = restored28.0;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    Some(c.pc + 128)
}

pub(super) fn calc_mix_param_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let sample = double(m, c.gpr[1].wrapping_add(112))?;
    let restored16 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(96))?;
    let field = word(m, c.gpr[1].wrapping_add(92))?;
    let field2 = word(m, c.gpr[1].wrapping_add(88))?;
    let field3 = word(m, c.gpr[1].wrapping_add(84))?;
    let field4 = word(m, c.gpr[1].wrapping_add(80))?;
    let field5 = word(m, c.gpr[1].wrapping_add(0x164))?;
    let value = c.gpr[1].wrapping_add(0x160);
    c.lr = field5;
    c.gpr[0] = field5;
    c.gpr[1] = value;
    c.gpr[28] = field4;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    c.fpr[16] = restored16.0;
    c.fpr[17][0] = sample;
    Some(c.lr & !3)
}

pub(super) fn get_instance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    fields.stage(m, 0x8041_700cu32, 1, 0u32)?;
    fields.stage(m, 0x8041_7010u32, 4, 0u32)?;
    fields.stage(m, 0x8041_7014u32, 4, 0x8041_7014u32)?;
    fields.stage(m, 0x8041_7018u32, 4, 0x8041_7014u32)?;
    fields.stage(m, 0x8041_701cu32, 4, 0u32)?;
    fields.stage(m, 0x8041_7020u32, 4, 0x8041_7020u32)?;
    fields.stage(m, 0x8041_7024u32, 4, 0x8041_7020u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x8041_700cu32;
    c.gpr[4] = 0x8028_2f70u32;
    c.gpr[5] = 0x8041_7000u32;
    c.gpr[6] = 0x8041_0000u32;
    c.gpr[7] = 0x8041_7020u32;
    c.gpr[8] = 0x8041_7014u32;
    call(c, 0x802d_c780, c.pc + 68)
}

pub(super) fn get_instance_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4918), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_700cu32;
    Some(c.lr & !3)
}

pub(super) fn get_instance_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_700cu32;
    Some(c.lr & !3)
}

pub(super) fn get_required_mem_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_mul(0x104);
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[27] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8028_307c } else { c.pc + 16 })
}

pub(super) fn setup_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = ((u64::from(0xfc0f_c0fdu32) * u64::from(c.gpr[5])) >> 32) as u32;
    let value2 = value.rotate_left(24) & 0x00ff_ffff;
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[6] = 0xfc10_0000u32;
    c.gpr[28] = 0;
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = value2;
    Some(if c.cr_bit(2) { 0x8028_3074 } else { c.pc + 28 })
}

pub(super) fn setup_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(0x104);
    let value2 = c.gpr[28].wrapping_add(1);
    compare(c, value2.cmp(&c.gpr[30]));
    c.gpr[28] = value2;
    c.gpr[29] = value;
    Some(if c.cr_bit(0) { 0x8028_3038 } else { c.pc + 16 })
}

pub(super) fn setup_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[27], 1, 1u32)?;
    let value = c.gpr[1].wrapping_add(48);
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[11] = value;
    call(c, 0x802d_cdc0, c.pc + 16)
}

pub(super) fn free_voice<const REG: usize, const REG2: usize>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(252);
    let value2 = c.gpr[REG2].wrapping_add(4);
    c.gpr[4] = value;
    c.gpr[29] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x8022_9190, c.pc + 20)
}

pub(super) fn update_all_voices(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    let value2 = c.gpr[3].wrapping_add(8);
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = value2;
    c.gpr[31] = field;
    Some(0x8028_3338)
}

pub(super) fn update_all_voices_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(8))?;
    let value = c.gpr[29].wrapping_add(8);
    c.gpr[29] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = field;
    Some(0x8028_3384)
}

pub(super) fn notify_voice_update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(8))?;
    let value = c.gpr[29].wrapping_add(8);
    c.gpr[29] = value;
    c.gpr[30] = field;
    c.gpr[31] = c.gpr[3];
    Some(0x8028_33ec)
}

pub(super) fn change_voice_priority(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(16);
    c.gpr[4] = c.gpr[29];
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value;
    call(c, 0x8022_9190, c.pc + 16)
}

pub(super) fn change_voice_priority_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(4))?;
    let field2 = word(m, c.gpr[28].wrapping_add(168))?;
    let field3 = word(m, field.wrapping_sub(84))?;
    compare(c, (field3 as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = field;
    Some(if !c.cr_bit(1) { 0x8028_34bc } else { c.pc + 20 })
}

pub(super) fn change_voice_priority_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_sub(84))?;
    let value = c.gpr[29].wrapping_sub(252);
    compare(c, (field as i32).cmp(&1i32));
    c.gpr[0] = field;
    c.gpr[3] = value;
    Some(if !c.cr_bit(1) { 0x8028_3508 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = 0xbffu32.wrapping_sub(c.gpr[3]);
    let value2 = value.checked_div(0xc00u32).unwrap_or(0);
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4540))?);
    carry(c, 0xbffu32 >= c.gpr[3]);
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[0] = 0xc00u32;
    c.gpr[5] = value2;
    c.gpr[6] = 0;
    c.fpr[1] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x8028_3604 } else { c.pc + 28 })
}

pub(super) fn calc_pitch_ratio_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].rotate_left(29) & 0x1fff_ffff;
    let value2 = c.gpr[5].wrapping_mul(0xc00);
    compare(c, (value as i32).cmp(&0));
    c.ctr = value;
    c.gpr[0] = value2;
    c.gpr[4] = value;
    Some(if c.cr_bit(2) { 0x8028_35f0 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_sub(1);
    c.ctr = c.gpr[5].wrapping_sub(1);
    c.gpr[6] = value;
    Some(if c.ctr != 0 { 0x8028_35f8 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(c.gpr[0]);
    let value2 = value.checked_div(0xc00u32).unwrap_or(0);
    compare(c, (value as i32).cmp(&(0xc00u32 as i32)));
    c.gpr[0] = 0xc00u32;
    c.gpr[3] = value;
    c.gpr[5] = value2;
    Some(if c.cr_bit(0) { 0x8028_364c } else { c.pc + 20 })
}

pub(super) fn calc_pitch_ratio_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].checked_div(0xc00u32).unwrap_or(0);
    compare(c, (c.gpr[3] as i32).cmp(&(0xc00u32 as i32)));
    c.gpr[0] = 0xc00u32;
    c.gpr[5] = value;
    Some(if c.cr_bit(0) { 0x8028_364c } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].rotate_left(29) & 0x1fff_ffff;
    let value2 = c.gpr[5].wrapping_mul(0xffff_f400);
    compare(c, (value as i32).cmp(&0));
    c.ctr = value;
    c.gpr[0] = value2;
    c.gpr[4] = value;
    Some(if c.cr_bit(2) { 0x8028_3638 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_add(1);
    c.ctr = c.gpr[5].wrapping_sub(1);
    c.gpr[6] = value;
    Some(if c.ctr != 0 { 0x8028_3640 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[3].wrapping_add(c.gpr[0]);
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x453c))?);
    compare(c, (c.gpr[6] as i32).cmp(&0));
    c.gpr[3] = value;
    c.gpr[5] = c.gpr[6];
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(1) { 0x8028_36ac } else { c.pc + 20 })
}

pub(super) fn calc_pitch_ratio_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x453c))?);
    compare(c, (c.gpr[6] as i32).cmp(&0));
    c.gpr[5] = c.gpr[6];
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(1) { 0x8028_36ac } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].rotate_left(29) & 0x1fff_ffff;
    let value2 = c.gpr[6].wrapping_neg();
    compare(c, (value as i32).cmp(&0));
    c.ctr = value;
    c.gpr[0] = value2;
    c.gpr[4] = value;
    Some(if c.cr_bit(2) { 0x8028_3698 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[0][0]);
    c.ctr = c.gpr[5].wrapping_sub(1);
    c.fpr[1] = [sample; 2];
    Some(if c.ctr != 0 { 0x8028_36a0 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[0][0]);
    c.ctr = c.ctr.wrapping_sub(1);
    c.fpr[1] = [sample; 2];
    Some(if c.ctr != 0 { 0x8028_36a0 } else { c.pc + 8 })
}

pub(super) fn calc_pitch_ratio_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[6].wrapping_add(c.gpr[0]);
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4538))?);
    let value2 = value.wrapping_neg();
    compare(c, (value as i32).cmp(&0));
    c.gpr[4] = value2;
    c.gpr[6] = value;
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x8028_3700 } else { c.pc + 20 })
}

pub(super) fn calc_pitch_ratio_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4538))?);
    let value = c.gpr[6].wrapping_neg();
    compare(c, (c.gpr[6] as i32).cmp(&0));
    c.gpr[4] = value;
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x8028_3700 } else { c.pc + 16 })
}

pub(super) fn calc_pitch_ratio_15(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[0][0]);
    c.ctr = c.gpr[4].wrapping_sub(1);
    c.fpr[1] = [sample; 2];
    Some(if c.ctr != 0 { 0x8028_36f8 } else { c.pc + 12 })
}

pub(super) fn calc_pitch_ratio_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    // The shift supplies carry for truncation toward zero. Incoming
    // XER carry has no bearing on the signed fraction.
    let pitch = c.gpr[3] as i32;
    let whole = pitch / 256;
    let fraction = pitch % 256;
    carry(c, pitch < 0 && whole == 0);
    compare(c, whole.cmp(&0));
    c.gpr[0] = (fraction - i32::from(pitch < 0)) as u32;
    c.gpr[3] = fraction as u32;
    c.gpr[4] = (pitch >> 8) as u32;
    c.gpr[5] = whole as u32;
    Some(if c.cr_bit(2) { 0x8028_3734 } else { c.pc + 32 })
}

pub(super) fn calc_pitch_ratio_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[5].rotate_left(2) & 0xffff_fffc;
    let sample = single(word(m, 0x802f_a7b0u32.wrapping_add(value))?);
    let sample2 = fmuls(c.fpr[1][0], sample);
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[4] = 0x802f_a7b0u32;
    c.fpr[0] = [sample; 2];
    c.fpr[1] = [sample2; 2];
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 28 })
}

pub(super) fn calc_pitch_ratio_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[3].rotate_left(2) & 0xffff_fffc;
    let sample = single(word(m, 0x802f_a7e0u32.wrapping_add(value))?);
    let sample2 = fmuls(c.fpr[1][0], sample);
    c.gpr[0] = value;
    c.gpr[4] = 0x802f_a7e0u32;
    c.fpr[0] = [sample; 2];
    c.fpr[1] = [sample2; 2];
    Some(c.lr & !3)
}

pub(super) fn calc_volume_ratio<const OFFSET: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.commit(m);
    float_order(c, c.fpr[1][0], sample);
    c.gpr[1] = value;
    c.fpr[REG] = [sample; 2];
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 16 })
}

pub(super) fn calc_volume_ratio_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x452c))?);
    let sample2 = fmuls(sample, c.fpr[1][0]);
    let sample3 = f64::from_bits(fp::to_int_bits(sample2, 1));
    fields.stage(m, c.gpr[1].wrapping_add(8), 8, sample3.to_bits())?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let value = field.wrapping_add(0x388);
    let value2 = value.rotate_left(2) & 0xffff_fffc;
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, 0x802f_abe0u32.wrapping_add(value2))?,
    ));
    let value3 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[1] = value3;
    c.gpr[3] = 0x802f_abe0u32;
    c.gpr[4] = field;
    c.fpr[0][0] = sample3;
    c.fpr[0][1] = sample2;
    c.fpr[2][0] = c.fpr[1][0];
    c.fpr[1] = [sample4; 2];
    Some(c.lr & !3)
}

pub(super) fn calc_volume_ratio_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x452c))?);
    let sample2 = fmuls(sample, c.fpr[2][0]);
    let sample3 = f64::from_bits(fp::to_int_bits(sample2, 1));
    fields.stage(m, c.gpr[1].wrapping_add(8), 8, sample3.to_bits())?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let value = field.wrapping_add(0x388);
    let value2 = value.rotate_left(2) & 0xffff_fffc;
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, 0x802f_abe0u32.wrapping_add(value2))?,
    ));
    let value3 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[1] = value3;
    c.gpr[3] = 0x802f_abe0u32;
    c.gpr[4] = field;
    c.fpr[0][0] = sample3;
    c.fpr[0][1] = sample2;
    c.fpr[1] = [sample4; 2];
    Some(c.lr & !3)
}

pub(super) fn calc_pan_ratio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4540))?);
    let field = word(m, c.gpr[3])?;
    let sample2 = fadds(sample, c.fpr[1][0]);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4538))?);
    let value = field.rotate_left(2) & 0xffff_fffc;
    let field2 = byte(m, c.gpr[3].wrapping_add(4))?;
    let sample4 = single(word(m, c.gpr[2].wrapping_sub(0x4524))?);
    let sample5 = fmuls(sample2, sample3);
    let field3 = word(m, 0x8034_f288u32.wrapping_add(value))?;
    let sample6 = fmuls(sample4, sample5);
    let sample7 = fadds(sample3, sample6);
    let sample8 = f64::from_bits(fp::to_int_bits(sample7, 1));
    fields.stage(m, c.gpr[1].wrapping_add(8), 8, sample8.to_bits())?;
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let value2 = field4.rotate_left(2) & 0xffff_fffc;
    let sample9 = single(u32::from_be_bytes(
        fields.read(m, field3.wrapping_add(value2))?,
    ));
    fields.commit(m);
    compare(c, (field2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[4] = field3;
    c.gpr[5] = value;
    c.fpr[0][0] = sample8;
    c.fpr[0][1] = sample7;
    c.fpr[1] = [sample5; 2];
    c.fpr[2] = [sample9; 2];
    Some(if c.cr_bit(2) { 0x8028_3840 } else { c.pc + 84 })
}

pub(super) fn calc_pan_ratio_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[1].wrapping_add(16);
    c.gpr[1] = value;
    c.fpr[1][0] = c.fpr[2][0];
    Some(c.lr & !3)
}

pub(super) fn calc_surround_pan_ratio(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4538))?);
    let field = word(m, c.gpr[3])?;
    let sample2 = fmuls(c.fpr[1][0], sample);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4524))?);
    let value = field.rotate_left(2) & 0xffff_fffc;
    let sample4 = single(word(m, c.gpr[2].wrapping_sub(0x453c))?);
    let field2 = word(m, 0x8034_f288u32.wrapping_add(value))?;
    let sample5 = fmuls(sample3, sample2);
    let sample6 = fadds(sample, sample5);
    let sample7 = f64::from_bits(fp::to_int_bits(sample6, 1));
    fields.stage(m, c.gpr[1].wrapping_add(8), 8, sample7.to_bits())?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let value2 = field3.rotate_left(2) & 0xffff_fffc;
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, field2.wrapping_add(value2))?,
    ));
    fields.commit(m);
    float_order(c, sample8, sample4);
    c.gpr[0] = value2;
    c.gpr[3] = field2;
    c.gpr[4] = 0x8034_f288u32;
    c.fpr[0] = [sample8; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    c.fpr[3] = [sample4; 2];
    Some(if !c.cr_bit(1) { 0x8028_3914 } else { c.pc + 76 })
}

pub(super) fn calc_surround_pan_ratio_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[1].wrapping_add(16);
    c.gpr[1] = value;
    c.fpr[1][0] = c.fpr[0][0];
    c.fpr[3][0] = c.fpr[0][0];
    Some(c.lr & !3)
}

pub(super) fn calc_lpf_freq(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x451c))?);
    float_order(c, c.fpr[1][0], sample);
    c.fpr[2][0] = c.fpr[1][0];
    c.fpr[1] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x8028_397c } else { c.pc + 16 })
}

pub(super) fn calc_lpf_freq_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x3e80u32;
    Some(0x8028_39bc)
}

pub(super) fn calc_random(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[13].wrapping_sub(0x5c10))?;
    let value = field.wrapping_mul(0x0019_660du32);
    let value2 = value.wrapping_add(0x3c6f_0000);
    let value3 = value2.wrapping_sub(0xca1);
    fields.stage(m, c.gpr[13].wrapping_sub(0x5c10), 4, value3)?;
    let value4 = value3.rotate_left(16) & 0xffff;
    fields.commit(m);
    c.gpr[0] = value3;
    c.gpr[3] = value4;
    c.gpr[4] = field;
    Some(c.lr & !3)
}

pub(super) fn get_data_ref_address_impl(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_add(c.gpr[5]);
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn get_data_ref_address_impl_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[3] = 0;
    Some(if !c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn sinit_ef_effectsystem_cpp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x4908), 4, 0x8034_f330u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x4904), 4, 0x8034_f6b8u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x4900), 4, 0x8034_f638u32)?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_7028u32;
    c.gpr[4] = 0x8034_f638u32;
    c.gpr[5] = 0x8034_f6b8u32;
    c.gpr[29] = 0x8041_7028u32;
    call(c, 0x801c_04d0, c.pc + 76)
}

pub(super) fn sinit_ef_effectsystem_cpp_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<21>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x44d8))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x44d4))?);
    let value = c.gpr[29].wrapping_add(172);
    fields.stage(m, c.gpr[30].wrapping_add(96), 1, 0u32)?;
    let value2 = value.wrapping_add(16);
    fields.stage(m, c.gpr[30].wrapping_add(100), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(104), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(108), 1, 1u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(112), 4, 0u32)?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(116),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(120),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(124),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(128),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(136),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(140),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(144),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[30].wrapping_add(148),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(m, c.gpr[30].wrapping_add(154), 1, 255u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(153), 1, 255u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(152), 1, 255u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(155), 1, 255u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(158), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(157), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(156), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(159), 1, 255u32)?;
    fields.commit(m);
    c.gpr[0] = 255;
    c.gpr[3] = value2;
    c.gpr[4] = 0;
    c.gpr[31] = 1;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    call(c, 0x8029_6dc0, c.pc + 116)
}

pub(super) fn sinit_ef_effectsystem_cpp_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x48fc))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8028_70e4 } else { c.pc + 12 })
}

pub(super) fn sinit_ef_effectsystem_cpp_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x48fc), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x5c08))?);
    fields.commit(m);
    c.gpr[3] = field;
    call(c, 0x801a_b1c0, c.pc + 12)
}

pub(super) fn sinit_ef_effectsystem_cpp_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let value = c.gpr[29].wrapping_add(172);
    fields.stage(m, c.gpr[29].wrapping_add(172), 4, 0u32)?;
    let value2 = value.wrapping_add(0x0001_0000);
    let value3 = c.gpr[29].wrapping_add(160);
    fields.stage(m, value2.wrapping_sub(0x3fec), 4, 0u32)?;
    fields.stage(m, value2.wrapping_sub(0x3f98), 4, 0u32)?;
    fields.stage(m, value2.wrapping_sub(0x3f9c), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = value;
    c.gpr[4] = 0x8028_65a0u32;
    c.gpr[5] = value3;
    c.gpr[6] = value2;
    call(c, 0x802d_c780, c.pc + 44)
}

pub(super) fn calc_global_mtx(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(112), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(112);
    fields.stage(m, value.wrapping_add(116), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(108), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(104), 4, c.gpr[30])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(0x120))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if c.cr_bit(2) { 0x8028_9134 } else { c.pc + 40 })
}

pub(super) fn emitter_parent(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let parent = word(m, c.gpr[3].wrapping_add(244))?;
    c.gpr[0] = parent;
    compare(c, (parent as i32).cmp(&0));
    Some(if parent == 0 {
        0x8028_90a4
    } else {
        0x8028_90b8
    })
}

pub(super) fn emitter_root(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let manager = word(m, c.gpr[3].wrapping_add(188))?;
    c.gpr[3] = manager.wrapping_add(84);
    c.gpr[4] = c.gpr[30].wrapping_add(292);
    call(c, 0x801c_0500, c.pc + 16)
}

pub(super) fn emitter_transform<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let object = c.gpr[30];
    let matrix = object.wrapping_add(292);
    c.gpr[3] = matrix;
    c.gpr[4] = matrix;
    c.gpr[5] = object.wrapping_add(OFFSET);
    call(c, TARGET, c.pc + 16)
}

pub(super) fn emitter_rotation(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let rotation = Vertex::read(m, c.gpr[30].wrapping_add(168))?;
    c.gpr[3] = c.gpr[1].wrapping_add(56);
    c.fpr[1] = [rotation.x; 2];
    c.fpr[2] = [rotation.y; 2];
    c.fpr[3] = [rotation.z; 2];
    call(c, 0x8029_63b0, c.pc + 20)
}

pub(super) fn emitter_concat(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let matrix = c.gpr[30].wrapping_add(292);
    c.gpr[3] = matrix;
    c.gpr[4] = c.gpr[1].wrapping_add(56);
    c.gpr[5] = matrix;
    call(c, 0x801c_0540, c.pc + 16)
}

pub(super) fn emitter_clean(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    super::super::put(m, c.gpr[30].wrapping_add(288), 0)?;
    c.gpr[0] = 0;
    compare(c, (c.gpr[31] as i32).cmp(&0));
    Some(if c.cr_bit(2) {
        0x8028_91a4
    } else {
        0x8028_913c
    })
}

pub(super) fn calc_global_mtx_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<12>::new();
    let field = word(m, c.gpr[30].wrapping_add(0x124))?;
    let field2 = word(m, c.gpr[30].wrapping_add(0x128))?;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, field2)?;
    fields.stage(m, c.gpr[31], 4, field)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x12c))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x130))?);
    fields.stage(m, c.gpr[31].wrapping_add(12), 4, field4)?;
    fields.stage(m, c.gpr[31].wrapping_add(8), 4, field3)?;
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x134))?);
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x138))?);
    fields.stage(m, c.gpr[31].wrapping_add(20), 4, field6)?;
    fields.stage(m, c.gpr[31].wrapping_add(16), 4, field5)?;
    let field7 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x13c))?);
    let field8 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x140))?);
    fields.stage(m, c.gpr[31].wrapping_add(28), 4, field8)?;
    fields.stage(m, c.gpr[31].wrapping_add(24), 4, field7)?;
    let field9 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x144))?);
    let field10 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x148))?);
    fields.stage(m, c.gpr[31].wrapping_add(36), 4, field10)?;
    fields.stage(m, c.gpr[31].wrapping_add(32), 4, field9)?;
    let field11 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x14c))?);
    let field12 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(0x150))?);
    fields.stage(m, c.gpr[31].wrapping_add(44), 4, field12)?;
    fields.stage(m, c.gpr[31].wrapping_add(40), 4, field11)?;
    fields.commit(m);
    c.gpr[0] = field12;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = field11;
    Some(0x8028_91a8)
}

pub(super) mod table;
