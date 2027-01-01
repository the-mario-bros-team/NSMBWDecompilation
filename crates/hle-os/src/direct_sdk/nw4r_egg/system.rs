//! Checked E1 system handlers.
use super::*;

pub(super) fn init_sound_system(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[3])?;
    let value2 = value.wrapping_add(8);
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[4])?;
    fields.stage(m, value.wrapping_add(12), 4, 0x4000u32)?;
    fields.stage(m, value.wrapping_add(20), 4, 0x4000u32)?;
    fields.commit(m);
    c.gpr[0] = 0x4000u32;
    c.gpr[1] = value;
    c.gpr[3] = value2;
    c.gpr[4] = 0x803f_d600u32;
    c.gpr[5] = 0x0001_55e0u32;
    c.gpr[6] = 0x8040_0000u32;
    call(c, 0x8027_b360, c.pc + 56)
}

pub(super) fn init_sound_system_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[13].wrapping_sub(0x4940))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    Some(if !c.cr_bit(2) { 0x8027_b4f4 } else { c.pc + 20 })
}

pub(super) fn init_sound_system_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4940), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x5c18))?);
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = field;
    call(c, 0x801a_b1c0, c.pc + 16)
}

pub(super) fn init_sound_system_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[3].cmp(&1u32));
    Some(if c.cr_bit(2) { 0x8027_b3a4 } else { c.pc + 8 })
}

pub(super) fn init_sound_system_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] & 255;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8027_b3d0 } else { c.pc + 8 })
}

pub(super) fn init_sound_system_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[26].wrapping_add(12))?;
    let field2 = word(m, c.gpr[26].wrapping_add(4))?;
    let value = c.gpr[27].wrapping_add(field);
    let value2 = value.wrapping_add(field2);
    c.gpr[0] = field2;
    c.gpr[3] = field;
    c.gpr[29] = value;
    c.gpr[30] = value2;
    call(c, 0x801a_3360, c.pc + 24)
}

pub(super) fn init_sound_system_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x493c), 4, c.gpr[3])?;
    fields.commit(m);
    c.gpr[28] = c.gpr[30];
    call(c, 0x8026_4ae0, c.pc + 12)
}

pub(super) fn init_sound_system_8<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(c.gpr[3]);
    c.gpr[30] = value;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn init_sound_system_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[26].wrapping_add(8))?;
    let field2 = word(m, c.gpr[26].wrapping_add(12))?;
    c.gpr[3] = 0x803f_d2d0u32;
    c.gpr[4] = field;
    c.gpr[5] = c.gpr[27];
    c.gpr[6] = field2;
    call(c, 0x8028_0530, c.pc + 24)
}

pub(super) fn init_sound_system_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[26])?;
    let field2 = word(m, c.gpr[26].wrapping_add(4))?;
    c.gpr[4] = field;
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = field2;
    call(c, 0x8027_b720, c.pc + 16)
}

pub(super) fn construct_and_register_object(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = 0x803f_d2d0u32;
    c.gpr[31] = 0x8040_0000u32;
    call(c, 0x8028_0490, c.pc + 28)
}

pub(super) fn construct_and_register_object_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_sub(0x2d30);
    c.gpr[3] = value;
    c.gpr[4] = 0x8028_04b0u32;
    c.gpr[5] = 0x803f_d2c0u32;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn get_instance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    fields.stage(m, 0x8041_2f40u32, 4, 0u32)?;
    fields.stage(m, 0x8041_2f5cu32, 4, 0u32)?;
    fields.stage(m, 0x8041_2f60u32, 4, 0u32)?;
    fields.stage(m, 0x8041_2f68u32, 4, 0u32)?;
    fields.stage(m, 0x8041_2f6cu32, 4, 0x8041_2f6cu32)?;
    fields.stage(m, 0x8041_2f70u32, 4, 0x8041_2f6cu32)?;
    fields.stage(m, 0x8041_2f74u32, 4, 0u32)?;
    fields.stage(m, 0x8041_2f78u32, 4, 0x8041_2f78u32)?;
    fields.stage(m, 0x8041_2f7cu32, 4, 0x8041_2f78u32)?;
    fields.stage(m, 0x8041_2f84u32, 1, 0u32)?;
    fields.stage(m, 0x8041_2f85u32, 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x8041_2f10u32;
    c.gpr[4] = 0x8041_2f30u32;
    c.gpr[5] = 4;
    c.gpr[6] = 0x8041_2f78u32;
    c.gpr[7] = 0x8041_2f6cu32;
    c.gpr[31] = 0x8041_2bf0u32;
    call(c, 0x801b_2390, c.pc + 80)
}

pub(super) fn get_instance_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x8027_b6b0u32;
    c.gpr[5] = 0x8041_2be0u32;
    call(c, 0x802d_c780, c.pc + 24)
}

pub(super) fn get_instance_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x4938), 1, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_2bf0u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn get_instance_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(12))?;
    let field2 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = 0x8041_2bf0u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3].wrapping_add(0x394))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[29] = c.gpr[6];
    Some(if c.cr_bit(2) { 0x8027_b758 } else { c.pc + 28 })
}

pub(super) fn create_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(0x394), 1, 1u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(0x350), 4, c.gpr[5])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4938))?,
    ));
    let value = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[31] = 1;
    Some(if !c.cr_bit(2) { 0x8027_b7ec } else { c.pc + 24 })
}

pub(super) fn create_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(c.gpr[29]);
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = 0x8027_b960u32;
    c.gpr[5] = 0x8041_2bf0u32;
    c.gpr[6] = value;
    c.gpr[7] = c.gpr[29];
    c.gpr[8] = c.gpr[27];
    c.gpr[9] = 0;
    call(c, 0x801b_5130, c.pc + 40)
}

pub(super) fn create_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_neg();
    let value2 = value | c.gpr[31];
    let value3 = value2.rotate_left(1) & 1;
    let value4 = c.gpr[1].wrapping_add(32);
    c.gpr[0] = value2;
    c.gpr[3] = value3;
    c.gpr[11] = value4;
    call(c, 0x802d_cdbc, c.pc + 20)
}

pub(super) fn ax_callback_func(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4938))?,
    ));
    let value2 = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { 0x8027_b8f0 } else { c.pc + 32 })
}

pub(super) fn ax_callback_func_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, 0x8041_2f85u32)?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[30] = 0x8041_2bf0u32;
    Some(if !c.cr_bit(2) { 0x8027_b914 } else { c.pc + 20 })
}

pub(super) fn ax_callback_func_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(0x320);
    c.gpr[3] = value;
    c.gpr[4] = 1;
    c.gpr[5] = 0;
    call(c, 0x801b_23f0, c.pc + 16)
}

pub(super) fn ax_callback_func_4<const REG: usize, const OFFSET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    let field2 = word(m, c.gpr[REG].wrapping_add(8))?;
    let field3 = word(m, field2.wrapping_add(OFFSET))?;
    c.ctr = field3;
    c.gpr[3] = c.gpr[REG];
    c.gpr[12] = field3;
    c.gpr[REG] = field;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn sound_thread_func(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_add(0x36c);
    c.gpr[4] = value;
    c.gpr[5] = 0x8027_b850u32;
    call(c, 0x8026_0ed0, c.pc + 16)
}

pub(super) fn sound_thread_func_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(8))?;
    compare(c, field.cmp(&1u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_b9b8 } else { c.pc + 12 })
}

pub(super) fn frame_process(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_sub(c.gpr[29]);
    let field = word(m, c.gpr[27].wrapping_add(0x37c))?;
    fields.stage(m, c.gpr[27].wrapping_add(0x390), 4, value)?;
    let value2 = c.gpr[27].wrapping_add(0x37c);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[30] = field;
    c.gpr[31] = value2;
    Some(0x8027_bbc8)
}

pub(super) fn read_strm_info(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, field.wrapping_add(8))?));
    let value2 = field.wrapping_add(8);
    let field3 = u32::from_be_bytes(fields.read(m, value2.wrapping_add(4))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = field2;
    c.gpr[5] = value2;
    c.gpr[31] = c.gpr[4];
    c.gpr[4] = field3;
    call(c, 0x8028_3a60, c.pc + 36)
}

pub(super) fn read_strm_info_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3])?;
    compare(c, (field as i32).cmp(&2i32));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { 0x8027_be84 } else { c.pc + 12 })
}

pub(super) fn read_strm_info_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 3;
    Some(0x8027_bea0)
}

pub(super) fn read_strm_info_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<13>::new();
    fields.stage(m, c.gpr[31], 4, c.gpr[0])?;
    let field = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(1))?));
    let value = field.wrapping_neg();
    let value2 = value | field;
    let value3 = value2.rotate_left(1) & 1;
    fields.stage(m, c.gpr[31].wrapping_add(4), 1, value3)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(2))?));
    fields.stage(m, c.gpr[31].wrapping_add(8), 4, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(3))?));
    let field4 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(4))?,
    ));
    let value4 = field3.rotate_left(16) & 0xffff_0000;
    let value5 = value4.wrapping_add(field4);
    fields.stage(m, c.gpr[31].wrapping_add(12), 4, value5)?;
    let field5 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(6))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(16), 2, field5)?;
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?);
    fields.stage(m, c.gpr[31].wrapping_add(20), 4, field6)?;
    let field7 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(12))?);
    fields.stage(m, c.gpr[31].wrapping_add(24), 4, field7)?;
    let field8 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(16))?);
    fields.stage(m, c.gpr[31].wrapping_add(28), 4, field8)?;
    let field9 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(20))?);
    fields.stage(m, c.gpr[31].wrapping_add(32), 4, field9)?;
    let field10 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(24))?);
    fields.stage(m, c.gpr[31].wrapping_add(36), 4, field10)?;
    let field11 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(28))?);
    fields.stage(m, c.gpr[31].wrapping_add(40), 4, field11)?;
    let field12 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(32))?);
    fields.stage(m, c.gpr[31].wrapping_add(44), 4, field12)?;
    let field13 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(36))?);
    fields.stage(m, c.gpr[31].wrapping_add(48), 4, field13)?;
    let field14 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(40))?);
    fields.commit(m);
    c.gpr[0] = field14;
    c.gpr[4] = value4;
    Some(c.pc + 128)
}

pub(super) fn read_strm_info_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[31].wrapping_add(52), 4, c.gpr[0])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(44))?);
    fields.stage(m, c.gpr[31].wrapping_add(56), 4, field)?;
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(48))?);
    fields.stage(m, c.gpr[31].wrapping_add(60), 4, field2)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value;
    c.gpr[3] = 1;
    c.gpr[31] = field3;
    Some(c.lr & !3)
}

pub(super) fn read_strm_track_info(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    let value2 = field.wrapping_add(8);
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, field.wrapping_add(16))?));
    let field3 = u32::from_be_bytes(fields.read(m, field.wrapping_add(20))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[6] = field;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = field2;
    c.gpr[30] = c.gpr[5];
    c.gpr[5] = value2;
    c.gpr[31] = c.gpr[4];
    c.gpr[4] = field3;
    call(c, 0x8028_3a60, c.pc + 56)
}

pub(super) fn read_strm_track_info_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3])?;
    compare(c, (c.gpr[30] as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    Some(if c.cr_bit(0) { 0x8027_bf9c } else { c.pc + 12 })
}

pub(super) fn read_strm_track_info_3<const REG: usize, const REG2: usize, const OFFSET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].rotate_left(3) & 0xffff_fff8;
    let field = word(m, c.gpr[REG2].wrapping_add(OFFSET))?;
    let value2 = c.gpr[3].wrapping_add(value);
    let value3 = field.wrapping_add(8);
    let field2 = byte(m, value2.wrapping_add(4))?;
    let field3 = word(m, value2.wrapping_add(8))?;
    c.gpr[0] = value;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = value3;
    c.gpr[6] = value2;
    call(c, 0x8028_3a60, c.pc + 28)
}

pub(super) fn read_strm_track_info_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    let field = byte(m, c.gpr[3])?;
    fields.stage(m, c.gpr[31], 1, field)?;
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(1))?));
    fields.stage(m, c.gpr[31].wrapping_add(1), 1, field2)?;
    let field3 = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?));
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, field3)?;
    fields.commit(m);
    compare(c, (field3 as i32).cmp(&32i32));
    c.gpr[0] = field3;
    c.gpr[5] = 32;
    Some(if c.cr_bit(1) { 0x8027_c128 } else { c.pc + 36 })
}

pub(super) fn read_strm_track_info_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    condition(c, (c.gpr[0] as i32).cmp(&0));
    c.gpr[5] = c.gpr[0];
    c.gpr[8] = 0;
    Some(if !c.cr_bit(5) { 0x8027_c1f0 } else { c.pc + 16 })
}

pub(super) fn read_strm_track_info_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].wrapping_sub(c.gpr[8]);
    compare(c, (c.gpr[8] as i32).cmp(&(c.gpr[5] as i32)));
    c.ctr = value;
    c.gpr[0] = value;
    Some(if !c.cr_bit(0) { 0x8027_c1f0 } else { c.pc + 16 })
}

pub(super) fn read_strm_track_info_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_add(c.gpr[8]);
    let value2 = c.gpr[31].wrapping_add(c.gpr[8]);
    let field = byte(m, value.wrapping_add(9))?;
    let value3 = c.gpr[8].wrapping_add(1);
    fields.stage(m, value2.wrapping_add(8), 1, field)?;
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[0] = field;
    c.gpr[4] = value2;
    c.gpr[5] = value;
    c.gpr[8] = value3;
    Some(if c.ctr != 0 { 0x8027_c1d8 } else { c.pc + 24 })
}

pub(super) fn load_file_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(128), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(128);
    fields.stage(m, value.wrapping_add(132), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(124), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(120), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(116), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(112), 4, c.gpr[28])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, field)?);
    let field3 = u32::from_be_bytes(fields.read(m, field2.wrapping_add(68))?);
    fields.commit(m);
    c.ctr = field3;
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[12] = field3;
    c.gpr[28] = c.gpr[5];
    c.gpr[5] = 0;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = field;
    c.gpr[31] = c.gpr[4];
    c.gpr[4] = 0;
    call(c, c.ctr & !3, c.pc + 68)
}

pub(super) fn load_file_header_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30])?;
    let value = c.gpr[1].wrapping_add(39);
    let value2 = value & 0xffff_ffe0;
    let field2 = word(m, field)?;
    let field3 = word(m, field2.wrapping_add(20))?;
    c.ctr = field3;
    c.gpr[0] = value;
    c.gpr[3] = field;
    c.gpr[4] = value2;
    c.gpr[5] = 64;
    c.gpr[12] = field3;
    c.gpr[29] = value2;
    call(c, c.ctr & !3, c.pc + 36)
}

pub(super) fn load_file_header_3<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    let value = field.wrapping_sub(0x5253_0000);
    compare(c, value.cmp(&0x544du32));
    c.gpr[0] = value;
    c.gpr[3] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn load_file_header_4<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[REG].wrapping_add(6))?);
    compare(c, field.cmp(&0x100u32));
    c.gpr[4] = field;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn load_file_header_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = 0x100u32.wrapping_sub(c.gpr[4]);
    let value2 = 0x100u32 | !c.gpr[4];
    let value3 = value.rotate_left(31) & 0x7fff_ffff;
    let value4 = value2.wrapping_sub(value3);
    let value5 = value4.rotate_left(1) & 1;
    carry(c, 0x100u32 >= c.gpr[4]);
    compare(c, (value5 as i32).cmp(&0));
    c.gpr[0] = value5;
    c.gpr[3] = value2;
    Some(if !c.cr_bit(2) { 0x8027_c2dc } else { c.pc + 32 })
}

pub(super) fn load_file_header_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(24))?;
    compare(c, field.cmp(&c.gpr[28]));
    c.gpr[0] = field;
    Some(if !c.cr_bit(1) { 0x8027_c2f0 } else { c.pc + 12 })
}

pub(super) fn load_file_header_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30])?;
    let field2 = word(m, c.gpr[29].wrapping_add(16))?;
    let field3 = word(m, field)?;
    let field4 = word(m, c.gpr[29].wrapping_add(20))?;
    let field5 = word(m, field3.wrapping_add(68))?;
    let value = field2.wrapping_add(field4);
    c.ctr = field5;
    c.gpr[0] = field4;
    c.gpr[3] = field;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = field2;
    c.gpr[12] = field5;
    c.gpr[29] = value;
    call(c, c.ctr & !3, c.pc + 40)
}

pub(super) fn load_file_header_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30])?;
    let field2 = word(m, field)?;
    let field3 = word(m, field2.wrapping_add(20))?;
    c.ctr = field3;
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = c.gpr[29];
    c.gpr[12] = field3;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn load_file_header_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = 0x100u32.wrapping_sub(c.gpr[4]);
    let value2 = 0x100u32 | !c.gpr[4];
    let value3 = value.rotate_left(31) & 0x7fff_ffff;
    let value4 = value2.wrapping_sub(value3);
    let value5 = value4.rotate_left(1) & 1;
    carry(c, 0x100u32 >= c.gpr[4]);
    compare(c, (value5 as i32).cmp(&0));
    c.gpr[0] = value5;
    c.gpr[3] = value2;
    Some(if c.cr_bit(2) { 0x8027_c3b0 } else { c.pc + 32 })
}

pub(super) fn load_file_header_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[30].wrapping_add(4), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(16))?);
    let value = field.wrapping_add(c.gpr[31]);
    fields.stage(m, c.gpr[30].wrapping_add(8), 4, value)?;
    let value2 = value.wrapping_add(8);
    let field2 = u32::from(u8::from_be_bytes(fields.read(m, value.wrapping_add(8))?));
    let field3 = u32::from_be_bytes(fields.read(m, value2.wrapping_add(4))?);
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = value2;
    call(c, 0x8028_3a60, c.pc + 32)
}

pub(super) fn read_strm_info_6<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 24 })
}

pub(super) fn read_adpcm_info(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?);
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[6];
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = c.gpr[5];
    Some(if !c.cr_bit(2) { 0x8027_c4f0 } else { c.pc + 56 })
}

pub(super) fn read_adpcm_info_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(8))?;
    let field2 = byte(m, field.wrapping_add(8))?;
    let value = field.wrapping_add(8);
    let field3 = word(m, value.wrapping_add(4))?;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = value;
    call(c, 0x8028_3a60, c.pc + 16)
}

pub(super) fn read_adpcm_info_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3])?;
    compare(c, field.cmp(&2u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { 0x8027_c5d8 } else { c.pc + 12 })
}

pub(super) fn read_adpcm_info_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[28].wrapping_add(8))?;
    let field2 = byte(m, field.wrapping_add(24))?;
    let value = field.wrapping_add(8);
    let field3 = word(m, field.wrapping_add(28))?;
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = value;
    call(c, 0x8028_3a60, c.pc + 20)
}

pub(super) fn read_adpcm_info_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[3])?;
    compare(c, (c.gpr[29] as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    Some(if !c.cr_bit(0) { 0x8027_c5d8 } else { c.pc + 12 })
}

pub(super) fn read_adpcm_info_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[28].wrapping_add(8))?;
    let field2 = byte(m, c.gpr[3])?;
    let field3 = word(m, c.gpr[3].wrapping_add(4))?;
    let value = field.wrapping_add(8);
    c.gpr[3] = field2;
    c.gpr[4] = field3;
    c.gpr[5] = value;
    call(c, 0x8028_3a60, c.pc + 24)
}

pub(super) fn read_adpcm_info_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<15>::new();
    let field = word(m, c.gpr[3])?;
    let field2 = word(m, c.gpr[3].wrapping_add(4))?;
    fields.stage(m, c.gpr[30].wrapping_add(4), 4, field2)?;
    fields.stage(m, c.gpr[30], 4, field)?;
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(8))?);
    let field4 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(12))?);
    fields.stage(m, c.gpr[30].wrapping_add(12), 4, field4)?;
    fields.stage(m, c.gpr[30].wrapping_add(8), 4, field3)?;
    let field5 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(16))?);
    let field6 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(20))?);
    fields.stage(m, c.gpr[30].wrapping_add(20), 4, field6)?;
    fields.stage(m, c.gpr[30].wrapping_add(16), 4, field5)?;
    let field7 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(24))?);
    let field8 = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(28))?);
    fields.stage(m, c.gpr[30].wrapping_add(28), 4, field8)?;
    fields.stage(m, c.gpr[30].wrapping_add(24), 4, field7)?;
    let field9 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(32))?,
    ));
    fields.stage(m, c.gpr[30].wrapping_add(32), 2, field9)?;
    let field10 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(34))?,
    ));
    fields.stage(m, c.gpr[30].wrapping_add(34), 2, field10)?;
    let field11 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(36))?,
    ));
    fields.stage(m, c.gpr[30].wrapping_add(36), 2, field11)?;
    let field12 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(38))?,
    ));
    fields.stage(m, c.gpr[30].wrapping_add(38), 2, field12)?;
    let field13 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(40))?,
    ));
    fields.stage(m, c.gpr[31], 2, field13)?;
    let field14 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(42))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(2), 2, field14)?;
    let field15 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(44))?,
    ));
    fields.stage(m, c.gpr[31].wrapping_add(4), 2, field15)?;
    let field16 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(36))?);
    fields.commit(m);
    c.gpr[0] = field16;
    c.gpr[3] = 1;
    c.gpr[4] = field7;
    Some(c.pc + 128)
}

pub(super) fn read_adpcm_info_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(28))?;
    let field2 = word(m, c.gpr[1].wrapping_add(24))?;
    let field3 = word(m, c.gpr[1].wrapping_add(20))?;
    let field4 = word(m, c.gpr[1].wrapping_add(16))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = c.gpr[0];
    c.gpr[1] = value;
    c.gpr[28] = field4;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) mod table;
