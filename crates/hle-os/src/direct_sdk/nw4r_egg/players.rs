//! Checked E1 players handlers.
use super::*;

pub(super) fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    Some(if c.cr_bit(2) { 0x8026_a0e4 } else { c.pc + 24 })
}

pub(super) fn create_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(3);
    let value2 = c.gpr[27].wrapping_add(c.gpr[28]);
    let value3 = value & 0xffff_fffc;
    compare(c, value3.cmp(&value2));
    c.gpr[0] = value;
    c.gpr[3] = value3;
    c.gpr[4] = value2;
    Some(if !c.cr_bit(1) { 0x8026_a100 } else { c.pc + 20 })
}

pub(super) fn create_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_sub(c.gpr[3]);
    c.gpr[4] = value;
    c.gpr[5] = 0;
    call(c, 0x801d_4b80, c.pc + 12)
}

pub(super) fn create_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[26], 4, c.gpr[3])?;
    fields.commit(m);
    compare(c, (c.gpr[3] as i32).cmp(&0));
    Some(if !c.cr_bit(2) { 0x8026_a120 } else { c.pc + 12 })
}

pub(super) fn create_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 20;
    c.gpr[5] = 4;
    call(c, 0x801d_4c40, c.pc + 12)
}

pub(super) fn create_6<const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    let value = c.gpr[3].wrapping_add(12);
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, value)?;
    let value2 = c.gpr[REG].wrapping_add(8);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, value2)?;
    let value3 = c.gpr[REG].wrapping_add(4);
    let value4 = c.gpr[1].wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[3] = value3;
    c.gpr[4] = value4;
    call(c, 0x8022_9160, c.pc + 56)
}

pub(super) fn alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_add(31);
    let value2 = value & 0xffff_ffe0;
    let field = word(m, c.gpr[3])?;
    let value3 = value2.wrapping_add(32);
    c.gpr[0] = value;
    c.gpr[7] = value2;
    c.gpr[27] = c.gpr[3];
    c.gpr[3] = field;
    c.gpr[28] = c.gpr[4];
    c.gpr[4] = value3;
    c.gpr[29] = c.gpr[5];
    c.gpr[5] = 32;
    c.gpr[30] = c.gpr[6];
    call(c, 0x801d_4c40, c.pc + 40)
}

pub(super) fn alloc_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(32);
    c.gpr[5] = c.gpr[3];
    c.gpr[31] = value;
    Some(if c.cr_bit(2) { 0x8026_a314 } else { c.pc + 12 })
}

pub(super) fn alloc_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, c.gpr[28])?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, c.gpr[30])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[27].wrapping_add(12))?);
    let value = c.gpr[1].wrapping_add(8);
    let value2 = field.wrapping_add(12);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, value2)?;
    let value3 = field.wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[3] = value3;
    c.gpr[4] = value;
    call(c, 0x8022_9160, c.pc + 52)
}

pub(super) fn save_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = field2;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = field;
    call(c, 0x801d_4e80, c.pc + 32)
}

pub(super) fn save_state_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31])?;
    c.gpr[3] = field;
    c.gpr[4] = 20;
    c.gpr[5] = 4;
    call(c, 0x801d_4c40, c.pc + 16)
}

pub(super) fn save_state_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(4))?;
    let value = field.wrapping_sub(1);
    let field2 = word(m, c.gpr[1].wrapping_add(36))?;
    let field3 = word(m, c.gpr[1].wrapping_add(28))?;
    let value2 = c.gpr[1].wrapping_add(32);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value2;
    c.gpr[3] = value;
    c.gpr[31] = field3;
    Some(c.lr & !3)
}

pub(super) fn process_effect_channels(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(12))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[4] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x8026_b5a8 } else { c.pc + 28 })
}

pub(super) fn process_effect_channels_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = word(m, c.gpr[5])?;
    let value = c.gpr[1].wrapping_add(8);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, field)?;
    let value2 = c.gpr[4].wrapping_add(44);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[5].wrapping_add(4))?);
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[5].wrapping_add(8))?);
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, field3)?;
    fields.commit(m);
    c.gpr[0] = field3;
    c.gpr[3] = value;
    c.gpr[4] = value2;
    call(c, 0x801a_5c10, c.pc + 36)
}

pub(super) fn create_impl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = c.gpr[6];
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 48)
}

pub(super) fn create_impl_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(3);
    let value2 = c.gpr[30].wrapping_add(3);
    let value3 = value & 0xffff_fffc;
    let value4 = value3.wrapping_sub(c.gpr[28]);
    let value5 = value2 & 0xffff_fffc;
    let value6 = c.gpr[29].wrapping_sub(value4);
    let value7 = value6.checked_div(value5).unwrap_or(0);
    compare(c, (value7 as i32).cmp(&0));
    c.gpr[0] = value6;
    c.gpr[4] = value5;
    c.gpr[6] = value3;
    c.gpr[7] = 0;
    c.gpr[30] = value7;
    Some(if c.cr_bit(2) { 0x8026_d97c } else { c.pc + 36 })
}

pub(super) fn create_impl_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_sub(8);
    compare(c, c.gpr[30].cmp(&8u32));
    c.gpr[5] = value;
    Some(if !c.cr_bit(1) { 0x8026_d958 } else { c.pc + 12 })
}

pub(super) fn create_impl_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].wrapping_add(7);
    let value2 = value.rotate_left(29) & 0x1fff_ffff;
    compare(c, c.gpr[5].cmp(&0u32));
    c.ctr = value2;
    c.gpr[0] = value2;
    Some(if !c.cr_bit(1) { 0x8026_d958 } else { c.pc + 20 })
}

pub(super) fn create_impl_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<16>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, c.gpr[6], 4, field)?;
    let value = c.gpr[7].wrapping_add(8);
    fields.stage(m, c.gpr[31], 4, c.gpr[6])?;
    let value2 = c.gpr[6].wrapping_add(c.gpr[4]);
    fields.stage(m, value2, 4, c.gpr[6])?;
    fields.stage(m, c.gpr[31], 4, value2)?;
    let value3 = value2.wrapping_add(c.gpr[4]);
    fields.stage(m, value3, 4, value2)?;
    fields.stage(m, c.gpr[31], 4, value3)?;
    let value4 = value3.wrapping_add(c.gpr[4]);
    fields.stage(m, value4, 4, value3)?;
    fields.stage(m, c.gpr[31], 4, value4)?;
    let value5 = value4.wrapping_add(c.gpr[4]);
    fields.stage(m, value5, 4, value4)?;
    fields.stage(m, c.gpr[31], 4, value5)?;
    let value6 = value5.wrapping_add(c.gpr[4]);
    fields.stage(m, value6, 4, value5)?;
    fields.stage(m, c.gpr[31], 4, value6)?;
    let value7 = value6.wrapping_add(c.gpr[4]);
    fields.stage(m, value7, 4, value6)?;
    fields.stage(m, c.gpr[31], 4, value7)?;
    fields.stage(m, value7.wrapping_add(c.gpr[4]), 4, value7)?;
    let value8 = value7.wrapping_add(c.gpr[4]);
    fields.stage(m, c.gpr[31], 4, value8)?;
    let value9 = value8.wrapping_add(c.gpr[4]);
    fields.commit(m);
    c.gpr[0] = value7;
    c.gpr[5] = value6;
    c.gpr[7] = value;
    c.gpr[8] = c.gpr[6];
    c.gpr[6] = value9;
    Some(c.pc + 128)
}

pub(super) fn create_impl_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_sub(c.gpr[7]);
    compare(c, c.gpr[7].cmp(&c.gpr[30]));
    c.ctr = value;
    c.gpr[0] = value;
    Some(if !c.cr_bit(0) { 0x8026_d97c } else { c.pc + 16 })
}

pub(super) fn create_impl_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, c.gpr[6], 4, field)?;
    fields.stage(m, c.gpr[31], 4, c.gpr[6])?;
    let value = c.gpr[6].wrapping_add(c.gpr[4]);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field;
    c.gpr[6] = value;
    Some(if c.ctr != 0 { 0x8026_d968 } else { c.pc + 20 })
}

pub(super) fn alloc_impl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31])?;
    fields.stage(m, c.gpr[30], 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    call(c, 0x801b_1180, c.pc + 12)
}

pub(super) fn alloc_impl_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let field2 = word(m, c.gpr[1].wrapping_add(12))?;
    let field3 = word(m, c.gpr[1].wrapping_add(8))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn free_impl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[30])?;
    fields.stage(m, c.gpr[31], 4, field)?;
    fields.stage(m, c.gpr[30], 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = field;
    call(c, 0x801b_1180, c.pc + 16)
}

pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(16))?);
    fields.commit(m);
    compare(c, field2.cmp(&field));
    c.gpr[1] = value;
    c.gpr[5] = field2;
    c.gpr[6] = field;
    Some(if !c.cr_bit(0) { 0x8026_dbd4 } else { c.pc + 20 })
}

pub(super) fn update_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let value = c.gpr[4] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x46d0))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, 0x4330_0000u32)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x46d8))?,
    ));
    let sample5 = fsubs(sample3, sample);
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(20))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(24), 4, 0x4330_0000u32)?;
    let sample7 = fmuls(sample2, sample5);
    let sample8 = ratio(sample7, sample4);
    let sample9 = fadds(sample6, sample8);
    let sample10 = f64::from_bits(fp::to_int_bits(sample9, 1));
    fields.stage(m, c.gpr[1].wrapping_add(16), 8, sample10.to_bits())?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value2 = field ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(28), 4, value2)?;
    let sample11 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(24))?,
    ));
    let sample12 = fsubs(sample11, sample);
    let sample13 = fsubs(sample9, sample12);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(20),
        4,
        fp::double_to_single(sample13.to_bits()),
    )?;
    let value3 = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[1] = value3;
    c.gpr[4] = value;
    c.fpr[0] = [sample13; 2];
    c.fpr[1] = [sample9; 2];
    c.fpr[2] = [sample7; 2];
    c.fpr[3] = [sample5; 2];
    c.fpr[4][0] = sample;
    Some(c.lr & !3)
}

pub(super) fn get_value(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x46e0))?);
    let sample2 = single(word(m, c.gpr[3])?);
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.commit(m);
    float_order(c, sample, sample2);
    c.gpr[1] = value;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(if !c.cr_bit(2) { 0x8026_dc58 } else { c.pc + 20 })
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31], 4, 0x8034_ec90u32)?;
    let value = c.gpr[31].wrapping_add(0x10c);
    fields.stage(m, c.gpr[31].wrapping_add(0x108), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = value;
    call(c, 0x8027_5d40, c.pc + 28)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[31].wrapping_add(0x108);
    fields.stage(m, c.gpr[31], 4, 0x8034_ef68u32)?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = 0x8034_ef68u32;
    call(c, 0x8027_5d40, c.pc + 20)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<13>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3], 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(1), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(2), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(3), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(5), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(56), 4, 0u32)?;
    let value2 = c.gpr[3].wrapping_add(64);
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x801a_b2e0, c.pc + 72)
}

pub(super) fn update_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(5))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn update_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[3].wrapping_add(16))?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = field;
    Some(0x8027_0370)
}

pub(super) fn update_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(0x8027_0370)
}

pub(super) fn remote_speaker_exec_command(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[3].wrapping_add(4), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(5), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(52))?);
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = field;
    c.gpr[4] = 1;
    c.gpr[5] = 0x8027_0720u32;
    Some(0x801e_1e20)
}

pub(super) fn remote_speaker_exec_command_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[3].wrapping_add(4), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(5), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 3u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(52))?);
    fields.commit(m);
    c.gpr[0] = 3;
    c.gpr[3] = field;
    c.gpr[4] = 4;
    c.gpr[5] = 0x8027_0830u32;
    c.gpr[6] = 1;
    Some(0x801e_1e20)
}

pub(super) fn update_stream_data(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(8))?;
    compare(c, (field as i32).cmp(&4i32));
    c.gpr[0] = field;
    c.gpr[25] = c.gpr[4];
    c.gpr[29] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8027_0700 } else { c.pc + 20 })
}

pub(super) fn update_stream_data_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[25])?;
    compare(c, (field as i32).cmp(&0));
    c.ctr = 2;
    c.gpr[0] = field;
    c.gpr[4] = 0;
    c.gpr[5] = 1;
    c.gpr[6] = c.gpr[25];
    Some(if c.cr_bit(2) { 0x8027_0474 } else { c.pc + 36 })
}

pub(super) fn update_stream_data_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_add(40);
    let value2 = c.gpr[4].wrapping_add(9);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[4] = value2;
    c.gpr[6] = value;
    Some(if c.ctr != 0 { 0x8027_0460 } else { c.pc + 12 })
}

pub(super) fn update_stream_data_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(1))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[26] = 0;
    c.gpr[30] = 0;
    Some(if !c.cr_bit(2) { 0x8027_0564 } else { c.pc + 20 })
}

pub(super) fn update_stream_data_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[29].wrapping_add(1), 1, c.gpr[30])?;
    let value = c.gpr[1].wrapping_add(64);
    fields.commit(m);
    c.gpr[11] = value;
    call(c, 0x802d_cdb8, c.pc + 12)
}

pub(super) fn speaker_on_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(3), 1, 1u32)?;
    let value = c.gpr[3].wrapping_add(20);
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = value;
    c.gpr[4] = 0;
    c.gpr[5] = 32;
    call(c, 0x8000_46b4, c.pc + 24)
}

pub(super) fn speaker_on_callback_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(8), 4, 2u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(16), 4, 2u32)?;
    fields.commit(m);
    c.gpr[0] = 2;
    Some(0x8027_07c8)
}

pub(super) fn speaker_on_callback_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(5), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn speaker_play_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 4u32)?;
    fields.commit(m);
    c.gpr[0] = 4;
    Some(0x8027_08bc)
}

pub(super) fn speaker_play_callback_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[30] as i32).cmp(&(0xffff_fffeu32 as i32)));
    Some(if c.cr_bit(2) { 0x8027_08f4 } else { c.pc + 8 })
}

pub(super) fn speaker_play_callback_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.ctr = c.gpr[12];
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    call(c, c.ctr & !3, c.pc + 16)
}

pub(super) fn speaker_play_callback_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(56), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(5), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn get_instance<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(OFFSET3), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(OFFSET4), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(OFFSET5), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4958))?,
    ));
    let value2 = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 36 })
}

pub(super) fn get_instance_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, 0x803f_c990u32, 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x803f_c9c8u32;
    c.gpr[29] = 0x803f_c9c8u32;
    c.gpr[30] = 0x803f_c990u32;
    c.gpr[31] = 0x803f_cc68u32;
    call(c, 0x8027_0120, c.pc + 32)
}

pub(super) fn get_instance_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(168);
    compare(c, value.cmp(&c.gpr[31]));
    c.gpr[29] = value;
    Some(if c.cr_bit(0) { 0x8027_0b0c } else { c.pc + 12 })
}

pub(super) fn get_instance_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[30].wrapping_add(108), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(0x114), 4, 1u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(0x1bc), 4, 2u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(0x264), 4, 3u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x4958), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_c990u32;
    c.gpr[4] = 1;
    c.gpr[5] = 0;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn get_instance_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(28))?;
    let field2 = word(m, c.gpr[1].wrapping_add(24))?;
    let field3 = word(m, c.gpr[1].wrapping_add(20))?;
    let field4 = word(m, c.gpr[1].wrapping_add(36))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_c990u32;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn setup(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3])?));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8027_0c08 } else { c.pc + 32 })
}

pub(super) fn setup_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, 0x8000_00f8u32)?;
    let value = field.rotate_left(30) & 0x3fff_ffff;
    let value2 = ((u64::from(0x431b_de83u32) * u64::from(value)) >> 32) as u32;
    let value3 = c.gpr[31].wrapping_add(8);
    let value4 = value2.rotate_left(17) & 0x0001_ffff;
    let value5 = value4.wrapping_mul(0x0065_b9abu32);
    let value6 = ((u64::from(0x1062_4dd3u32) * u64::from(value5)) >> 32) as u32;
    let value7 = value6.rotate_left(23) & 0x007f_ffff;
    c.gpr[0] = value6;
    c.gpr[5] = c.gpr[3];
    c.gpr[3] = value3;
    c.gpr[6] = c.gpr[4];
    c.gpr[4] = value4;
    c.gpr[7] = 0;
    c.gpr[8] = value7;
    c.gpr[9] = 0x8027_0c20u32;
    c.gpr[10] = 0x1062_4dd3u32;
    call(c, 0x801a_b5b0, c.pc + 84)
}

pub(super) fn setup_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31], 1, 1u32)?;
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

pub(super) fn remote_speaker_alarm_proc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0x803f_c990u32;
    call(c, 0x801a_2020, c.pc + 12)
}

pub(super) fn remote_speaker_alarm_proc_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&40i32));
    Some(if c.cr_bit(0) { 0x8027_0cfc } else { c.pc + 8 })
}

pub(super) fn remote_speaker_alarm_proc_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(56);
    let field = word(m, c.gpr[30].wrapping_add(64))?;
    compare(c, (field as i32).cmp(&4i32));
    c.gpr[0] = field;
    c.gpr[29] = value;
    c.gpr[31] = 0;
    Some(if !c.cr_bit(2) { 0x8027_0cd8 } else { c.pc + 20 })
}

pub(super) fn remote_speaker_alarm_proc_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(64))?;
    compare(c, (field as i32).cmp(&4i32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_0cd8 } else { c.pc + 12 })
}

pub(super) fn remote_speaker_alarm_proc_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = value;
    c.gpr[5] = 40;
    call(c, 0x801a_2050, c.pc + 16)
}

pub(super) fn remote_speaker_alarm_proc_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(1);
    let value2 = c.gpr[29].wrapping_add(168);
    let value3 = c.gpr[30].wrapping_add(168);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[29] = value2;
    c.gpr[30] = value3;
    c.gpr[31] = value;
    Some(if c.cr_bit(0) { 0x8027_0cb0 } else { c.pc + 20 })
}

pub(super) fn init_seq_player(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<16>::new();
    fields.stage(m, 0x803f_cc68u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc6au32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc6cu32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc6eu32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc70u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc72u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc74u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc76u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc78u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc7au32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc7cu32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc7eu32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc80u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc82u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc84u32, 2, 0xffff_ffffu32)?;
    fields.stage(m, 0x803f_cc86u32, 2, 0xffff_ffffu32)?;
    fields.commit(m);
    c.gpr[0] = 0xffff_ffffu32;
    c.gpr[3] = 0x803f_cc68u32;
    Some(c.lr & !3)
}

pub(super) fn parse_next_tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[24].wrapping_add(0u32);
    let field = word(m, value.wrapping_add(0x100))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[26] = 0;
    c.gpr[27] = 0;
    c.gpr[28] = field;
    c.gpr[29] = value;
    c.gpr[30] = 0;
    c.gpr[31] = 0;
    Some(if c.cr_bit(2) { 0x8027_1c88 } else { c.pc + 32 })
}

pub(super) fn parse_next_tick_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[24].wrapping_add(c.gpr[31]);
    let field = word(m, value.wrapping_add(0x100))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[28] = field;
    c.gpr[29] = value;
    Some(if c.cr_bit(2) { 0x8027_1c88 } else { c.pc + 16 })
}

pub(super) fn parse_next_tick_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[26].wrapping_add(1);
    let value2 = c.gpr[31].wrapping_add(4);
    compare(c, (value as i32).cmp(&16i32));
    c.gpr[26] = value;
    c.gpr[27] = 1;
    c.gpr[31] = value2;
    Some(if c.cr_bit(0) { 0x8027_1be8 } else { c.pc + 20 })
}

pub(super) fn parse_next_tick_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[26].wrapping_add(1);
    let value2 = c.gpr[31].wrapping_add(4);
    compare(c, (value as i32).cmp(&16i32));
    c.gpr[26] = value;
    c.gpr[31] = value2;
    Some(if c.cr_bit(0) { 0x8027_1be8 } else { c.pc + 16 })
}

pub(super) fn parse_next_tick_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(48);
    c.gpr[3] = 0;
    c.gpr[11] = value;
    call(c, 0x802d_cdb4, c.pc + 12)
}

pub(super) fn step_sequence_tracks(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[30].wrapping_add(224))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x468c))?);
    float_order(c, sample, sample2);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(if !c.cr_bit(1) { 0x8027_1da4 } else { c.pc + 16 })
}

pub(super) fn step_sequence_tracks_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, 0i32.cmp(&15i32));
    c.gpr[31] = 0;
    Some(if !c.cr_bit(1) { 0x8027_1ddc } else { c.pc + 12 })
}

pub(super) fn step_sequence_tracks_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[31] as i32).cmp(&15i32));
    Some(if !c.cr_bit(1) { 0x8027_1ddc } else { c.pc + 8 })
}

pub(super) fn step_sequence_tracks_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(1);
    let value2 = c.gpr[30].wrapping_add(4);
    compare(c, (value as i32).cmp(&16i32));
    c.gpr[30] = value2;
    c.gpr[31] = value;
    Some(if c.cr_bit(0) { 0x8027_1dcc } else { c.pc + 16 })
}

pub(super) fn update_tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<23>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(112), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(112);
    fields.stage(m, value.wrapping_add(116), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(96))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(80))?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x468c))?,
    ));
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(64))?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4680))?,
    ));
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(48))?;
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4688))?,
    ));
    SavedFloat(c.fpr[27]).stage(&mut fields, m, value.wrapping_add(32))?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(234))?,
    ));
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(236))?,
    ));
    fields.stage(m, value.wrapping_add(8), 4, 0x4330_0000u32)?;
    let value2 = field.wrapping_mul(field2);
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(212))?,
    ));
    let value3 = value2 ^ 0x8000_0000;
    fields.stage(m, value.wrapping_add(12), 4, value3)?;
    let sample5 = f64::from_bits(u64::from_be_bytes(fields.read(m, value.wrapping_add(8))?));
    let sample6 = fsubs(sample5, sample3);
    let sample7 = fmuls(sample4, sample6);
    fields.commit(m);
    c.gpr[0] = value3;
    c.gpr[1] = value;
    c.gpr[5] = field;
    c.gpr[30] = 0x4330_0000u32;
    c.gpr[31] = c.gpr[3];
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample6; 2];
    c.fpr[28][0] = sample3;
    c.fpr[29] = [sample2; 2];
    c.fpr[30] = [sample; 2];
    Some(c.pc + 128)
}

pub(super) fn update_tick_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = ratio(c.fpr[0][0], c.fpr[29][0]);
    float_order(c, c.fpr[30][0], sample);
    c.fpr[1] = [sample; 2];
    Some(if c.cr_bit(2) { 0x8027_204c } else { c.pc + 12 })
}

pub(super) fn update_tick_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(216))?);
    let value = c.gpr[4] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value)?;
    let sample2 = ratio(sample, c.fpr[1][0]);
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4690))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[30])?;
    let sample4 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample5 = fsubs(sample4, c.fpr[28][0]);
    fields.commit(m);
    c.gpr[0] = value;
    c.fpr[0][0] = sample4;
    c.fpr[0][1] = sample;
    c.fpr[2] = [sample2; 2];
    c.fpr[27] = [sample5; 2];
    c.fpr[31] = [sample3; 2];
    Some(0x8027_2038)
}

pub(super) fn update_tick_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fsubs(c.fpr[27][0], c.fpr[2][0]);
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 1;
    c.fpr[27] = [sample; 2];
    call(c, 0x8027_1bb0, c.pc + 16)
}

pub(super) fn update_tick_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let field = byte(m, c.gpr[31].wrapping_add(234))?;
    let field2 = u32::from(half(m, c.gpr[31].wrapping_add(236))?);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[30])?;
    let value = field.wrapping_mul(field2);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(0x160))?);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(212))?,
    ));
    let value2 = field3.wrapping_add(1);
    fields.stage(m, c.gpr[31].wrapping_add(0x160), 4, value2)?;
    let value3 = value ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value3)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let sample3 = fsubs(sample2, c.fpr[28][0]);
    let sample4 = fmuls(sample, sample3);
    let sample5 = ratio(sample4, c.fpr[29][0]);
    fields.commit(m);
    float_order(c, c.fpr[30][0], sample5);
    c.gpr[0] = value3;
    c.gpr[3] = value2;
    c.gpr[4] = field3;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    Some(if c.cr_bit(2) { 0x8027_204c } else { c.pc + 64 })
}

pub(super) mod table;
