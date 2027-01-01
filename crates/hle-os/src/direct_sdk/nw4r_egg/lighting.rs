//! Checked E1 lighting handlers.
use super::*;

pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x5b18), 2, c.gpr[3])?;
    fields.commit(m);
    c.gpr[3] = 24;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = 4;
    c.gpr[27] = 0;
    c.gpr[28] = 0x802f_d208u32;
    c.gpr[29] = 0x8042_46c8u32;
    c.gpr[30] = 1;
    call(c, 0x802b_9240, c.pc + 44)
}

pub(super) fn initialize_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 24;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = 4;
    call(c, 0x802b_9240, c.pc + 16)
}

pub(super) fn initialize_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 64;
    c.gpr[5] = 4;
    c.gpr[6] = 1;
    call(c, 0x802c_0a80, c.pc + 16)
}

pub(super) fn initialize_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[29], 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(12))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[12] = field2;
    c.gpr[26] = c.gpr[3];
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn initialize_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[26].wrapping_add(10), 1, c.gpr[30])?;
    fields.stage(m, c.gpr[26].wrapping_add(11), 1, c.gpr[30])?;
    fields.commit(m);
    compare(c, (c.gpr[27] as i32).cmp(&1i32));
    c.gpr[24] = 64;
    c.gpr[25] = 32;
    Some(if c.cr_bit(2) { 0x802c_b9f4 } else { c.pc + 24 })
}

pub(super) fn initialize_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[27] as i32).cmp(&7i32));
    Some(if c.cr_bit(2) { 0x802c_ba04 } else { c.pc + 8 })
}

pub(super) fn initialize_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[27] as i32).cmp(&8i32));
    Some(if c.cr_bit(2) { 0x802c_ba10 } else { c.pc + 8 })
}

pub(super) fn initialize_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[27] as i32).cmp(&9i32));
    Some(if c.cr_bit(2) { 0x802c_ba1c } else { c.pc + 8 })
}

pub(super) fn initialize_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[25] = 16;
    Some(0x802c_ba24)
}

pub(super) fn initialize_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[24] = 36;
    c.gpr[25] = 4;
    Some(0x802c_ba24)
}

pub(super) fn initialize_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[24] = 42;
    c.gpr[25] = 10;
    Some(0x802c_ba24)
}

pub(super) fn initialize_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[31];
    c.gpr[24] = 45;
    c.gpr[25] = 13;
    call(c, 0x802c_1270, c.pc + 20)
}

pub(super) fn initialize_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[25].wrapping_add(1);
    let value2 = c.gpr[24].wrapping_sub(1);
    let value3 = value & 0xffff;
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[30])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[28])?);
    let value4 = value2 & 0xffff;
    let value5 = c.gpr[2].wrapping_sub(0x3e40);
    let value6 = c.gpr[2].wrapping_sub(0x3e3c);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = field;
    c.gpr[5] = 115;
    c.gpr[6] = value3;
    c.gpr[7] = value4;
    c.gpr[8] = value5;
    c.gpr[9] = value6;
    c.gpr[10] = 1;
    call(c, 0x802c_0e30, c.pc + 48)
}

pub(super) fn initialize_14(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(1);
    let value2 = c.gpr[28].wrapping_add(4);
    let value3 = c.gpr[29].wrapping_add(4);
    compare(c, (value as i32).cmp(&14i32));
    c.gpr[27] = value;
    c.gpr[28] = value2;
    c.gpr[29] = value3;
    Some(if c.cr_bit(0) { 0x802c_b970 } else { c.pc + 20 })
}

pub(super) fn initialize_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[13].wrapping_sub(0x5b18))?);
    compare(c, field.cmp(&0x100u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x802c_ba8c } else { c.pc + 12 })
}

pub(super) fn initialize_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[0].cmp(&128u32));
    Some(if !c.cr_bit(2) { 0x802c_baa0 } else { c.pc + 8 })
}

pub(super) fn initialize_17(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[0].cmp(&64u32));
    Some(if !c.cr_bit(2) { 0x802c_bab4 } else { c.pc + 8 })
}

pub(super) fn initialize_18(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[0].cmp(&32u32));
    Some(if !c.cr_bit(2) { 0x802c_bac8 } else { c.pc + 8 })
}

pub(super) fn initialize_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x5b16), 1, 0xffff_fffeu32)?;
    fields.commit(m);
    c.gpr[0] = 0xffff_fffeu32;
    Some(0x802c_bb00)
}

pub(super) fn initialize_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[13].wrapping_sub(0x5b18))?);
    c.gpr[4] = field;
    c.gpr[5] = field;
    c.gpr[6] = 6;
    call(c, 0x802c_0a80, c.pc + 16)
}

pub(super) fn initialize_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4790), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(12))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn initialize_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let field = word(m, c.gpr[13].wrapping_sub(0x4790))?;
    let value = c.gpr[1].wrapping_add(48);
    fields.stage(m, field.wrapping_add(12), 1, 0u32)?;
    fields.stage(m, field.wrapping_add(13), 1, 0u32)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4790))?);
    fields.stage(m, field2.wrapping_add(10), 1, 1u32)?;
    fields.stage(m, field2.wrapping_add(11), 1, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = field2;
    c.gpr[4] = field;
    c.gpr[11] = value;
    call(c, 0x802d_cdb4, c.pc + 40)
}

pub(super) fn draw_light_textures(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<14>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(0x130), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(0x130);
    fields.stage(m, value.wrapping_add(0x134), 4, c.lr)?;
    let value2 = value.wrapping_add(240);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(0x120))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(0x110))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(0x100))?;
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(240))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, 0x802d_cd6c, c.pc + 52)
}

pub(super) fn draw_light_textures_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let field = byte(m, c.gpr[3].wrapping_add(4))?;
    let field2 = word(m, c.gpr[3].wrapping_add(12))?;
    let value = field & 16;
    let field3 = byte(m, c.gpr[3].wrapping_add(4))?;
    let field4 = byte(m, field2.wrapping_add(29))?;
    fields.stage(m, c.gpr[1].wrapping_add(136), 4, 0x4330_0000u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(144), 4, 0x4330_0000u32)?;
    let value2 = field3.rotate_left(27) & 1;
    let value3 = 1u32.checked_shl(field4 & 63).unwrap_or(0);
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = field4;
    c.gpr[4] = 1;
    c.gpr[5] = field3;
    c.gpr[6] = 0x4330_0000u32;
    c.gpr[26] = value3;
    c.gpr[29] = c.gpr[3];
    c.gpr[31] = value2;
    c.fpr[28][0] = c.fpr[1][0];
    c.fpr[29][0] = c.fpr[2][0];
    c.fpr[30][0] = c.fpr[3][0];
    c.fpr[31][0] = c.fpr[4][0];
    Some(if c.cr_bit(2) { 0x802c_d938 } else { c.pc + 68 })
}

pub(super) fn draw_light_textures_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(16))?;
    let value = field & c.gpr[26];
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { 0x802c_d938 } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[3].wrapping_add(6))?);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x802c_d544 } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[29].wrapping_add(4))?;
    let value = field & 64;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802c_d594 } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let field = u32::from(half(m, c.gpr[13].wrapping_sub(0x4746))?);
    fields.stage(m, c.gpr[1].wrapping_add(140), 4, field)?;
    let value = 0x210u32.wrapping_sub(field);
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4748))?,
    ));
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(136))?,
    ));
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(148), 4, field2)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3bd0))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(140), 4, value2)?;
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(144))?,
    ));
    let sample4 = fsubs(sample, sample2);
    let sample5 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3bc8))?,
    ));
    let sample6 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(136))?,
    ));
    let sample7 = fsubs(sample3, sample2);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3bd8))?,
    ));
    let sample9 = fsubs(sample6, sample5);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(16))?);
    let value3 = field3 | c.gpr[26];
    fields.stage(m, c.gpr[29].wrapping_add(16), 4, value3)?;
    fields.commit(m);
    carry(c, 0x210u32 >= field);
    c.gpr[0] = value3;
    c.gpr[3] = 1;
    c.fpr[0][0] = sample6;
    c.fpr[1][0] = sample5;
    c.fpr[2][0] = sample3;
    c.fpr[3][0] = sample2;
    c.fpr[28] = [sample8; 2];
    c.fpr[29] = [sample4; 2];
    c.fpr[30] = [sample7; 2];
    c.fpr[31] = [sample9; 2];
    call(c, 0x802d_2f20, c.pc + 84)
}

pub(super) fn draw_light_textures_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    available(c)?;
    let sample = f64::from_bits(fp::to_int_bits(c.fpr[28][0], 1));
    let sample2 = f64::from_bits(fp::to_int_bits(c.fpr[29][0], 1));
    let sample3 = double(m, c.gpr[2].wrapping_sub(0x3bc8))?;
    fields.stage(m, c.gpr[1].wrapping_add(152), 8, sample.to_bits())?;
    let sample4 = f64::from_bits(fp::to_int_bits(c.fpr[30][0], 1));
    fields.stage(m, c.gpr[1].wrapping_add(168), 8, sample2.to_bits())?;
    let sample5 = f64::from_bits(fp::to_int_bits(c.fpr[31][0], 1));
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(156))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(172))?);
    let value = field & 1;
    fields.stage(m, c.gpr[1].wrapping_add(184), 8, sample4.to_bits())?;
    let value2 = field2 & 1;
    let value3 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(148), 4, value3)?;
    let value4 = value2 ^ 0x8000_0000;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(188))?);
    fields.stage(m, c.gpr[1].wrapping_add(140), 4, value4)?;
    let sample6 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(144))?,
    ));
    let value5 = field3 & 0xffff;
    fields.stage(m, c.gpr[1].wrapping_add(192), 8, sample5.to_bits())?;
    let sample7 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(136))?,
    ));
    let sample8 = fsubs(sample6, sample3);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(196))?);
    let sample9 = fsubs(sample7, sample3);
    let sample10 = fadds(c.fpr[28][0], sample8);
    let value6 = field4 & 0xffff;
    let sample11 = fadds(c.fpr[29][0], sample9);
    let sample12 = f64::from_bits(fp::to_int_bits(sample10, 1));
    let sample13 = f64::from_bits(fp::to_int_bits(sample11, 1));
    fields.stage(m, c.gpr[1].wrapping_add(160), 8, sample12.to_bits())?;
    fields.stage(m, c.gpr[1].wrapping_add(176), 8, sample13.to_bits())?;
    fields.commit(m);
    c.gpr[0] = value4;
    c.gpr[5] = value5;
    c.gpr[6] = value6;
    c.gpr[27] = c.gpr[3];
    c.gpr[3] = value3;
    c.fpr[0][0] = sample13;
    c.fpr[0][1] = sample11;
    c.fpr[1][0] = sample12;
    c.fpr[1][1] = sample10;
    c.fpr[2] = [sample8; 2];
    c.fpr[3][0] = sample3;
    Some(c.pc + 128)
}

pub(super) fn draw_light_textures_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(164))?;
    let field2 = word(m, c.gpr[1].wrapping_add(180))?;
    let value = field & 0xffff;
    let value2 = field2 & 0xffff;
    c.gpr[3] = value;
    c.gpr[4] = value2;
    call(c, 0x802c_be70, c.pc + 20)
}

pub(super) fn draw_light_textures_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[29].wrapping_add(6))?);
    let value = c.gpr[1].wrapping_add(14);
    let value2 = c.gpr[1].wrapping_add(12);
    let value3 = c.gpr[1].wrapping_add(10);
    let value4 = c.gpr[1].wrapping_add(8);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = value3;
    c.gpr[6] = value4;
    c.gpr[7] = field;
    c.gpr[30] = 0;
    call(c, 0x802c_c000, c.pc + 28)
}

pub(super) fn draw_light_textures_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = u32::from(half(m, c.gpr[1].wrapping_add(10))?);
    let field2 = u32::from(half(m, c.gpr[1].wrapping_add(8))?);
    let value = field & 3;
    let value2 = field.wrapping_add(value);
    let value3 = field2 & 3;
    let value4 = field2.wrapping_add(value3);
    fields.stage(m, c.gpr[1].wrapping_add(10), 2, value2)?;
    fields.stage(m, c.gpr[1].wrapping_add(8), 2, value4)?;
    let field3 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[29].wrapping_add(4))?,
    ));
    let value5 = field3 & 64;
    fields.commit(m);
    compare(c, (value5 as i32).cmp(&0));
    c.gpr[0] = value5;
    c.gpr[3] = field3;
    c.gpr[4] = value4;
    c.gpr[5] = value2;
    Some(if !c.cr_bit(2) { 0x802c_d6c0 } else { c.pc + 44 })
}

pub(super) fn draw_light_textures_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    call(c, 0x802d_2e90, c.pc + 12)
}

pub(super) fn draw_light_textures_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[13].wrapping_sub(0x4734))?;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, field)?;
    fields.commit(m);
    compare(c, (c.gpr[31] as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { 0x802c_d71c } else { c.pc + 16 })
}

pub(super) fn draw_light_textures_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4744))?;
    compare(c, (field as i32).cmp(&1i32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x802c_d71c } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = byte(m, c.gpr[1].wrapping_add(23))?;
    let field2 = byte(m, c.gpr[1].wrapping_add(20))?;
    let value = ((field as i32) >> 2) as u32;
    let field3 = byte(m, c.gpr[1].wrapping_add(21))?;
    let field4 = byte(m, c.gpr[1].wrapping_add(22))?;
    let value2 = ((field2 as i32) >> 2) as u32;
    let value3 = field3.rotate_left(18) & 0xfff0_0000;
    let value4 = (value3 & 0x03ff_ffff) | (value2.rotate_left(26) & 0xfc00_0000);
    let value5 = (value4 & 0xfff0_3fff) | (field4.rotate_left(12) & 0x000f_c000);
    let value6 = (value5 & 0xffff_c0ff) | (value.rotate_left(8) & 0x3f00);
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value6)?;
    fields.commit(m);
    carry(c, (field2 as i32) < 0 && field2 & 3 != 0);
    c.gpr[0] = value6;
    c.gpr[3] = value2;
    c.gpr[4] = field4;
    c.gpr[5] = value;
    c.gpr[25] = 0;
    c.gpr[26] = 0;
    Some(0x802c_d740)
}

pub(super) fn draw_light_textures_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(8))?;
    let field2 = word(m, field.wrapping_add(c.gpr[26]))?;
    c.gpr[3] = field2;
    c.gpr[4] = c.gpr[25];
    call(c, 0x802c_c050, c.pc + 16)
}

pub(super) fn draw_light_textures_16<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[26].wrapping_add(4);
    let value2 = c.gpr[25].wrapping_add(1);
    let field = u32::from(half(m, c.gpr[29].wrapping_add(6))?);
    compare(c, (value2 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[25] = value2;
    c.gpr[26] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 20 })
}

pub(super) fn draw_light_textures_17<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[29].wrapping_add(6))?);
    compare(c, (c.gpr[25] as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(8))?;
    let value = c.gpr[1].wrapping_add(20);
    let field2 = word(m, field.wrapping_add(c.gpr[26]))?;
    compare(c, (c.gpr[31] as i32).cmp(&0));
    c.gpr[3] = field2;
    c.gpr[4] = value;
    c.gpr[5] = 0;
    Some(if c.cr_bit(2) { 0x802c_d780 } else { c.pc + 24 })
}

pub(super) fn draw_light_textures_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4744))?;
    let field2 = word(m, c.gpr[13].wrapping_sub(0x4740))?;
    c.gpr[3] = field;
    c.gpr[4] = field2;
    call(c, 0x802d_2e90, c.pc + 12)
}

pub(super) fn draw_light_textures_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[29].wrapping_add(4))?;
    let value = field & 64;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { 0x802c_d8e4 } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[29].wrapping_add(4))?;
    let value = field & 128;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802c_d928 } else { c.pc + 12 })
}

pub(super) fn draw_light_textures_22<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG] & 255;
    c.gpr[3] = value;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn draw_light_textures_23(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(240);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(0x120))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(0x110))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(0x100))?;
    let restored28 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(240))?;
    c.gpr[11] = value;
    c.fpr[28] = restored28.0;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdb8, c.pc + 40)
}

pub(super) mod table;
