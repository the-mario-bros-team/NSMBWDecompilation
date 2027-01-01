//! Checked E1 draw handlers.
use super::*;

pub(super) fn create_display_list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<23>::new();
    paired(c, false, true)?;
    let value = c.gpr[1] & 31;
    let value2 = 0xffff_be60u32.wrapping_sub(value);
    fields.stage(m, c.gpr[1].wrapping_add(value2), 4, c.gpr[1])?;
    let value3 = c.gpr[1].wrapping_add(value2);
    let value4 = c.gpr[1].wrapping_sub(112);
    fields.stage(m, c.gpr[1].wrapping_add(4), 4, c.lr)?;
    fields.stage(m, c.gpr[1].wrapping_sub(16), 8, c.fpr[31][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(8),
        4,
        fp::double_to_single(c.fpr[31][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(4),
        4,
        fp::double_to_single(c.fpr[31][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_sub(32), 8, c.fpr[30][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(24),
        4,
        fp::double_to_single(c.fpr[30][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(20),
        4,
        fp::double_to_single(c.fpr[30][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_sub(48), 8, c.fpr[29][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(40),
        4,
        fp::double_to_single(c.fpr[29][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(36),
        4,
        fp::double_to_single(c.fpr[29][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_sub(64), 8, c.fpr[28][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(56),
        4,
        fp::double_to_single(c.fpr[28][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(52),
        4,
        fp::double_to_single(c.fpr[28][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_sub(80), 8, c.fpr[27][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(72),
        4,
        fp::double_to_single(c.fpr[27][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(68),
        4,
        fp::double_to_single(c.fpr[27][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_sub(96), 8, c.fpr[26][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(88),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(84),
        4,
        fp::double_to_single(c.fpr[26][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_sub(112), 8, c.fpr[25][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(104),
        4,
        fp::double_to_single(c.fpr[25][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_sub(100),
        4,
        fp::double_to_single(c.fpr[25][1].to_bits()),
    )?;
    fields.commit(m);
    carry(c, 0xffff_be60u32 >= value);
    c.gpr[0] = c.lr;
    c.gpr[11] = value4;
    c.gpr[12] = c.gpr[1];
    c.gpr[1] = value3;
    call(c, 0x802d_cd50, c.pc + 88)
}

pub(super) fn create_display_list_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_add(0x40c0), 4, 0x4330_0000u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(0x40c8), 4, 0x4330_0000u32)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e10))?,
    ));
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e20))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e08))?,
    ));
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e2c))?,
    ));
    let value = c.gpr[2].wrapping_sub(0x3d78);
    fields.commit(m);
    c.spr[SPR_GQR0 + 2] = 0x0004_0004u32;
    c.spr[SPR_GQR0 + 3] = 0x0005_0005u32;
    c.spr[SPR_GQR0 + 4] = 0x0006_0006u32;
    c.spr[SPR_GQR0 + 5] = 0x0007_0007u32;
    c.gpr[0] = 0x4330_0000u32;
    c.gpr[19] = c.gpr[3];
    c.gpr[3] = 0x0007_0007u32;
    c.gpr[21] = 0;
    c.gpr[22] = 0x8035_0000u32;
    c.gpr[23] = value;
    c.gpr[24] = 0xcc01_0000u32;
    c.gpr[25] = 0;
    c.gpr[26] = 1;
    c.gpr[27] = 2;
    c.gpr[29] = 0x8042_45b8u32;
    c.gpr[30] = 0;
    c.gpr[31] = 0;
    c.fpr[27] = [sample5; 2];
    c.fpr[28][0] = sample;
    c.fpr[29] = [sample2; 2];
    c.fpr[30] = [sample3; 2];
    c.fpr[31] = [sample4; 2];
    Some(c.pc + 128)
}

pub(super) fn create_display_list_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(192);
    c.gpr[3] = value;
    c.gpr[4] = 0x4000u32;
    c.gpr[28] = 3;
    call(c, 0x801a_c440, c.pc + 16)
}

pub(super) fn create_display_list_4<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(192);
    c.gpr[3] = value;
    c.gpr[4] = 0x4000u32;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn create_display_list_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[21].cmp(&17u32));
    Some(if c.cr_bit(1) { 0x802c_2dcc } else { c.pc + 8 })
}

pub(super) fn create_display_list_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[22].wrapping_add(0x198);
    let field = word(m, value.wrapping_add(c.gpr[30]))?;
    c.ctr = field;
    c.gpr[4] = field;
    Some(field & !3)
}

pub(super) fn create_display_list_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[2].wrapping_sub(0x3e38))?;
    let value = c.gpr[1].wrapping_add(40);
    fields.stage(m, c.gpr[1].wrapping_add(40), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = 4;
    c.gpr[4] = value;
    call(c, 0x801c_69e0, c.pc + 20)
}

pub(super) fn create_display_list_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 168;
    c.gpr[4] = 0;
    c.gpr[5] = 2;
    call(c, 0x801c_5570, c.pc + 16)
}

pub(super) fn create_display_list_9<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3e28))?);
    let value = c.gpr[1].wrapping_add(OFFSET);
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(OFFSET2))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(OFFSET3))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[2].wrapping_sub(OFFSET4))?);
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = 4;
    c.gpr[4] = value;
    c.fpr[0] = [sample6; 2];
    call(c, 0x801c_69e0, c.pc + 68)
}

pub(super) fn create_display_list_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3e28))?);
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e24))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    fields.commit(m);
    c.fpr[0] = [sample6; 2];
    Some(0x802c_2dcc)
}

pub(super) fn create_display_list_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 128;
    c.gpr[4] = 0;
    c.gpr[5] = 24;
    call(c, 0x801c_5570, c.pc + 16)
}

pub(super) fn create_display_list_12<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    c.gpr[4] = 5;
    c.gpr[5] = 4;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, TARGET, c.pc + 24)
}

pub(super) fn create_display_list_13<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 3;
    c.gpr[4] = 7;
    c.gpr[5] = 6;
    c.gpr[6] = 2;
    c.gpr[7] = 1;
    call(c, TARGET, c.pc + 24)
}

pub(super) fn create_display_list_14<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 5;
    c.gpr[4] = 6;
    c.gpr[5] = 7;
    c.gpr[6] = 4;
    c.gpr[7] = 2;
    call(c, TARGET, c.pc + 24)
}

pub(super) fn create_display_list_15<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 3;
    c.gpr[4] = 2;
    c.gpr[5] = 1;
    c.gpr[6] = 0;
    c.gpr[7] = 3;
    call(c, TARGET, c.pc + 24)
}

pub(super) fn create_display_list_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 4;
    c.gpr[5] = 7;
    c.gpr[6] = 3;
    c.gpr[7] = 4;
    call(c, 0x802c_1340, c.pc + 24)
}

pub(super) fn create_display_list_17(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 2;
    c.gpr[4] = 6;
    c.gpr[5] = 5;
    c.gpr[6] = 1;
    c.gpr[7] = 5;
    call(c, 0x802c_1340, c.pc + 24)
}

pub(super) fn create_display_list_18(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 4;
    c.gpr[4] = 8;
    call(c, 0x801c_90a0, c.pc + 12)
}

pub(super) fn create_display_list_19(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 8;
    c.gpr[4] = 16;
    call(c, 0x801c_90a0, c.pc + 12)
}

pub(super) fn create_display_list_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[21].wrapping_add(c.gpr[23]);
    let field = byte(m, value.wrapping_sub(5))?;
    let value2 = field.wrapping_add(1);
    let value3 = value2 & 0xffff;
    let value4 = value3.wrapping_sub(1);
    let value5 = value4 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(0x40c4), 4, value5)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(0x40c0))?,
    ));
    let sample2 = fsubs(sample, c.fpr[28][0]);
    let sample3 = ratio(c.fpr[27][0], sample2);
    fields.commit(m);
    c.gpr[0] = value5;
    c.gpr[3] = 176;
    c.gpr[4] = 0;
    c.gpr[5] = value3;
    c.gpr[20] = value3;
    c.fpr[0] = [sample2; 2];
    c.fpr[25] = [sample3; 2];
    call(c, 0x801c_5570, c.pc + 56)
}

pub(super) fn create_display_list_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let sample = fmuls(c.fpr[30][0], c.fpr[1][0]);
    let value = c.gpr[18].wrapping_add(1);
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&(c.gpr[20] as i32)));
    c.gpr[18] = value;
    c.fpr[0] = [sample2; 2];
    Some(if c.cr_bit(0) { 0x802c_2a74 } else { c.pc + 32 })
}

pub(super) fn create_display_list_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[21].wrapping_add(c.gpr[23]);
    let field = byte(m, value.wrapping_sub(9))?;
    let value2 = field.wrapping_add(1);
    let value3 = value2 & 0xffff;
    let value4 = value3.wrapping_sub(1);
    let value5 = value2.rotate_left(1) & 0xfffe;
    let value6 = value4 ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(0x40cc), 4, value6)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(0x40c8))?,
    ));
    let sample2 = fsubs(sample, c.fpr[28][0]);
    let sample3 = ratio(c.fpr[27][0], sample2);
    fields.commit(m);
    c.gpr[0] = value6;
    c.gpr[3] = 152;
    c.gpr[4] = 0;
    c.gpr[5] = value5;
    c.gpr[20] = value3;
    c.fpr[0] = [sample2; 2];
    c.fpr[25] = [sample3; 2];
    call(c, 0x801c_5570, c.pc + 56)
}

pub(super) fn create_display_list_23(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<12>::new();
    available(c)?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    let sample = fmuls(c.fpr[30][0], c.fpr[1][0]);
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3d74))?,
    ));
    let sample3 = fmuls(c.fpr[31][0], c.fpr[26][0]);
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let value = c.gpr[18].wrapping_add(1);
    let sample4 = fmuls(c.fpr[31][0], sample);
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    let sample7 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&(c.gpr[20] as i32)));
    c.gpr[18] = value;
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample4; 2];
    c.fpr[2] = [sample3; 2];
    c.fpr[3] = [sample; 2];
    Some(if c.cr_bit(0) { 0x802c_2b14 } else { c.pc + 88 })
}

pub(super) fn create_display_list_24(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3e28))?);
    let value = c.gpr[1].wrapping_add(144);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3e1c))?);
    c.gpr[3] = value;
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3][0] = sample;
    call(c, 0x801c_0bd0, c.pc + 20)
}

pub(super) fn create_display_list_25<const OFFSET: u32, const OFFSET2: u32, const OFFSET3: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let value = c.gpr[21].wrapping_add(c.gpr[23]);
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    let field = byte(m, value.wrapping_sub(OFFSET2))?;
    let value2 = c.gpr[1].wrapping_add(OFFSET3);
    c.gpr[3] = value2;
    c.gpr[4] = field;
    c.fpr[1] = [sample; 2];
    call(c, 0x802c_13f0, c.pc + 20)
}

pub(super) fn create_display_list_26<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3d70))?);
    let value = c.gpr[1].wrapping_add(OFFSET);
    c.gpr[3] = value;
    c.gpr[4] = 122;
    c.fpr[1] = [sample; 2];
    call(c, 0x801c_0970, c.pc + 16)
}

pub(super) fn create_display_list_27(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3e28))?);
    let value = c.gpr[1].wrapping_add(144);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3d74))?);
    c.gpr[3] = value;
    c.gpr[4] = value;
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3][0] = sample;
    call(c, 0x801c_0c10, c.pc + 24)
}

pub(super) fn create_display_list_28(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3d6c))?);
    let value = c.gpr[1].wrapping_add(48);
    c.gpr[3] = value;
    c.gpr[4] = 120;
    c.fpr[1] = [sample; 2];
    call(c, 0x801c_0970, c.pc + 16)
}

pub(super) fn create_display_list_29<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[REG])?;
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[25])?;
    fields.commit(m);
    compare(c, (c.gpr[21] as i32).cmp(&13i32));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn create_display_list_30<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[REG])?;
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[REG2])?;
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[25])?;
    fields.commit(m);
    compare(c, (c.gpr[21] as i32).cmp(&13i32));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 20 })
}

pub(super) fn create_display_list_31(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[28])?;
    fields.commit(m);
    Some(0x802c_2dcc)
}

pub(super) fn create_display_list_32(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 176;
    c.gpr[4] = 0;
    c.gpr[5] = 5;
    call(c, 0x801c_5570, c.pc + 16)
}

pub(super) fn create_display_list_33(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<15>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3d74))?);
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let sample7 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3d74))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample8.to_bits()),
    )?;
    let sample9 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample9.to_bits()),
    )?;
    let sample10 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3d74))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample10.to_bits()),
    )?;
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3d74))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample11.to_bits()),
    )?;
    let sample12 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample12.to_bits()),
    )?;
    let sample13 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3d74))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample13.to_bits()),
    )?;
    let sample14 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e1c))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample14.to_bits()),
    )?;
    let sample15 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3e28))?,
    ));
    fields.vertex(
        m,
        c.gpr[24].wrapping_sub(0x8000),
        4,
        fp::double_to_single(sample15.to_bits()),
    )?;
    fields.commit(m);
    c.fpr[0] = [sample15; 2];
    Some(0x802c_2dcc)
}

pub(super) fn create_display_list_34<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[REG])?;
    fields.commit(m);
    compare(c, (c.gpr[21] as i32).cmp(&16i32));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn create_display_list_35<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[REG])?;
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[REG2])?;
    fields.commit(m);
    compare(c, (c.gpr[21] as i32).cmp(&16i32));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn create_display_list_36(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.vertex(m, c.gpr[24].wrapping_sub(0x8000), 1, c.gpr[28])?;
    fields.commit(m);
    call(c, 0x801c_9530, c.pc + 8)
}

pub(super) fn create_display_list_37(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[29].wrapping_add(c.gpr[31]);
    let value2 = c.gpr[3].rotate_left(1) & 0xffff_fffe;
    fields.stage(m, value.wrapping_add(4), 4, c.gpr[3])?;
    let value3 = value2.wrapping_sub(c.gpr[3]);
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[4] = c.gpr[19];
    c.gpr[5] = 32;
    c.gpr[20] = c.gpr[3];
    c.gpr[3] = value3;
    call(c, 0x802b_9270, c.pc + 32)
}

pub(super) fn create_display_list_38(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[29].wrapping_add(c.gpr[31]), 4, c.gpr[3])?;
    let value = c.gpr[1].wrapping_add(192);
    fields.commit(m);
    compare(c, c.gpr[20].cmp(&0u32));
    c.gpr[4] = c.gpr[20];
    c.gpr[5] = c.gpr[3];
    c.gpr[6] = value;
    Some(if !c.cr_bit(1) { 0x802c_2e84 } else { c.pc + 24 })
}

pub(super) fn create_display_list_39(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    let field = byte(m, c.gpr[6])?;
    fields.stage(m, c.gpr[5], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(1))?));
    fields.stage(m, c.gpr[5].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(2))?));
    fields.stage(m, c.gpr[5].wrapping_add(2), 1, field3)?;
    let field4 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(3))?));
    fields.stage(m, c.gpr[5].wrapping_add(3), 1, field4)?;
    let field5 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(4))?));
    fields.stage(m, c.gpr[5].wrapping_add(4), 1, field5)?;
    let field6 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(5))?));
    fields.stage(m, c.gpr[5].wrapping_add(5), 1, field6)?;
    let field7 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(6))?));
    fields.stage(m, c.gpr[5].wrapping_add(6), 1, field7)?;
    let field8 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[6].wrapping_add(7))?));
    let value = c.gpr[6].wrapping_add(8);
    fields.stage(m, c.gpr[5].wrapping_add(7), 1, field8)?;
    let value2 = c.gpr[5].wrapping_add(8);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field8;
    c.gpr[5] = value2;
    c.gpr[6] = value;
    Some(if c.ctr != 0 { 0x802c_2e14 } else { c.pc + 76 })
}

pub(super) fn create_display_list_40(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[20] & 7;
    compare(c, (value as i32).cmp(&0));
    c.gpr[4] = value;
    Some(if c.cr_bit(2) { 0x802c_2e84 } else { c.pc + 8 })
}

pub(super) fn create_display_list_41(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[21].wrapping_add(1);
    let value2 = c.gpr[30].wrapping_add(4);
    let value3 = c.gpr[31].wrapping_add(8);
    compare(c, (value as i32).cmp(&18i32));
    c.gpr[21] = value;
    c.gpr[30] = value2;
    c.gpr[31] = value3;
    Some(if c.cr_bit(0) { 0x802c_27dc } else { c.pc + 20 })
}

pub(super) fn create_display_list_42(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    paired(c, true, false)?;
    let field = word(m, c.gpr[13].wrapping_sub(0x47d0))?;
    let value = field | 1;
    fields.stage(m, c.gpr[13].wrapping_sub(0x47d0), 4, value)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1])?);
    single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(8))?));
    let sample2 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(4))?));
    let sample3 = f64::from_bits(u64::from_be_bytes(fields.read(m, field2.wrapping_sub(16))?));
    single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(24))?));
    let sample5 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(20))?));
    let sample6 = f64::from_bits(u64::from_be_bytes(fields.read(m, field2.wrapping_sub(32))?));
    single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(40))?));
    let sample8 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(36))?));
    let sample9 = f64::from_bits(u64::from_be_bytes(fields.read(m, field2.wrapping_sub(48))?));
    single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(56))?));
    let sample11 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(52))?));
    let sample12 = f64::from_bits(u64::from_be_bytes(fields.read(m, field2.wrapping_sub(64))?));
    single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(72))?));
    let sample14 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(68))?));
    let sample15 = f64::from_bits(u64::from_be_bytes(fields.read(m, field2.wrapping_sub(80))?));
    single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(88))?));
    let sample17 = single(u32::from_be_bytes(fields.read(m, field2.wrapping_sub(84))?));
    let sample18 = f64::from_bits(u64::from_be_bytes(fields.read(m, field2.wrapping_sub(96))?));
    single(u32::from_be_bytes(
        fields.read(m, field2.wrapping_sub(104))?,
    ));
    let sample20 = single(u32::from_be_bytes(
        fields.read(m, field2.wrapping_sub(100))?,
    ));
    let sample21 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, field2.wrapping_sub(112))?,
    ));
    let value2 = field2.wrapping_sub(112);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[10] = field2;
    c.gpr[11] = value2;
    c.fpr[25][0] = sample21;
    c.fpr[25][1] = sample20;
    c.fpr[26][0] = sample18;
    c.fpr[26][1] = sample17;
    c.fpr[27][0] = sample15;
    c.fpr[27][1] = sample14;
    c.fpr[28][0] = sample12;
    c.fpr[28][1] = sample11;
    c.fpr[29][0] = sample9;
    c.fpr[29][1] = sample8;
    c.fpr[30][0] = sample6;
    c.fpr[30][1] = sample5;
    c.fpr[31][0] = sample3;
    c.fpr[31][1] = sample2;
    call(c, 0x802d_cd9c, c.pc + 80)
}

pub(super) fn create_display_list_43(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[10].wrapping_add(4))?;
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = c.gpr[10];
    Some(c.lr & !3)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<15>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3cc8))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3cbc))?);
    let field = word(m, c.gpr[5])?;
    let field2 = word(m, c.gpr[5].wrapping_add(4))?;
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x3cc4))?);
    let sample4 = single(word(m, c.gpr[2].wrapping_sub(0x3cc0))?);
    fields.stage(m, c.gpr[3].wrapping_add(56), 4, 0x8035_0338u32)?;
    fields.stage(m, c.gpr[3], 4, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, c.gpr[6])?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, field)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, field2)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(16),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(20),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(24),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(28),
        4,
        fp::double_to_single(c.fpr[2][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(32),
        4,
        fp::double_to_single(sample2.to_bits()),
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
        c.gpr[3].wrapping_add(48),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(52), 2, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[5] = field2;
    c.gpr[7] = field;
    c.gpr[8] = 0x8035_0338u32;
    c.fpr[0] = [sample; 2];
    c.fpr[3] = [sample2; 2];
    c.fpr[4] = [sample4; 2];
    c.fpr[5] = [sample3; 2];
    Some(c.lr & !3)
}

pub(super) fn store_float_pairs(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3cc8))?);
    let value = c.gpr[13].wrapping_sub(0x47c8);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3cbc))?);
    let value2 = c.gpr[13].wrapping_sub(0x47c0);
    fields.stage(
        m,
        c.gpr[13].wrapping_sub(0x47c8),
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
        c.gpr[13].wrapping_sub(0x47c0),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        value2.wrapping_add(4),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = value2;
    c.gpr[4] = value;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<14>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 0x8035_0350u32)?;
    fields.stage(m, c.gpr[3], 2, 0x280u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(2), 2, 0x210u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 2, 32u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(14), 2, 0x100u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 2, 0x260u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(22), 2, 0x340u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4838))?);
    let field2 = u32::from_be_bytes(fields.read(m, field)?);
    let field3 = u32::from_be_bytes(fields.read(m, field2.wrapping_add(8))?);
    fields.commit(m);
    c.ctr = field3;
    c.gpr[0] = 0x340u32;
    c.gpr[1] = value;
    c.gpr[4] = 0x260u32;
    c.gpr[5] = 0x100u32;
    c.gpr[6] = 32;
    c.gpr[7] = 0;
    c.gpr[8] = 0x210u32;
    c.gpr[9] = 0x280u32;
    c.gpr[10] = 0x8035_0350u32;
    c.gpr[12] = field3;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = field;
    call(c, c.ctr & !3, c.pc + 120)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[3])?;
    let field2 = u32::from(half(m, field.wrapping_add(4))?);
    fields.stage(m, c.gpr[31], 2, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4838))?);
    let field4 = u32::from_be_bytes(fields.read(m, field3)?);
    let field5 = u32::from_be_bytes(fields.read(m, field4.wrapping_add(8))?);
    fields.commit(m);
    c.ctr = field5;
    c.gpr[0] = field2;
    c.gpr[3] = field3;
    c.gpr[12] = field5;
    call(c, c.ctr & !3, c.pc + 32)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[3])?;
    let field2 = u32::from(half(m, field.wrapping_add(6))?);
    fields.stage(m, c.gpr[31].wrapping_add(2), 2, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4838))?);
    let field4 = u32::from_be_bytes(fields.read(m, field3)?);
    let field5 = u32::from_be_bytes(fields.read(m, field4.wrapping_add(16))?);
    fields.commit(m);
    c.ctr = field5;
    c.gpr[0] = field2;
    c.gpr[3] = field3;
    c.gpr[12] = field5;
    call(c, c.ctr & !3, c.pc + 32)
}

pub(super) fn construct_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    let field = word(m, c.gpr[3].wrapping_add(20))?;
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?));
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(9))?));
    let field4 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(10))?,
    ));
    let field5 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(11))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(4), 1, field2)?;
    fields.stage(m, c.gpr[31].wrapping_add(5), 1, field3)?;
    fields.stage(m, c.gpr[31].wrapping_add(6), 1, field4)?;
    fields.stage(m, c.gpr[31].wrapping_add(7), 1, field5)?;
    let field6 = u32::from(u16::from_be_bytes(fields.read(m, c.gpr[31])?));
    let field7 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(2))?,
    ));
    fields.commit(m);
    c.gpr[0] = field5;
    c.gpr[3] = field6;
    c.gpr[4] = field7;
    c.gpr[5] = 6;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    call(c, 0x801c_6ba0, c.pc + 64)
}

pub(super) fn construct_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].rotate_left(2) & 0xffff_fffc;
    let value2 = value.wrapping_sub(c.gpr[3]);
    fields.stage(m, c.gpr[31].wrapping_add(16), 4, value2)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let value3 = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value3;
    c.gpr[3] = c.gpr[31];
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x3c78))?);
    let sample2 = single(word(m, c.gpr[4])?);
    let sample3 = single(word(m, c.gpr[4].wrapping_add(8))?);
    let sample4 = single(word(m, c.gpr[4].wrapping_add(4))?);
    let sample5 = fmuls(sample, sample2);
    let sample6 = single(word(m, c.gpr[2].wrapping_sub(0x3c7c))?);
    let sample7 = fmuls(sample, sample3);
    let sample8 = fmuls(sample, sample4);
    let sample9 = single(word(m, c.gpr[2].wrapping_sub(0x3c80))?);
    let sample10 = fadds(sample6, sample5);
    fields.stage(m, c.gpr[1].wrapping_sub(48), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(48);
    let sample11 = fadds(sample6, sample7);
    let sample12 = fadds(sample6, sample8);
    fields.stage(
        m,
        value.wrapping_add(8),
        4,
        fp::double_to_single(sample10.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(12),
        4,
        fp::double_to_single(sample12.to_bits()),
    )?;
    fields.stage(
        m,
        value.wrapping_add(16),
        4,
        fp::double_to_single(sample11.to_bits()),
    )?;
    fields.commit(m);
    float_order(c, sample10, sample9);
    c.gpr[1] = value;
    c.fpr[0] = [sample9; 2];
    c.fpr[1] = [sample10; 2];
    c.fpr[2] = [sample12; 2];
    c.fpr[3] = [sample6; 2];
    c.fpr[4] = [sample11; 2];
    c.fpr[5] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x802c_7d80 } else { c.pc + 72 })
}

pub(super) fn update_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(8),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.commit(m);
    Some(0x802c_7d90)
}

pub(super) fn update_3<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(OFFSET))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x3c80))?);
    float_order(c, sample, sample2);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn update_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(8))?);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(12))?);
    let sample3 = single(word(m, c.gpr[1].wrapping_add(16))?);
    let sample4 = f64::from_bits(fp::to_int_bits(sample, 1));
    let sample5 = f64::from_bits(fp::to_int_bits(sample2, 1));
    let sample6 = f64::from_bits(fp::to_int_bits(sample3, 1));
    fields.stage(m, c.gpr[1].wrapping_add(24), 8, sample4.to_bits())?;
    fields.stage(m, c.gpr[1].wrapping_add(32), 8, sample5.to_bits())?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    fields.stage(m, c.gpr[1].wrapping_add(40), 8, sample6.to_bits())?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(44))?);
    fields.stage(m, c.gpr[3].wrapping_add(3), 1, field)?;
    fields.stage(m, c.gpr[3].wrapping_add(2), 1, field2)?;
    fields.stage(m, c.gpr[3].wrapping_add(1), 1, field3)?;
    let value = c.gpr[1].wrapping_add(48);
    fields.commit(m);
    c.gpr[0] = field3;
    c.gpr[1] = value;
    c.gpr[4] = field2;
    c.gpr[5] = field;
    c.fpr[0][0] = sample6;
    c.fpr[0][1] = sample3;
    c.fpr[1][0] = sample5;
    c.fpr[1][1] = sample2;
    c.fpr[2][0] = sample4;
    c.fpr[2][1] = sample;
    Some(c.lr & !3)
}

// The depth-of-field pass keeps the object and mode across calls.
// Read flags, builder choice and pane again after each callback.
fn begin_pass(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    super::super::push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    let mode = c.gpr[4] as i32;
    super::super::branch(c, mode.cmp(&0), mode != 0, 0x802c_3cf4, 36)
}

fn pass_gate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gate = word(m, c.gpr[13].wrapping_sub(0x5b00))? & 2;
    c.gpr[0] = gate;
    super::super::branch(c, gate.cmp(&0), gate != 0, 0x802c_3cf0, 12)
}

fn pass_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flags = half(m, c.gpr[3].wrapping_add(28))?;
    c.gpr[0] = flags.into();
    c.gpr[3] = u32::from((flags >> 2) & 1);
    c.gpr[4] = c.gpr[30];
    call(c, 0x802d_2270, c.pc + 16)
}

fn pass_kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let kind = word(m, c.gpr[30].wrapping_add(32))?;
    c.gpr[0] = kind;
    super::super::branch(c, (kind as i32).cmp(&2), kind != 2, 0x802c_3d10, 12)
}

fn standard_pass(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = c.gpr[31];
    call(c, 0x802c_3d80, c.pc + 12)
}

fn pass_mode<const MODE: i32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let mode = c.gpr[31] as i32;
    super::super::branch(c, mode.cmp(&MODE), mode == MODE, TARGET, 8)
}

fn unregister<const SLOT: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = SLOT;
    c.gpr[4] = c.gpr[30];
    call(c, TARGET, c.pc + 12)
}

fn clear_pane(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    // Clearing the pane can overlap saved registers through a RAM mirror.
    // Validate the entire frame first, then restore from the updated bytes.
    m.ram(c.gpr[1], 24)?;
    super::super::store(m, c.gpr[30].wrapping_add(136), 0)?;
    pop::<16, 30>(c, m)
}

pub(super) mod table;
