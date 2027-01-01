//! Checked E1 layout handlers.
use super::*;

pub(super) fn sinit_ef_resource_cpp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = 0x8042_3170u32;
    c.gpr[4] = 4;
    c.gpr[31] = 0x8042_0000u32;
    call(c, 0x8022_8dd0, c.pc + 32)
}

pub(super) fn sinit_ef_resource_cpp_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(0x3170);
    let value2 = value.wrapping_add(16);
    c.gpr[3] = value2;
    c.gpr[4] = 4;
    c.gpr[31] = value;
    call(c, 0x8022_8dd0, c.pc + 16)
}

pub(super) fn convert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[4])?;
    let field2 = word(m, c.gpr[4].wrapping_add(4))?;
    fields.stage(m, c.gpr[3], 4, field)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, field2)?;
    fields.commit(m);
    c.gpr[0] = field2;
    c.gpr[5] = field;
    Some(c.lr & !3)
}

pub(super) fn store_seven_table_ptrs(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x48f0), 4, 0x8034_f668u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x48ec), 4, 0x8034_f658u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x48e8), 4, 0x8034_f688u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x48e4), 4, 0x8034_f678u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x48e0), 4, 0x8034_f698u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x48dc), 4, 0x8034_f6a8u32)?;
    fields.stage(m, c.gpr[13].wrapping_sub(0x48d8), 4, 0x8034_f648u32)?;
    fields.commit(m);
    c.gpr[3] = 0x8034_f648u32;
    c.gpr[4] = 0x8034_f6a8u32;
    c.gpr[5] = 0x8034_f698u32;
    c.gpr[6] = 0x8034_f678u32;
    c.gpr[7] = 0x8034_f688u32;
    c.gpr[8] = 0x8034_f658u32;
    c.gpr[9] = 0x8034_f668u32;
    Some(c.lr & !3)
}

pub(super) fn write_float_matrices(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<23>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4168))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4164))?);
    fields.stage(m, 0x8042_37b0u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_37b4u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37b8u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37bcu32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_37c0u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_37c4u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37c8u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37ccu32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_37d0u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_37d4u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37d8u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37dcu32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_37e0u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_37e4u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37e8u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37ecu32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37f0u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_37f4u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.stage(
        m,
        0x8042_37f8u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_37fcu32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_3800u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        0x8042_3804u32,
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(m, 0x8042_3808u32, 4, fp::double_to_single(sample.to_bits()))?;
    fields.commit(m);
    c.gpr[3] = 0x8042_37e0u32;
    c.gpr[4] = 0x8042_37d4u32;
    c.gpr[5] = 0x8042_37c8u32;
    c.gpr[6] = 0x8042_37bcu32;
    c.gpr[7] = 0x8042_37b0u32;
    c.gpr[8] = 0x8042_37b0u32;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    Some(c.pc + 128)
}

pub(super) fn lyt_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x5b88))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = field;
    call(c, 0x801a_b1c0, c.pc + 20)
}

pub(super) fn lyt_init_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.spr[SPR_GQR0 + 2] = 0x0004_0004u32;
    c.spr[SPR_GQR0 + 3] = 0x0005_0005u32;
    c.spr[SPR_GQR0 + 4] = 0x0006_0006u32;
    c.spr[SPR_GQR0 + 5] = 0x0007_0007u32;
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0x0007_0007u32;
    Some(c.lr & !3)
}

pub(super) fn destroy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[3].wrapping_add(20))?;
    fields.stage(m, c.gpr[3], 4, 0x8034_f7f0u32)?;
    let value = c.gpr[3].wrapping_add(20);
    fields.commit(m);
    c.gpr[4] = 0x8034_f7f0u32;
    c.gpr[30] = value;
    c.gpr[31] = field;
    Some(0x802a_b710)
}

pub(super) fn destroy_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31])?;
    let value = c.gpr[27].wrapping_add(16);
    let value2 = c.gpr[1].wrapping_add(8);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[29] = c.gpr[31];
    c.gpr[31] = field;
    call(c, 0x8022_90c0, c.pc + 24)
}

pub(super) fn destroy_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_sub(4);
    let field = byte(m, value.wrapping_add(214))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[29] = value;
    Some(if !c.cr_bit(2) { 0x802a_b710 } else { c.pc + 16 })
}

pub(super) fn destroy_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[27])?;
    let field2 = word(m, field.wrapping_add(80))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = 0;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn destroy_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[27].wrapping_add(40))?;
    condition(c, (field as i32).cmp(&0));
    c.gpr[29] = field;
    Some(if c.cr_bit(6) { 0x802a_b770 } else { c.pc + 12 })
}

pub(super) fn destroy_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sum = c.gpr[27].overflowing_add(28);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.gpr[3] = sum.0;
    Some(if c.cr_bit(2) { 0x802a_b780 } else { c.pc + 8 })
}

pub(super) fn destroy_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sum = c.gpr[27].overflowing_add(16);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.gpr[3] = sum.0;
    Some(if c.cr_bit(2) { 0x802a_b790 } else { c.pc + 8 })
}

pub(super) fn find_descendant_pane(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    let value2 = c.gpr[3].wrapping_add(188);
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x802b_67b0, c.pc + 48)
}

pub(super) fn find_descendant_pane_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_sub(4))?;
    let value = c.gpr[31].wrapping_sub(4);
    let field2 = word(m, field.wrapping_add(60))?;
    c.ctr = field2;
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[29];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn find_descendant_pane_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(36))?;
    let field2 = word(m, c.gpr[1].wrapping_add(28))?;
    let field3 = word(m, c.gpr[1].wrapping_add(24))?;
    let field4 = word(m, c.gpr[1].wrapping_add(20))?;
    let field5 = word(m, c.gpr[1].wrapping_add(16))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0;
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn recompute_pane_matrices(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(187))?;
    let value = field & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[6] = field;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if !c.cr_bit(2) { 0x802a_ba9c } else { c.pc + 20 })
}

pub(super) fn recompute_pane_matrices_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[4].wrapping_add(80))?;
    let value = field.rotate_left(28) & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802a_bd38 } else { c.pc + 12 })
}

pub(super) fn recompute_pane_matrices_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = byte(m, c.gpr[4].wrapping_add(80))?;
    let field2 = word(m, c.gpr[3].wrapping_add(68))?;
    let value = field.rotate_left(27) & 1;
    let field3 = word(m, c.gpr[3].wrapping_add(72))?;
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, field2)?;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, field3)?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = field3;
    c.gpr[5] = field2;
    Some(if c.cr_bit(2) { 0x802a_bae0 } else { c.pc + 28 })
}

pub(super) fn recompute_pane_matrices_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[6] & 4;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802a_bae0 } else { c.pc + 8 })
}

pub(super) fn recompute_pane_matrices_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(8))?);
    let sample2 = single(word(m, c.gpr[4].wrapping_add(68))?);
    let sample3 = single(word(m, c.gpr[1].wrapping_add(12))?);
    let sample4 = single(word(m, c.gpr[4].wrapping_add(72))?);
    let sample5 = fmuls(sample, sample2);
    let sample6 = fmuls(sample3, sample4);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(8),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(12),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let sample7 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    let value = c.gpr[1].wrapping_add(64);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(12))?,
    ));
    let sample9 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4024))?,
    ));
    fields.commit(m);
    c.gpr[3] = value;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample7; 2];
    c.fpr[2] = [sample8; 2];
    c.fpr[3] = [sample9; 2];
    call(c, 0x801c_0c60, c.pc + 52)
}

pub(super) fn recompute_pane_matrices_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(8))?);
    let value = c.gpr[1].wrapping_add(64);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(12))?);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4024))?);
    c.gpr[3] = value;
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample3; 2];
    call(c, 0x801c_0c60, c.pc + 20)
}

pub(super) fn recompute_pane_matrices_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x401c))?);
    let value = c.gpr[1].wrapping_add(16);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(56))?);
    let sample3 = fmuls(sample, sample2);
    c.gpr[3] = value;
    c.gpr[4] = 120;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample3; 2];
    call(c, 0x801c_0970, c.pc + 24)
}

pub(super) fn recompute_pane_matrices_8<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const OFFSET2: u32,
    const OFFSET3: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    let value2 = c.gpr[REG2].wrapping_add(OFFSET2);
    let value3 = c.gpr[REG2].wrapping_add(OFFSET3);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = value3;
    call(c, 0x801c_0540, c.pc + 16)
}

pub(super) fn recompute_pane_matrices_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x401c))?);
    let value = c.gpr[1].wrapping_add(16);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(60))?);
    let sample3 = fmuls(sample, sample2);
    c.gpr[3] = value;
    c.gpr[4] = 121;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample3; 2];
    call(c, 0x801c_0970, c.pc + 24)
}

pub(super) fn recompute_pane_matrices_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x401c))?);
    let value = c.gpr[1].wrapping_add(16);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(64))?);
    let sample3 = fmuls(sample, sample2);
    c.gpr[3] = value;
    c.gpr[4] = 122;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample3; 2];
    call(c, 0x801c_0970, c.pc + 24)
}

pub(super) fn recompute_pane_matrices_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[30].wrapping_add(44))?);
    let value = c.gpr[1].wrapping_add(112);
    let sample2 = single(word(m, c.gpr[30].wrapping_add(48))?);
    let value2 = c.gpr[30].wrapping_add(84);
    let sample3 = single(word(m, c.gpr[30].wrapping_add(52))?);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample3; 2];
    call(c, 0x801c_0c10, c.pc + 24)
}

pub(super) fn recompute_pane_matrices_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[31].wrapping_add(80))?;
    let value = field.rotate_left(26) & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802a_bc74 } else { c.pc + 12 })
}

pub(super) fn recompute_pane_matrices_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(184))?;
    fields.stage(m, c.gpr[1].wrapping_add(164), 4, field)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4010))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(160), 4, 0x4330_0000u32)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(76))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(160))?,
    ));
    let sample4 = fsubs(sample3, sample);
    let sample5 = fmuls(sample4, sample2);
    let sample6 = f64::from_bits(fp::to_int_bits(sample5, 1));
    fields.stage(m, c.gpr[1].wrapping_add(168), 8, sample6.to_bits())?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(172))?);
    fields.stage(m, c.gpr[30].wrapping_add(185), 1, field2)?;
    fields.commit(m);
    c.gpr[0] = field2;
    c.gpr[3] = field;
    c.fpr[0][0] = sample6;
    c.fpr[0][1] = sample5;
    c.fpr[1][0] = sample;
    c.fpr[2] = [sample2; 2];
    Some(0x802a_bc7c)
}

pub(super) fn recompute_pane_matrices_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(184))?;
    fields.stage(m, c.gpr[30].wrapping_add(185), 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[30].wrapping_add(187))?,
    ));
    let field3 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(80))?,
    ));
    let value = field2 & 2;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(76))?,
    ));
    let value2 = field3.rotate_left(26) & 1;
    let value3 = value2.wrapping_neg();
    let value4 = value3 | value2;
    let value5 = value4.rotate_left(1) & 1;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value4;
    c.gpr[3] = value2;
    c.gpr[27] = value5;
    c.gpr[28] = 0;
    c.fpr[31] = [sample; 2];
    Some(if c.cr_bit(2) { 0x802a_bcb4 } else { c.pc + 48 })
}

pub(super) fn recompute_pane_matrices_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(187))?;
    let field2 = byte(m, c.gpr[31].wrapping_add(80))?;
    let value = field & 2;
    let sample = single(word(m, c.gpr[31].wrapping_add(76))?);
    let value2 = field2.rotate_left(26) & 1;
    let value3 = value2.wrapping_neg();
    let value4 = value3 | value2;
    let value5 = value4.rotate_left(1) & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value4;
    c.gpr[3] = value2;
    c.gpr[27] = value5;
    c.gpr[28] = 0;
    c.fpr[31] = [sample; 2];
    Some(if c.cr_bit(2) { 0x802a_bcb4 } else { c.pc + 40 })
}

pub(super) fn recompute_pane_matrices_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(76))?);
    let value = c.gpr[3].rotate_left(26) & 1;
    let value2 = value.wrapping_neg();
    let value3 = value2 | value;
    let value4 = value3.rotate_left(1) & 1;
    c.gpr[0] = value3;
    c.gpr[3] = value;
    c.gpr[27] = value4;
    c.fpr[31] = [sample; 2];
    Some(if c.cr_bit(2) { 0x802a_bcb4 } else { c.pc + 24 })
}

pub(super) fn recompute_pane_matrices_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(184))?;
    compare(c, field.cmp(&255u32));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { 0x802a_bcb4 } else { c.pc + 12 })
}

pub(super) fn recompute_pane_matrices_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let field = byte(m, c.gpr[30].wrapping_add(184))?;
    fields.stage(m, c.gpr[1].wrapping_add(172), 4, field)?;
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(80))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(168), 4, 0x4330_0000u32)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4010))?,
    ));
    let value = field2 | 64;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(168))?,
    ));
    let sample3 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4018))?,
    ));
    let sample4 = fsubs(sample2, sample);
    fields.stage(m, c.gpr[31].wrapping_add(80), 1, value)?;
    let sample5 = fmuls(c.fpr[31][0], sample4);
    let sample6 = fmuls(sample3, sample5);
    fields.stage(
        m,
        c.gpr[31].wrapping_add(76),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(20))?);
    let value2 = c.gpr[30].wrapping_add(20);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = 0x4330_0000u32;
    c.gpr[29] = field3;
    c.gpr[30] = value2;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample5; 2];
    c.fpr[2][0] = sample;
    Some(0x802a_bd18)
}

pub(super) fn recompute_pane_matrices_19<const REG: usize, const OFFSET: u32, const REG2: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_sub(4))?;
    let value = c.gpr[REG].wrapping_sub(4);
    let field2 = word(m, field.wrapping_add(OFFSET))?;
    c.ctr = field2;
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[REG2];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn recompute_pane_matrices_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    paired(c, true, false)?;
    let field = byte(m, c.gpr[31].wrapping_add(80))?;
    let value = (field & 0xffff_ffbf) | (c.gpr[27].rotate_left(6) & 64);
    fields.stage(
        m,
        c.gpr[31].wrapping_add(76),
        4,
        fp::double_to_single(c.fpr[31][0].to_bits()),
    )?;
    fields.stage(m, c.gpr[31].wrapping_add(80), 1, value)?;
    let value2 = c.gpr[1].wrapping_add(208);
    let restored31 = SavedFloat::read(&fields, m, c.gpr[1].wrapping_add(208))?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[11] = value2;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdc0, c.pc + 32)
}

pub(super) fn recompute_pane_matrices_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(208))?;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdc0, c.pc + 12)
}

pub(super) fn update_window_and_children(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(187))?,
    ));
    let value2 = field & 1;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802a_bdc8 } else { c.pc + 44 })
}

pub(super) fn draw_pane_and_children(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(32))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[12] = field2;
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[3];
    call(c, c.ctr & !3, c.pc + 48)
}

pub(super) fn draw_pane_and_children_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29] & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { 0x802a_be70 } else { c.pc + 8 })
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4008))?);
    let value = c.gpr[3].wrapping_add(8);
    fields.stage(m, c.gpr[3], 4, 0x8034_f878u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0u32)?;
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
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = 0x8034_f878u32;
    c.gpr[5] = value;
    c.fpr[0] = [sample; 2];
    Some(c.lr & !3)
}

pub(super) fn color_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3], 4, 0xffff_ffffu32)?;
    fields.commit(m);
    c.gpr[0] = 0xffff_ffffu32;
    Some(c.lr & !3)
}

pub(super) mod table;
