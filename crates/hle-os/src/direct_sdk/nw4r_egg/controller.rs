//! Checked E1 controller handlers.
use super::*;

pub(super) fn update_pad_state(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6].wrapping_add(4);
    let value2 = c.gpr[7].wrapping_add(4);
    let value3 = c.gpr[8].wrapping_add(4);
    let value4 = c.gpr[9].wrapping_add(4);
    let value5 = c.gpr[11].wrapping_add(1);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[6] = value;
    c.gpr[7] = value2;
    c.gpr[8] = value3;
    c.gpr[9] = value4;
    c.gpr[11] = value5;
    Some(if c.ctr != 0 { 0x802b_cfa8 } else { c.pc + 24 })
}

pub(super) fn update_pad_state_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(0xb4c);
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = value;
    c.gpr[5] = 1;
    call(c, 0x802b_c9e0, c.pc + 16)
}

pub(super) fn update_pad_state_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(24))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[29] = 1;
    Some(if c.cr_bit(2) { 0x802b_d0dc } else { c.pc + 16 })
}

pub(super) fn update_pad_state_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(40))?);
    let sample2 = single(word(m, c.gpr[31].wrapping_add(36))?);
    let sample3 = single(word(m, c.gpr[31].wrapping_add(0xb24))?);
    let sample4 = single(word(m, c.gpr[31].wrapping_add(0xb20))?);
    let sample5 = fsubs(sample3, sample);
    let sample6 = single(word(m, c.gpr[31].wrapping_add(44))?);
    let sample7 = fsubs(sample4, sample2);
    let sample8 = single(word(m, c.gpr[31].wrapping_add(0xb28))?);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(32),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample9 = fsubs(sample8, sample6);
    let sample10 = fmuls(sample7, sample7);
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f00))?,
    ));
    let sample12 = fmuls(sample5, sample5);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(36),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample13 = fmuls(sample9, sample9);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(40),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let sample14 = fadds(sample10, sample12);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(44),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let sample15 = fadds(sample13, sample14);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(48),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(52),
        4,
        fp::double_to_single(sample9.to_bits()),
    )?;
    fields.commit(m);
    float_order(c, sample15, sample11);
    c.fpr[0] = [sample11; 2];
    c.fpr[1] = [sample15; 2];
    c.fpr[2] = [sample10; 2];
    c.fpr[3] = [sample13; 2];
    c.fpr[4] = [sample; 2];
    c.fpr[5] = [sample6; 2];
    c.fpr[6] = [sample9; 2];
    c.fpr[7] = [sample5; 2];
    c.fpr[8] = [sample7; 2];
    Some(if !c.cr_bit(1) { 0x802b_d144 } else { c.pc + 92 })
}

pub(super) fn update_pad_state_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(0xb30))?);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(20))?);
    let sample3 = single(word(m, c.gpr[31].wrapping_add(0xb2c))?);
    let sample4 = fsubs(sample, sample2);
    let sample5 = single(word(m, c.gpr[1].wrapping_add(16))?);
    let sample6 = single(word(m, c.gpr[2].wrapping_sub(0x3efc))?);
    let sample7 = fsubs(sample3, sample5);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(28),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    let sample8 = fmuls(sample4, sample4);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(24),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let sample9 = fmuls(sample7, sample7);
    let sample10 = fadds(sample9, sample8);
    fields.commit(m);
    float_order(c, sample10, sample6);
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample10; 2];
    c.fpr[2] = [sample9; 2];
    c.fpr[3] = [sample4; 2];
    Some(if !c.cr_bit(1) { 0x802b_d194 } else { c.pc + 56 })
}

pub(super) fn update_pad_state_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(0xb34))?;
    compare(c, field.cmp(&0x0003_4bc0u32));
    c.gpr[0] = 0x0003_4bc0u32;
    c.gpr[3] = 0x0003_0000u32;
    c.gpr[4] = field;
    Some(if !c.cr_bit(0) { 0x802b_d1c4 } else { c.pc + 20 })
}

pub(super) fn update_pad_state_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[4].wrapping_add(1);
    fields.stage(m, c.gpr[31].wrapping_add(0xb34), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    Some(0x802b_d1c4)
}

pub(super) fn end_frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<9>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(48), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(48);
    fields.stage(m, value.wrapping_add(52), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(44), 4, c.gpr[31])?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(44))?,
    ));
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(40))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(36))?,
    ));
    fields.stage(
        m,
        value.wrapping_add(16),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(20),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(24),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb20),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb24),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb28),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let value2 = value.wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = c.gpr[3];
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    call(c, 0x802b_c8c0, c.pc + 68)
}

pub(super) fn end_frame_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(44))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(40))?);
    let sample3 = single(word(m, c.gpr[3].wrapping_add(36))?);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(16),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(20),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(24),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb20),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb24),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(0xb28),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let value = c.gpr[1].wrapping_add(8);
    fields.commit(m);
    c.gpr[3] = value;
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    call(c, 0x802b_c8c0, c.pc + 44)
}

pub(super) fn end_frame_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(8))?);
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb2c),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(12))?,
    ));
    fields.stage(
        m,
        c.gpr[31].wrapping_add(0xb30),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(44))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(52))?);
    let value = c.gpr[1].wrapping_add(48);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[31] = field;
    c.fpr[0] = [sample2; 2];
    Some(c.lr & !3)
}

pub(super) fn create_instance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4810))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { 0x802b_d344 } else { c.pc + 24 })
}

pub(super) fn create_instance_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0xe60u32;
    call(c, 0x802b_9210, c.pc + 8)
}

pub(super) fn create_instance_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4810), 4, c.gpr[3])?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x480c), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4810))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = field2;
    Some(c.lr & !3)
}

pub(super) fn get_nth_controller(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[5] = 0;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if c.cr_bit(0) { 0x802b_d3a8 } else { c.pc + 40 })
}

pub(super) fn get_nth_controller_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(28))?;
    let value = c.gpr[31].rotate_left(2) & 0xffff_fffc;
    let field2 = word(m, c.gpr[1].wrapping_add(12))?;
    let field3 = word(m, field.wrapping_add(value))?;
    let field4 = word(m, c.gpr[1].wrapping_add(8))?;
    let field5 = word(m, c.gpr[1].wrapping_add(20))?;
    let value2 = c.gpr[1].wrapping_add(16);
    c.lr = field5;
    c.gpr[0] = field5;
    c.gpr[1] = value2;
    c.gpr[3] = field3;
    c.gpr[30] = field4;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn controller_alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x47fc))?;
    let field2 = word(m, field.wrapping_add(16))?;
    let field3 = word(m, field2.wrapping_add(12))?;
    c.ctr = field3;
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = field;
    c.gpr[12] = field3;
    Some(field3 & !3)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0x8034_ffd8u32)?;
    fields.commit(m);
    c.gpr[4] = 0x8034_ffd8u32;
    c.gpr[31] = c.gpr[3];
    call(c, 0x802b_a2d0, c.pc + 20)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    let field = word(m, 0x802f_cf70u32)?;
    fields.stage(m, c.gpr[31], 4, 0x8035_0020u32)?;
    let field2 = u32::from_be_bytes(fields.read(m, 0x802f_cf74u32)?);
    let field3 = u32::from_be_bytes(fields.read(m, 0x802f_cf78u32)?);
    let field4 = u32::from_be_bytes(fields.read(m, 0x802f_cf7cu32)?);
    fields.stage(m, c.gpr[31].wrapping_add(20), 4, 0x8035_0004u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(24), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(28), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(0xe24), 4, 0x8034_ffe8u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(0xe28), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(0xe2c), 4, 0u32)?;
    let field5 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4800))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, field)?;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field2)?;
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, field3)?;
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, field4)?;
    fields.commit(m);
    compare(c, (field5 as i32).cmp(&0));
    c.gpr[0] = field5;
    c.gpr[3] = field4;
    c.gpr[4] = field3;
    c.gpr[5] = field2;
    c.gpr[6] = field;
    c.gpr[7] = 0x8034_ffe8u32;
    c.gpr[8] = 0x8035_0004u32;
    Some(if !c.cr_bit(2) {
        0x802b_d590
    } else {
        c.pc + 104
    })
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4838))?;
    let field2 = word(m, c.gpr[13].wrapping_sub(0x5b50))?;
    let field3 = word(m, field.wrapping_add(28))?;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = 0;
    call(c, 0x802b_9430, c.pc + 20)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3].wrapping_add(52), 4, 0x8034_ff70u32)?;
    fields.commit(m);
    c.gpr[4] = 0x8034_ff70u32;
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = 28;
    call(c, 0x802b_9210, c.pc + 24)
}

pub(super) fn construct_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x47fc), 4, c.gpr[3])?;
    fields.commit(m);
    c.gpr[0] = c.gpr[3];
    c.gpr[3] = 0x802b_d400u32;
    c.gpr[4] = 0x802b_d420u32;
    call(c, 0x801d_fb10, c.pc + 28)
}

pub(super) fn construct_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(32);
    c.gpr[3] = value;
    c.gpr[4] = 64;
    call(c, 0x801e_daf0, c.pc + 12)
}

pub(super) fn construct_7<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(16))?;
    let field2 = word(m, field.wrapping_add(OFFSET))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[31];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn construct_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    let field = word(m, value)?;
    c.gpr[3] = field;
    c.gpr[4] = 0x802b_d460u32;
    c.gpr[28] = value;
    c.gpr[29] = 0;
    c.gpr[30] = 0x802c_0000u32;
    call(c, 0x801e_e0b0, c.pc + 24)
}

pub(super) fn construct_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[28])?;
    let value = c.gpr[30].wrapping_sub(0x2ba0);
    c.gpr[3] = field;
    c.gpr[4] = value;
    call(c, 0x801e_e0b0, c.pc + 12)
}

pub(super) fn construct_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(1);
    let value2 = c.gpr[28].wrapping_add(4);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[28] = value2;
    c.gpr[29] = value;
    Some(if c.cr_bit(0) { 0x802b_d5d4 } else { c.pc + 16 })
}

pub(super) fn construct_11<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(OFFSET))?;
    let value = c.gpr[31].wrapping_add(OFFSET);
    let field2 = word(m, field.wrapping_add(12))?;
    c.ctr = field2;
    c.gpr[3] = value;
    c.gpr[4] = 4;
    c.gpr[5] = 0;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn construct_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4808))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[28] = 0;
    c.gpr[29] = 0;
    Some(if c.cr_bit(2) { 0x802b_d670 } else { c.pc + 20 })
}

pub(super) fn construct_13<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    c.gpr[REG2] = 0;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn construct_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(28))?;
    c.gpr[3] = 0xbd0u32;
    c.gpr[30] = field;
    call(c, 0x802b_9210, c.pc + 12)
}

pub(super) fn construct_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[30].wrapping_add(c.gpr[28]), 4, c.gpr[3])?;
    let value = c.gpr[29].wrapping_add(1);
    let value2 = c.gpr[28].wrapping_add(4);
    fields.commit(m);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[28] = value2;
    c.gpr[29] = value;
    Some(if c.cr_bit(0) { 0x802b_d614 } else { c.pc + 20 })
}

pub(super) fn construct_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    compare(c, 0i32.cmp(&0));
    c.gpr[3] = 0;
    c.gpr[27] = 0;
    c.gpr[28] = 0;
    c.gpr[29] = value;
    c.gpr[30] = 253;
    Some(if c.cr_bit(0) { 0x802b_d71c } else { c.pc + 28 })
}

pub(super) fn construct_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31].wrapping_add(28))?;
    let field2 = word(m, c.gpr[29])?;
    let field3 = word(m, field.wrapping_add(c.gpr[28]))?;
    fields.stage(m, field3.wrapping_add(4), 4, field2)?;
    fields.commit(m);
    compare(c, (c.gpr[27] as i32).cmp(&0));
    c.gpr[0] = field2;
    c.gpr[3] = 0;
    c.gpr[4] = field3;
    Some(if c.cr_bit(0) { 0x802b_d764 } else { c.pc + 28 })
}

pub(super) fn construct_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31].wrapping_add(0xe2c))?;
    let value = c.gpr[27].wrapping_add(1);
    let value2 = c.gpr[29].wrapping_add(4);
    fields.stage(m, field.wrapping_add(c.gpr[28]), 4, c.gpr[30])?;
    let value3 = c.gpr[28].wrapping_add(4);
    fields.commit(m);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[3] = field;
    c.gpr[27] = value;
    c.gpr[28] = value3;
    c.gpr[29] = value2;
    Some(if c.cr_bit(0) { 0x802b_d700 } else { c.pc + 28 })
}

pub(super) fn begin_frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = 0;
    c.gpr[31] = 0;
    Some(0x802b_d940)
}

pub(super) fn begin_frame_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(28))?;
    let field2 = word(m, field.wrapping_add(c.gpr[31]))?;
    let field3 = word(m, field2)?;
    let field4 = word(m, field3.wrapping_add(48))?;
    c.ctr = field4;
    c.gpr[3] = field2;
    c.gpr[4] = 0;
    c.gpr[12] = field4;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn end_frame_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(48), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(48);
    fields.stage(m, value.wrapping_add(52), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(44), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(40), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(36), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(32), 4, c.gpr[28])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[29] = 0;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = 0;
    Some(0x802b_db10)
}

pub(super) fn end_frame_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(28))?;
    let field2 = word(m, field.wrapping_add(c.gpr[29]))?;
    let field3 = word(m, field2)?;
    let field4 = word(m, field3.wrapping_add(52))?;
    c.ctr = field4;
    c.gpr[3] = field2;
    c.gpr[12] = field4;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn end_frame_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&(0xffff_ffffu32 as i32)));
    Some(if !c.cr_bit(2) { 0x802b_db08 } else { c.pc + 8 })
}

pub(super) fn end_frame_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(0xe20))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[28] = 253;
    Some(if c.cr_bit(2) { 0x802b_dac8 } else { c.pc + 16 })
}

pub(super) fn end_frame_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[30].wrapping_add(0xe2c))?;
    fields.stage(m, field.wrapping_add(c.gpr[29]), 4, c.gpr[28])?;
    let value = c.gpr[29].wrapping_add(4);
    let value2 = c.gpr[31].wrapping_add(1);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(24))?);
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&(field2 as i32)));
    c.gpr[3] = field2;
    c.gpr[29] = value;
    c.gpr[31] = value2;
    Some(if c.cr_bit(0) { 0x802b_d99c } else { c.pc + 28 })
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3f10))?);
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(20),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(16),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.fpr[0] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn construct_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_ff88u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 0u32)?;
    let value2 = c.gpr[3].wrapping_add(4);
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[1] = value;
    c.gpr[4] = 28;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x8022_8dd0, c.pc + 52)
}

pub(super) fn construct_20(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(16);
    c.gpr[3] = value;
    c.gpr[4] = 28;
    call(c, 0x8022_8dd0, c.pc + 12)
}

pub(super) fn create_unit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[25] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[28] = 0;
    c.gpr[30] = 0x8034_ff94u32;
    c.gpr[31] = 0;
    Some(0x802b_ddc4)
}

pub(super) fn create_unit_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3], 4, c.gpr[30])?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 1, c.gpr[31])?;
    fields.commit(m);
    call(c, 0x802b_db40, c.pc + 12)
}

pub(super) fn create_unit_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(1);
    let value2 = value & 255;
    compare(c, value2.cmp(&c.gpr[26]));
    c.gpr[0] = value2;
    c.gpr[28] = value;
    Some(if c.cr_bit(0) { 0x802b_dd94 } else { c.pc + 16 })
}

pub(super) fn create_unit_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28] & 255;
    compare(c, value.cmp(&c.gpr[26]));
    c.gpr[0] = value;
    Some(if c.cr_bit(0) { 0x802b_dd94 } else { c.pc + 12 })
}

pub(super) fn calc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<14>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(80), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(80);
    fields.stage(m, value.wrapping_add(84), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(64))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(48))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(32))?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(12))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802b_df30 } else { c.pc + 64 })
}

pub(super) fn calc_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let field = word(m, c.gpr[1].wrapping_add(84))?;
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(64))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(48))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(32))?;
    let field2 = word(m, c.gpr[1].wrapping_add(28))?;
    let field3 = word(m, c.gpr[1].wrapping_add(24))?;
    let field4 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(80);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    Some(c.lr & !3)
}

pub(super) fn construct_and_set_vtable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = 0x8042_38d8u32;
    c.gpr[31] = 0x8042_0000u32;
    call(c, 0x802b_c7a0, c.pc + 28)
}

pub(super) fn construct_and_set_vtable_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let value = c.gpr[31].wrapping_add(0x38d8);
    fields.stage(m, c.gpr[31].wrapping_add(0x38d8), 4, 0x8034_ffa0u32)?;
    fields.stage(m, value.wrapping_add(0xc2c), 1, 254u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value2 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value2;
    c.gpr[3] = value;
    c.gpr[4] = 0x8034_ffa0u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn make_identity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<13>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3ef0))?);
    fields.stage(m, c.gpr[3], 4, fp::double_to_single(sample.to_bits()))?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3eec))?,
    ));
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
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(12),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(16),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(24),
        4,
        fp::double_to_single(sample.to_bits()),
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
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(36),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(44),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(40),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(20),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, c.gpr[3], 4, fp::double_to_single(sample2.to_bits()))?;
    fields.commit(m);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn construct_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<12>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(8))?);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(12))?);
    let sample3 = single(word(m, c.gpr[1].wrapping_add(16))?);
    let sample4 = single(word(m, c.gpr[1].wrapping_add(20))?);
    fields.stage(m, c.gpr[3], 4, fp::double_to_single(c.fpr[1][0].to_bits()))?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(4),
        4,
        fp::double_to_single(c.fpr[2][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(8),
        4,
        fp::double_to_single(c.fpr[3][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(12),
        4,
        fp::double_to_single(c.fpr[4][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(16),
        4,
        fp::double_to_single(c.fpr[5][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(20),
        4,
        fp::double_to_single(c.fpr[6][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(24),
        4,
        fp::double_to_single(c.fpr[7][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(28),
        4,
        fp::double_to_single(c.fpr[8][0].to_bits()),
    )?;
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
    fields.stage(
        m,
        c.gpr[3].wrapping_add(40),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(44),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.commit(m);
    c.fpr[0] = [sample4; 2];
    c.fpr[9] = [sample3; 2];
    c.fpr[10] = [sample2; 2];
    c.fpr[11] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn store_matrix_constants(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3ef0))?,
    ));
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3eec))?,
    ));
    fields.stage(
        m,
        value.wrapping_add(8),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(12),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(16),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(20),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = 0x8042_4558u32;
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    c.fpr[3][0] = sample;
    c.fpr[4][0] = sample;
    c.fpr[5][0] = sample;
    c.fpr[6][0] = sample2;
    c.fpr[7][0] = sample;
    c.fpr[8][0] = sample;
    call(c, 0x802b_e580, c.pc + 72)
}

pub(super) fn store_float_rows(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<18>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3ee8))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3ee4))?);
    let value = c.gpr[13].wrapping_sub(0x47f8);
    let value2 = c.gpr[13].wrapping_sub(0x47f0);
    let value3 = c.gpr[13].wrapping_sub(0x47e8);
    fields.stage(
        m,
        c.gpr[13].wrapping_sub(0x47f8),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(4),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[13].wrapping_sub(0x47f0),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        value2.wrapping_add(4),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[13].wrapping_sub(0x47e8),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        value3.wrapping_add(4),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_4588u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(m, 0x8042_458cu32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(m, 0x8042_4590u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_4594u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_4598u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(m, 0x8042_459cu32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(m, 0x8042_45a0u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_45a4u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_45a8u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(m, 0x8042_45acu32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(m, 0x8042_45b0u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_45b4u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = 0x8042_45acu32;
    c.gpr[4] = 0x8042_45a0u32;
    c.gpr[5] = 0x8042_4594u32;
    c.gpr[6] = 0x8042_4588u32;
    c.gpr[7] = value3;
    c.gpr[8] = value2;
    c.gpr[9] = value;
    c.gpr[10] = 0x8042_4588u32;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn set_global_sda_47e0_c236(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x47e0), 4, 0xffff_ffffu32)?;
    fields.commit(m);
    c.gpr[0] = 0xffff_ffffu32;
    Some(c.lr & !3)
}

pub(super) mod table;
