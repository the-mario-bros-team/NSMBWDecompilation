//! Checked E1 sequence handlers.
use super::*;

pub(super) fn update_tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(212))?);
    let value = c.gpr[4].wrapping_add(1);
    fields.stage(m, c.gpr[31].wrapping_add(0x160), 4, value)?;
    let value2 = c.gpr[0] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value2)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample3 = fsubs(sample2, c.fpr[28][0]);
    let sample4 = fmuls(sample, sample3);
    let sample5 = ratio(sample4, c.fpr[29][0]);
    fields.commit(m);
    float_order(c, c.fpr[30][0], sample5);
    c.gpr[0] = value2;
    c.gpr[3] = value;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    Some(if c.cr_bit(2) { 0x8027_204c } else { c.pc + 44 })
}

pub(super) fn update_tick_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = ratio(c.fpr[31][0], c.fpr[1][0]);
    float_order(c, sample, c.fpr[27][0]);
    c.fpr[2] = [sample; 2];
    Some(if c.cr_bit(0) { 0x8027_1ee0 } else { c.pc + 12 })
}

pub(super) fn update_tick_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    float_order(c, c.fpr[2][0], c.fpr[27][0]);
    Some(if c.cr_bit(0) { 0x8027_1ee0 } else { c.pc + 8 })
}

pub(super) fn update_tick_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    paired(c, true, false)?;
    let sample = fsubs(c.fpr[2][0], c.fpr[27][0]);
    let sample2 = fmuls(sample, c.fpr[1][0]);
    fields.stage(
        m,
        c.gpr[31].wrapping_add(216),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(116))?);
    let restored31 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(96))?;
    let restored30 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(80))?;
    let restored29 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(64))?;
    let restored28 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(48))?;
    let restored27 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(32))?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(16))?);
    let value = c.gpr[1].wrapping_add(112);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    c.fpr[0] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    c.fpr[27] = restored27.0;
    c.fpr[28] = restored28.0;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    Some(c.lr & !3)
}

pub(super) fn update_channel_length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_sub(1);
    fields.stage(m, c.gpr[31].wrapping_add(176), 4, value)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(176))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_3258 } else { c.pc + 20 })
}

pub(super) fn parse_next_tick<const OFFSET: u32, const OFFSET2: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = half(m, c.gpr[30].wrapping_add(OFFSET))? as i16 as i32 as u32;
    let field2 = half(m, c.gpr[30].wrapping_add(OFFSET2))? as i16 as i32 as u32;
    compare(c, (field as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field2;
    c.gpr[3] = field;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn parse_next_tick_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let sum = c.gpr[3].overflowing_add(0xffff_ffff);
    fields.stage(m, c.gpr[30].wrapping_add(68), 4, sum.0)?;
    fields.commit(m);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.gpr[0] = sum.0;
    Some(if !c.cr_bit(1) { 0x8027_33a8 } else { c.pc + 12 })
}

pub(super) fn update_channel_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<35>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(240), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(240);
    fields.stage(m, value.wrapping_add(244), 4, c.lr)?;
    let value2 = value.wrapping_add(64);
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
    SavedFloat(c.fpr[21]).stage(&mut fields, m, value.wrapping_add(64))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, 0x802d_cd70, c.pc + 108)
}

pub(super) fn update_channel_param_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<33>::new();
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
    fields.stage(m, c.gpr[1].wrapping_add(64), 8, c.fpr[21][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(72),
        4,
        fp::double_to_single(c.fpr[21][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(76),
        4,
        fp::double_to_single(c.fpr[21][1].to_bits()),
    )?;
    fields.commit(m);
    call(c, 0x802d_cd70, c.pc + 92)
}

pub(super) fn update_channel_param_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_add(24), 4, 0x4330_0000u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(32), 4, 0x4330_0000u32)?;
    fields.commit(m);
    c.gpr[0] = 0x4330_0000u32;
    c.gpr[30] = c.gpr[3];
    call(c, 0x8027_b5f0, c.pc + 20)
}

pub(super) fn update_channel_param_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = half(m, c.gpr[30].wrapping_add(114))? as i16 as i32 as u32;
    let field2 = half(m, c.gpr[30].wrapping_add(116))? as i16 as i32 as u32;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4678))?);
    compare(c, (field2 as i32).cmp(&(field as i32)));
    c.gpr[3] = field2;
    c.gpr[4] = field;
    c.fpr[29] = [sample; 2];
    Some(if c.cr_bit(0) { 0x8027_363c } else { c.pc + 20 })
}

pub(super) fn update_channel_param_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, c.gpr[0])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(136))?,
    ));
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4658))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(196))?);
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, field)?;
    let sample3 = fsubs(sample2, sample);
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, field2.wrapping_add(232))?));
    let sample4 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4670))?,
    ));
    let sample6 = fsubs(sample4, sample);
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, field3)?;
    let sample7 = ratio(sample3, sample5);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(8))?,
    ));
    let sample9 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    let sample10 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_add(4))?));
    let field4 =
        u16::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(132))?) as i16 as i32 as u32;
    let field5 =
        u16::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(134))?) as i16 as i32 as u32;
    let sample11 = fsubs(sample9, sample);
    let sample12 = ratio(sample6, sample5);
    let sample13 = fmuls(sample7, sample7);
    let sample14 = ratio(sample11, sample5);
    let sample15 = fmuls(c.fpr[29][0], sample13);
    let sample16 = fmuls(sample12, sample12);
    let sample17 = fmuls(sample14, sample14);
    let sample18 = fmuls(sample15, sample16);
    let sample19 = fmuls(sample18, sample17);
    let sample20 = fmuls(sample19, sample8);
    let sample21 = fmuls(sample20, sample10);
    fields.commit(m);
    compare(c, (field5 as i32).cmp(&(field4 as i32)));
    c.gpr[0] = field3;
    c.gpr[3] = field2;
    c.gpr[5] = field5;
    c.gpr[6] = field4;
    c.fpr[0] = [sample8; 2];
    c.fpr[1] = [sample17; 2];
    c.fpr[2] = [sample16; 2];
    c.fpr[3] = [sample14; 2];
    c.fpr[4] = [sample5; 2];
    c.fpr[5] = [sample10; 2];
    c.fpr[6] = [sample7; 2];
    c.fpr[29] = [sample21; 2];
    Some(if c.cr_bit(0) { 0x8027_36e0 } else { c.pc + 124 })
}

pub(super) fn update_channel_param_6<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(OFFSET))?;
    let value = field as i8 as i32 as u32;
    c.gpr[0] = value;
    Some(TARGET)
}

pub(super) fn update_channel_param_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let value = c.gpr[0] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, value)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(138))?,
    ));
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4650))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, field)?;
    let sample3 = fsubs(sample2, sample);
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x466c))?,
    ));
    let sample5 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4658))?,
    ));
    let sample6 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    let sample7 = fmuls(sample3, sample4);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4678))?,
    ));
    let sample9 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(8))?,
    ));
    let sample10 = fsubs(sample6, sample5);
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(12))?,
    ));
    let sample12 = fmuls(sample8, sample9);
    let field2 =
        u16::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(120))?) as i16 as i32 as u32;
    let sample13 = fmuls(sample10, sample7);
    let field3 =
        u16::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(122))?) as i16 as i32 as u32;
    let sample14 = fmuls(sample12, sample11);
    let sample15 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4674))?,
    ));
    fields.commit(m);
    compare(c, (field3 as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field;
    c.gpr[5] = field3;
    c.gpr[6] = field2;
    c.fpr[0] = [sample11; 2];
    c.fpr[1] = [sample7; 2];
    c.fpr[2] = [sample10; 2];
    c.fpr[3][0] = sample5;
    c.fpr[4] = [sample9; 2];
    c.fpr[26] = [sample15; 2];
    c.fpr[27] = [sample14; 2];
    c.fpr[28] = [sample13; 2];
    Some(if c.cr_bit(0) { 0x8027_376c } else { c.pc + 92 })
}

pub(super) fn update_channel_param_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = double(m, c.gpr[2].wrapping_sub(0x4650))?;
    let sample2 = double(m, c.gpr[1].wrapping_add(24))?;
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, c.gpr[0])?;
    let sample3 = fsubs(sample2, sample);
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x466c))?,
    ));
    let sample5 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4658))?,
    ));
    let sample6 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    let sample7 = fmuls(sample3, sample4);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4678))?,
    ));
    let sample9 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(8))?,
    ));
    let sample10 = fsubs(sample6, sample5);
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(12))?,
    ));
    let sample12 = fmuls(sample8, sample9);
    let field =
        u16::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(120))?) as i16 as i32 as u32;
    let sample13 = fmuls(sample10, sample7);
    let field2 =
        u16::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(122))?) as i16 as i32 as u32;
    let sample14 = fmuls(sample12, sample11);
    let sample15 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4674))?,
    ));
    fields.commit(m);
    compare(c, (field2 as i32).cmp(&(field as i32)));
    c.gpr[5] = field2;
    c.gpr[6] = field;
    c.fpr[0] = [sample11; 2];
    c.fpr[1] = [sample7; 2];
    c.fpr[2] = [sample10; 2];
    c.fpr[3][0] = sample5;
    c.fpr[4] = [sample9; 2];
    c.fpr[26] = [sample15; 2];
    c.fpr[27] = [sample14; 2];
    c.fpr[28] = [sample13; 2];
    Some(if c.cr_bit(0) { 0x8027_376c } else { c.pc + 80 })
}

pub(super) fn update_channel_param_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(118))?;
    let field2 = byte(m, c.gpr[30].wrapping_add(119))?;
    let value = field as i8 as i32 as u32;
    let value2 = field2 as i8 as i32 as u32;
    let value3 = value2.wrapping_sub(value);
    let value4 = c.gpr[5].wrapping_mul(value3);
    let value5 = quotient(value4, c.gpr[6]);
    let value6 = field.wrapping_add(value5);
    let value7 = value6 as i8 as i32 as u32;
    let value8 = value7 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, value8)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4650))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4668))?,
    ));
    let sample4 = fsubs(sample2, sample);
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4678))?,
    ));
    let sample6 = ratio(sample4, sample3);
    fields.commit(m);
    float_order(c, sample6, sample5);
    c.gpr[0] = value8;
    c.gpr[4] = value;
    c.gpr[7] = field;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2] = [sample5; 2];
    Some(if !c.cr_bit(1) { 0x8027_37bc } else { c.pc + 76 })
}

pub(super) fn update_channel_param_10<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[0] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET), 4, value)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4650))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(OFFSET2))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4668))?,
    ));
    let sample4 = fsubs(sample2, sample);
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(OFFSET3))?,
    ));
    let sample6 = ratio(sample4, sample3);
    fields.commit(m);
    float_order(c, sample6, sample5);
    c.gpr[0] = value;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2] = [sample5; 2];
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 40 })
}

pub(super) fn update_channel_param_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fadds(c.fpr[26][0], c.fpr[0][0]);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(24))?);
    let sample3 = single(word(m, c.gpr[3].wrapping_add(208))?);
    let sample4 = single(word(m, c.gpr[30].wrapping_add(16))?);
    let sample5 = fmuls(sample, sample2);
    let sample6 = single(word(m, c.gpr[3].wrapping_add(12))?);
    let field = half(m, c.gpr[30].wrapping_add(126))? as i16 as i32 as u32;
    let field2 = half(m, c.gpr[30].wrapping_add(128))? as i16 as i32 as u32;
    let sample7 = fmuls(sample5, sample3);
    let sample8 = single(word(m, c.gpr[2].wrapping_sub(0x4674))?);
    let sample9 = fadds(sample7, sample4);
    let sample10 = fadds(sample9, sample6);
    compare(c, (field2 as i32).cmp(&(field as i32)));
    c.gpr[5] = field2;
    c.gpr[6] = field;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample6; 2];
    c.fpr[2] = [sample3; 2];
    c.fpr[25] = [sample8; 2];
    c.fpr[26] = [sample10; 2];
    Some(if c.cr_bit(0) { 0x8027_3814 } else { c.pc + 60 })
}

pub(super) fn update_channel_param_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fadds(c.fpr[26][0], c.fpr[2][0]);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(24))?);
    let sample3 = single(word(m, c.gpr[3].wrapping_add(208))?);
    let sample4 = single(word(m, c.gpr[30].wrapping_add(16))?);
    let sample5 = fmuls(sample, sample2);
    let sample6 = single(word(m, c.gpr[3].wrapping_add(12))?);
    let field = half(m, c.gpr[30].wrapping_add(126))? as i16 as i32 as u32;
    let field2 = half(m, c.gpr[30].wrapping_add(128))? as i16 as i32 as u32;
    let sample7 = fmuls(sample5, sample3);
    let sample8 = single(word(m, c.gpr[2].wrapping_sub(0x4674))?);
    let sample9 = fadds(sample7, sample4);
    let sample10 = fadds(sample9, sample6);
    compare(c, (field2 as i32).cmp(&(field as i32)));
    c.gpr[5] = field2;
    c.gpr[6] = field;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample6; 2];
    c.fpr[2] = [sample3; 2];
    c.fpr[25] = [sample8; 2];
    c.fpr[26] = [sample10; 2];
    Some(if c.cr_bit(0) { 0x8027_3814 } else { c.pc + 56 })
}

pub(super) fn update_channel_param_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = double(m, c.gpr[2].wrapping_sub(0x4650))?;
    let sample2 = double(m, c.gpr[1].wrapping_add(24))?;
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4668))?);
    let sample4 = fsubs(sample2, sample);
    let sample5 = single(word(m, c.gpr[2].wrapping_sub(0x4660))?);
    let sample6 = ratio(sample4, sample3);
    float_order(c, sample6, sample5);
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2] = [sample5; 2];
    Some(if !c.cr_bit(1) { 0x8027_3864 } else { c.pc + 32 })
}

pub(super) fn update_channel_param_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fadds(c.fpr[25][0], c.fpr[0][0]);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(20))?);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4674))?);
    let sample4 = single(word(m, c.gpr[30].wrapping_add(156))?);
    let sample5 = fadds(sample, sample2);
    let sample6 = single(word(m, c.gpr[3].wrapping_add(16))?);
    let sample7 = fadds(sample3, sample4);
    let field = byte(m, c.gpr[3].wrapping_add(28))?;
    let sample8 = single(word(m, c.gpr[3].wrapping_add(20))?);
    let sample9 = fadds(sample5, sample6);
    let field2 = byte(m, c.gpr[30].wrapping_add(154))?;
    let sample10 = fadds(sample7, sample8);
    let sample11 = single(word(m, c.gpr[30].wrapping_add(160))?);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[31] = field2;
    c.fpr[1] = [sample6; 2];
    c.fpr[2][0] = c.fpr[0][0];
    c.fpr[0] = [sample8; 2];
    c.fpr[23] = [sample11; 2];
    c.fpr[24] = [sample10; 2];
    c.fpr[25] = [sample9; 2];
    Some(if c.cr_bit(2) { 0x8027_38bc } else { c.pc + 64 })
}

pub(super) fn update_channel_param_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(150))?;
    let value = c.gpr[1].wrapping_add(8);
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, field)?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4674))?,
    ));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4658))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4670))?,
    ));
    let sample5 = fsubs(sample3, sample2);
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4678))?,
    ));
    let sample7 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(40))?,
    ));
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(29))?,
    ));
    let sample8 = ratio(sample5, sample4);
    let sample9 = fsubs(sample8, sample6);
    let sample10 = fadds(sample, sample9);
    let sample11 = fadds(sample10, sample7);
    let value2 = c.gpr[30].wrapping_add(0u32);
    fields.stage(m, value, 4, fp::double_to_single(sample.to_bits()))?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, value2.wrapping_add(151))?));
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, field3)?;
    let sample12 = single(u32::from_be_bytes(fields.read(m, value)?));
    let sample13 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(196))?);
    let sample14 = fsubs(sample13, sample2);
    let sample15 = ratio(sample14, sample4);
    let sample16 = fadds(sample12, sample15);
    fields.stage(m, value, 4, fp::double_to_single(sample16.to_bits()))?;
    fields.commit(m);
    c.gpr[0] = field3;
    c.gpr[3] = field4;
    c.gpr[4] = 0;
    c.gpr[27] = 0;
    c.gpr[28] = value;
    c.gpr[29] = field2;
    c.fpr[0] = [sample16; 2];
    c.fpr[1] = [sample15; 2];
    c.fpr[2] = [sample7; 2];
    c.fpr[21][0] = sample;
    c.fpr[22] = [sample11; 2];
    c.fpr[30][0] = sample2;
    c.fpr[31] = [sample4; 2];
    call(c, 0x8026_5f60, c.pc + 120)
}

pub(super) fn update_channel_param_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let value = c.gpr[30].wrapping_add(c.gpr[27]);
    fields.stage(
        m,
        c.gpr[28],
        4,
        fp::double_to_single(c.fpr[21][0].to_bits()),
    )?;
    let field = u32::from(u8::from_be_bytes(fields.read(m, value.wrapping_add(151))?));
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, field)?;
    let sample = single(u32::from_be_bytes(fields.read(m, c.gpr[28])?));
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(196))?);
    let sample3 = fsubs(sample2, c.fpr[30][0]);
    let sample4 = ratio(sample3, c.fpr[31][0]);
    let sample5 = fadds(sample, sample4);
    fields.stage(m, c.gpr[28], 4, fp::double_to_single(sample5.to_bits()))?;
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = field2;
    c.gpr[4] = c.gpr[27];
    c.fpr[0] = [sample5; 2];
    c.fpr[1] = [sample4; 2];
    call(c, 0x8026_5f60, c.pc + 52)
}

pub(super) fn update_channel_param_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = word(m, c.gpr[30].wrapping_add(200))?;
    let sample = single(word(m, c.gpr[1].wrapping_add(8))?);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(12))?);
    let sample3 = single(word(m, c.gpr[1].wrapping_add(16))?);
    c.gpr[27] = field;
    c.fpr[21] = [sample; 2];
    c.fpr[30] = [sample3; 2];
    c.fpr[31] = [sample2; 2];
    Some(0x8027_3a54)
}

pub(super) fn update_channel_param_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(64),
        4,
        fp::double_to_single(c.fpr[29][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(128),
        4,
        fp::double_to_single(c.fpr[28][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(68),
        4,
        fp::double_to_single(c.fpr[27][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(72),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(76),
        4,
        fp::double_to_single(c.fpr[25][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(80),
        4,
        fp::double_to_single(c.fpr[24][0].to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[31];
    c.fpr[1][0] = c.fpr[23][0];
    call(c, 0x8026_8900, c.pc + 40)
}

pub(super) fn update_channel_param_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    available(c)?;
    fields.stage(m, c.gpr[27].wrapping_add(60), 1, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(196))?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(32))?);
    fields.stage(m, c.gpr[27].wrapping_add(88), 4, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(196))?);
    let sample = single(u32::from_be_bytes(fields.read(m, field3.wrapping_add(36))?));
    fields.stage(
        m,
        c.gpr[27].wrapping_add(92),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(96),
        4,
        fp::double_to_single(c.fpr[22][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(100),
        4,
        fp::double_to_single(c.fpr[21][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(104),
        4,
        fp::double_to_single(c.fpr[31][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[27].wrapping_add(108),
        4,
        fp::double_to_single(c.fpr[30][0].to_bits()),
    )?;
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(196))?);
    fields.commit(m);
    c.gpr[0] = field2;
    c.gpr[3] = field4;
    c.gpr[4] = 0;
    c.gpr[26] = 0;
    c.gpr[28] = c.gpr[27];
    c.fpr[0] = [sample; 2];
    call(c, 0x8026_5fa0, c.pc + 64)
}

pub(super) fn update_channel_param_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[26].wrapping_add(1);
    fields.stage(
        m,
        c.gpr[28].wrapping_add(112),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    let value2 = c.gpr[28].wrapping_add(4);
    fields.commit(m);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[26] = value;
    c.gpr[28] = value2;
    Some(if c.cr_bit(0) { 0x8027_39c0 } else { c.pc + 20 })
}

pub(super) fn update_channel_param_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[28].wrapping_add(112),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    let value = c.gpr[28].wrapping_add(4);
    fields.commit(m);
    compare(c, (c.gpr[26] as i32).cmp(&4i32));
    c.gpr[28] = value;
    Some(if c.cr_bit(0) { 0x8027_39c0 } else { c.pc + 16 })
}

pub(super) fn update_channel_param_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(c.gpr[28]);
    let field = word(m, c.gpr[27].wrapping_add(208))?;
    let value2 = value.wrapping_add(80);
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = value2;
    call(c, 0x8028_17d0, c.pc + 20)
}

pub(super) fn update_channel_param_23(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(24);
    let value2 = c.gpr[26].wrapping_add(1);
    let field = word(m, c.gpr[30].wrapping_add(196))?;
    let field2 = word(m, field.wrapping_add(228))?;
    compare(c, (value2 as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field2;
    c.gpr[3] = field;
    c.gpr[26] = value2;
    c.gpr[28] = value;
    Some(if c.cr_bit(0) { 0x8027_39ec } else { c.pc + 24 })
}

pub(super) fn update_channel_param_24(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(196))?;
    let field2 = word(m, field.wrapping_add(228))?;
    compare(c, (c.gpr[26] as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field2;
    c.gpr[3] = field;
    Some(if c.cr_bit(0) { 0x8027_39ec } else { c.pc + 16 })
}

pub(super) fn update_channel_param_25(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[30].wrapping_add(88))?);
    fields.stage(
        m,
        c.gpr[27].wrapping_add(28),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(92))?,
    ));
    fields.stage(
        m,
        c.gpr[27].wrapping_add(32),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(96))?);
    fields.stage(m, c.gpr[27].wrapping_add(36), 4, field)?;
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(100))?,
    ));
    fields.stage(m, c.gpr[27].wrapping_add(40), 1, field2)?;
    let field3 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(101))?,
    ));
    fields.stage(m, c.gpr[27].wrapping_add(41), 2, field3)?;
    let field4 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(103))?,
    ));
    fields.stage(m, c.gpr[27].wrapping_add(43), 1, field4)?;
    let field5 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(104))?,
    ));
    fields.stage(m, c.gpr[27].wrapping_add(52), 1, field5)?;
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[27].wrapping_add(212))?);
    fields.commit(m);
    compare(c, (field6 as i32).cmp(&0));
    c.gpr[0] = field5;
    c.gpr[27] = field6;
    c.fpr[0] = [sample2; 2];
    Some(if !c.cr_bit(2) { 0x8027_3964 } else { c.pc + 68 })
}

pub(super) fn update_channel_param_26(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(64);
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
    let restored21 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(64))?;
    c.gpr[11] = value;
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
    call(c, 0x802d_cdbc, c.pc + 96)
}

pub(super) fn update_channel_param_27(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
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
    let restored21 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(64))?;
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
    call(c, 0x802d_cdbc, c.pc + 92)
}

pub(super) fn channel_callback_func(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    let field2 = word(m, field.wrapping_add(88))?;
    c.ctr = field2;
    c.gpr[4] = c.gpr[29];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn channel_callback_func_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29].wrapping_add(212))?;
    fields.stage(m, c.gpr[3].wrapping_add(212), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    call(c, 0x8027_b5f0, c.pc + 12)
}

pub(super) fn channel_callback_func_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[0].wrapping_add(212))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[3] = c.gpr[0];
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_3be0 } else { c.pc + 16 })
}

pub(super) fn calc_angle_and_distance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4600))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x45fc))?);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x45f8))?);
    let sample4 = single(word(m, c.gpr[2].wrapping_sub(0x45f4))?);
    fields.stage(m, c.gpr[3], 4, 0x8034_f060u32)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(8),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(12),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(16),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[4] = 0x8034_f060u32;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample3; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<18>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45e8))?,
    ));
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45e4))?,
    ));
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45e0))?,
    ));
    fields.stage(
        m,
        c.gpr[3].wrapping_add(48),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(52),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(56),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(60),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(64),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(68),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(72),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(76),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(80),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(84), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(88), 1, 1u32)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(92),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(96),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(100), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(104), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[1] = value;
    c.gpr[4] = 0;
    c.gpr[31] = c.gpr[3];
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    call(c, 0x8023_8110, c.pc + 104)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x45d8))?);
    let value = c.gpr[3].wrapping_add(16);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x45d4))?);
    fields.stage(m, c.gpr[3], 4, 0x8034_f080u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0x8034_f098u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, 0x803f_cc88u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 32u32)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(32),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(36),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(40), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 32;
    c.gpr[4] = 0x803f_cc88u32;
    c.gpr[5] = 0;
    c.gpr[6] = 0x8034_f098u32;
    c.gpr[7] = 0x8034_f080u32;
    c.gpr[8] = value;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn forward_to_80274cb0_c235(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x803f_cc88u32;
    Some(0x8027_4cb0)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[3], 4, 0x8034_f0d8u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, 47u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(9), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 47;
    c.gpr[4] = 0;
    c.gpr[5] = 0x8034_f0d8u32;
    Some(c.lr & !3)
}

pub(super) fn detail_open_group_stream(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(4))?;
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[25] = c.gpr[3];
    c.gpr[3] = field;
    c.gpr[26] = c.gpr[5];
    c.gpr[5] = value;
    c.gpr[27] = c.gpr[6];
    call(c, 0x8027_6660, c.pc + 24)
}

pub(super) fn detail_open_group_stream_2<const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[25])?;
    let field2 = word(m, field.wrapping_add(24))?;
    let field3 = word(m, c.gpr[1].wrapping_add(OFFSET))?;
    let field4 = word(m, c.gpr[1].wrapping_add(OFFSET2))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = c.gpr[27];
    c.gpr[6] = field3;
    c.gpr[7] = field4;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 36)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    fields.stage(m, c.gpr[3].wrapping_add(40), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(44), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(48), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(52), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(56), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(60), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(64), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) mod table;
