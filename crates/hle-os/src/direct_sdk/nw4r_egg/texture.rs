//! Checked E1 texture handlers.
use super::*;

pub(super) fn configure(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<9>::new();
    let value = c.gpr[2].wrapping_sub(0x3450);
    let field = byte(m, c.gpr[2].wrapping_sub(0x3450))?;
    let field2 = byte(m, value.wrapping_add(1))?;
    let field3 = byte(m, value.wrapping_add(2))?;
    let field4 = byte(m, value.wrapping_add(3))?;
    let field5 = word(m, c.gpr[2].wrapping_sub(0x3e78))?;
    let field6 = u32::from(half(m, c.gpr[2].wrapping_sub(0x3e74))?);
    let field7 = byte(m, c.gpr[2].wrapping_sub(0x3e72))?;
    fields.stage(m, c.gpr[31].wrapping_add(24), 1, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(25), 1, field)?;
    fields.stage(m, c.gpr[31].wrapping_add(26), 1, field2)?;
    fields.stage(m, c.gpr[31].wrapping_add(27), 1, field3)?;
    fields.stage(m, c.gpr[31].wrapping_add(28), 1, field4)?;
    fields.stage(m, c.gpr[31].wrapping_add(32), 4, 0x00ff_ffffu32)?;
    fields.stage(m, c.gpr[31].wrapping_add(36), 4, field5)?;
    fields.stage(m, c.gpr[31].wrapping_add(40), 2, field6)?;
    fields.stage(m, c.gpr[31].wrapping_add(42), 1, field7)?;
    let field8 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field9 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value2 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field9;
    c.gpr[0] = field9;
    c.gpr[1] = value2;
    c.gpr[3] = field6;
    c.gpr[4] = field5;
    c.gpr[5] = 0x00ff_ffffu32;
    c.gpr[6] = field4;
    c.gpr[7] = field3;
    c.gpr[8] = field2;
    c.gpr[9] = field;
    c.gpr[10] = 0;
    c.gpr[31] = field8;
    Some(c.lr & !3)
}

pub(super) fn blend_color(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3e70))?);
    fields.stage(m, c.gpr[1].wrapping_sub(64), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(64);
    fields.stage(m, value.wrapping_add(8), 4, 0x4330_0000u32)?;
    fields.stage(m, value.wrapping_add(16), 4, 0x4330_0000u32)?;
    fields.commit(m);
    float_order(c, c.fpr[1][0], sample);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.gpr[0] = 0x4330_0000u32;
    c.gpr[1] = value;
    c.fpr[0] = [sample; 2];
    Some(c.pc + 28)
}

pub(super) fn blend_color_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let field = byte(m, c.gpr[4])?;
    let field2 = byte(m, c.gpr[5])?;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field)?;
    let value = field2.wrapping_sub(field);
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(1))?));
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value2)?;
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[5].wrapping_add(1))?));
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let value3 = field4.wrapping_sub(field3);
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let value4 = value3 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value4)?;
    let field5 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(2))?));
    let field6 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[5].wrapping_add(2))?));
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field3)?;
    let value5 = field6.wrapping_sub(field5);
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let value6 = value5 ^ 0x8000_0000;
    let sample4 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value6)?;
    let sample5 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e60))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field5)?;
    let sample6 = fsubs(sample, sample5);
    let sample7 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let field7 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(3))?));
    let sample8 = fsubs(sample3, sample5);
    let sample9 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e68))?,
    ));
    let sample10 = fsubs(sample7, sample5);
    let sample11 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample12 = fsubs(sample2, sample9);
    let field8 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[5].wrapping_add(3))?));
    fields.commit(m);
    c.gpr[0] = field8;
    c.gpr[4] = field7;
    c.gpr[6] = field3;
    c.gpr[7] = field5;
    c.fpr[0][0] = sample7;
    c.fpr[2][0] = sample3;
    c.fpr[3] = [sample10; 2];
    c.fpr[4][0] = sample11;
    c.fpr[5] = [sample8; 2];
    c.fpr[6][0] = sample4;
    c.fpr[7] = [sample6; 2];
    c.fpr[8][0] = sample5;
    c.fpr[9] = [sample12; 2];
    c.fpr[10][0] = sample9;
    Some(c.pc + 128)
}

pub(super) fn blend_color_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[7][0]);
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, c.gpr[4])?;
    let sample2 = fsubs(c.fpr[6][0], c.fpr[10][0]);
    let value = c.gpr[0].wrapping_sub(c.gpr[4]);
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value2)?;
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample4 = fmuls(c.fpr[1][0], c.fpr[5][0]);
    let sample5 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let sample6 = fsubs(c.fpr[4][0], c.fpr[10][0]);
    let sample7 = fmuls(c.fpr[1][0], c.fpr[3][0]);
    let sample8 = fsubs(sample5, c.fpr[8][0]);
    let sample9 = fsubs(sample3, c.fpr[10][0]);
    let sample10 = fadds(c.fpr[9][0], sample);
    let sample11 = fmuls(c.fpr[1][0], sample8);
    let sample12 = fadds(sample2, sample4);
    let sample13 = fadds(sample6, sample7);
    let sample14 = fadds(sample9, sample11);
    let sample15 = f64::from_bits(fp::to_int_bits(sample10, 1));
    let sample16 = f64::from_bits(fp::to_int_bits(sample12, 1));
    let sample17 = f64::from_bits(fp::to_int_bits(sample13, 1));
    fields.stage(m, c.gpr[1].wrapping_add(24), 8, sample15.to_bits())?;
    let sample18 = f64::from_bits(fp::to_int_bits(sample14, 1));
    fields.stage(m, c.gpr[1].wrapping_add(32), 8, sample16.to_bits())?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    fields.stage(m, c.gpr[1].wrapping_add(40), 8, sample17.to_bits())?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(44))?);
    fields.stage(m, c.gpr[1].wrapping_add(48), 8, sample18.to_bits())?;
    fields.stage(m, c.gpr[3], 1, field)?;
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(52))?);
    fields.stage(m, c.gpr[3].wrapping_add(1), 1, field2)?;
    fields.commit(m);
    c.gpr[0] = field4;
    c.gpr[4] = field3;
    c.gpr[5] = field2;
    c.fpr[0][0] = sample18;
    c.fpr[0][1] = sample14;
    c.fpr[1][0] = sample17;
    c.fpr[2] = [sample9; 2];
    c.fpr[3] = [sample13; 2];
    c.fpr[4][0] = sample16;
    c.fpr[4][1] = sample6;
    c.fpr[5] = [sample12; 2];
    c.fpr[6][0] = sample15;
    c.fpr[6][1] = sample2;
    c.fpr[7] = [sample10; 2];
    Some(c.pc + 128)
}

pub(super) fn blend_color_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(2), 1, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(3), 1, c.gpr[0])?;
    let value = c.gpr[1].wrapping_add(64);
    fields.commit(m);
    c.gpr[1] = value;
    Some(c.lr & !3)
}

pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(96), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(96);
    fields.stage(m, value.wrapping_add(100), 4, c.lr)?;
    let value2 = value.wrapping_add(64);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(80))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(64))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, 0x802d_cd64, c.pc + 36)
}

pub(super) fn update_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_add(1);
    condition(c, (value as i32).cmp(&0));
    c.gpr[23] = 0;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[6];
    c.gpr[28] = c.gpr[8];
    c.gpr[29] = c.gpr[9];
    c.gpr[30] = value;
    Some(if !c.cr_bit(5) { 0x802c_0748 } else { c.pc + 32 })
}

pub(super) fn update_3<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0;
    Some(if c.cr_bit(4) { TARGET } else { c.pc + 8 })
}

pub(super) fn update_4<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&(0x7fff_fffeu32 as i32)));
    c.gpr[0] = 0x7fff_fffeu32;
    c.gpr[REG2] = 0x8000_0000u32;
    Some(if c.cr_bit(1) { TARGET } else { c.pc + 16 })
}

pub(super) fn update_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[10].wrapping_add(7);
    let value2 = value.rotate_left(29) & 0x1fff_ffff;
    compare(c, (c.gpr[10] as i32).cmp(&0));
    c.ctr = value2;
    c.gpr[0] = value2;
    c.gpr[12] = c.gpr[4];
    Some(if !c.cr_bit(1) { 0x802c_0708 } else { c.pc + 24 })
}

pub(super) fn update_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<27>::new();
    let field = byte(m, c.gpr[8])?;
    let value = c.gpr[23].wrapping_add(8);
    fields.stage(m, c.gpr[12], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[8].wrapping_add(1))?));
    fields.stage(m, c.gpr[12].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[8].wrapping_add(2))?));
    fields.stage(m, c.gpr[12].wrapping_add(2), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[8].wrapping_add(3))?));
    fields.stage(m, c.gpr[12].wrapping_add(3), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(4), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(5), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(6), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(7), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(8), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(9), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(10), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(11), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(12), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(13), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(14), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(15), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(16), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(17), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(18), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(19), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(20), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(21), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(22), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(23), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(24), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(25), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(26), 1, field3)?;
    fields.commit(m);
    c.gpr[0] = field4;
    c.gpr[3] = field3;
    c.gpr[10] = field2;
    c.gpr[11] = field;
    c.gpr[23] = value;
    Some(c.pc + 128)
}

pub(super) fn update_7<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[12].wrapping_add(27), 1, c.gpr[0])?;
    fields.stage(m, c.gpr[12].wrapping_add(28), 1, c.gpr[11])?;
    fields.stage(m, c.gpr[12].wrapping_add(29), 1, c.gpr[10])?;
    fields.stage(m, c.gpr[12].wrapping_add(30), 1, c.gpr[REG])?;
    fields.stage(m, c.gpr[12].wrapping_add(31), 1, c.gpr[0])?;
    let value = c.gpr[12].wrapping_add(32);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[12] = value;
    Some(if c.ctr != 0 { TARGET } else { c.pc + 28 })
}

pub(super) fn update_8<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[REG2].wrapping_sub(c.gpr[REG]);
    let value3 = c.gpr[4].wrapping_add(value);
    compare(c, (c.gpr[REG] as i32).cmp(&(c.gpr[REG2] as i32)));
    c.ctr = value2;
    c.gpr[0] = value2;
    c.gpr[REG3] = value3;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 24 })
}

pub(super) fn update_9<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let field = byte(m, c.gpr[REG])?;
    fields.stage(m, c.gpr[REG2], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[REG].wrapping_add(1))?,
    ));
    fields.stage(m, c.gpr[REG2].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[REG].wrapping_add(2))?,
    ));
    fields.stage(m, c.gpr[REG2].wrapping_add(2), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[REG].wrapping_add(3))?,
    ));
    fields.stage(m, c.gpr[REG2].wrapping_add(3), 1, field4)?;
    let value = c.gpr[REG2].wrapping_add(4);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field4;
    c.gpr[REG2] = value;
    Some(if c.ctr != 0 { TARGET } else { c.pc + 40 })
}

pub(super) fn update_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[7].wrapping_sub(1);
    condition(c, (value as i32).cmp(&(c.gpr[5] as i32)));
    c.gpr[3] = value;
    c.gpr[31] = value;
    Some(if !c.cr_bit(4) { 0x802c_0904 } else { c.pc + 16 })
}

pub(super) fn update_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].wrapping_sub(c.gpr[31]);
    let value2 = c.gpr[5].wrapping_sub(8);
    compare(c, (value as i32).cmp(&8i32));
    c.gpr[10] = value2;
    c.gpr[23] = value;
    Some(if !c.cr_bit(1) { 0x802c_08c4 } else { c.pc + 16 })
}

pub(super) fn update_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = 0;
    c.gpr[12] = 0;
    c.gpr[24] = 0;
    c.gpr[25] = 0;
    Some(if c.cr_bit(5) { 0x802c_0790 } else { c.pc + 20 })
}

pub(super) fn update_13(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_sub(0x8000_0000);
    compare(c, value.cmp(&0u32));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802c_07c4 } else { c.pc + 12 })
}

pub(super) fn update_14(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_neg();
    let value2 = c.gpr[5] & 0x8000_0000;
    let value3 = value & 0x8000_0000;
    compare(c, (value2 as i32).cmp(&(value3 as i32)));
    c.gpr[0] = value3;
    c.gpr[8] = 1;
    c.gpr[12] = value2;
    Some(if !c.cr_bit(2) { 0x802c_07f4 } else { c.pc + 24 })
}

pub(super) fn update_15(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[10].wrapping_add(7);
    let value2 = c.gpr[31].rotate_left(2) & 0xffff_fffc;
    let value3 = value.wrapping_sub(c.gpr[31]);
    let value4 = value3.rotate_left(29) & 0x1fff_ffff;
    let value5 = c.gpr[4].wrapping_add(value2);
    compare(c, (c.gpr[31] as i32).cmp(&(c.gpr[10] as i32)));
    c.ctr = value4;
    c.gpr[0] = value4;
    c.gpr[8] = value2;
    c.gpr[12] = value5;
    Some(if !c.cr_bit(0) { 0x802c_08c4 } else { c.pc + 32 })
}

pub(super) fn update_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<27>::new();
    let field = byte(m, c.gpr[9])?;
    let value = c.gpr[3].wrapping_add(8);
    fields.stage(m, c.gpr[12], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[9].wrapping_add(1))?));
    fields.stage(m, c.gpr[12].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[9].wrapping_add(2))?));
    fields.stage(m, c.gpr[12].wrapping_add(2), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[9].wrapping_add(3))?));
    fields.stage(m, c.gpr[12].wrapping_add(3), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(4), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(5), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(6), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(7), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(8), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(9), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(10), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(11), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(12), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(13), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(14), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(15), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(16), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(17), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(18), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(19), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(20), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(21), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(22), 1, field3)?;
    fields.stage(m, c.gpr[12].wrapping_add(23), 1, field4)?;
    fields.stage(m, c.gpr[12].wrapping_add(24), 1, field)?;
    fields.stage(m, c.gpr[12].wrapping_add(25), 1, field2)?;
    fields.stage(m, c.gpr[12].wrapping_add(26), 1, field3)?;
    fields.commit(m);
    c.gpr[0] = field4;
    c.gpr[3] = value;
    c.gpr[8] = field3;
    c.gpr[10] = field2;
    c.gpr[11] = field;
    Some(c.pc + 128)
}

pub(super) fn update_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[30].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[7].wrapping_sub(c.gpr[6]);
    let sample = double(m, c.gpr[2].wrapping_sub(0x3e60))?;
    let value3 = c.gpr[4].wrapping_add(value);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3e6c))?);
    let value4 = value2 ^ 0x8000_0000;
    c.gpr[0] = value;
    c.gpr[3] = value2;
    c.gpr[23] = value3;
    c.gpr[24] = 0x4330_0000u32;
    c.gpr[25] = value4;
    c.fpr[30][0] = sample;
    c.fpr[31] = [sample2; 2];
    Some(0x802c_0a00)
}

pub(super) fn update_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let value = c.gpr[30].wrapping_sub(c.gpr[27]);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[24])?;
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value2)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, c.gpr[25])?;
    let sample2 = fsubs(sample, c.fpr[30][0]);
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, c.gpr[24])?;
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let sample4 = fsubs(sample3, c.fpr[30][0]);
    let sample5 = ratio(sample2, sample4);
    fields.commit(m);
    compare(c, (c.gpr[26] as i32).cmp(&1i32));
    c.gpr[0] = value2;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    Some(if c.cr_bit(2) { 0x802c_0984 } else { c.pc + 52 })
}

pub(super) fn update_19(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[26] as i32).cmp(&5i32));
    Some(if c.cr_bit(2) { 0x802c_09bc } else { c.pc + 8 })
}

pub(super) fn update_20(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[26] as i32).cmp(&6i32));
    Some(if c.cr_bit(2) { 0x802c_09d0 } else { c.pc + 8 })
}

pub(super) fn update_21(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[1][0]);
    c.fpr[1] = [sample; 2];
    Some(0x802c_09e8)
}

pub(super) fn update_22(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[1][0]);
    let sample2 = fmuls(sample, sample);
    c.fpr[1] = [sample2; 2];
    Some(0x802c_09e8)
}

pub(super) fn update_23(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[1][0]);
    let sample2 = fmuls(sample, sample);
    let sample3 = fmuls(sample2, sample2);
    c.fpr[1] = [sample3; 2];
    Some(0x802c_09e8)
}

pub(super) fn update_24(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[1][0], c.fpr[1][0]);
    let sample2 = fmuls(sample, sample);
    let sample3 = fmuls(sample2, sample2);
    let sample4 = fmuls(sample3, sample3);
    c.fpr[1] = [sample4; 2];
    Some(0x802c_09e8)
}

pub(super) fn update_25(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fsubs(c.fpr[1][0], c.fpr[31][0]);
    let sample2 = -sample;
    let sample3 = fmuls(sample2, sample);
    let sample4 = fadds(c.fpr[31][0], sample3);
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample4; 2];
    Some(0x802c_09e8)
}

pub(super) fn update_26(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[23].wrapping_add(4);
    let value2 = c.gpr[30].wrapping_add(1);
    compare(c, (value2 as i32).cmp(&(c.gpr[31] as i32)));
    c.gpr[23] = value;
    c.gpr[30] = value2;
    Some(if c.cr_bit(0) { 0x802c_0924 } else { c.pc + 16 })
}

pub(super) fn update_27(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(64);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(80))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(64))?;
    c.gpr[11] = value;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdb0, c.pc + 24)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    fields.stage(m, c.gpr[3], 4, 0x8035_0110u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 2, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(6), 2, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(9), 1, 6u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(10), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(11), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(13), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[4] = 6;
    c.gpr[5] = 0;
    c.gpr[6] = 0x8035_0110u32;
    Some(c.lr & !3)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    fields.stage(m, c.gpr[3].wrapping_add(4), 2, c.gpr[4])?;
    fields.stage(m, c.gpr[3], 4, 0x8035_0110u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(6), 2, c.gpr[5])?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(9), 1, c.gpr[6])?;
    fields.stage(m, c.gpr[3].wrapping_add(10), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(11), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(13), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[7] = 0;
    c.gpr[8] = 0x8035_0110u32;
    Some(c.lr & !3)
}

pub(super) fn configure_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    Some(c.lr & !3)
}

pub(super) fn set_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, c.gpr[4])?;
    let field = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?));
    let value = field & 253;
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, value)?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn flush(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(6))?,
    ));
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(9))?));
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = field2;
    c.gpr[5] = field3;
    c.gpr[6] = 0;
    c.gpr[7] = 1;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = field;
    call(c, 0x801c_6ba0, c.pc + 44)
}

pub(super) fn fill_normal_map_sphere(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<17>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(176), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(176);
    fields.stage(m, value.wrapping_add(180), 4, c.lr)?;
    let value2 = value.wrapping_add(96);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(160))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(144))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(128))?;
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(112))?;
    SavedFloat(c.fpr[27]).stage(&mut fields, m, value.wrapping_add(96))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, 0x802d_cd64, c.pc + 60)
}

pub(super) fn fill_normal_map_sphere_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let field = u32::from(half(m, c.gpr[3].wrapping_add(4))?);
    let field2 = u32::from(half(m, c.gpr[3].wrapping_add(6))?);
    let value = field.rotate_left(1) & 1;
    fields.stage(m, c.gpr[1].wrapping_add(32), 4, 0x4330_0000u32)?;
    let value2 = value.wrapping_add(field);
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e60))?,
    ));
    let value3 = ((value2 as i32) >> 1) as u32;
    let value4 = field2.rotate_left(1) & 1;
    let value5 = value3 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, value5)?;
    let value6 = value4.wrapping_add(field2);
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e70))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    let value7 = ((value6 as i32) >> 1) as u32;
    let sample4 = fsubs(sample3, sample);
    let sample5 = fmuls(sample4, sample4);
    fields.commit(m);
    carry(c, (value6 as i32) < 0 && value6 & 1 != 0);
    c.gpr[0] = value6;
    c.gpr[24] = 0;
    c.gpr[25] = value7;
    c.gpr[26] = 0x4330_0000u32;
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = value5;
    c.gpr[29] = field2;
    c.gpr[30] = field;
    c.gpr[31] = value3;
    c.fpr[0][0] = sample3;
    c.fpr[28] = [sample4; 2];
    c.fpr[29][0] = sample;
    c.fpr[30] = [sample5; 2];
    c.fpr[31] = [sample2; 2];
    Some(0x802c_0ddc)
}

pub(super) fn fill_normal_map_sphere_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[24] & 0xffff;
    let value2 = c.gpr[25].wrapping_sub(value);
    let value3 = value2 ^ 0x8000_0000;
    c.gpr[0] = value2;
    c.gpr[23] = 0;
    c.gpr[27] = value3;
    Some(0x802c_0dcc)
}

pub(super) fn fill_normal_map_sphere_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let value = c.gpr[23] & 0xffff;
    fields.stage(m, c.gpr[1].wrapping_add(32), 4, c.gpr[26])?;
    let value2 = value.wrapping_sub(c.gpr[31]);
    let value3 = value2 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(36), 4, value3)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(32))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(44), 4, c.gpr[27])?;
    let sample2 = fsubs(sample, c.fpr[29][0]);
    fields.stage(m, c.gpr[1].wrapping_add(40), 4, c.gpr[26])?;
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(40))?,
    ));
    let sample4 = fmuls(sample2, sample2);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(16),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample5 = fsubs(sample3, c.fpr[29][0]);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(20),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    let sample6 = fmuls(sample5, sample5);
    let sample7 = fadds(sample4, sample6);
    fields.commit(m);
    float_order(c, sample7, c.fpr[30][0]);
    c.gpr[0] = value3;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[27] = [sample7; 2];
    Some(if !c.cr_bit(1) { 0x802c_0d60 } else { c.pc + 72 })
}

pub(super) fn fill_normal_map_sphere_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3e70))?);
    c.fpr[0] = [sample; 2];
    Some(0x802c_0d88)
}

pub(super) fn fill_normal_map_sphere_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fsubs(c.fpr[30][0], c.fpr[27][0]);
    float_order(c, sample, c.fpr[31][0]);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.fpr[1] = [sample; 2];
    Some(c.pc + 12)
}

pub(super) fn fill_normal_map_sphere_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[0][0] = c.fpr[31][0];
    Some(0x802c_0d88)
}

pub(super) fn fill_normal_map_sphere_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = fmuls(c.fpr[28][0], c.fpr[28][0]);
    let sample2 = fsubs(sample, c.fpr[27][0]);
    let sample3 = fmuls(sample2, c.fpr[1][0]);
    let value = c.gpr[1].wrapping_add(16);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(24),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value;
    c.fpr[0] = [sample3; 2];
    call(c, 0x801c_1470, c.pc + 28)
}

pub(super) fn fill_normal_map_sphere_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[1].wrapping_add(16);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(24),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value;
    call(c, 0x801c_1470, c.pc + 16)
}

pub(super) fn fill_normal_map_sphere_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = byte(m, c.gpr[1].wrapping_add(15))?;
    fields.stage(m, c.gpr[1].wrapping_add(12), 1, field)?;
    let value = c.gpr[23] & 0xffff;
    let value2 = c.gpr[24] & 0xffff;
    let value3 = c.gpr[1].wrapping_add(8);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, field2)?;
    fields.commit(m);
    c.gpr[0] = field2;
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = value;
    c.gpr[5] = value2;
    c.gpr[6] = value3;
    call(c, 0x802c_1280, c.pc + 36)
}

pub(super) fn fill_normal_map_sphere_11<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(1);
    let value2 = value & 0xffff;
    compare(c, (value2 as i32).cmp(&(c.gpr[REG2] as i32)));
    c.gpr[0] = value2;
    c.gpr[REG] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn fill_normal_map_sphere_12<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG] & 0xffff;
    compare(c, (value as i32).cmp(&(c.gpr[REG2] as i32)));
    c.gpr[0] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn fill_normal_map_sphere_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(96);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(160))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(144))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(128))?;
    let restored28 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(112))?;
    let restored27 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(96))?;
    c.gpr[11] = value;
    c.fpr[27] = restored27.0;
    c.fpr[28] = restored28.0;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdb0, c.pc + 48)
}

pub(super) fn make_linear_gradient(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[1].wrapping_add(0x144b))?;
    compare(c, (c.gpr[5] as i32).cmp(&115i32));
    c.gpr[23] = c.gpr[10];
    c.gpr[24] = c.gpr[3];
    c.gpr[25] = c.gpr[6];
    c.gpr[26] = c.gpr[7];
    c.gpr[27] = field;
    c.gpr[31] = 0;
    Some(if c.cr_bit(2) { 0x802c_0e6c } else { c.pc + 32 })
}

pub(super) fn make_linear_gradient_2<const OFFSET: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[3].wrapping_add(OFFSET))?);
    c.gpr[REG] = field;
    Some(TARGET)
}

pub(super) fn make_linear_gradient_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].rotate_left(31) & 0x7fff;
    let value2 = c.gpr[1].wrapping_add(0x410);
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = value2;
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = c.gpr[25];
    c.gpr[7] = c.gpr[26];
    c.gpr[28] = value;
    call(c, 0x802c_05e0, c.pc + 28)
}

pub(super) fn make_linear_gradient_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(16);
    let value2 = c.gpr[1].wrapping_add(0x410);
    compare(c, (c.gpr[30] as i32).cmp(&0));
    c.ctr = c.gpr[30];
    c.gpr[4] = value2;
    c.gpr[5] = c.gpr[28];
    c.gpr[6] = value;
    c.gpr[7] = 0;
    Some(if !c.cr_bit(1) { 0x802c_0f64 } else { c.pc + 28 })
}

pub(super) fn make_linear_gradient_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[7].wrapping_sub(c.gpr[28]);
    compare(c, (c.gpr[7] as i32).cmp(&(c.gpr[28] as i32)));
    c.gpr[0] = value;
    Some(if !c.cr_bit(0) { 0x802c_0ee8 } else { c.pc + 12 })
}

pub(super) fn make_linear_gradient_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[5].rotate_left(2) & 0xffff_fffc;
    let field = byte(m, c.gpr[4].wrapping_add(value))?;
    let value2 = c.gpr[7].wrapping_sub(c.gpr[28]);
    fields.stage(m, c.gpr[6], 1, field)?;
    fields.commit(m);
    compare(c, (c.gpr[7] as i32).cmp(&(c.gpr[28] as i32)));
    c.gpr[0] = value2;
    c.gpr[3] = field;
    Some(if !c.cr_bit(0) { 0x802c_0f04 } else { c.pc + 28 })
}

pub(super) fn make_linear_gradient_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[0].rotate_left(2) & 0xffff_fffc;
    let field = byte(m, c.gpr[4].wrapping_add(value))?;
    let value2 = c.gpr[7].wrapping_sub(c.gpr[28]);
    fields.stage(m, c.gpr[6], 1, field)?;
    fields.commit(m);
    compare(c, (c.gpr[7] as i32).cmp(&(c.gpr[28] as i32)));
    c.gpr[0] = value2;
    c.gpr[3] = field;
    Some(if !c.cr_bit(0) { 0x802c_0f04 } else { c.pc + 24 })
}

pub(super) fn make_linear_gradient_8<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[5].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[4].wrapping_add(value);
    let field = byte(m, value2.wrapping_add(OFFSET))?;
    let value3 = c.gpr[7].wrapping_sub(c.gpr[28]);
    fields.stage(m, c.gpr[6].wrapping_add(OFFSET), 1, field)?;
    fields.commit(m);
    compare(c, (c.gpr[7] as i32).cmp(&(c.gpr[28] as i32)));
    c.gpr[0] = value3;
    c.gpr[3] = field;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 32 })
}

pub(super) fn make_linear_gradient_9<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[0].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[4].wrapping_add(value);
    let field = byte(m, value2.wrapping_add(OFFSET))?;
    let value3 = c.gpr[7].wrapping_sub(c.gpr[28]);
    fields.stage(m, c.gpr[6].wrapping_add(OFFSET), 1, field)?;
    fields.commit(m);
    compare(c, (c.gpr[7] as i32).cmp(&(c.gpr[28] as i32)));
    c.gpr[0] = value3;
    c.gpr[3] = field;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 28 })
}

pub(super) fn make_linear_gradient_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[5].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[5].wrapping_add(1);
    let value3 = c.gpr[4].wrapping_add(value);
    let value4 = c.gpr[7].wrapping_add(1);
    let field = byte(m, value3.wrapping_add(3))?;
    fields.stage(m, c.gpr[6].wrapping_add(3), 1, field)?;
    let value5 = c.gpr[6].wrapping_add(4);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field;
    c.gpr[3] = value3;
    c.gpr[5] = value2;
    c.gpr[6] = value5;
    c.gpr[7] = value4;
    Some(if c.ctr != 0 { 0x802c_0ed8 } else { c.pc + 36 })
}

pub(super) fn make_linear_gradient_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[0].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[5].wrapping_add(1);
    let value3 = c.gpr[4].wrapping_add(value);
    let value4 = c.gpr[7].wrapping_add(1);
    let field = byte(m, value3.wrapping_add(3))?;
    fields.stage(m, c.gpr[6].wrapping_add(3), 1, field)?;
    let value5 = c.gpr[6].wrapping_add(4);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field;
    c.gpr[3] = value3;
    c.gpr[5] = value2;
    c.gpr[6] = value5;
    c.gpr[7] = value4;
    Some(if c.ctr != 0 { 0x802c_0ed8 } else { c.pc + 32 })
}

pub(super) fn make_linear_gradient_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    condition(c, (c.gpr[30] as i32).cmp(&0));
    c.gpr[5] = 0;
    Some(if !c.cr_bit(5) { 0x802c_111c } else { c.pc + 12 })
}

pub(super) fn make_linear_gradient_13(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_add(7);
    let value2 = c.gpr[1].wrapping_add(16);
    let value3 = value.rotate_left(29) & 0x1fff_ffff;
    let value4 = c.gpr[1].wrapping_add(0x410);
    compare(c, (c.gpr[6] as i32).cmp(&0));
    c.ctr = value3;
    c.gpr[0] = value3;
    c.gpr[3] = value2;
    c.gpr[4] = value4;
    Some(if !c.cr_bit(1) { 0x802c_10cc } else { c.pc + 28 })
}

pub(super) fn make_linear_gradient_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<15>::new();
    let field = byte(m, c.gpr[3])?;
    let value = c.gpr[5].wrapping_add(8);
    fields.stage(m, c.gpr[4], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(1))?));
    fields.stage(m, c.gpr[4].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(2))?));
    fields.stage(m, c.gpr[4].wrapping_add(2), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(3))?));
    fields.stage(m, c.gpr[4].wrapping_add(3), 1, field4)?;
    let field5 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?));
    fields.stage(m, c.gpr[4].wrapping_add(4), 1, field5)?;
    let field6 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(5))?));
    fields.stage(m, c.gpr[4].wrapping_add(5), 1, field6)?;
    let field7 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(6))?));
    fields.stage(m, c.gpr[4].wrapping_add(6), 1, field7)?;
    let field8 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(7))?));
    fields.stage(m, c.gpr[4].wrapping_add(7), 1, field8)?;
    let field9 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?));
    fields.stage(m, c.gpr[4].wrapping_add(8), 1, field9)?;
    let field10 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(9))?));
    fields.stage(m, c.gpr[4].wrapping_add(9), 1, field10)?;
    let field11 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(10))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(10), 1, field11)?;
    let field12 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(11))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(11), 1, field12)?;
    let field13 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(12))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(12), 1, field13)?;
    let field14 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(13))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(13), 1, field14)?;
    let field15 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(14))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(14), 1, field15)?;
    let field16 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(15))?,
    ));
    fields.commit(m);
    c.gpr[0] = field16;
    c.gpr[5] = value;
    Some(c.pc + 128)
}

pub(super) fn make_linear_gradient_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<16>::new();
    fields.stage(m, c.gpr[4].wrapping_add(15), 1, c.gpr[0])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(16))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(16), 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(17))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(17), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(18))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(18), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(19))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(19), 1, field4)?;
    let field5 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(20))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(20), 1, field5)?;
    let field6 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(21))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(21), 1, field6)?;
    let field7 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(22))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(22), 1, field7)?;
    let field8 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(23))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(23), 1, field8)?;
    let field9 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(24))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(24), 1, field9)?;
    let field10 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(25))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(25), 1, field10)?;
    let field11 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(26))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(26), 1, field11)?;
    let field12 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(27))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(27), 1, field12)?;
    let field13 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(28))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(28), 1, field13)?;
    let field14 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(29))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(29), 1, field14)?;
    let field15 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(30))?,
    ));
    fields.stage(m, c.gpr[4].wrapping_add(30), 1, field15)?;
    let field16 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(31))?,
    ));
    fields.commit(m);
    c.gpr[0] = field16;
    Some(c.pc + 128)
}

pub(super) fn make_linear_gradient_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_add(32);
    fields.stage(m, c.gpr[4].wrapping_add(31), 1, c.gpr[0])?;
    let value2 = c.gpr[4].wrapping_add(32);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    Some(if c.ctr != 0 { 0x802c_0fbc } else { c.pc + 16 })
}

pub(super) fn make_linear_gradient_17(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[1].wrapping_add(16);
    let value3 = c.gpr[1].wrapping_add(0x410);
    let value4 = c.gpr[30].wrapping_sub(c.gpr[5]);
    let value5 = value2.wrapping_add(value);
    let value6 = value3.wrapping_add(value);
    compare(c, (c.gpr[5] as i32).cmp(&(c.gpr[30] as i32)));
    c.ctr = value4;
    c.gpr[0] = value4;
    c.gpr[3] = value5;
    c.gpr[4] = value6;
    c.gpr[6] = value;
    Some(if !c.cr_bit(0) { 0x802c_111c } else { c.pc + 36 })
}

pub(super) fn make_linear_gradient_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let field = byte(m, c.gpr[3])?;
    fields.stage(m, c.gpr[4], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(1))?));
    fields.stage(m, c.gpr[4].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(2))?));
    fields.stage(m, c.gpr[4].wrapping_add(2), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(3))?));
    let value = c.gpr[3].wrapping_add(4);
    fields.stage(m, c.gpr[4].wrapping_add(3), 1, field4)?;
    let value2 = c.gpr[4].wrapping_add(4);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field4;
    c.gpr[3] = value;
    c.gpr[4] = value2;
    Some(if c.ctr != 0 { 0x802c_10f0 } else { c.pc + 44 })
}

pub(super) fn make_linear_gradient_19(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_neg();
    let value2 = value | c.gpr[27];
    let value3 = ((value2 as i32) >> 31) as u32;
    let value4 = c.gpr[25] & !value3;
    let value5 = value4 & 0xffff;
    compare(c, (c.gpr[27] as i32).cmp(&0));
    carry(c, (value2 as i32) < 0 && value2 & 0x7fff_ffff != 0);
    c.gpr[0] = value4;
    c.gpr[28] = value5;
    Some(if c.cr_bit(2) { 0x802c_113c } else { c.pc + 28 })
}

pub(super) fn make_linear_gradient_20(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30] & 0xffff;
    let value2 = c.gpr[1].wrapping_add(0x410);
    c.gpr[26] = value2;
    c.gpr[27] = value;
    Some(0x802c_11ac)
}

pub(super) fn make_linear_gradient_21(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].rotate_left(2) & 0x0003_fffc;
    c.gpr[25] = value;
    c.gpr[30] = 0;
    Some(0x802c_119c)
}

pub(super) fn make_linear_gradient_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[26].wrapping_add(c.gpr[25]))?;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field)?;
    let value = c.gpr[28] & 0xffff;
    let value2 = c.gpr[30] & 0xffff;
    let value3 = c.gpr[1].wrapping_add(12);
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = c.gpr[24];
    c.gpr[4] = value;
    c.gpr[5] = value2;
    c.gpr[6] = value3;
    call(c, 0x802c_1280, c.pc + 28)
}

pub(super) fn make_linear_gradient_23<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(1);
    let value2 = value & 0xffff;
    compare(c, value2.cmp(&c.gpr[REG2]));
    c.gpr[0] = value2;
    c.gpr[REG] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn make_linear_gradient_24<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG] & 0xffff;
    compare(c, value.cmp(&c.gpr[REG2]));
    c.gpr[0] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[30] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x802c_1208 } else { c.pc + 32 })
}

pub(super) fn alloc_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[3].wrapping_add(4))?);
    let field2 = u32::from(half(m, c.gpr[30].wrapping_add(6))?);
    let field3 = byte(m, c.gpr[30].wrapping_add(9))?;
    c.gpr[3] = field;
    c.gpr[5] = field3;
    c.gpr[6] = 0;
    c.gpr[7] = 1;
    c.gpr[31] = c.gpr[4];
    c.gpr[4] = field2;
    call(c, 0x801c_6ba0, c.pc + 28)
}

pub(super) fn alloc_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = byte(m, c.gpr[30].wrapping_add(8))?;
    let value = field | 4;
    fields.stage(m, c.gpr[30].wrapping_add(8), 1, value)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value2 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value2;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn set_color(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(9))?;
    compare(c, (field as i32).cmp(&6i32));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { 0x802c_12a8 } else { c.pc + 12 })
}

pub(super) fn set_color_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[0] as i32).cmp(&22i32));
    Some(if c.cr_bit(2) { 0x802c_12a8 } else { c.pc + 8 })
}

pub(super) fn set_color_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let field = u32::from(half(m, c.gpr[3].wrapping_add(4))?);
    let value = c.gpr[5].rotate_left(30) & 0x3fff;
    let field2 = word(m, c.gpr[3].wrapping_add(16))?;
    let value2 = ((c.gpr[4] as i32) >> 2) as u32;
    let value3 = field.rotate_left(30) & 0x3fff_ffff;
    let value4 = c.gpr[4].rotate_left(1) & 6;
    let value5 = value.wrapping_mul(value3);
    let value6 = c.gpr[5].rotate_left(3) & 24;
    let field3 = byte(m, c.gpr[6].wrapping_add(3))?;
    let value7 = value4.wrapping_add(value6);
    let value8 = value2.wrapping_add(value5);
    let value9 = value8.rotate_left(6) & 0xffff_ffc0;
    let value10 = field2.wrapping_add(value9);
    fields.stage(m, value10.wrapping_add(value7), 1, field3)?;
    let value11 = value10.wrapping_add(value7);
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6])?));
    fields.stage(m, value11.wrapping_add(1), 1, field4)?;
    let field5 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(1))?));
    fields.stage(m, value11.wrapping_add(32), 1, field5)?;
    let field6 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(2))?));
    fields.stage(m, value11.wrapping_add(33), 1, field6)?;
    fields.commit(m);
    carry(c, (c.gpr[4] as i32) < 0 && c.gpr[4] & 3 != 0);
    c.gpr[0] = field6;
    c.gpr[3] = value11;
    c.gpr[4] = value7;
    c.gpr[7] = value;
    c.gpr[8] = value2;
    c.gpr[9] = value4;
    c.gpr[10] = field2;
    Some(c.lr & !3)
}

pub(super) fn set_color_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[3].wrapping_add(4))?);
    let value = c.gpr[5].rotate_left(30) & 0x3fff;
    let value2 = ((c.gpr[4] as i32) >> 3) as u32;
    let value3 = c.gpr[4] & 7;
    let value4 = field.rotate_left(29) & 0x1fff_ffff;
    let value5 = c.gpr[5].rotate_left(3) & 24;
    let value6 = value.wrapping_mul(value4);
    let field2 = word(m, c.gpr[3].wrapping_add(16))?;
    let value7 = value3.wrapping_add(value5);
    let field3 = byte(m, c.gpr[6])?;
    let value8 = value2.wrapping_add(value6);
    let value9 = value8.rotate_left(5) & 0xffff_ffe0;
    let value10 = value9.wrapping_add(value7);
    fields.stage(m, field2.wrapping_add(value10), 1, field3)?;
    fields.commit(m);
    carry(c, (c.gpr[4] as i32) < 0 && c.gpr[4] & 7 != 0);
    c.gpr[0] = value10;
    c.gpr[3] = field2;
    c.gpr[4] = value9;
    c.gpr[5] = field3;
    c.gpr[7] = value;
    c.gpr[8] = value2;
    c.gpr[9] = value3;
    Some(c.lr & !3)
}

pub(super) fn draw_quad_normal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let normal = c.gpr[7] as u8;
    for index in [3, 4, 5, 6] {
        m.write_u8(0xcc00_8000, c.gpr[index] as u8).unwrap();
        m.write_u8(0xcc00_8000, normal).unwrap();
    }
    c.gpr[8] = 0xcc01_0000u32;
    Some(c.lr & !3)
}

pub(super) fn draw_quad_line_strip_normal(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    c.gpr[3] = 176;
    c.gpr[28] = c.gpr[4];
    c.gpr[4] = 0;
    c.gpr[29] = c.gpr[5];
    c.gpr[5] = 5;
    c.gpr[30] = c.gpr[6];
    c.gpr[31] = c.gpr[7];
    call(c, 0x801c_5570, c.pc + 36)
}

pub(super) fn draw_quad_line_strip_normal_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let normal = c.gpr[31] as u8;
    for index in [27, 28, 29, 30, 27] {
        m.write_u8(0xcc00_8000, c.gpr[index] as u8).unwrap();
        m.write_u8(0xcc00_8000, normal).unwrap();
    }
    c.gpr[3] = 0xcc01_0000u32;
    c.gpr[11] = c.gpr[1].wrapping_add(32);
    call(c, 0x802d_cdc0, c.pc + 52)
}

pub(super) fn draw_circle_ypolygon_fan(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<20>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(224), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(224);
    fields.stage(m, value.wrapping_add(228), 4, c.lr)?;
    let value2 = value.wrapping_add(128);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(208))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(192))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(176))?;
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(160))?;
    SavedFloat(c.fpr[27]).stage(&mut fields, m, value.wrapping_add(144))?;
    SavedFloat(c.fpr[26]).stage(&mut fields, m, value.wrapping_add(128))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, 0x802d_cd6c, c.pc + 68)
}

pub(super) fn draw_circle_ypolygon_fan_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<9>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_add(80), 4, 0x4330_0000u32)?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    let value = c.gpr[4].wrapping_add(1);
    fields.stage(m, c.gpr[1].wrapping_add(84), 4, c.gpr[4])?;
    let value2 = c.gpr[1].wrapping_add(68);
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e18))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(80))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e2c))?,
    ));
    let sample5 = fsubs(sample3, sample2);
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e24))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(88), 4, 0x4330_0000u32)?;
    let sample7 = ratio(sample4, sample5);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(68),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(72),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(76),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(56),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(60),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(64),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[0] = 0x4330_0000u32;
    c.gpr[4] = value2;
    c.gpr[5] = value2;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = value;
    c.fpr[0] = [sample6; 2];
    c.fpr[2] = [sample; 2];
    c.fpr[3] = [sample4; 2];
    c.fpr[4] = [sample5; 2];
    c.fpr[26] = [sample7; 2];
    call(c, 0x801c_1160, c.pc + 88)
}

pub(super) fn draw_circle_ypolygon_fan_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(1);
    let value2 = value & 0xffff;
    c.gpr[0] = value;
    c.gpr[3] = 160;
    c.gpr[4] = 0;
    c.gpr[5] = value2;
    call(c, 0x801c_5570, c.pc + 20)
}

pub(super) fn emit_fan_origin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let center = Vertex::read(m, c.gpr[1].wrapping_add(56))?;
    let edge = Vertex::read(m, c.gpr[1].wrapping_add(68))?;
    center.emit(m);
    edge.emit(m);
    compare(c, (c.gpr[31] as i32).cmp(&0));
    c.gpr[25] = 0;
    c.gpr[29] = 0xcc01_0000;
    c.fpr[0] = [edge.x; 2];
    c.fpr[1] = [edge.y; 2];
    c.fpr[2] = [edge.z; 2];
    Some(if !c.cr_bit(1) { 0x802c_16c8 } else { c.pc + 64 })
}

pub(super) fn draw_circle_ypolygon_fan_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = -c.fpr[26][0];
    let sample2 = double(m, c.gpr[2].wrapping_sub(0x3e10))?;
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x3e20))?);
    let value = c.gpr[1].wrapping_add(56);
    let sample4 = single(word(m, c.gpr[2].wrapping_sub(0x3e1c))?);
    let value2 = c.gpr[1].wrapping_add(32);
    let sample5 = single(word(m, c.gpr[2].wrapping_sub(0x3e28))?);
    let value3 = c.gpr[1].wrapping_add(20);
    c.gpr[26] = value3;
    c.gpr[27] = value;
    c.gpr[28] = value2;
    c.fpr[27] = [sample5; 2];
    c.fpr[28][0] = sample;
    c.fpr[29][0] = sample2;
    c.fpr[30] = [sample3; 2];
    c.fpr[31] = [sample4; 2];
    Some(0x802c_16c0)
}

pub(super) fn draw_circle_ypolygon_fan_5<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let sample = fmuls(c.fpr[31][0], c.fpr[1][0]);
    let value = c.gpr[1].wrapping_add(OFFSET);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(OFFSET2),
        4,
        fp::double_to_single(c.fpr[27][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(OFFSET3),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(OFFSET4),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = value;
    c.gpr[5] = value;
    c.fpr[0] = [sample; 2];
    call(c, 0x801c_1160, c.pc + 32)
}

pub(super) fn draw_circle_ypolygon_fan_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let value = c.gpr[25].wrapping_sub(1);
    let sample = single(word(m, c.gpr[1].wrapping_add(52))?);
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(92), 4, value2)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(48))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(88))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(44))?,
    ));
    let sample5 = fsubs(sample3, c.fpr[29][0]);
    fields.vertex(
        m,
        c.gpr[29].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[29].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample6 = fmuls(c.fpr[28][0], sample5);
    fields.vertex(
        m,
        c.gpr[29].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample7 = fmuls(c.fpr[30][0], sample6);
    fields.commit(m);
    c.gpr[0] = value2;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample7; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample; 2];
    call(c, 0x8023_7c40, c.pc + 56)
}

pub(super) fn draw_circle_ypolygon_fan_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[25].wrapping_sub(1);
    let sample = fmuls(c.fpr[31][0], c.fpr[1][0]);
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(84), 4, value2)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(80))?,
    ));
    let sample3 = fsubs(sample2, c.fpr[29][0]);
    let sample4 = fmuls(c.fpr[28][0], sample3);
    let sample5 = fmuls(c.fpr[30][0], sample4);
    fields.commit(m);
    c.gpr[0] = value2;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    c.fpr[26] = [sample; 2];
    call(c, 0x8023_7bd0, c.pc + 36)
}

pub(super) fn draw_circle_ypolygon_fan_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let value = c.gpr[25].wrapping_add(1);
    let sample = fmuls(c.fpr[31][0], c.fpr[1][0]);
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(92), 4, value2)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(88))?,
    ));
    fields.stage(
        m,
        c.gpr[1].wrapping_add(32),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample3 = fsubs(sample2, c.fpr[29][0]);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(36),
        4,
        fp::double_to_single(c.fpr[27][0].to_bits()),
    )?;
    let sample4 = fmuls(c.fpr[28][0], sample3);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(40),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    let sample5 = fmuls(c.fpr[30][0], sample4);
    fields.commit(m);
    c.gpr[0] = value2;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    call(c, 0x8023_7c40, c.pc + 48)
}

pub(super) fn draw_circle_ypolygon_fan_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[25].wrapping_add(1);
    let sample = fmuls(c.fpr[31][0], c.fpr[1][0]);
    let value2 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(84), 4, value2)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(80))?,
    ));
    let sample3 = fsubs(sample2, c.fpr[29][0]);
    let sample4 = fmuls(c.fpr[28][0], sample3);
    let sample5 = fmuls(c.fpr[30][0], sample4);
    fields.commit(m);
    c.gpr[0] = value2;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    c.fpr[26] = [sample; 2];
    call(c, 0x8023_7bd0, c.pc + 36)
}

pub(super) fn draw_circle_ypolygon_fan_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    paired(c, true, true)?;
    let sample = single(word(m, c.gpr[28])?);
    let sample2 = single(word(m, c.gpr[28].wrapping_add(4))?);
    let value = c.gpr[1].wrapping_add(20);
    let sample3 = single(word(m, c.gpr[27])?);
    let sample4 = single(word(m, c.gpr[27].wrapping_add(4))?);
    let value2 = c.gpr[1].wrapping_add(32);
    let sample5 = single(word(m, c.gpr[26])?);
    let sample6 = single(word(m, c.gpr[26].wrapping_add(4))?);
    let value3 = c.gpr[1].wrapping_add(8);
    let sample7 = fsubs(sample, sample3);
    let sample8 = fsubs(sample2, sample4);
    let sample9 = single(word(m, c.gpr[28].wrapping_add(8))?);
    let sample10 = fsubs(sample5, sample3);
    let sample11 = fsubs(sample6, sample4);
    let sample12 = single(word(m, c.gpr[27].wrapping_add(8))?);
    fields.stage(m, c.gpr[28], 4, fp::double_to_single(sample7.to_bits()))?;
    fields.stage(
        m,
        c.gpr[28].wrapping_add(4),
        4,
        fp::double_to_single(sample8.to_bits()),
    )?;
    let sample13 = fsubs(sample9, sample12);
    let sample14 = fsubs(1.0f64, 1.0f64);
    let sample15 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[26].wrapping_add(8))?,
    ));
    fields.stage(m, c.gpr[26], 4, fp::double_to_single(sample10.to_bits()))?;
    fields.stage(
        m,
        c.gpr[26].wrapping_add(4),
        4,
        fp::double_to_single(sample11.to_bits()),
    )?;
    let sample16 = fsubs(sample15, sample12);
    let sample17 = fsubs(1.0f64, 1.0f64);
    fields.stage(
        m,
        c.gpr[28].wrapping_add(8),
        4,
        fp::double_to_single(sample13.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[26].wrapping_add(8),
        4,
        fp::double_to_single(sample16.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = value3;
    c.fpr[0][0] = sample13;
    c.fpr[0][1] = sample14;
    c.fpr[1][0] = sample12;
    c.fpr[1][1] = 1.0f64;
    c.fpr[2][0] = sample9;
    c.fpr[2][1] = 1.0f64;
    c.fpr[3][0] = sample16;
    c.fpr[3][1] = sample17;
    c.fpr[4][0] = sample15;
    c.fpr[4][1] = 1.0f64;
    call(c, 0x801c_1530, c.pc + 72)
}

pub(super) fn draw_circle_ypolygon_fan_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(16))?);
    let value = c.gpr[25].wrapping_add(1);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(12))?);
    let sample3 = single(word(m, c.gpr[1].wrapping_add(8))?);
    fields.vertex(
        m,
        c.gpr[29].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[29].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[29].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&(c.gpr[31] as i32)));
    c.gpr[25] = value;
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    Some(if c.cr_bit(0) { 0x802c_1514 } else { c.pc + 36 })
}

pub(super) fn draw_circle_ypolygon_fan_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(128);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(208))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(192))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(176))?;
    let restored28 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(160))?;
    let restored27 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(144))?;
    let restored26 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(128))?;
    c.gpr[11] = value;
    c.fpr[26] = restored26.0;
    c.fpr[27] = restored27.0;
    c.fpr[28] = restored28.0;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdb8, c.pc + 56)
}

pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { 0x802c_1734 } else { c.pc + 28 })
}

pub(super) fn initialize_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0x8035_0120u32;
    c.gpr[5] = 4;
    c.gpr[6] = 4;
    c.gpr[7] = 22;
    c.gpr[8] = 1;
    c.gpr[9] = 1;
    c.gpr[10] = 0;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = 0x8042_4678u32;
    c.gpr[31] = 0x8042_0000u32;
    call(c, 0x801c_6d90, c.pc + 48)
}

pub(super) fn initialize_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_4648u32;
    call(c, 0x801c_04d0, c.pc + 12)
}

pub(super) mod table;
