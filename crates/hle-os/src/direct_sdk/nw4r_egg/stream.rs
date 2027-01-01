//! Checked E1 stream handlers.
use super::*;

pub(super) fn load_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, 0x8041_6fa0u32)?;
    let value = c.gpr[1].wrapping_add(8);
    fields.commit(m);
    c.gpr[7] = 0x8041_6fa0u32;
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = value;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = 0x8041_6fa0u32;
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = c.gpr[6];
    call(c, 0x801b_2e60, c.pc + 40)
}

pub(super) fn load_header_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(12);
    c.gpr[3] = value;
    c.gpr[4] = 0x8041_2fa0u32;
    c.gpr[5] = 0x4000u32;
    call(c, 0x8027_c210, c.pc + 20)
}

pub(super) fn load_header_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(c.gpr[28]);
    let value2 = c.gpr[1].wrapping_add(12);
    let value3 = value.wrapping_add(0xb60);
    c.gpr[3] = value2;
    c.gpr[4] = value3;
    c.gpr[5] = c.gpr[27];
    call(c, 0x8027_c470, c.pc + 20)
}

pub(super) fn load_header_4<const OFFSET: u32, const OFFSET2: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(1);
    let value2 = c.gpr[28].wrapping_add(OFFSET);
    let field = word(m, c.gpr[29].wrapping_add(OFFSET2))?;
    compare(c, (value as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[27] = value;
    c.gpr[28] = value2;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 20 })
}

pub(super) fn load_header_5<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(192))?;
    let value = field.wrapping_sub(3);
    let value2 = value.leading_zeros();
    let value3 = value2.rotate_left(27) & 0x07ff_ffff;
    compare(c, (value3 as i32).cmp(&0));
    c.gpr[0] = value3;
    c.gpr[3] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 20 })
}

pub(super) fn load_header_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(c.gpr[28]);
    let value2 = value.wrapping_add(0x81c);
    let value3 = c.gpr[1].wrapping_add(12);
    let value4 = value.wrapping_add(0x844);
    c.gpr[3] = value3;
    c.gpr[4] = value2;
    c.gpr[5] = value4;
    c.gpr[6] = c.gpr[27];
    call(c, 0x8027_c4b0, c.pc + 24)
}

pub(super) fn load_header_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[29].wrapping_add(0x114), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[27] = 0;
    Some(0x8027_d904)
}

pub(super) fn load_header_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = byte(m, c.gpr[29].wrapping_add(0x10e))?;
    let field2 = word(m, c.gpr[29].wrapping_add(0x114))?;
    let value = field2.wrapping_add(1);
    fields.stage(m, c.gpr[29].wrapping_add(0x114), 4, value)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[3] = field2;
    Some(if !c.cr_bit(2) { 0x8027_d910 } else { c.pc + 24 })
}

pub(super) fn load_header_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(1);
    let field = word(m, c.gpr[29].wrapping_add(0x124))?;
    compare(c, (value as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[27] = value;
    Some(if c.cr_bit(0) { 0x8027_d8e0 } else { c.pc + 16 })
}

pub(super) fn load_header_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(224))?;
    compare(c, field.cmp(&2u32));
    c.gpr[4] = field;
    Some(if c.cr_bit(1) { 0x8027_d934 } else { c.pc + 12 })
}

pub(super) fn load_header_11<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let sum = c.gpr[1].overflowing_add(8);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.gpr[0] = sum.0;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn load_stream_data(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[13].wrapping_sub(0x4a60);
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[16] = c.gpr[5];
    c.gpr[17] = value;
    c.gpr[19] = c.gpr[3];
    c.gpr[20] = c.gpr[4];
    c.gpr[21] = c.gpr[7];
    c.gpr[22] = c.gpr[8];
    c.gpr[23] = c.gpr[9];
    Some(if c.cr_bit(2) { 0x8027_d9e0 } else { c.pc + 36 })
}

pub(super) fn load_stream_data_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(104), 4, 1u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, 0x8041_6fa0u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = 0x8041_6fa0u32;
    call(c, 0x801b_2e60, c.pc + 24)
}

pub(super) fn load_stream_data_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8041_2fa0u32;
    c.gpr[4] = 0x4000u32;
    c.gpr[29] = 0x8041_0000u32;
    call(c, 0x801a_c440, c.pc + 16)
}

pub(super) fn load_stream_data_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[19].wrapping_add(208))?);
    let value = c.gpr[29].wrapping_add(0x2fa0);
    let value2 = c.gpr[1].wrapping_add(16);
    let value3 = c.gpr[16].wrapping_add(field);
    c.gpr[0] = field;
    c.gpr[27] = 0;
    c.gpr[28] = value3;
    c.gpr[30] = value;
    c.gpr[31] = value2;
    Some(0x8027_db14)
}

pub(super) fn load_stream_data_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[19].wrapping_add(0x810))?;
    let value = c.gpr[27].wrapping_add(2);
    compare(c, (value as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[3] = value;
    c.gpr[26] = 2;
    Some(if !c.cr_bit(1) { 0x8027_da44 } else { c.pc + 20 })
}

pub(super) fn load_stream_data_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[20])?;
    let value = c.gpr[21].wrapping_mul(c.gpr[26]);
    let field2 = word(m, field.wrapping_add(68))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = 0;
    c.gpr[12] = field2;
    c.gpr[25] = value;
    call(c, c.ctr & !3, c.pc + 32)
}

pub(super) fn load_stream_data_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[20])?;
    let value = c.gpr[29].wrapping_add(0x2fa0);
    let field2 = word(m, field.wrapping_add(20))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = value;
    c.gpr[5] = c.gpr[25];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn load_stream_data_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_mul(52);
    let value2 = c.gpr[27].rotate_left(1) & 0xffff_fffe;
    c.gpr[17] = value2;
    c.gpr[18] = value;
    c.gpr[24] = 0;
    Some(0x8027_db08)
}

pub(super) fn load_stream_data_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[21].wrapping_mul(c.gpr[24]);
    let field = byte(m, c.gpr[30].wrapping_add(value))?;
    fields.stage(m, c.gpr[31].wrapping_add(c.gpr[17]), 2, field)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[19].wrapping_add(0x11c))?);
    let value2 = c.gpr[21].wrapping_mul(c.gpr[24]);
    let value3 = c.gpr[19].wrapping_add(c.gpr[18]);
    let field3 = u32::from_be_bytes(fields.read(m, value3.wrapping_add(0x818))?);
    let value4 = field2.wrapping_mul(c.gpr[22]);
    let value5 = value2.wrapping_add(c.gpr[30]);
    let value6 = value4.wrapping_add(field3);
    fields.commit(m);
    c.gpr[0] = value4;
    c.gpr[3] = value6;
    c.gpr[4] = value5;
    c.gpr[5] = c.gpr[21];
    c.gpr[16] = value6;
    call(c, 0x8000_4364, c.pc + 52)
}

pub(super) fn load_stream_data_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[19].wrapping_add(0x11c))?;
    let value = c.gpr[21].wrapping_mul(c.gpr[24]);
    let value2 = c.gpr[19].wrapping_add(c.gpr[18]);
    let field2 = word(m, value2.wrapping_add(0x818))?;
    let value3 = field.wrapping_mul(c.gpr[22]);
    let value4 = value.wrapping_add(c.gpr[30]);
    let value5 = value3.wrapping_add(field2);
    c.gpr[0] = value3;
    c.gpr[3] = value5;
    c.gpr[4] = value4;
    c.gpr[5] = c.gpr[21];
    c.gpr[16] = value5;
    call(c, 0x8000_4364, c.pc + 40)
}

pub(super) fn load_stream_data_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(1);
    let value2 = c.gpr[18].wrapping_add(52);
    let value3 = c.gpr[17].wrapping_add(2);
    let value4 = c.gpr[24].wrapping_add(1);
    compare(c, (value4 as i32).cmp(&(c.gpr[26] as i32)));
    c.gpr[17] = value3;
    c.gpr[18] = value2;
    c.gpr[24] = value4;
    c.gpr[27] = value;
    Some(if c.cr_bit(0) { 0x8027_dab0 } else { c.pc + 24 })
}

pub(super) fn load_stream_data_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(c.gpr[25]);
    let field = word(m, c.gpr[19].wrapping_add(0x810))?;
    compare(c, (c.gpr[27] as i32).cmp(&(field as i32)));
    c.gpr[7] = field;
    c.gpr[28] = value;
    Some(if c.cr_bit(0) { 0x8027_da2c } else { c.pc + 16 })
}

pub(super) fn load_stream_data_13(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(16);
    c.gpr[3] = 0;
    c.gpr[4] = 0;
    c.gpr[6] = value;
    c.gpr[8] = 0;
    Some(0x8027_db68)
}

pub(super) fn load_stream_data_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[19].wrapping_add(c.gpr[3]);
    let field = u32::from(half(m, c.gpr[6].wrapping_add(c.gpr[4]))?);
    fields.stage(m, value.wrapping_add(0x84a), 2, field)?;
    let value2 = c.gpr[8].wrapping_add(1);
    let value3 = c.gpr[3].wrapping_add(52);
    let value4 = c.gpr[4].wrapping_add(2);
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&(c.gpr[7] as i32)));
    c.gpr[0] = field;
    c.gpr[3] = value3;
    c.gpr[4] = value4;
    c.gpr[5] = value;
    c.gpr[8] = value2;
    Some(if !c.cr_bit(0) { 0x8027_db78 } else { c.pc + 32 })
}

pub(super) fn load_stream_data_15(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[8] as i32).cmp(&16i32));
    Some(if c.cr_bit(0) { 0x8027_db50 } else { c.pc + 8 })
}

pub(super) fn load_stream_data_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[19].wrapping_add(0x10c), 1, 1u32)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[19].wrapping_add(0x103))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_dba4 } else { c.pc + 20 })
}

pub(super) fn load_stream_data_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[19].wrapping_add(0x114))?;
    let sum = field.overflowing_add(0xffff_ffff);
    fields.stage(m, c.gpr[19].wrapping_add(0x114), 4, sum.0)?;
    fields.commit(m);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.gpr[0] = sum.0;
    Some(if !c.cr_bit(2) { 0x8027_dba4 } else { c.pc + 16 })
}

pub(super) fn load_stream_data_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[19].wrapping_add(0x103), 1, 1u32)?;
    let sum = c.gpr[1].overflowing_add(8);
    fields.commit(m);
    carry(c, sum.1);
    compare(c, (sum.0 as i32).cmp(&0));
    c.gpr[0] = sum.0;
    Some(if c.cr_bit(2) { 0x8027_dbb4 } else { c.pc + 16 })
}

pub(super) fn setup_player(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = word(m, c.gpr[3].wrapping_add(0x804))?;
    let value = c.gpr[1].wrapping_add(16);
    let field2 = word(m, field.wrapping_add(8))?;
    let value2 = c.gpr[1].wrapping_add(12);
    let value3 = c.gpr[1].wrapping_add(8);
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = value;
    c.gpr[5] = value2;
    c.gpr[6] = value3;
    c.gpr[27] = field2;
    c.gpr[31] = c.gpr[3];
    call(c, 0x8027_ede0, c.pc + 44)
}

pub(super) fn setup_player_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = word(m, c.gpr[31].wrapping_add(212))?;
    let field2 = word(m, c.gpr[31].wrapping_add(232))?;
    let field3 = word(m, c.gpr[31].wrapping_add(228))?;
    let value = field.checked_div(field2).unwrap_or(0);
    let field4 = word(m, c.gpr[31].wrapping_add(224))?;
    fields.stage(m, c.gpr[31].wrapping_add(0x11c), 4, field3)?;
    let value2 = field4.wrapping_sub(1);
    fields.stage(m, c.gpr[31].wrapping_add(0x144), 4, value2)?;
    fields.stage(m, c.gpr[31].wrapping_add(0x140), 4, value)?;
    fields.commit(m);
    compare(c, (field3 as i32).cmp(&(0x2000u32 as i32)));
    c.gpr[0] = field3;
    c.gpr[3] = value2;
    c.gpr[4] = value;
    Some(if !c.cr_bit(1) { 0x8027_dc54 } else { c.pc + 44 })
}

pub(super) fn setup_player_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[27].checked_div(c.gpr[0]).unwrap_or(0);
    fields.stage(m, c.gpr[31].wrapping_add(0x120), 4, value)?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[0] = value;
    Some(if !c.cr_bit(0) { 0x8027_dc6c } else { c.pc + 16 })
}

pub(super) fn setup_player_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[0] as i32).cmp(&32i32));
    Some(if !c.cr_bit(1) { 0x8027_dc7c } else { c.pc + 8 })
}

pub(super) fn setup_player_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    let field = word(m, c.gpr[31].wrapping_add(0x120))?;
    let field2 = byte(m, c.gpr[31].wrapping_add(0x10a))?;
    let value = field.wrapping_sub(1);
    fields.stage(m, c.gpr[31].wrapping_add(0x124), 4, value)?;
    fields.stage(m, c.gpr[31].wrapping_add(0x118), 4, value)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(16))?);
    fields.stage(m, c.gpr[31].wrapping_add(0x13c), 4, field3)?;
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(16))?);
    fields.stage(m, c.gpr[31].wrapping_add(0x130), 4, field4)?;
    fields.stage(m, c.gpr[31].wrapping_add(0x12c), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(0x138), 4, 0u32)?;
    fields.commit(m);
    compare(c, (field2 as i32).cmp(&0));
    c.gpr[0] = field3;
    c.gpr[3] = 0;
    c.gpr[4] = field4;
    c.gpr[5] = value;
    Some(if c.cr_bit(2) { 0x8027_dcc0 } else { c.pc + 56 })
}

pub(super) fn setup_player_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(0x144))?;
    let value = c.gpr[5].wrapping_add(1);
    let field2 = word(m, c.gpr[31].wrapping_add(0x140))?;
    let value2 = field.wrapping_sub(c.gpr[4]);
    let value3 = value2.wrapping_add(1);
    let value4 = field.wrapping_sub(field2);
    let value5 = value.wrapping_sub(value3);
    let value6 = value4.wrapping_add(1);
    let value7 = quotient(value5, value6);
    let value8 = value7.wrapping_mul(value6);
    let value9 = value5.wrapping_sub(value8);
    compare(c, (value9 as i32).cmp(&0));
    c.gpr[0] = value9;
    c.gpr[3] = value6;
    c.gpr[4] = value5;
    c.gpr[6] = field;
    c.gpr[7] = value;
    Some(if !c.cr_bit(2) { 0x8027_dcf4 } else { c.pc + 48 })
}

pub(super) fn setup_player_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(0x128), 4, c.gpr[5])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(0x128))?);
    fields.stage(m, c.gpr[31].wrapping_add(0x134), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    call(c, 0x801b_1140, c.pc + 16)
}

pub(super) fn update_entry_states(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(0x101))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x8027_e05c } else { c.pc + 40 })
}

pub(super) fn update_entry_states_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(0x80c))?;
    let value = c.gpr[3].wrapping_add(0xb58);
    compare(c, (field as i32).cmp(&0));
    c.ctr = field;
    c.gpr[0] = field;
    c.gpr[4] = value;
    Some(if !c.cr_bit(1) { 0x8027_df70 } else { c.pc + 20 })
}

pub(super) fn update_entry_states_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[4])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { 0x8027_df68 } else { c.pc + 16 })
}

pub(super) fn update_entry_states_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[4])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { 0x8027_df68 } else { c.pc + 12 })
}

pub(super) fn update_entry_states_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(0xb58);
    c.gpr[29] = value;
    c.gpr[30] = 0;
    Some(0x8027_e050)
}

pub(super) fn update_voice_params(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<26>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(208), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(208);
    fields.stage(m, value.wrapping_add(212), 4, c.lr)?;
    let value2 = value.wrapping_add(80);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(192))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(176))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(160))?;
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(144))?;
    SavedFloat(c.fpr[27]).stage(&mut fields, m, value.wrapping_add(128))?;
    SavedFloat(c.fpr[26]).stage(&mut fields, m, value.wrapping_add(112))?;
    SavedFloat(c.fpr[25]).stage(&mut fields, m, value.wrapping_add(96))?;
    SavedFloat(c.fpr[24]).stage(&mut fields, m, value.wrapping_add(80))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, 0x802d_cd70, c.pc + 84)
}

pub(super) fn update_voice_params_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<24>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_add(192), 8, c.fpr[31][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(200),
        4,
        fp::double_to_single(c.fpr[31][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(204),
        4,
        fp::double_to_single(c.fpr[31][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(176), 8, c.fpr[30][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(184),
        4,
        fp::double_to_single(c.fpr[30][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(188),
        4,
        fp::double_to_single(c.fpr[30][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(160), 8, c.fpr[29][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(168),
        4,
        fp::double_to_single(c.fpr[29][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(172),
        4,
        fp::double_to_single(c.fpr[29][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(144), 8, c.fpr[28][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(152),
        4,
        fp::double_to_single(c.fpr[28][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(156),
        4,
        fp::double_to_single(c.fpr[28][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(128), 8, c.fpr[27][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(136),
        4,
        fp::double_to_single(c.fpr[27][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(140),
        4,
        fp::double_to_single(c.fpr[27][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(112), 8, c.fpr[26][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(120),
        4,
        fp::double_to_single(c.fpr[26][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(124),
        4,
        fp::double_to_single(c.fpr[26][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(96), 8, c.fpr[25][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(104),
        4,
        fp::double_to_single(c.fpr[25][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(108),
        4,
        fp::double_to_single(c.fpr[25][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(80), 8, c.fpr[24][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(88),
        4,
        fp::double_to_single(c.fpr[24][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(92),
        4,
        fp::double_to_single(c.fpr[24][1].to_bits()),
    )?;
    fields.commit(m);
    call(c, 0x802d_cd70, c.pc + 68)
}

pub(super) fn update_voice_params_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[4])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[26] = c.gpr[4];
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x8027_e34c } else { c.pc + 20 })
}

pub(super) fn update_voice_params_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let field = byte(m, c.gpr[4].wrapping_add(8))?;
    fields.stage(m, c.gpr[1].wrapping_add(44), 4, field)?;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4598))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(40), 4, 0x4330_0000u32)?;
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45a0))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(40))?,
    ));
    let sample4 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4594))?,
    ));
    let sample5 = fsubs(sample3, sample2);
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[4].wrapping_add(9))?));
    let sample7 = fmuls(sample, sample6);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[4].wrapping_add(48))?,
    ));
    let sample9 = ratio(sample5, sample4);
    let sample10 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(8))?,
    ));
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45b0))?,
    ));
    let sample12 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(12))?,
    ));
    let sample13 = fmuls(sample7, sample9);
    let sample14 = fmuls(sample, sample10);
    let sample15 = fadds(sample11, sample12);
    let sample16 = fmuls(sample13, sample8);
    fields.commit(m);
    compare(c, field2.cmp(&1u32));
    c.gpr[0] = field;
    c.gpr[5] = 0x4330_0000u32;
    c.gpr[6] = field2;
    c.fpr[0] = [sample8; 2];
    c.fpr[1] = [sample9; 2];
    c.fpr[2] = [sample10; 2];
    c.fpr[3] = [sample6; 2];
    c.fpr[4] = [sample12; 2];
    c.fpr[29] = [sample15; 2];
    c.fpr[30] = [sample14; 2];
    c.fpr[31] = [sample16; 2];
    Some(if c.cr_bit(1) { 0x8027_e174 } else { c.pc + 96 })
}

pub(super) fn update_voice_params_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let value = c.gpr[6].wrapping_sub(64);
    fields.stage(m, c.gpr[1].wrapping_add(40), 4, c.gpr[5])?;
    let value2 = value ^ 0x8000_0000;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45a8))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(44), 4, value2)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4590))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(40))?,
    ));
    let sample4 = fsubs(sample3, sample);
    let sample5 = ratio(sample4, sample2);
    let sample6 = fadds(c.fpr[29][0], sample5);
    let sample7 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[4].wrapping_add(52))?,
    ));
    let value3 = c.gpr[1].wrapping_add(24);
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45b0))?,
    ));
    let sample9 = fadds(sample6, sample7);
    let sample10 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(16))?,
    ));
    let sample11 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4598))?,
    ));
    let sample12 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(20))?,
    ));
    let sample13 = fadds(sample8, sample10);
    let sample14 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45b0))?,
    ));
    let sample15 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(40))?,
    ));
    let sample16 = fadds(sample11, sample12);
    let sample17 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(24))?,
    ));
    let sample18 = fadds(sample14, sample15);
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(29))?,
    ));
    let field2 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(28))?,
    ));
    let sample19 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x45b0))?,
    ));
    fields.stage(m, value3, 4, fp::double_to_single(sample19.to_bits()))?;
    fields.commit(m);
    c.gpr[0] = value2;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    c.gpr[27] = 0;
    c.gpr[28] = field;
    c.gpr[29] = field2;
    c.gpr[30] = value3;
    c.fpr[0] = [sample15; 2];
    c.fpr[1] = [sample12; 2];
    c.fpr[2][0] = sample;
    c.fpr[24] = [sample18; 2];
    c.fpr[25] = [sample17; 2];
    c.fpr[26] = [sample16; 2];
    c.fpr[27] = [sample13; 2];
    c.fpr[28] = [sample19; 2];
    c.fpr[29] = [sample9; 2];
    call(c, 0x8026_5f60, c.pc + 124)
}

pub(super) fn update_voice_params_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[30],
        4,
        fp::double_to_single(c.fpr[28][0].to_bits()),
    )?;
    fields.commit(m);
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[27];
    call(c, 0x8026_5f60, c.pc + 16)
}

pub(super) fn update_voice_params_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0;
    c.gpr[27] = 0;
    c.gpr[30] = value;
    call(c, 0x8026_5fa0, c.pc + 20)
}

pub(super) fn update_voice_params_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[27].wrapping_add(1);
    fields.stage(m, c.gpr[30], 4, fp::double_to_single(c.fpr[1][0].to_bits()))?;
    let value2 = c.gpr[30].wrapping_add(4);
    fields.commit(m);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[27] = value;
    c.gpr[30] = value2;
    Some(if c.cr_bit(0) { 0x8027_e214 } else { c.pc + 20 })
}

pub(super) fn update_voice_params_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[29];
    c.fpr[1][0] = c.fpr[25][0];
    call(c, 0x8028_1610, c.pc + 16)
}

pub(super) fn update_voice_params_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(36))?);
    c.gpr[3] = c.gpr[27];
    c.fpr[1] = [sample; 2];
    call(c, 0x8028_16e0, c.pc + 12)
}

pub(super) fn update_voice_params_11<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let value = c.gpr[1].wrapping_add(OFFSET);
    let sample = single(word(m, value)?);
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = 0;
    c.gpr[28] = 0;
    c.gpr[29] = value;
    c.fpr[1] = [sample; 2];
    call(c, TARGET, c.pc + 24)
}

pub(super) fn update_voice_params_12<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[29])?);
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = c.gpr[28];
    c.fpr[1] = [sample; 2];
    call(c, TARGET, c.pc + 16)
}

pub(super) fn update_voice_params_13(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(80);
    c.gpr[28] = 0;
    c.gpr[29] = value;
    Some(0x8027_e338)
}

pub(super) fn update_voice_params_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(80);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(192))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(176))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(160))?;
    let restored28 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(144))?;
    let restored27 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(128))?;
    let restored26 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(112))?;
    let restored25 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(96))?;
    let restored24 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(80))?;
    c.gpr[11] = value;
    c.fpr[24] = restored24.0;
    c.fpr[25] = restored25.0;
    c.fpr[26] = restored26.0;
    c.fpr[27] = restored27.0;
    c.fpr[28] = restored28.0;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    call(c, 0x802d_cdbc, c.pc + 72)
}

pub(super) fn redispatch_until_quotient(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(0x102))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x8027_e564 } else { c.pc + 44 })
}

pub(super) fn redispatch_until_quotient_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(12))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[4] = 0;
    c.gpr[5] = field;
    Some(if c.cr_bit(2) { 0x8027_e430 } else { c.pc + 16 })
}

pub(super) fn redispatch_until_quotient_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[5])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[5] = 0;
    c.gpr[6] = field;
    Some(if c.cr_bit(2) { 0x8027_e424 } else { c.pc + 16 })
}

pub(super) fn redispatch_until_quotient_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(0x808))?;
    let value = c.gpr[13].wrapping_sub(0x4a60);
    compare(c, (field as i32).cmp(&0));
    c.gpr[28] = field;
    c.gpr[29] = value;
    Some(if c.cr_bit(2) { 0x8027_e48c } else { c.pc + 16 })
}

pub(super) fn redispatch_until_quotient_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] ^ 1;
    let value2 = value.leading_zeros();
    let value3 = c.gpr[3].checked_shl(value2 & 63).unwrap_or(0);
    let value4 = value3.rotate_left(1) & 1;
    compare(c, (value4 as i32).cmp(&0));
    c.gpr[0] = value4;
    Some(if c.cr_bit(2) { 0x8027_e4cc } else { c.pc + 24 })
}

pub(super) fn redispatch_until_quotient_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(232))?;
    let value = c.gpr[3].checked_div(field).unwrap_or(0);
    c.gpr[0] = field;
    c.gpr[28] = value;
    Some(0x8027_e558)
}

pub(super) fn redispatch_until_quotient_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(0x138))?;
    compare(c, (field as i32).cmp(&(c.gpr[28] as i32)));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_e504 } else { c.pc + 12 })
}

pub(super) fn update_loading_block_index(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = byte(m, c.gpr[3].wrapping_add(0x10e))?;
    let field2 = word(m, c.gpr[3].wrapping_add(0x148))?;
    let value = field2.wrapping_add(1);
    fields.stage(m, c.gpr[3].wrapping_add(0x148), 4, value)?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[4] = field2;
    c.gpr[29] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8027_ed04 } else { c.pc + 28 })
}

pub(super) fn update_loading_block_index_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(224))?;
    let field2 = word(m, c.gpr[3].wrapping_add(0x130))?;
    let value = field.wrapping_sub(1);
    compare(c, (field2 as i32).cmp(&(value as i32)));
    c.gpr[0] = value;
    c.gpr[4] = field;
    c.gpr[8] = field2;
    Some(if !c.cr_bit(0) { 0x8027_eb3c } else { c.pc + 20 })
}

pub(super) fn update_loading_block_index_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(228))?;
    let field2 = word(m, c.gpr[3].wrapping_add(200))?;
    let field3 = u32::from(half(m, c.gpr[3].wrapping_add(208))?);
    let value = field.wrapping_mul(field2);
    let field4 = word(m, c.gpr[3].wrapping_add(0x12c))?;
    let field5 = word(m, c.gpr[3].wrapping_add(0x810))?;
    let field6 = word(m, c.gpr[3].wrapping_add(220))?;
    let value2 = field3.wrapping_add(value);
    let value3 = c.gpr[31].wrapping_mul(field5);
    let value4 = c.gpr[8].wrapping_mul(value2);
    let value5 = field3.wrapping_add(value3);
    let value6 = field6.wrapping_add(value4);
    compare(c, (field4 as i32).cmp(&0));
    c.gpr[0] = value4;
    c.gpr[4] = value3;
    c.gpr[5] = field6;
    c.gpr[6] = field5;
    c.gpr[7] = field3;
    c.gpr[26] = value6;
    c.gpr[27] = value5;
    c.gpr[30] = 0;
    Some(if !c.cr_bit(2) { 0x8027_eb8c } else { c.pc + 60 })
}

pub(super) fn update_loading_block_index_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(192))?;
    compare(c, (field as i32).cmp(&3i32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_eb8c } else { c.pc + 12 })
}

pub(super) fn update_loading_block_index_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<20>::new();
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 1, 0u32)?;
    fields.stage(m, c.gpr[3], 4, 0x8034_f1e8u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(32), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(36), 4, 0xffff_ffffu32)?;
    fields.stage(m, c.gpr[3].wrapping_add(40), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(44), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(48), 4, 0u32)?;
    fields.stage(m, c.gpr[28].wrapping_add(16), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(0x808))?);
    fields.stage(m, c.gpr[28].wrapping_add(20), 4, field)?;
    fields.stage(m, c.gpr[28].wrapping_add(24), 4, c.gpr[27])?;
    fields.stage(m, c.gpr[28].wrapping_add(28), 4, c.gpr[26])?;
    fields.stage(m, c.gpr[28].wrapping_add(32), 4, c.gpr[31])?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(0x12c))?);
    fields.stage(m, c.gpr[28].wrapping_add(36), 4, field2)?;
    fields.stage(m, c.gpr[28].wrapping_add(40), 1, c.gpr[30])?;
    fields.commit(m);
    c.gpr[0] = field2;
    c.gpr[4] = 0x8034_f1e8u32;
    c.gpr[5] = 0;
    call(c, 0x801b_1140, c.pc + 108)
}

pub(super) fn update_loading_block_index_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[29].wrapping_add(0x178);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, value)?;
    let value2 = c.gpr[29].wrapping_add(0x174);
    let value3 = c.gpr[1].wrapping_add(8);
    let value4 = c.gpr[28].wrapping_add(44);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[4] = value3;
    c.gpr[5] = value4;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x8022_9160, c.pc + 28)
}

pub(super) fn update_loading_block_index_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29].wrapping_add(0x130))?;
    let field2 = word(m, c.gpr[29].wrapping_add(0x144))?;
    let value = field.wrapping_add(1);
    fields.stage(m, c.gpr[29].wrapping_add(0x130), 4, value)?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field2;
    c.gpr[3] = value;
    Some(if !c.cr_bit(1) { 0x8027_ec9c } else { c.pc + 24 })
}

pub(super) fn update_loading_block_index_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29].wrapping_add(0x12c))?;
    let field2 = word(m, c.gpr[29].wrapping_add(0x128))?;
    let value = field.wrapping_add(1);
    fields.stage(m, c.gpr[29].wrapping_add(0x12c), 4, value)?;
    fields.commit(m);
    compare(c, (value as i32).cmp(&(field2 as i32)));
    c.gpr[0] = field2;
    c.gpr[3] = value;
    Some(if c.cr_bit(0) { 0x8027_ecfc } else { c.pc + 24 })
}

pub(super) fn update_loading_block_index_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29].wrapping_add(0x144))?;
    let field2 = word(m, c.gpr[29].wrapping_add(0x130))?;
    let field3 = word(m, c.gpr[29].wrapping_add(0x124))?;
    let field4 = word(m, c.gpr[29].wrapping_add(0x140))?;
    let value = field.wrapping_sub(field2);
    fields.stage(m, c.gpr[29].wrapping_add(0x12c), 4, 0u32)?;
    let value2 = value.wrapping_add(1);
    let value3 = field3.wrapping_add(1);
    let value4 = field.wrapping_sub(field4);
    let value5 = value3.wrapping_sub(value2);
    let value6 = value4.wrapping_add(1);
    let value7 = quotient(value5, value6);
    let value8 = value7.wrapping_mul(value6);
    let value9 = value5.wrapping_sub(value8);
    fields.commit(m);
    compare(c, (value9 as i32).cmp(&0));
    c.gpr[0] = value9;
    c.gpr[3] = value6;
    c.gpr[4] = value5;
    c.gpr[5] = field;
    c.gpr[6] = field3;
    c.gpr[7] = value3;
    Some(if !c.cr_bit(2) { 0x8027_ecf8 } else { c.pc + 64 })
}

pub(super) fn calc_start_offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(0x150))?;
    let field2 = word(m, c.gpr[3].wrapping_add(204))?;
    let value = field.wrapping_mul(field2);
    let value2 = ((i64::from(field as i32) * i64::from(field2 as i32)) >> 32) as u32;
    c.gpr[0] = field2;
    c.gpr[3] = value2;
    c.gpr[4] = value;
    c.gpr[5] = 0;
    c.gpr[6] = 0x3e8u32;
    c.gpr[7] = field;
    call(c, 0x802d_cec4, c.pc + 28)
}

pub(super) fn calc_start_offset_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[28], 4, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(216))?);
    fields.commit(m);
    compare(c, c.gpr[4].cmp(&field));
    c.gpr[0] = 0;
    c.gpr[3] = field;
    Some(if c.cr_bit(0) { 0x8027_eea8 } else { c.pc + 20 })
}

pub(super) fn calc_start_offset_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[29].wrapping_add(232))?;
    let value = quotient(c.gpr[4], field);
    fields.stage(m, c.gpr[30], 4, value)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(232))?);
    let value2 = c.gpr[4].checked_div(field2).unwrap_or(0);
    let value3 = value2.wrapping_mul(field2);
    let value4 = c.gpr[4].wrapping_sub(value3);
    fields.stage(m, c.gpr[31], 4, value4)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field7 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(16))?);
    let value5 = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field3;
    c.gpr[0] = field3;
    c.gpr[1] = value5;
    c.gpr[3] = 1;
    c.gpr[5] = field2;
    c.gpr[28] = field7;
    c.gpr[29] = field6;
    c.gpr[30] = field5;
    c.gpr[31] = field4;
    Some(c.lr & !3)
}

pub(super) fn get_player_track(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[4] as i32).cmp(&7i32));
    Some(if !c.cr_bit(1) { 0x8027_f030 } else { c.pc + 8 })
}

pub(super) fn get_player_track_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_mul(56);
    let value2 = c.gpr[3].wrapping_add(value);
    let value3 = value2.wrapping_add(0xb58);
    c.gpr[0] = value;
    c.gpr[3] = value3;
    Some(c.lr & !3)
}

pub(super) fn execute(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(16))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(20))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(24))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(28))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = field2;
    c.gpr[5] = field3;
    c.gpr[6] = field4;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = field;
    call(c, 0x8027_d660, c.pc + 40)
}

pub(super) fn detach_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(16))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(20))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(28))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(24))?);
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(32))?);
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(36))?);
    let field7 = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(40))?,
    ));
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = field2;
    c.gpr[5] = field3;
    c.gpr[6] = field4;
    c.gpr[7] = field5;
    c.gpr[8] = field6;
    c.gpr[9] = field7;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = field;
    call(c, 0x8027_d960, c.pc + 60)
}

pub(super) fn detach_entry_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(16))?;
    let value = c.gpr[29].wrapping_add(44);
    let value2 = field.wrapping_add(0x174);
    c.gpr[4] = value;
    c.gpr[5] = field;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x8022_9190, c.pc + 20)
}

pub(super) fn detach_entry_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(16))?;
    let value = field.wrapping_add(0x180);
    compare(c, (c.gpr[29] as i32).cmp(&0));
    c.gpr[3] = field;
    c.gpr[30] = value;
    Some(if c.cr_bit(2) { 0x8027_f23c } else { c.pc + 16 })
}

pub(super) fn detach_entry_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29].wrapping_add(16))?;
    let field2 = word(m, field.wrapping_add(0x148))?;
    let value = field2.wrapping_sub(1);
    fields.stage(m, field.wrapping_add(0x148), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = field2;
    c.gpr[5] = field;
    call(c, 0x801b_1180, c.pc + 24)
}

pub(super) fn set_track_volume(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.gpr[24] = c.gpr[3];
    c.gpr[25] = c.gpr[4];
    c.gpr[26] = c.gpr[5];
    c.fpr[29][0] = c.fpr[1][0];
    call(c, 0x801b_1140, c.pc + 20)
}

pub(super) fn set_track_volume_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4588))?);
    let sample2 = double(m, c.gpr[2].wrapping_sub(0x4580))?;
    c.gpr[27] = 0;
    c.gpr[28] = c.gpr[24];
    c.gpr[29] = 0x4330_0000u32;
    c.gpr[30] = 0;
    c.gpr[31] = c.gpr[3];
    c.fpr[30] = [sample; 2];
    c.fpr[31][0] = sample2;
    Some(0x8027_f98c)
}

pub(super) fn set_track_volume_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[25] & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8027_f980 } else { c.pc + 8 })
}

pub(super) fn set_track_volume_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    float_order(c, c.fpr[29][0], c.fpr[30][0]);
    Some(if !c.cr_bit(0) { 0x8027_f918 } else { c.pc + 8 })
}

pub(super) fn set_track_volume_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[28].wrapping_add(0xe38))?;
    let field2 = word(m, c.gpr[28].wrapping_add(0xe3c))?;
    compare(c, (field2 as i32).cmp(&(field as i32)));
    c.gpr[0] = field2;
    c.gpr[3] = field;
    Some(if c.cr_bit(0) { 0x8027_f930 } else { c.pc + 16 })
}

pub(super) fn set_track_volume_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<8>::new();
    available(c)?;
    let value = c.gpr[0] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(12), 4, value)?;
    let value2 = c.gpr[3] ^ 0x8000_0000;
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[28].wrapping_add(0xe34))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[29])?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[28].wrapping_add(0xe30))?,
    ));
    let sample3 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(8))?,
    ));
    fields.stage(m, c.gpr[1].wrapping_add(20), 4, value2)?;
    let sample4 = fsubs(sample, sample2);
    let sample5 = fsubs(sample3, c.fpr[31][0]);
    fields.stage(m, c.gpr[1].wrapping_add(16), 4, c.gpr[29])?;
    let sample6 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(16))?,
    ));
    let sample7 = fmuls(sample5, sample4);
    let sample8 = fsubs(sample6, c.fpr[31][0]);
    let sample9 = ratio(sample7, sample8);
    let sample10 = fadds(sample2, sample9);
    fields.stage(
        m,
        c.gpr[28].wrapping_add(0xe30),
        4,
        fp::double_to_single(sample10.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[28].wrapping_add(0xe34),
        4,
        fp::double_to_single(c.fpr[29][0].to_bits()),
    )?;
    fields.stage(m, c.gpr[28].wrapping_add(0xe38), 4, c.gpr[26])?;
    fields.stage(m, c.gpr[28].wrapping_add(0xe3c), 4, c.gpr[30])?;
    let value3 = c.gpr[25].rotate_left(31) & 0x7fff_ffff;
    let value4 = c.gpr[28].wrapping_add(16);
    let value5 = c.gpr[27].wrapping_add(1);
    fields.commit(m);
    compare(c, (value5 as i32).cmp(&8i32));
    c.gpr[0] = value2;
    c.gpr[25] = value3;
    c.gpr[27] = value5;
    c.gpr[28] = value4;
    c.fpr[0] = [sample10; 2];
    c.fpr[1] = [sample7; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample5; 2];
    Some(if !c.cr_bit(0) {
        0x8027_f99c
    } else {
        c.pc + 100
    })
}

pub(super) fn set_track_volume_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[25].rotate_left(31) & 0x7fff_ffff;
    let value2 = c.gpr[28].wrapping_add(16);
    let value3 = c.gpr[27].wrapping_add(1);
    compare(c, (value3 as i32).cmp(&8i32));
    c.gpr[25] = value;
    c.gpr[27] = value3;
    c.gpr[28] = value2;
    Some(if !c.cr_bit(0) { 0x8027_f99c } else { c.pc + 20 })
}

pub(super) fn set_track_volume_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[27] as i32).cmp(&8i32));
    Some(if !c.cr_bit(0) { 0x8027_f99c } else { c.pc + 8 })
}

pub(super) fn get_field_213(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(0x213))?;
    c.gpr[3] = field;
    Some(c.lr & !3)
}

pub(super) fn get_element_player_list(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[13].wrapping_sub(0x4928);
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.commit(m);
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[0] = 0;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x8027_fc80 } else { c.pc + 44 })
}

pub(super) fn construct_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[13].wrapping_sub(0x4928);
    c.gpr[31] = value;
    Some(if c.cr_bit(2) { 0x8027_fcdc } else { c.pc + 8 })
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[29], 4, c.gpr[30])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[30])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(24))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[3] = c.gpr[30];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29])?;
    fields.stage(m, field.wrapping_add(0xe28), 4, c.gpr[29])?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(28))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(24))?);
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(32);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[29];
    c.gpr[29] = field5;
    c.gpr[30] = field4;
    c.gpr[31] = field3;
    Some(c.lr & !3)
}

pub(super) fn detach_sound(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[4].wrapping_add(0xe28), 4, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 20 })
}

pub(super) fn detach_sound_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn get_instance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8041_6fc4u32;
    c.gpr[4] = 0x8027_ff40u32;
    c.gpr[5] = 0x8027_fee0u32;
    c.gpr[6] = 12;
    c.gpr[7] = 3;
    c.gpr[31] = 0x8041_6fc4u32;
    call(c, 0x802d_c9a0, c.pc + 40)
}

pub(super) fn get_instance_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(36), 4, 0u32)?;
    let value = c.gpr[31].wrapping_add(44);
    fields.stage(m, c.gpr[31].wrapping_add(40), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = value;
    call(c, 0x801b_4b20, c.pc + 20)
}

pub(super) fn get_instance_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x8027_fe70u32;
    c.gpr[5] = 0x8041_6fb8u32;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn get_instance_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4920), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_6fc4u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn get_instance_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(12))?;
    let field2 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_6fc4u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn task_list_ctor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let value = c.gpr[3].wrapping_add(4);
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, value)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, value)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[4] = value;
    Some(c.lr & !3)
}

pub(super) fn append_task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let value = c.gpr[31].wrapping_mul(12);
    fields.stage(m, c.gpr[30].wrapping_add(12), 1, 1u32)?;
    let value2 = c.gpr[1].wrapping_add(8);
    let value3 = c.gpr[29].wrapping_add(value);
    let value4 = value3.wrapping_add(4);
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, value4)?;
    let value5 = c.gpr[30].wrapping_add(4);
    fields.commit(m);
    c.gpr[0] = value4;
    c.gpr[4] = value2;
    c.gpr[5] = value5;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value3;
    call(c, 0x8022_9160, c.pc + 40)
}

pub(super) fn pop_task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[28] = c.gpr[3];
    call(c, 0x801b_1140, c.pc + 36)
}

pub(super) mod table;
