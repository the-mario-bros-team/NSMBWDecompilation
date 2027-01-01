//! Checked E1 channels handlers.
use super::*;

pub(super) fn set_mix<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[18].wrapping_add(OFFSET))?);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn set_mix_2<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[17].wrapping_add(OFFSET), 2, c.gpr[0])?;
    fields.commit(m);
    Some(TARGET)
}

pub(super) fn set_src(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<9>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(64), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(64);
    fields.stage(m, value.wrapping_add(68), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(48))?;
    fields.stage(m, value.wrapping_add(44), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(40), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(36), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(32), 4, c.gpr[28])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[4];
    c.gpr[31] = c.gpr[3];
    c.fpr[31][0] = c.fpr[1][0];
    call(c, 0x801b_1140, c.pc + 52)
}

pub(super) fn set_src_2<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG2] = field;
    c.gpr[REG3] = c.gpr[3];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn set_src_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let field = word(m, c.gpr[31].wrapping_add(24))?;
    fields.stage(m, c.gpr[1].wrapping_add(24), 4, 0x4330_0000u32)?;
    let value = field ^ 0x8000_0000;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4880))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, value)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4890))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    let sample4 = fsubs(sample3, sample);
    let sample5 = fmuls(c.fpr[31][0], sample4);
    let sample6 = ratio(sample5, sample2);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = field;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample5; 2];
    c.fpr[2][0] = sample;
    c.fpr[31] = [sample6; 2];
    call(c, 0x801b_1140, c.pc + 48)
}

pub(super) fn set_src_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let value = c.gpr[3].rotate_left(16) & 0xffff;
    fields.stage(m, c.gpr[28].wrapping_add(206), 2, value)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31])?);
    fields.stage(m, field.wrapping_add(208), 2, c.gpr[3])?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(4))?);
    let value2 = field2 & 0x0001_0000;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[3] = field2;
    c.gpr[4] = field;
    Some(if !c.cr_bit(2) { 0x8026_3a34 } else { c.pc + 28 })
}

pub(super) fn set_src_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3] | 0x0002_0000;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = c.gpr[29];
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn set_ve(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<12>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(80), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(80);
    fields.stage(m, value.wrapping_add(84), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(64))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(48))?;
    fields.stage(m, value.wrapping_add(44), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(40), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(36), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(32), 4, c.gpr[28])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    c.fpr[30][0] = c.fpr[1][0];
    c.fpr[31][0] = c.fpr[2][0];
    call(c, 0x801b_1140, c.pc + 60)
}

pub(super) fn set_ve_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x486c))?);
    let sample2 = fmuls(sample, c.fpr[30][0]);
    let sample3 = fmuls(sample, c.fpr[31][0]);
    let sample4 = f64::from_bits(fp::to_int_bits(sample2, 1));
    let sample5 = f64::from_bits(fp::to_int_bits(sample3, 1));
    fields.stage(m, c.gpr[1].wrapping_add(8), 8, sample4.to_bits())?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    fields.stage(m, c.gpr[1].wrapping_add(16), 8, sample5.to_bits())?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&(0xffffu32 as i32)));
    c.gpr[3] = field;
    c.gpr[4] = field2;
    c.gpr[30] = 0xffffu32;
    c.fpr[0][0] = sample5;
    c.fpr[0][1] = sample3;
    c.fpr[1][0] = sample4;
    c.fpr[1][1] = sample2;
    Some(if !c.cr_bit(1) { 0x8026_3afc } else { c.pc + 52 })
}

pub(super) fn set_ve_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = ((c.gpr[3] as i32) >> 31) as u32;
    let value2 = c.gpr[3] & !value;
    carry(c, (c.gpr[3] as i32) < 0 && c.gpr[3] & 0x7fff_ffff != 0);
    compare(c, (c.gpr[4] as i32).cmp(&(0xffffu32 as i32)));
    c.gpr[0] = value;
    c.gpr[3] = 0x0001_0000u32;
    c.gpr[29] = 0xffffu32;
    c.gpr[30] = value2;
    Some(if !c.cr_bit(1) { 0x8026_3b18 } else { c.pc + 24 })
}

pub(super) fn set_ve_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = ((c.gpr[4] as i32) >> 31) as u32;
    let value2 = c.gpr[4] & !value;
    carry(c, (c.gpr[4] as i32) < 0 && c.gpr[4] & 0x7fff_ffff != 0);
    c.gpr[0] = value;
    c.gpr[29] = value2;
    call(c, 0x801b_1140, c.pc + 12)
}

pub(super) fn set_ve_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[28].wrapping_add(14), 2, c.gpr[30])?;
    fields.commit(m);
    call(c, 0x801b_1180, c.pc + 8)
}

pub(super) fn set_ve_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let field = word(m, c.gpr[1].wrapping_add(84))?;
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(64))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(48))?;
    let field2 = word(m, c.gpr[1].wrapping_add(44))?;
    let field3 = word(m, c.gpr[1].wrapping_add(40))?;
    let field4 = word(m, c.gpr[1].wrapping_add(36))?;
    let field5 = word(m, c.gpr[1].wrapping_add(32))?;
    let value = c.gpr[1].wrapping_add(80);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    Some(c.lr & !3)
}

pub(super) fn set_lpf(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31])?;
    condition(c, (field as i32).cmp(&0));
    c.gpr[4] = field;
    c.gpr[30] = c.gpr[3];
    Some(if !c.cr_bit(6) { 0x8026_3bd0 } else { c.pc + 16 })
}

pub(super) fn set_lpf_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[28].cmp(&0x3e80u32));
    Some(if c.cr_bit(0) { 0x8026_3c28 } else { c.pc + 8 })
}

pub(super) fn set_lpf_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_add(24), 2, 0u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(26), 2, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    call(c, 0x801b_1140, c.pc + 16)
}

pub(super) fn set_lpf_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_add(226);
    let value2 = c.gpr[1].wrapping_add(24);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = 8;
    call(c, 0x8000_4364, c.pc + 16)
}

pub(super) fn set_lpf_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31].wrapping_add(4))?;
    let value = field | 0x0008_0000;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = c.gpr[29];
    call(c, 0x801b_1180, c.pc + 20)
}

pub(super) fn sync(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    fields.stage(m, c.gpr[5].wrapping_add(146), 2, field)?;
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(14))?,
    ));
    let field3 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(8))?,
    ));
    let value = field2.wrapping_sub(field3);
    let value2 = ((i64::from(0x2aaa_aaabu32 as i32) * i64::from(value as i32)) >> 32) as u32;
    let value3 = ((value2 as i32) >> 4) as u32;
    let value4 = value3.rotate_left(1) & 1;
    let value5 = value3.wrapping_add(value4);
    let value6 = value5 as i16 as i32 as u32;
    let value7 = value6.wrapping_neg();
    let value8 = value7 & !value6;
    let value9 = value8.rotate_left(1) & 1;
    let value10 = value6.wrapping_add(value9);
    fields.commit(m);
    carry(c, (value2 as i32) < 0 && value2 & 15 != 0);
    compare(c, (value10 as i32).cmp(&0));
    c.gpr[0] = value10;
    c.gpr[4] = value4;
    c.gpr[6] = 0xffff_ffffu32;
    c.gpr[7] = field2;
    c.gpr[8] = value6;
    Some(if c.cr_bit(2) { 0x8026_4298 } else { c.pc + 72 })
}

pub(super) fn sync_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = 1u32.wrapping_mul(96);
    let field = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    let field2 = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    let value2 = field2.wrapping_add(value);
    let value3 = c.gpr[7].wrapping_sub(value2);
    let value4 = c.gpr[8].wrapping_mul(96);
    let value5 = field.wrapping_add(value4);
    compare(c, (value3 as i32).cmp(&0));
    c.gpr[0] = value5;
    c.gpr[4] = value3;
    c.gpr[5] = field;
    c.gpr[6] = 1;
    Some(if !c.cr_bit(0) { 0x8026_42bc } else { c.pc + 36 })
}

pub(super) fn sync_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_mul(96);
    let field = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    let field2 = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    let value2 = field2.wrapping_add(value);
    let value3 = c.gpr[7].wrapping_sub(value2);
    let value4 = c.gpr[8].wrapping_mul(96);
    let value5 = field.wrapping_add(value4);
    compare(c, (value3 as i32).cmp(&0));
    c.gpr[0] = value5;
    c.gpr[4] = value3;
    c.gpr[5] = field;
    Some(if !c.cr_bit(0) { 0x8026_42bc } else { c.pc + 32 })
}

pub(super) fn sync_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_neg();
    let value2 = c.gpr[7].wrapping_sub(c.gpr[0]);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[4] = value;
    Some(if !c.cr_bit(0) { 0x8026_42c8 } else { c.pc + 12 })
}

pub(super) fn sync_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[7].wrapping_sub(c.gpr[0]);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if !c.cr_bit(0) { 0x8026_42c8 } else { c.pc + 8 })
}

pub(super) fn sync_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[0].wrapping_neg();
    compare(c, (value as i32).cmp(&(c.gpr[4] as i32)));
    c.gpr[0] = value;
    Some(if !c.cr_bit(0) { 0x8026_42dc } else { c.pc + 12 })
}

pub(super) fn sync_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, field.wrapping_add(148), 2, c.gpr[8])?;
    fields.commit(m);
    c.gpr[4] = field;
    Some(0x8026_42e4)
}

pub(super) fn sync_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, field.wrapping_add(148), 2, c.gpr[6])?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31])?);
    let field3 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(8))?,
    ));
    let field4 = u16::from_be_bytes(fields.read(m, field2.wrapping_add(148))?) as i16 as i32 as u32;
    let value = field4.wrapping_mul(96);
    let value2 = field3.wrapping_add(value);
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[4] = field3;
    c.gpr[6] = field2;
    Some(if !c.cr_bit(0) { 0x8026_4324 } else { c.pc + 32 })
}

pub(super) fn sync_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31])?;
    let field2 = u32::from(half(m, c.gpr[31].wrapping_add(8))?);
    let field3 = half(m, field.wrapping_add(148))? as i16 as i32 as u32;
    let value = field3.wrapping_mul(96);
    let value2 = field2.wrapping_add(value);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[4] = field2;
    c.gpr[6] = field;
    Some(if !c.cr_bit(0) { 0x8026_4324 } else { c.pc + 24 })
}

pub(super) fn sync_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[0] as i32).cmp(&(0xffffu32 as i32)));
    c.gpr[4] = 0x0001_0000u32;
    c.gpr[5] = 0xffffu32;
    Some(if !c.cr_bit(1) { 0x8026_4358 } else { c.pc + 16 })
}

pub(super) fn sync_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31])?;
    let field2 = half(m, field.wrapping_add(148))? as i16 as i32 as u32;
    compare(c, (field2 as i32).cmp(&0));
    c.gpr[0] = field2;
    c.gpr[4] = field;
    Some(if !c.cr_bit(2) { 0x8026_437c } else { c.pc + 16 })
}

pub(super) fn sync_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = half(m, c.gpr[31].wrapping_add(10))? as i16 as i32 as u32;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8026_437c } else { c.pc + 12 })
}

pub(super) fn sync_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    let field = u32::from(half(m, c.gpr[31].wrapping_add(14))?);
    fields.stage(m, c.gpr[4].wrapping_add(146), 2, field)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(4))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[31])?);
    let value = field2 & 0xffff_fdff;
    let value2 = value | 0x100;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, value2)?;
    let field4 = u32::from(u16::from_be_bytes(
        fields.read(m, field3.wrapping_add(146))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(8), 2, field4)?;
    let field5 = u16::from_be_bytes(fields.read(m, field3.wrapping_add(148))?) as i16 as i32 as u32;
    fields.stage(m, c.gpr[31].wrapping_add(10), 2, field5)?;
    let field6 = u32::from_be_bytes(fields.read(m, field3.wrapping_add(28))?);
    let value3 = field6 | value2;
    fields.stage(m, field3.wrapping_add(28), 4, value3)?;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = value3;
    c.gpr[5] = field3;
    c.gpr[6] = value2;
    call(c, 0x801b_1180, c.pc + 68)
}

pub(super) fn sync_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    let field = word(m, c.gpr[31].wrapping_add(4))?;
    let field2 = word(m, c.gpr[31])?;
    let value = field & 0xffff_fdff;
    let value2 = value | 0x100;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, value2)?;
    let field3 = u32::from(u16::from_be_bytes(
        fields.read(m, field2.wrapping_add(146))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(8), 2, field3)?;
    let field4 = u16::from_be_bytes(fields.read(m, field2.wrapping_add(148))?) as i16 as i32 as u32;
    fields.stage(m, c.gpr[31].wrapping_add(10), 2, field4)?;
    let field5 = u32::from_be_bytes(fields.read(m, field2.wrapping_add(28))?);
    let value3 = field5 | value2;
    fields.stage(m, field2.wrapping_add(28), 4, value3)?;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = value3;
    c.gpr[5] = field2;
    c.gpr[6] = value2;
    call(c, 0x801b_1180, c.pc + 60)
}

pub(super) fn set_voice_mix(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[29])?);
    let value = c.gpr[6].wrapping_add(62);
    fields.stage(m, c.gpr[6].wrapping_add(60), 2, field)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = 0;
    c.gpr[4] = field;
    c.gpr[5] = value;
    Some(if c.cr_bit(2) { 0x8026_4458 } else { c.pc + 24 })
}

pub(super) fn set_voice_mix_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[0] | 1;
    let field = u32::from(half(m, c.gpr[29].wrapping_add(2))?);
    let value2 = c.gpr[29].wrapping_add(4);
    fields.stage(m, c.gpr[5], 2, field)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[4] = value2;
    c.gpr[6] = field;
    Some(if c.cr_bit(2) { 0x8026_4470 } else { c.pc + 24 })
}

pub(super) fn set_voice_mix_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[29].wrapping_add(2))?);
    let value = c.gpr[29].wrapping_add(4);
    fields.stage(m, c.gpr[5], 2, field)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[4] = value;
    c.gpr[6] = field;
    Some(if c.cr_bit(2) { 0x8026_4470 } else { c.pc + 20 })
}

pub(super) fn set_voice_mix_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[4])?);
    fields.stage(m, c.gpr[5].wrapping_add(2), 2, field)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[6] = field;
    Some(if c.cr_bit(2) { 0x8026_4484 } else { c.pc + 16 })
}

pub(super) fn set_voice_mix_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[0] | 2;
    let field = u32::from(half(m, c.gpr[4].wrapping_add(2))?);
    fields.stage(m, c.gpr[5].wrapping_add(4), 2, field)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[6] = field;
    Some(if c.cr_bit(2) { 0x8026_4498 } else { c.pc + 20 })
}

pub(super) fn set_voice_mix_6<
    const OFFSET: u32,
    const OFFSET2: u32,
    const REG: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[4].wrapping_add(OFFSET))?);
    fields.stage(m, c.gpr[5].wrapping_add(OFFSET2), 2, field)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn set_voice_mix_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[30])?;
    fields.stage(m, field.wrapping_add(52), 4, c.gpr[0])?;
    fields.commit(m);
    compare(c, (c.gpr[31] as i32).cmp(&0));
    c.gpr[4] = field;
    Some(if c.cr_bit(2) { 0x8026_464c } else { c.pc + 16 })
}

pub(super) fn set_voice_mix_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[30])?;
    let field2 = word(m, field.wrapping_add(28))?;
    let value = field2 | 18;
    fields.stage(m, field.wrapping_add(28), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[4] = field;
    Some(0x8026_4658)
}

pub(super) fn set_voice_mix_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[30].wrapping_add(4))?;
    let value = field | 18;
    fields.stage(m, c.gpr[30].wrapping_add(4), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn get_instance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<10>::new();
    fields.stage(m, 0x803f_c91cu32, 4, 0u32)?;
    fields.stage(m, 0x803f_c920u32, 4, 0x803f_c920u32)?;
    fields.stage(m, 0x803f_c924u32, 4, 0x803f_c920u32)?;
    fields.stage(m, 0x803f_c928u32, 4, 0u32)?;
    fields.stage(m, 0x803f_c92cu32, 4, 0x803f_c92cu32)?;
    fields.stage(m, 0x803f_c930u32, 4, 0x803f_c92cu32)?;
    fields.stage(m, 0x803f_c934u32, 4, 0u32)?;
    fields.stage(m, 0x803f_c938u32, 4, 0x803f_c938u32)?;
    fields.stage(m, 0x803f_c93cu32, 4, 0x803f_c938u32)?;
    fields.stage(m, 0x803f_c940u32, 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x803f_c91cu32;
    c.gpr[4] = 0x8026_4b70u32;
    c.gpr[5] = 0x803f_c910u32;
    c.gpr[6] = 0x803f_c938u32;
    c.gpr[7] = 0x803f_c92cu32;
    c.gpr[8] = 0x803f_c920u32;
    call(c, 0x802d_c780, c.pc + 84)
}

pub(super) fn get_instance_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4990), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_c91cu32;
    Some(c.lr & !3)
}

pub(super) fn get_instance_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_c91cu32;
    Some(c.lr & !3)
}

pub(super) fn get_required_mem_size(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_add(16);
    let value2 = value.wrapping_mul(72);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    Some(c.lr & !3)
}

pub(super) fn setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(36))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8026_4cac } else { c.pc + 44 })
}

pub(super) fn setup_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = ((u64::from(0x38e3_8e39u32) * u64::from(c.gpr[5])) >> 32) as u32;
    let value2 = value.rotate_left(28) & 0x0fff_ffff;
    fields.stage(m, c.gpr[3].wrapping_add(40), 4, value2)?;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[6] = 0x38e4_0000u32;
    c.gpr[29] = 0;
    c.gpr[30] = c.gpr[4];
    Some(if c.cr_bit(2) { 0x8026_4ca4 } else { c.pc + 32 })
}

pub(super) fn setup_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[28].wrapping_add(36), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(16))?);
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn free_ax_voice(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x8026_4fd0 } else { c.pc + 16 })
}

pub(super) fn free_ax_voice_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29])?;
    c.gpr[3] = field;
    call(c, 0x801a_0300, c.pc + 8)
}

pub(super) fn free_ax_voice_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 0xffff_ffffu32;
    call(c, 0x8026_1db0, c.pc + 12)
}

pub(super) fn get_fx_send<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[4].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[3].wrapping_add(value);
    let sample = single(word(m, value2.wrapping_add(OFFSET))?);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn get_remote_out_volume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(64))?);
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(160), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(160);
    fields.stage(m, value.wrapping_add(164), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(156), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(152), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(148), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(36))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[12] = field2;
    c.gpr[29] = c.gpr[3];
    call(c, c.ctr & !3, c.pc + 44)
}

pub(super) fn update_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[29].wrapping_add(133))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[30] = 0;
    Some(if !c.cr_bit(2) { 0x8026_68d4 } else { c.pc + 16 })
}

pub(super) fn get_instance_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, 0x803f_c958u32, 4, 0u32)?;
    fields.stage(m, 0x803f_c95cu32, 4, 0u32)?;
    fields.stage(m, 0x803f_c960u32, 4, 0x803f_c960u32)?;
    fields.stage(m, 0x803f_c964u32, 4, 0x803f_c960u32)?;
    fields.stage(m, 0x803f_c968u32, 1, 0u32)?;
    fields.stage(m, 0x803f_c96cu32, 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x803f_c958u32;
    c.gpr[4] = 0x8026_7cc0u32;
    c.gpr[5] = 0x803f_c948u32;
    c.gpr[6] = 0x8040_0000u32;
    c.gpr[7] = 0x803f_c960u32;
    call(c, 0x802d_c780, c.pc + 60)
}

pub(super) fn get_instance_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4978), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_c958u32;
    Some(c.lr & !3)
}

pub(super) fn get_instance_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_c958u32;
    Some(c.lr & !3)
}

pub(super) fn get_required_mem_size_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_add(1);
    let value2 = value.wrapping_mul(224);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    Some(c.lr & !3)
}

pub(super) fn setup_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = 224;
    call(c, 0x8026_d860, c.pc + 20)
}

pub(super) fn setup_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[28].wrapping_add(20), 4, c.gpr[3])?;
    fields.stage(m, c.gpr[28].wrapping_add(24), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[28].wrapping_add(28), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[28].wrapping_add(16), 1, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, c.pc + 28)
}

pub(super) fn update_all_channel(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    let value2 = c.gpr[3].wrapping_add(8);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = value2;
    c.gpr[31] = field;
    Some(0x8026_7e04)
}

pub(super) fn update_all_channel_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31])?;
    let value = c.gpr[31].wrapping_sub(216);
    c.gpr[3] = value;
    c.gpr[4] = 1;
    c.gpr[31] = field;
    call(c, 0x8026_7f40, c.pc + 20)
}

pub(super) fn update_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<36>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(240), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(240);
    fields.stage(m, value.wrapping_add(244), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(224))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(208))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(192))?;
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(176))?;
    SavedFloat(c.fpr[27]).stage(&mut fields, m, value.wrapping_add(160))?;
    SavedFloat(c.fpr[26]).stage(&mut fields, m, value.wrapping_add(144))?;
    SavedFloat(c.fpr[25]).stage(&mut fields, m, value.wrapping_add(128))?;
    SavedFloat(c.fpr[24]).stage(&mut fields, m, value.wrapping_add(112))?;
    SavedFloat(c.fpr[23]).stage(&mut fields, m, value.wrapping_add(96))?;
    SavedFloat(c.fpr[22]).stage(&mut fields, m, value.wrapping_add(80))?;
    fields.stage(m, value.wrapping_add(76), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(72), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(68), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(54))?,
    ));
    fields.stage(m, value.wrapping_add(40), 4, 0x4330_0000u32)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[5] = 0x4330_0000u32;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(c.pc + 128)
}

pub(super) fn update_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<35>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_add(224), 8, c.fpr[31][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(232),
        4,
        fp::double_to_single(c.fpr[31][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(236),
        4,
        fp::double_to_single(c.fpr[31][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(208), 8, c.fpr[30][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(216),
        4,
        fp::double_to_single(c.fpr[30][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(220),
        4,
        fp::double_to_single(c.fpr[30][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(192), 8, c.fpr[29][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(200),
        4,
        fp::double_to_single(c.fpr[29][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(204),
        4,
        fp::double_to_single(c.fpr[29][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(176), 8, c.fpr[28][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(184),
        4,
        fp::double_to_single(c.fpr[28][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(188),
        4,
        fp::double_to_single(c.fpr[28][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(160), 8, c.fpr[27][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(168),
        4,
        fp::double_to_single(c.fpr[27][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(172),
        4,
        fp::double_to_single(c.fpr[27][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(144), 8, c.fpr[26][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(152),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(156),
        4,
        fp::double_to_single(c.fpr[26][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(128), 8, c.fpr[25][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(136),
        4,
        fp::double_to_single(c.fpr[25][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(140),
        4,
        fp::double_to_single(c.fpr[25][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(112), 8, c.fpr[24][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(120),
        4,
        fp::double_to_single(c.fpr[24][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(124),
        4,
        fp::double_to_single(c.fpr[24][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(96), 8, c.fpr[23][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(104),
        4,
        fp::double_to_single(c.fpr[23][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(108),
        4,
        fp::double_to_single(c.fpr[23][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(80), 8, c.fpr[22][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(88),
        4,
        fp::double_to_single(c.fpr[22][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(92),
        4,
        fp::double_to_single(c.fpr[22][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(76), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[1].wrapping_add(72), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[1].wrapping_add(68), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(54))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(40), 4, c.gpr[5])?;
    fields.stage(m, c.gpr[1].wrapping_add(48), 4, c.gpr[5])?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if c.cr_bit(2) { 0x8026_85b0 } else { c.pc + 120 })
}

pub(super) fn update_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[1].wrapping_add(48), 4, c.gpr[5])?;
    fields.commit(m);
    Some(if c.cr_bit(2) { 0x8026_85b0 } else { c.pc + 8 })
}

pub(super) fn update_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = u32::from(half(m, c.gpr[30].wrapping_add(164))?);
    let field2 = u32::from(half(m, c.gpr[30].wrapping_add(162))?);
    compare(c, field.cmp(&field2));
    c.gpr[0] = field2;
    c.gpr[3] = field;
    c.fpr[31][0] = c.fpr[1][0];
    Some(if !c.cr_bit(0) { 0x8026_7ffc } else { c.pc + 20 })
}

pub(super) fn update_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4814))?);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(144))?);
    let sample3 = single(word(m, c.gpr[30].wrapping_add(64))?);
    let sample4 = fmuls(sample, sample2);
    let field = u32::from(half(m, c.gpr[30].wrapping_add(162))?);
    let field2 = u32::from(half(m, c.gpr[30].wrapping_add(164))?);
    let sample5 = fmuls(sample4, sample3);
    compare(c, field2.cmp(&field));
    c.gpr[3] = field2;
    c.gpr[4] = field;
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[30] = [sample5; 2];
    Some(if c.cr_bit(0) { 0x8026_8028 } else { c.pc + 36 })
}

pub(super) fn update_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_add(44), 4, c.gpr[0])?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4800))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(40))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4810))?,
    ));
    let sample4 = fsubs(sample2, sample);
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4814))?,
    ));
    let sample6 = ratio(sample4, sample3);
    let sample7 = fmuls(c.fpr[30][0], sample6);
    fields.commit(m);
    c.gpr[3] = c.gpr[30];
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2][0] = sample;
    c.fpr[29] = [sample5; 2];
    c.fpr[30] = [sample7; 2];
    call(c, 0x8026_9710, c.pc + 40)
}

pub(super) fn update_9<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(52))?;
    let sample = fmuls(c.fpr[REG][0], c.fpr[1][0]);
    compare(c, field.cmp(&1u32));
    c.gpr[0] = field;
    c.fpr[REG] = [sample; 2];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn update_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30])?;
    compare(c, (field as i32).cmp(&4i32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8026_82ac } else { c.pc + 12 })
}

pub(super) fn update_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4818))?);
    float_order(c, sample, c.fpr[29][0]);
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(2) { 0x8026_82ac } else { c.pc + 12 })
}

pub(super) fn update_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = word(m, c.gpr[30].wrapping_add(192))?;
    fields.stage(m, c.gpr[30].wrapping_add(208), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(53), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(54), 1, 0u32)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = 0;
    c.gpr[12] = field;
    Some(if c.cr_bit(2) { 0x8026_80fc } else { c.pc + 28 })
}

pub(super) fn update_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[30].wrapping_add(55), 1, 0u32)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4978))?,
    ));
    let value = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[7] = 0;
    Some(if !c.cr_bit(2) { 0x8026_817c } else { c.pc + 20 })
}

pub(super) fn update_14(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(216);
    c.gpr[3] = 0x803f_c95cu32;
    c.gpr[4] = value;
    c.gpr[31] = 0x803f_c958u32;
    call(c, 0x8022_9190, c.pc + 20)
}

pub(super) fn update_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[30][0], c.fpr[29][0]);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4818))?);
    float_order(c, sample2, sample);
    c.fpr[0] = [sample; 2];
    c.fpr[1] = [sample2; 2];
    Some(if !c.cr_bit(2) { 0x8026_82ac } else { c.pc + 16 })
}

pub(super) fn update_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let field = word(m, c.gpr[30].wrapping_add(172))?;
    let field2 = word(m, c.gpr[30].wrapping_add(168))?;
    let sample = double(m, c.gpr[2].wrapping_sub(0x47f8))?;
    let value = field2.wrapping_sub(field);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4818))?);
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(52), 4, value2)?;
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4818))?,
    ));
    let sample4 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(48))?,
    ));
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(132))?,
    ));
    let sample6 = fsubs(sample4, sample);
    let sample7 = fadds(sample2, sample6);
    fields.commit(m);
    float_order(c, sample3, sample5);
    c.gpr[0] = value2;
    c.gpr[3] = field;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample3; 2];
    c.fpr[2] = [sample5; 2];
    c.fpr[3][0] = sample;
    c.fpr[4] = [sample7; 2];
    Some(if !c.cr_bit(2) { 0x8026_82e8 } else { c.pc + 56 })
}

pub(super) fn update_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(136))?;
    let field2 = word(m, c.gpr[30].wrapping_add(140))?;
    compare(c, (field as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field;
    c.gpr[4] = field2;
    Some(if c.cr_bit(0) { 0x8026_82fc } else { c.pc + 16 })
}

pub(super) fn update_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let value = c.gpr[4].wrapping_sub(c.gpr[0]);
    let value2 = c.gpr[4] ^ 0x8000_0000;
    let value3 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(44), 4, value3)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(40))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(52), 4, value2)?;
    let sample2 = fsubs(sample, c.fpr[3][0]);
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(48))?,
    ));
    let sample4 = fmuls(c.fpr[2][0], sample2);
    let sample5 = fsubs(sample3, c.fpr[3][0]);
    let sample6 = ratio(sample4, sample5);
    let sample7 = fadds(c.fpr[4][0], sample6);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(128))?,
    ));
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(52))?,
    ));
    let sample9 = fadds(sample7, sample8);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[3] = value3;
    c.fpr[0] = [sample8; 2];
    c.fpr[1] = [sample6; 2];
    c.fpr[4] = [sample9; 2];
    Some(if !c.cr_bit(2) { 0x8026_8344 } else { c.pc + 68 })
}

pub(super) fn update_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fadds(c.fpr[4][0], c.fpr[1][0]);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(128))?);
    let field = byte(m, c.gpr[30].wrapping_add(52))?;
    let sample3 = fadds(sample, sample2);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.fpr[0] = [sample2; 2];
    c.fpr[4] = [sample3; 2];
    Some(if !c.cr_bit(2) { 0x8026_8344 } else { c.pc + 24 })
}

pub(super) fn update_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = fadds(c.fpr[4][0], c.fpr[31][0]);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4808))?);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4814))?);
    let sample4 = fmuls(sample2, sample);
    let sample5 = single(word(m, c.gpr[30].wrapping_add(156))?);
    let sample6 = single(word(m, c.gpr[30].wrapping_add(68))?);
    let sample7 = fmuls(sample3, sample5);
    let sample8 = f64::from_bits(fp::to_int_bits(sample4, 1));
    fields.stage(m, c.gpr[1].wrapping_add(56), 8, sample8.to_bits())?;
    let sample9 = fmuls(sample7, sample6);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(60))?);
    fields.commit(m);
    c.gpr[3] = field;
    c.fpr[0][0] = sample8;
    c.fpr[0][1] = sample4;
    c.fpr[1] = [sample6; 2];
    c.fpr[2] = [sample5; 2];
    c.fpr[4] = [sample; 2];
    c.fpr[23] = [sample9; 2];
    call(c, 0x8028_35b0, c.pc + 48)
}

pub(super) fn update_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4818))?);
    let sample2 = fmuls(c.fpr[1][0], c.fpr[23][0]);
    let sample3 = single(word(m, c.gpr[30].wrapping_add(148))?);
    let field = byte(m, c.gpr[30].wrapping_add(52))?;
    let sample4 = fadds(sample, sample3);
    let sample5 = single(word(m, c.gpr[30].wrapping_add(72))?);
    let sample6 = fadds(sample4, sample5);
    compare(c, field.cmp(&2u32));
    c.gpr[0] = field;
    c.fpr[0] = [sample5; 2];
    c.fpr[27] = [sample6; 2];
    c.fpr[28] = [sample2; 2];
    Some(if !c.cr_bit(2) { 0x8026_8398 } else { c.pc + 36 })
}

pub(super) fn update_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4818))?);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(152))?);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4814))?);
    let sample4 = single(word(m, c.gpr[30].wrapping_add(100))?);
    let sample5 = fadds(sample, sample2);
    let sample6 = single(word(m, c.gpr[30].wrapping_add(108))?);
    let sample7 = fadds(sample, sample4);
    let sample8 = single(word(m, c.gpr[30].wrapping_add(104))?);
    let sample9 = fadds(sample, sample6);
    let sample10 = single(word(m, c.gpr[30].wrapping_add(76))?);
    let sample11 = fadds(sample, sample8);
    let sample12 = single(word(m, c.gpr[30].wrapping_add(112))?);
    let sample13 = fmuls(sample3, sample12);
    let sample14 = single(word(m, c.gpr[30].wrapping_add(120))?);
    let sample15 = fadds(sample5, sample10);
    let sample16 = single(word(m, c.gpr[30].wrapping_add(116))?);
    let sample17 = single(word(m, c.gpr[30].wrapping_add(124))?);
    let sample18 = fmuls(sample3, sample14);
    let sample19 = fmuls(sample3, sample16);
    let sample20 = single(word(m, c.gpr[30].wrapping_add(80))?);
    let sample21 = fmuls(sample3, sample17);
    let sample22 = single(word(m, c.gpr[30].wrapping_add(92))?);
    let sample23 = single(word(m, c.gpr[2].wrapping_sub(0x4818))?);
    let sample24 = single(word(m, c.gpr[30].wrapping_add(96))?);
    let sample25 = fadds(sample3, sample20);
    let sample26 = fmuls(sample3, sample22);
    let field = byte(m, c.gpr[30].wrapping_add(60))?;
    let sample27 = fadds(sample23, sample24);
    compare(c, (c.gpr[31] as i32).cmp(&0));
    c.gpr[31] = field;
    c.fpr[0] = [sample21; 2];
    c.fpr[1] = [sample18; 2];
    c.fpr[2] = [sample19; 2];
    c.fpr[3] = [sample13; 2];
    c.fpr[4] = [sample24; 2];
    c.fpr[5] = [sample9; 2];
    c.fpr[6] = [sample11; 2];
    c.fpr[7] = [sample7; 2];
    c.fpr[8] = [sample22; 2];
    c.fpr[9] = [sample20; 2];
    c.fpr[24] = [sample27; 2];
    c.fpr[25] = [sample26; 2];
    c.fpr[26] = [sample25; 2];
    c.fpr[31] = [sample15; 2];
    Some(c.pc + 128)
}

pub(super) fn update_23(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(24),
        4,
        fp::double_to_single(c.fpr[7][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(28),
        4,
        fp::double_to_single(c.fpr[6][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(32),
        4,
        fp::double_to_single(c.fpr[5][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(8),
        4,
        fp::double_to_single(c.fpr[3][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(12),
        4,
        fp::double_to_single(c.fpr[2][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(16),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(20),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.commit(m);
    Some(if c.cr_bit(2) { 0x8026_8478 } else { c.pc + 32 })
}

pub(super) fn update_24(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(28);
    c.gpr[3] = value;
    c.gpr[4] = 3;
    call(c, 0x8026_dba0, c.pc + 12)
}

pub(super) fn update_25(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4814))?);
    c.gpr[3] = c.gpr[30];
    c.fpr[22] = [sample; 2];
    c.fpr[23][0] = c.fpr[1][0];
    call(c, 0x8026_9710, c.pc + 16)
}

pub(super) fn update_26<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(208))?;
    let field2 = word(m, c.gpr[30].wrapping_add(OFFSET))?;
    c.gpr[3] = field;
    c.gpr[4] = field2;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn update_27<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let field = word(m, c.gpr[30].wrapping_add(208))?;
    c.gpr[3] = field;
    c.fpr[1][0] = c.fpr[REG][0];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn update_28(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = word(m, c.gpr[30].wrapping_add(208))?;
    c.gpr[3] = field;
    c.fpr[1][0] = c.fpr[22][0];
    c.fpr[2][0] = c.fpr[29][0];
    call(c, 0x8028_14d0, c.pc + 16)
}

pub(super) fn update_29(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = word(m, c.gpr[30].wrapping_add(208))?;
    let field2 = byte(m, c.gpr[30].wrapping_add(59))?;
    let sample = single(word(m, c.gpr[30].wrapping_add(84))?);
    c.gpr[3] = field;
    c.gpr[4] = field2;
    c.fpr[1] = [sample; 2];
    call(c, 0x8028_1610, c.pc + 16)
}

pub(super) fn update_30(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[30].wrapping_add(84))?);
    c.fpr[1] = [sample; 2];
    call(c, 0x8028_1610, c.pc + 8)
}

pub(super) fn update_31<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let value = c.gpr[1].wrapping_add(OFFSET);
    let field = word(m, c.gpr[30].wrapping_add(208))?;
    let sample = single(word(m, value)?);
    c.gpr[3] = field;
    c.gpr[4] = 0;
    c.gpr[29] = 0;
    c.gpr[31] = value;
    c.fpr[1] = [sample; 2];
    call(c, TARGET, c.pc + 24)
}

pub(super) fn update_32<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = word(m, c.gpr[30].wrapping_add(208))?;
    let sample = single(word(m, c.gpr[31])?);
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[29];
    c.fpr[1] = [sample; 2];
    call(c, TARGET, c.pc + 16)
}

pub(super) fn update_33(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[31])?);
    c.fpr[1] = [sample; 2];
    call(c, 0x8028_1790, c.pc + 8)
}

pub(super) fn update_34(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let field = word(m, c.gpr[1].wrapping_add(244))?;
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(224))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(208))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(192))?;
    let restored28 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(176))?;
    let restored27 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(160))?;
    let restored26 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(144))?;
    let restored25 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(128))?;
    let restored24 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(112))?;
    let restored23 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(96))?;
    let restored22 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(80))?;
    let field2 = word(m, c.gpr[1].wrapping_add(76))?;
    let field3 = word(m, c.gpr[1].wrapping_add(72))?;
    let field4 = word(m, c.gpr[1].wrapping_add(68))?;
    let value = c.gpr[1].wrapping_add(240);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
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
    Some(c.lr & !3)
}

pub(super) fn note_off(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31], 4, 4u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(53), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn update_sweep(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[3].wrapping_add(136))?;
    let field2 = word(m, c.gpr[3].wrapping_add(140))?;
    let value = field.wrapping_add(c.gpr[4]);
    fields.stage(m, c.gpr[3].wrapping_add(136), 4, value)?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&(field2 as i32)));
    c.gpr[0] = value;
    c.gpr[5] = field2;
    Some(if !c.cr_bit(1) { c.lr & !3 } else { c.pc + 24 })
}

pub(super) fn update_sweep_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(136), 4, c.gpr[5])?;
    fields.commit(m);
    Some(c.lr & !3)
}

pub(super) fn set_biquad_filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    fields.stage(m, c.gpr[3].wrapping_add(59), 1, c.gpr[4])?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(84),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.commit(m);
    Some(c.lr & !3)
}

pub(super) fn voice_callback_func(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[5];
    Some(if c.cr_bit(2) { 0x8026_894c } else { c.pc + 32 })
}

pub(super) fn voice_callback_func_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[30].wrapping_add(208), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(53), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(54), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(55), 1, 0u32)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4978))?,
    ));
    let value = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[7] = 0;
    Some(if !c.cr_bit(2) { 0x8026_8a10 } else { c.pc + 32 })
}

pub(super) fn free_channel(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(192), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(196), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn get_instance_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    call(c, 0x801b_1140, c.pc + 24)
}

pub(super) fn get_instance_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[13].wrapping_sub(0x4970))?;
    let value = field as i8 as i32 as u32;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[31] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8026_8cc0 } else { c.pc + 16 })
}

pub(super) fn get_instance_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, 0x803f_c984u32, 4, 0u32)?;
    fields.stage(m, 0x803f_c988u32, 4, 0x803f_c988u32)?;
    fields.stage(m, 0x803f_c98cu32, 4, 0x803f_c988u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x803f_c984u32;
    c.gpr[4] = 0x8026_8cf0u32;
    c.gpr[5] = 0x803f_c978u32;
    c.gpr[6] = 0x803f_c988u32;
    call(c, 0x802d_c780, c.pc + 48)
}

pub(super) fn get_instance_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4970), 1, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[31];
    c.gpr[30] = 0x803f_c984u32;
    call(c, 0x801b_1180, c.pc + 24)
}

pub(super) fn get_instance_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[30] = 0x803f_c984u32;
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn register_dispose_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let value2 = c.gpr[3].wrapping_add(4);
    let value3 = value.wrapping_add(8);
    fields.stage(m, value.wrapping_add(8), 4, value2)?;
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[1] = value;
    c.gpr[5] = c.gpr[4];
    c.gpr[4] = value3;
    call(c, 0x8022_9160, c.pc + 32)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[31].wrapping_add(0x108);
    fields.stage(m, c.gpr[31], 4, 0x8034_ead0u32)?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = 0x8034_ead0u32;
    call(c, 0x8027_5d40, c.pc + 20)
}

pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[1].wrapping_add(39);
    let value2 = value & 0xffff_ffe0;
    fields.stage(m, c.gpr[29].wrapping_add(0x188), 1, 1u32)?;
    let value3 = c.gpr[29].wrapping_add(0x14c);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value3;
    c.gpr[4] = value2;
    c.gpr[5] = 64;
    c.gpr[6] = 0;
    c.gpr[7] = 2;
    c.gpr[31] = value2;
    call(c, 0x801c_ab20, c.pc + 40)
}

pub(super) fn open_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sum = c.gpr[3].overflowing_add(0xffff_ffff);
    let value = sum.0.wrapping_add(1);
    let value2 = c.gpr[30].wrapping_add(sum.0);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.ctr = value;
    c.gpr[0] = value;
    c.gpr[3] = value2;
    c.gpr[31] = sum.0;
    Some(if c.cr_bit(0) { 0x8026_91fc } else { c.pc + 20 })
}

pub(super) fn open_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3])?;
    let value = field as i8 as i32 as u32;
    compare(c, (value as i32).cmp(&47i32));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8026_91b8 } else { c.pc + 16 })
}

pub(super) fn open_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[0] as i32).cmp(&92i32));
    Some(if !c.cr_bit(2) { 0x8026_91f0 } else { c.pc + 8 })
}

pub(super) fn open_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[31] as i32).cmp(&(0x100u32 as i32)));
    Some(if c.cr_bit(0) { 0x8026_91c8 } else { c.pc + 8 })
}

pub(super) fn open_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(112);
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    call(c, 0x802e_19f8, c.pc + 16)
}

pub(super) fn open_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[1].wrapping_add(112);
    fields.stage(m, value.wrapping_add(c.gpr[31]), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = value;
    call(c, 0x8027_5cc0, c.pc + 20)
}

pub(super) fn open_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_sub(1);
    let value2 = c.gpr[3].wrapping_sub(1);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[3] = value2;
    c.gpr[31] = value;
    Some(if c.ctr != 0 { 0x8026_91a0 } else { c.pc + 12 })
}

pub(super) fn window_stream_init_from_open_file(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(0x188))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[8] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[6];
    c.gpr[31] = c.gpr[7];
    Some(if !c.cr_bit(2) { 0x8026_92ac } else { c.pc + 52 })
}

pub(super) fn window_stream_init_from_open_file_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[5].cmp(&120u32));
    Some(if !c.cr_bit(0) { 0x8026_92bc } else { c.pc + 8 })
}

pub(super) fn window_stream_init_from_open_file_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[8].wrapping_add(0x14c);
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = value;
    c.gpr[5] = 0;
    call(c, 0x8022_a620, c.pc + 16)
}

pub(super) fn window_stream_init_from_open_file_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[29].wrapping_add(112), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[29], 4, 0x8034_ea68u32)?;
    fields.stage(m, c.gpr[29].wrapping_add(116), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = 0;
    call(c, 0x8022_a440, c.pc + 36)
}

pub(super) fn window_stream_read_clamped(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(24))?;
    let field2 = word(m, c.gpr[3].wrapping_add(112))?;
    let field3 = word(m, c.gpr[3].wrapping_add(116))?;
    let value = field.wrapping_add(c.gpr[5]);
    let value2 = field2.wrapping_add(field3);
    compare(c, value.cmp(&value2));
    c.gpr[0] = value;
    c.gpr[6] = value2;
    c.gpr[7] = field2;
    c.gpr[8] = field;
    Some(if !c.cr_bit(1) { 0x8026_9538 } else { c.pc + 28 })
}

pub(super) fn window_stream_seek_clamped(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(112))?;
    let value = c.gpr[4].wrapping_add(field);
    c.gpr[0] = field;
    c.gpr[4] = value;
    Some(0x8026_958c)
}

pub(super) fn window_stream_seek_clamped_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(116))?;
    let value = c.gpr[5].wrapping_add(field);
    compare(c, (c.gpr[4] as i32).cmp(&(value as i32)));
    c.gpr[0] = value;
    Some(if !c.cr_bit(1) { 0x8026_95b4 } else { c.pc + 16 })
}

pub(super) fn get_unk_74(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(116))?;
    c.gpr[3] = field;
    Some(c.lr & !3)
}

pub(super) fn get_value(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x47e4))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(16))?);
    float_order(c, sample, sample2);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 16 })
}

pub(super) fn get_value_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(4))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x47e8))?);
    let sample3 = ratio(sample, sample2);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample3; 2];
    Some(c.lr & !3)
}

pub(super) fn update_35(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    Some(if c.cr_bit(2) { 0x8026_976c } else { c.pc + 16 })
}

pub(super) fn update_36(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x47e0))?);
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.ctr = c.gpr[4];
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(1) { 0x8026_9894 } else { c.pc + 16 })
}

pub(super) fn update_37(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(4))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(16))?);
    let sample3 = fmuls(sample, sample2);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.commit(m);
    float_order(c, sample3, c.fpr[0][0]);
    c.fpr[1] = [sample3; 2];
    c.fpr[2] = [sample; 2];
    Some(if !c.cr_bit(1) { 0x8026_97b4 } else { c.pc + 28 })
}

pub(super) fn update_38(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(4))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(16))?);
    let sample3 = fmuls(sample, sample2);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.commit(m);
    float_order(c, sample3, c.fpr[0][0]);
    c.fpr[1] = [sample3; 2];
    c.fpr[2] = [sample; 2];
    Some(if !c.cr_bit(1) { 0x8026_97b4 } else { c.pc + 24 })
}

pub(super) fn update_39(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    available(c)?;
    let value = c.gpr[4] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(20))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, 0x4330_0000u32)?;
    let value2 = field.rotate_left(1) & 0xffff_fffe;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x47d8))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let field2 = u16::from_be_bytes(fields.read(m, 0x802f_a460u32.wrapping_add(value2))?) as i16
        as i32 as u32;
    let sample3 = fsubs(sample2, sample);
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(8))?,
    ));
    let value3 = field2 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value3)?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let sample6 = fmuls(sample4, sample3);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, 0x4330_0000u32)?;
    let sample7 = fsubs(sample5, sample6);
    let sample8 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample9 = fsubs(sample8, sample);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    fields.commit(m);
    float_order(c, sample7, sample9);
    c.gpr[0] = value3;
    c.gpr[4] = 0x802f_a460u32;
    c.gpr[5] = 0x4330_0000u32;
    c.gpr[6] = field;
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample9; 2];
    c.fpr[2][0] = sample8;
    c.fpr[2][1] = sample3;
    c.fpr[3][0] = sample;
    Some(if !c.cr_bit(0) { 0x8026_9894 } else { c.pc + 96 })
}

pub(super) fn update_40(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let value = c.gpr[4] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x47d8))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, 0x4330_0000u32)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(12))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let sample5 = fsubs(sample3, sample);
    let sample6 = fmuls(sample2, sample5);
    let sample7 = fsubs(sample4, sample6);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let value2 = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.gpr[0] = 0x4330_0000u32;
    c.gpr[1] = value2;
    c.gpr[4] = value;
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample6; 2];
    c.fpr[2] = [sample5; 2];
    c.fpr[3][0] = sample;
    Some(c.lr & !3)
}

pub(super) fn update_41(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = double(m, c.gpr[2].wrapping_sub(0x47d8))?;
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, c.gpr[0])?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(12))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let sample5 = fsubs(sample3, sample);
    let sample6 = fmuls(sample2, sample5);
    let sample7 = fsubs(sample4, sample6);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.gpr[1] = value;
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample6; 2];
    c.fpr[2] = [sample5; 2];
    c.fpr[3][0] = sample;
    Some(c.lr & !3)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let value = c.gpr[3].wrapping_add(8);
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, value)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = value;
    Some(c.lr & !3)
}

pub(super) mod table;
