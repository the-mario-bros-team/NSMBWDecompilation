//! Checked E1 archive handlers.
use super::*;

pub(super) fn read_group_info(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(40))?);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, field.wrapping_add(32))?));
    let field3 = u32::from_be_bytes(fields.read(m, field.wrapping_add(36))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[6] = field;
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = field2;
    c.gpr[29] = c.gpr[5];
    c.gpr[5] = field;
    c.gpr[30] = c.gpr[4];
    c.gpr[4] = field3;
    call(c, 0x8028_3a60, c.pc + 60)
}

pub(super) fn read_group_info_2<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    compare(c, c.gpr[REG].cmp(&field));
    c.gpr[0] = field;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn read_group_info_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].rotate_left(3) & 0xffff_fff8;
    let field = word(m, c.gpr[28].wrapping_add(40))?;
    let value2 = c.gpr[3].wrapping_add(value);
    let field2 = byte(m, value2.wrapping_add(4))?;
    let field3 = word(m, value2.wrapping_add(8))?;
    c.gpr[0] = value;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = field;
    call(c, 0x8028_3a60, c.pc + 24)
}

pub(super) fn read_group_info_4<const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(OFFSET))?;
    let field2 = word(m, c.gpr[30].wrapping_add(OFFSET2))?;
    let field3 = word(m, c.gpr[28].wrapping_add(40))?;
    c.gpr[3] = field;
    c.gpr[4] = field2;
    c.gpr[5] = field3;
    call(c, 0x8028_3a60, c.pc + 16)
}

pub(super) fn read_group_info_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[29].wrapping_add(4), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(16))?);
    fields.stage(m, c.gpr[29].wrapping_add(8), 4, field)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(20))?);
    fields.stage(m, c.gpr[29].wrapping_add(12), 4, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(24))?);
    fields.stage(m, c.gpr[29].wrapping_add(16), 4, field3)?;
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[30].wrapping_add(28))?);
    fields.stage(m, c.gpr[29].wrapping_add(20), 4, field4)?;
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[31])?);
    fields.stage(m, c.gpr[29], 4, field5)?;
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let field7 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field8 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field9 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field10 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(16))?);
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field6;
    c.gpr[0] = field6;
    c.gpr[1] = value;
    c.gpr[3] = 1;
    c.gpr[28] = field10;
    c.gpr[29] = field9;
    c.gpr[30] = field8;
    c.gpr[31] = field7;
    Some(c.lr & !3)
}

pub(super) fn get_group_count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(40))?);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, field.wrapping_add(32))?));
    let field3 = u32::from_be_bytes(fields.read(m, field.wrapping_add(36))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = field;
    call(c, 0x8028_3a60, c.pc + 28)
}

pub(super) fn get_group_count_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    let value = field.wrapping_sub(1);
    let field2 = word(m, c.gpr[1].wrapping_add(20))?;
    let value2 = c.gpr[1].wrapping_add(16);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value2;
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(0x21c), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_2e20, c.pc + 36)
}

pub(super) fn load_group(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[23] = c.gpr[6];
    c.gpr[24] = c.gpr[7];
    c.gpr[25] = c.gpr[5];
    c.gpr[26] = c.gpr[4];
    c.gpr[31] = c.gpr[3];
    call(c, 0x801b_2e60, c.pc + 24)
}

pub(super) fn load_group_2<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(24))?;
    let value = c.gpr[31].wrapping_add(28);
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = value;
    c.gpr[6] = 0x200u32;
    call(c, TARGET, c.pc + 20)
}

pub(super) fn load_group_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(0x21c), 4, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(24))?);
    let value = c.gpr[1].wrapping_add(8);
    fields.commit(m);
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = value;
    c.gpr[30] = 0;
    call(c, 0x8027_5800, c.pc + 24)
}

pub(super) fn load_group_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(0x21c), 4, 0u32)?;
    fields.commit(m);
    compare(c, (c.gpr[23] as i32).cmp(&0));
    c.gpr[0] = 0;
    Some(if c.cr_bit(2) { 0x8027_7638 } else { c.pc + 16 })
}

pub(super) fn load_group_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[23], 4, c.gpr[26])?;
    fields.commit(m);
    compare(c, (c.gpr[28] as i32).cmp(&0));
    Some(if c.cr_bit(2) { 0x8027_7664 } else { c.pc + 12 })
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<21>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let value2 = c.gpr[3].wrapping_add(76);
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0x8034_f0f8u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0x8034_f10cu32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(32), 4, 0x8034_f138u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(36), 4, c.gpr[3])?;
    fields.stage(m, c.gpr[3].wrapping_add(40), 4, 0x8034_f128u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(44), 4, c.gpr[3])?;
    fields.stage(m, c.gpr[3].wrapping_add(52), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(56), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(60), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(64), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(68), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0x8034_f10cu32;
    c.gpr[1] = value;
    c.gpr[4] = 0x8034_f128u32;
    c.gpr[5] = 0x8034_f138u32;
    c.gpr[6] = 0x8034_f0f8u32;
    c.gpr[7] = value2;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = 0;
    Some(c.pc + 128)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[3].wrapping_add(72), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(76), 4, c.gpr[7])?;
    fields.stage(m, c.gpr[3].wrapping_add(80), 4, c.gpr[7])?;
    let value = c.gpr[3].wrapping_add(84);
    fields.commit(m);
    c.gpr[3] = value;
    call(c, 0x801b_2e20, c.pc + 20)
}

pub(super) fn construct_4<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    let value = c.gpr[30].wrapping_add(OFFSET);
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET2), 4, c.gpr[31])?;
    let value2 = c.gpr[30].wrapping_add(OFFSET3);
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET4), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET), 4, value)?;
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET5), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    call(c, 0x801b_2e20, c.pc + 28)
}

pub(super) fn construct_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    let value = c.gpr[30].wrapping_add(224);
    fields.stage(m, c.gpr[30].wrapping_add(188), 4, 0x8034_eef0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(192), 4, value)?;
    fields.stage(m, c.gpr[30].wrapping_add(196), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(224), 4, 0x8034_eed0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(228), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(232), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = 0x8034_eed0u32;
    c.gpr[4] = 0x8034_eef0u32;
    call(c, 0x8026_8c60, c.pc + 48)
}

pub(super) fn update(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[26] = 0;
    c.gpr[27] = 0;
    c.gpr[31] = c.gpr[3];
    Some(0x8027_83f8)
}

pub(super) fn update_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(64))?;
    let value = field.wrapping_add(c.gpr[27]);
    c.gpr[0] = field;
    c.gpr[3] = value;
    call(c, 0x8027_a750, c.pc + 12)
}

pub(super) fn update_3<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(OFFSET))?;
    compare(c, field.cmp(&2u32));
    c.gpr[0] = field;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn update_4<const OFFSET: u32, const TARGET: u32, const TARGET2: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(OFFSET);
    c.gpr[3] = value;
    c.gpr[4] = TARGET;
    c.gpr[5] = TARGET2;
    c.gpr[6] = 12;
    c.gpr[7] = 128;
    call(c, 0x802d_c9a0, c.pc + 32)
}

pub(super) fn update_5<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const REG: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[31].wrapping_add(OFFSET))?;
    let value = c.gpr[31].wrapping_add(OFFSET2);
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET3), 4, field)?;
    let value2 = c.gpr[1].wrapping_add(OFFSET3);
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[REG] = field;
    call(c, 0x8022_90c0, c.pc + 20)
}

pub(super) fn update_6<
    const REG: usize,
    const OFFSET: u32,
    const OFFSET2: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_sub(OFFSET))?;
    let field2 = word(m, c.gpr[REG].wrapping_sub(OFFSET2))?;
    let value = field.wrapping_add(field2);
    compare(c, (value as i32).cmp(&127i32));
    c.gpr[0] = field2;
    c.gpr[3] = value;
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 20 })
}

pub(super) fn update_7<const OFFSET: u32, const OFFSET2: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = ((c.gpr[3] as i32) >> 31) as u32;
    let value2 = c.gpr[3] & !value;
    let value3 = value2.wrapping_mul(12);
    let value4 = c.gpr[1].wrapping_add(OFFSET);
    let value5 = c.gpr[1].wrapping_add(OFFSET2);
    let value6 = value4.wrapping_add(value3);
    let value7 = value6.wrapping_add(4);
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET2), 4, value7)?;
    fields.commit(m);
    carry(c, (c.gpr[3] as i32) < 0 && c.gpr[3] & 0x7fff_ffff != 0);
    c.gpr[0] = value7;
    c.gpr[3] = value6;
    c.gpr[4] = value5;
    c.gpr[5] = c.gpr[REG];
    call(c, 0x8022_9160, c.pc + 40)
}

pub(super) fn update_8<const OFFSET: u32, const OFFSET2: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(OFFSET);
    let value2 = c.gpr[31].wrapping_add(OFFSET2);
    let field = word(m, value)?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[27] = value;
    c.gpr[28] = 0;
    c.gpr[30] = value2;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 24 })
}

pub(super) fn update_9<const REG: usize, const OFFSET: u32, const REG2: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[REG].wrapping_add(4))?;
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET), 4, field)?;
    let value = c.gpr[1].wrapping_add(OFFSET);
    fields.commit(m);
    c.gpr[3] = c.gpr[REG];
    c.gpr[4] = value;
    c.gpr[REG2] = field;
    call(c, 0x8022_90c0, c.pc + 20)
}

pub(super) fn update_10<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(1);
    let value2 = c.gpr[27].wrapping_add(12);
    compare(c, (value as i32).cmp(&128i32));
    c.gpr[27] = value2;
    c.gpr[28] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn update_11<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(OFFSET);
    c.gpr[3] = value;
    c.gpr[4] = TARGET;
    c.gpr[5] = 12;
    c.gpr[6] = 128;
    call(c, 0x802d_ca98, c.pc + 24)
}

pub(super) fn load_group_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].rotate_left(3) & 0xffff_fff8;
    let value2 = c.gpr[3].wrapping_add(value);
    let field = word(m, value2.wrapping_add(4))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[3] = value2;
    Some(if c.cr_bit(2) { 0x8027_9c24 } else { c.pc + 20 })
}

pub(super) fn load_group_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[28].wrapping_add(16))?;
    let value = c.gpr[1].wrapping_add(16);
    c.gpr[3] = value;
    c.gpr[4] = field;
    call(c, 0x8027_7050, c.pc + 12)
}

pub(super) fn load_group_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(16);
    let value2 = c.gpr[1].wrapping_add(8);
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = value2;
    c.gpr[7] = c.gpr[31];
    call(c, 0x8027_70d0, c.pc + 24)
}

pub(super) fn load_group_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[29].rotate_left(3) & 0xffff_fff8;
    let value2 = c.gpr[4].wrapping_add(value);
    fields.stage(m, value2.wrapping_add(4), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[28].wrapping_add(20))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[3] = field;
    c.gpr[4] = field2;
    Some(if c.cr_bit(2) { 0x8027_9ca8 } else { c.pc + 28 })
}

pub(super) fn load_group_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[29].rotate_left(3) & 0xffff_fff8;
    let value2 = c.gpr[3].wrapping_add(value);
    fields.stage(m, value2.wrapping_add(8), 4, c.gpr[4])?;
    let value3 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value3;
    c.gpr[4] = 0xffff_ffffu32;
    call(c, 0x8027_7090, c.pc + 24)
}

pub(super) fn is_loaded_group(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].rotate_left(3) & 0xffff_fff8;
    let value2 = c.gpr[3].wrapping_add(value);
    let field = word(m, value2.wrapping_add(4))?;
    let value3 = field.wrapping_neg();
    let value4 = value3 | field;
    let value5 = value4.rotate_left(1) & 1;
    c.gpr[0] = value4;
    c.gpr[3] = value5;
    Some(c.lr & !3)
}

pub(super) fn construct_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_f148u32)?;
    let value2 = c.gpr[3].wrapping_add(28);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = 0x8034_f148u32;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x8026_9ee0, c.pc + 40)
}

pub(super) fn alloc_tagged_record(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    let value2 = c.gpr[3].wrapping_add(4);
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = value2;
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = value2;
    call(c, 0x801b_2e60, c.pc + 44)
}

pub(super) fn alloc_tagged_record_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(28);
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = 0x8027_a4f0u32;
    c.gpr[6] = 0;
    call(c, 0x8026_a2a0, c.pc + 24)
}

pub(super) fn alloc(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(4);
    c.gpr[27] = c.gpr[3];
    c.gpr[3] = value;
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = c.gpr[6];
    c.gpr[31] = value;
    call(c, 0x801b_2e60, c.pc + 28)
}

pub(super) fn alloc_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(28);
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = c.gpr[30];
    call(c, 0x8026_a2a0, c.pc + 20)
}

pub(super) fn save_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let value2 = c.gpr[3].wrapping_add(4);
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value2;
    c.gpr[31] = value2;
    call(c, 0x801b_2e60, c.pc + 36)
}

pub(super) fn detail_sort_priority_list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(12))?;
    compare(c, field.cmp(&2u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(0) { 0x8027_aa40 } else { c.pc + 12 })
}

pub(super) fn detail_sort_priority_list_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[13].wrapping_sub(0x4948))?;
    let value = field as i8 as i32 as u32;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { 0x8027_aa90 } else { c.pc + 12 })
}

pub(super) fn detail_sort_priority_list_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x803f_ccb0u32;
    c.gpr[4] = 0x8027_a5f0u32;
    c.gpr[5] = 0x8027_a610u32;
    c.gpr[6] = 12;
    c.gpr[7] = 128;
    call(c, 0x802d_c9a0, c.pc + 36)
}

pub(super) fn detail_sort_priority_list_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    c.gpr[4] = 0x8027_ab90u32;
    c.gpr[5] = 0x803f_cca0u32;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn detail_sort_priority_list_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4948), 1, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[30] = 0x803f_ccb0u32;
    Some(0x8027_aaf0)
}

pub(super) fn detail_sort_priority_list_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 0x803f_ccb0u32;
    Some(0x8027_aaf0)
}

pub(super) fn detail_sort_priority_list_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = ((c.gpr[3] as i32) >> 31) as u32;
    let value2 = c.gpr[3] & !value;
    let value3 = value2.wrapping_mul(12);
    let value4 = c.gpr[1].wrapping_add(16);
    let value5 = c.gpr[30].wrapping_add(value3);
    let value6 = value5.wrapping_add(4);
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, value6)?;
    fields.commit(m);
    carry(c, (c.gpr[3] as i32) < 0 && c.gpr[3] & 0x7fff_ffff != 0);
    c.gpr[0] = value6;
    c.gpr[3] = value5;
    c.gpr[4] = value4;
    c.gpr[5] = c.gpr[29];
    call(c, 0x8022_9160, c.pc + 36)
}

pub(super) fn detail_sort_priority_list_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(16);
    let field = word(m, 0x803f_ccb0u32)?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[27] = 0;
    c.gpr[29] = 0x803f_ccb0u32;
    c.gpr[30] = value;
    Some(if c.cr_bit(2) { 0x8027_ab50 } else { c.pc + 28 })
}

pub(super) fn detail_sort_priority_list_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(1);
    let value2 = c.gpr[29].wrapping_add(12);
    compare(c, (value as i32).cmp(&128i32));
    c.gpr[27] = value;
    c.gpr[29] = value2;
    Some(if c.cr_bit(0) { 0x8027_ab0c } else { c.pc + 16 })
}

pub(super) mod table;
