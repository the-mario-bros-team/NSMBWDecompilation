//! Checked E1 storage handlers.
use super::*;

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<11>::new();
    available(c)?;
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f98))?,
    ));
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let sample2 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x3f94))?,
    ));
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_fb68u32)?;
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
        fp::double_to_single(sample2.to_bits()),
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
    let value2 = c.gpr[3].wrapping_add(80);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = 0;
    c.gpr[5] = 1;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample; 2];
    call(c, 0x8000_46b4, c.pc + 84)
}

pub(super) fn bind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[5].wrapping_add(8))?;
    let field2 = word(m, c.gpr[4].wrapping_add(4))?;
    let field3 = word(m, field.wrapping_add(12))?;
    compare(c, field2.cmp(&field3));
    c.gpr[3] = field3;
    c.gpr[6] = field2;
    Some(if !c.cr_bit(2) { 0x802b_630c } else { c.pc + 20 })
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3], 4, 0x8034_fba0u32)?;
    fields.commit(m);
    c.gpr[4] = 0x8034_fba0u32;
    Some(c.lr & !3)
}

pub(super) fn find_name_resource(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(64), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(64);
    fields.stage(m, value.wrapping_add(68), 4, c.lr)?;
    let value2 = value.wrapping_add(24);
    fields.stage(m, value.wrapping_add(60), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(56), 4, c.gpr[30])?;
    let value3 = c.gpr[13].wrapping_sub(0x5b78);
    fields.stage(m, value.wrapping_add(52), 4, c.gpr[29])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[5] = value2;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[4] = value3;
    c.gpr[31] = 0xffff_ffffu32;
    call(c, 0x8019_ff00, c.pc + 48)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    let value = c.gpr[31].wrapping_add(40);
    fields.stage(m, c.gpr[31].wrapping_add(32), 4, 0u32)?;
    fields.stage(m, c.gpr[31], 4, 0x8034_fbb8u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(36), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(40), 4, value)?;
    fields.stage(m, c.gpr[31].wrapping_add(44), 4, value)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value2 = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value2;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x8034_fbb8u32;
    c.gpr[5] = value;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[31], 4, 0x8034_fbd0u32)?;
    let value = c.gpr[31].wrapping_add(24);
    fields.stage(m, c.gpr[31].wrapping_add(20), 4, 1u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(16), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = value;
    c.gpr[4] = 0;
    c.gpr[5] = 28;
    c.gpr[6] = 1;
    call(c, 0x8000_46b4, c.pc + 44)
}

pub(super) fn init_handle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    let value2 = c.gpr[3].wrapping_add(24);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = value2;
    c.gpr[31] = c.gpr[5];
    call(c, 0x8019_f660, c.pc + 40)
}

pub(super) fn init_handle_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_neg();
    let value2 = value | c.gpr[3];
    let value3 = value2.rotate_left(1) & 1;
    compare(c, (value3 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[3] = value3;
    Some(if c.cr_bit(2) { 0x802b_74a0 } else { c.pc + 16 })
}

pub(super) fn find_archive(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4888))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = 0;
    Some(if c.cr_bit(2) { 0x802b_7520 } else { c.pc + 44 })
}

pub(super) fn find_archive_2<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    c.gpr[31] = 0x8042_0000u32;
    Some(TARGET)
}

pub(super) fn append_list(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(0x4888))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x802b_7578 } else { c.pc + 32 })
}

pub(super) fn append_list_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_3860u32;
    c.gpr[4] = c.gpr[31];
    call(c, 0x8022_8df0, c.pc + 16)
}

pub(super) fn mount(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 60;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    call(c, 0x802b_9240, c.pc + 16)
}

pub(super) fn mount_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = 1;
    c.gpr[31] = c.gpr[3];
    call(c, 0x802b_7460, c.pc + 20)
}

pub(super) fn construct_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 1, 0u32)?;
    fields.stage(m, c.gpr[3], 4, 0x8034_fbe0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[1] = value;
    c.gpr[4] = 0x8034_fbe0u32;
    c.gpr[31] = c.gpr[3];
    call(c, 0x802b_7bc0, c.pc + 44)
}

pub(super) fn destroy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3], 4, 0x8034_fbe0u32)?;
    let field = u32::from_be_bytes(fields.read(m, 0x8034_fbf0u32)?);
    fields.commit(m);
    c.ctr = field;
    c.gpr[12] = field;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn initiate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(120), 4, c.gpr[3])?;
    let value2 = c.gpr[3].wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x801b_2e20, c.pc + 32)
}

pub(super) fn open(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[3].wrapping_neg();
    let value2 = value | c.gpr[3];
    let value3 = value2.rotate_left(1) & 1;
    fields.stage(m, c.gpr[31].wrapping_add(4), 1, value3)?;
    fields.commit(m);
    compare(c, (value3 as i32).cmp(&0));
    c.gpr[0] = value3;
    Some(if c.cr_bit(2) { 0x802b_7c90 } else { c.pc + 20 })
}

pub(super) fn open_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_3870u32;
    c.gpr[4] = c.gpr[31];
    call(c, 0x8022_8df0, c.pc + 16)
}

pub(super) fn open_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = byte(m, c.gpr[31].wrapping_add(4))?;
    let field2 = word(m, c.gpr[1].wrapping_add(12))?;
    let field3 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field3;
    c.gpr[0] = field3;
    c.gpr[1] = value;
    c.gpr[3] = field;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn forward_converted_value(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = c.gpr[4];
    call(c, 0x801c_a680, c.pc + 28)
}

pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from(u8::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(4))?));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802b_7d58 } else { c.pc + 32 })
}

pub(super) fn close_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(4), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = 0x8042_3870u32;
    c.gpr[4] = c.gpr[31];
    call(c, 0x8022_8f80, c.pc + 24)
}

pub(super) fn run_locked_job(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    let value2 = c.gpr[3].wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    c.gpr[3] = value2;
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = c.gpr[6];
    call(c, 0x801b_2e60, c.pc + 52)
}

pub(super) fn run_locked_job_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[28].wrapping_add(196), 4, c.gpr[3])?;
    let value = c.gpr[28].wrapping_add(60);
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = c.gpr[30];
    c.gpr[6] = c.gpr[31];
    c.gpr[7] = 0x802b_7eb0u32;
    c.gpr[8] = 2;
    c.gpr[31] = 0xffff_ffffu32;
    call(c, 0x801c_aa30, c.pc + 40)
}

pub(super) fn run_locked_job_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(36))?;
    let field2 = word(m, c.gpr[1].wrapping_add(28))?;
    let field3 = word(m, c.gpr[1].wrapping_add(24))?;
    let field4 = word(m, c.gpr[1].wrapping_add(20))?;
    let field5 = word(m, c.gpr[1].wrapping_add(16))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn sync(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    let value2 = c.gpr[3].wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x801b_2e60, c.pc + 28)
}

pub(super) fn sync_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(196), 4, 0u32)?;
    let value = c.gpr[31].wrapping_add(8);
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = value;
    call(c, 0x801b_2f40, c.pc + 16)
}

pub(super) fn sync_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(28))?;
    let field2 = word(m, c.gpr[1].wrapping_add(36))?;
    let field3 = word(m, c.gpr[1].wrapping_add(8))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = field3;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn dvd_file_done_process(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[4].wrapping_add(60))?;
    let value = field.wrapping_add(160);
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = value;
    c.gpr[5] = 0;
    c.gpr[6] = field;
    Some(0x801b_23f0)
}

pub(super) fn load_to_main_ram(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[25] = c.gpr[3];
    c.gpr[3] = value;
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[28] = c.gpr[6];
    c.gpr[29] = c.gpr[7];
    c.gpr[30] = c.gpr[8];
    c.gpr[31] = c.gpr[9];
    call(c, 0x802b_7b00, c.pc + 36)
}

pub(super) fn load_to_main_ram_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[3] = value;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = c.gpr[27];
    c.gpr[6] = c.gpr[28];
    c.gpr[7] = c.gpr[29];
    c.gpr[8] = c.gpr[30];
    c.gpr[9] = c.gpr[31];
    call(c, 0x802b_7f80, c.pc + 32)
}

pub(super) fn load_to_main_ram_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(8);
    c.gpr[4] = 0xffff_ffffu32;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value;
    call(c, 0x802b_7b50, c.pc + 16)
}

pub(super) fn load_to_main_ram_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4878))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[12] = field;
    c.gpr[23] = c.gpr[5];
    c.gpr[24] = c.gpr[6];
    c.gpr[25] = c.gpr[7];
    c.gpr[26] = c.gpr[8];
    c.gpr[27] = c.gpr[9];
    c.gpr[28] = 0;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if c.cr_bit(2) { 0x802b_7fec } else { c.pc + 44 })
}

pub(super) fn load_to_main_ram_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[27], 4, c.gpr[3])?;
    let value = c.gpr[3].wrapping_add(31);
    let value2 = value & 0xffff_ffe0;
    fields.commit(m);
    compare(c, (c.gpr[31] as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[29] = value2;
    Some(if !c.cr_bit(2) { 0x802b_8040 } else { c.pc + 20 })
}

pub(super) fn load_to_main_ram_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_sub(c.gpr[25]);
    compare(c, (c.gpr[24] as i32).cmp(&1i32));
    c.gpr[3] = value;
    c.gpr[4] = 0xffff_ffe0u32;
    Some(if !c.cr_bit(2) { 0x802b_8030 } else { c.pc + 16 })
}

pub(super) fn load_to_main_ram_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 32;
    c.gpr[5] = c.gpr[23];
    call(c, 0x802b_8cc0, c.pc + 12)
}

pub(super) fn load_to_main_ram_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[28] = 1;
    c.gpr[31] = c.gpr[3];
    Some(if !c.cr_bit(2) { 0x802b_8050 } else { c.pc + 16 })
}

pub(super) fn load_to_main_ram_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[29].wrapping_sub(c.gpr[25]);
    let value2 = c.gpr[30].wrapping_add(60);
    c.gpr[3] = value2;
    c.gpr[4] = c.gpr[31];
    c.gpr[5] = value;
    c.gpr[6] = c.gpr[25];
    c.gpr[7] = 2;
    c.gpr[29] = value;
    call(c, 0x801c_ab20, c.pc + 28)
}

pub(super) fn load_to_main_ram_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[26], 4, c.gpr[29])?;
    let value = c.gpr[1].wrapping_add(144);
    fields.commit(m);
    c.gpr[3] = c.gpr[31];
    c.gpr[11] = value;
    call(c, 0x802d_cdb0, c.pc + 16)
}

pub(super) fn load_to_main_ramdecomp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(72))?;
    let field2 = word(m, c.gpr[1].wrapping_add(76))?;
    compare(c, (c.gpr[7] as i32).cmp(&1i32));
    c.gpr[20] = field2;
    c.gpr[23] = 0xffff_ffe0u32;
    c.gpr[24] = c.gpr[9];
    c.gpr[25] = c.gpr[3];
    c.gpr[26] = c.gpr[4];
    c.gpr[27] = c.gpr[5];
    c.gpr[28] = c.gpr[6];
    c.gpr[29] = c.gpr[8];
    c.gpr[30] = c.gpr[10];
    c.gpr[31] = field;
    Some(if !c.cr_bit(2) { 0x802b_8198 } else { c.pc + 48 })
}

pub(super) fn load_to_main_ramdecomp_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[7] as i32).cmp(&1i32));
    c.gpr[22] = 32;
    c.gpr[23] = 32;
    Some(if !c.cr_bit(2) { 0x802b_81a8 } else { c.pc + 16 })
}

pub(super) fn load_to_main_ramdecomp_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[25])?;
    let field2 = word(m, field.wrapping_add(28))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[25];
    c.gpr[12] = field2;
    c.gpr[22] = 0xffff_ffe0u32;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn load_to_main_ramdecomp_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(31);
    let value2 = value & 0xffff_ffe0;
    let value3 = value2.wrapping_sub(c.gpr[29]);
    compare(c, (c.gpr[24] as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[21] = value3;
    Some(if c.cr_bit(2) { 0x802b_81f4 } else { c.pc + 20 })
}

pub(super) fn load_to_main_ramdecomp_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[25].wrapping_add(60);
    c.gpr[4] = c.gpr[20];
    c.gpr[5] = c.gpr[3];
    c.gpr[3] = value;
    c.gpr[6] = c.gpr[29];
    c.gpr[7] = 2;
    call(c, 0x801c_ab20, c.pc + 24)
}

pub(super) fn load_to_main_ramdecomp_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[26])?;
    let field2 = word(m, field.wrapping_add(16))?;
    c.ctr = field2;
    c.gpr[12] = field2;
    c.gpr[24] = c.gpr[3];
    c.gpr[3] = c.gpr[26];
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn load_to_main_ramdecomp_7(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[24] as i32).cmp(&(c.gpr[3] as i32)));
    Some(if !c.cr_bit(2) { 0x802b_82a4 } else { c.pc + 8 })
}

pub(super) fn load_to_main_ramdecomp_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[26])?;
    let field2 = word(m, field.wrapping_add(8))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[26];
    c.gpr[4] = c.gpr[27];
    c.gpr[5] = c.gpr[21];
    c.gpr[12] = field2;
    c.gpr[22] = 0;
    call(c, c.ctr & !3, c.pc + 32)
}

pub(super) fn load_to_main_ramdecomp_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[21].wrapping_sub(c.gpr[22]);
    let value2 = c.gpr[25].wrapping_add(60);
    compare(c, value.cmp(&c.gpr[30]));
    c.gpr[3] = value2;
    c.gpr[4] = c.gpr[20];
    c.gpr[5] = value;
    Some(if c.cr_bit(0) { 0x802b_837c } else { c.pc + 20 })
}

pub(super) fn load_to_main_ramdecomp_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(31);
    let value2 = c.gpr[29].wrapping_add(c.gpr[22]);
    let value3 = value & 0xffff_ffe0;
    c.gpr[0] = value;
    c.gpr[5] = value3;
    c.gpr[6] = value2;
    c.gpr[7] = 2;
    call(c, 0x801c_ab20, c.pc + 24)
}

pub(super) fn load_to_main_ramdecomp_11(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[5].wrapping_add(31);
    let value2 = c.gpr[29].wrapping_add(c.gpr[22]);
    let value3 = value & 0xffff_ffe0;
    c.gpr[0] = value;
    c.gpr[5] = value3;
    c.gpr[6] = value2;
    c.gpr[7] = 2;
    call(c, 0x801c_ab20, c.pc + 20)
}

pub(super) fn load_to_main_ramdecomp_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[23] = c.gpr[3];
    Some(if c.cr_bit(0) { 0x802b_83c8 } else { c.pc + 12 })
}

pub(super) fn load_to_main_ramdecomp_13(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[22].wrapping_add(c.gpr[23]);
    c.gpr[22] = value;
    Some(0x802b_8364)
}

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, c.gpr[5])?;
    let value2 = c.gpr[3].wrapping_add(12);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = value2;
    call(c, 0x801d_6880, c.pc + 28)
}

pub(super) fn decomp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    let value2 = c.gpr[3].wrapping_add(12);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = value2;
    call(c, 0x801d_6b60, c.pc + 20)
}

pub(super) fn decomp_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].leading_zeros();
    let value2 = value.rotate_left(27) & 0x07ff_ffff;
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value3 = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value3;
    c.gpr[3] = value2;
    Some(c.lr & !3)
}

pub(super) fn return_32(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 32;
    Some(c.lr & !3)
}

pub(super) fn construct_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0x8034_fc80u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, c.gpr[5])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[4])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(16))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[0] = c.gpr[4];
    c.gpr[1] = value;
    c.gpr[6] = 0x8034_fc80u32;
    c.gpr[12] = field2;
    c.gpr[31] = c.gpr[3];
    let original = c.gpr[3];
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = original;
    call(c, c.ctr & !3, c.pc + 68)
}

pub(super) fn relay_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(24))?;
    let field2 = word(m, c.gpr[3].wrapping_add(20))?;
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = field;
    c.gpr[5] = field2;
    Some(0x802b_8cc0)
}

pub(super) fn initialize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = 0x8042_3880u32;
    c.gpr[4] = 32;
    call(c, 0x8022_8dd0, c.pc + 28)
}

pub(super) fn initialize_2<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_3890u32;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn initialize_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(0x486c), 4, 1u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    Some(c.lr & !3)
}

pub(super) fn construct_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    let value = c.gpr[13].wrapping_sub(0x5b60);
    fields.stage(m, c.gpr[30], 4, 0x8034_fd10u32)?;
    let value2 = c.gpr[30].wrapping_add(40);
    fields.stage(m, c.gpr[30].wrapping_add(16), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[30].wrapping_add(20), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(24), 4, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(52), 4, value)?;
    fields.stage(m, c.gpr[30].wrapping_add(28), 2, 0u32)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    c.gpr[4] = 8;
    c.gpr[5] = 0;
    call(c, 0x8022_8dd0, c.pc + 52)
}

pub(super) fn construct_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_3890u32;
    c.gpr[31] = 0x8042_0000u32;
    call(c, 0x801b_2e60, c.pc + 12)
}

pub(super) fn construct_9(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_3880u32;
    c.gpr[4] = c.gpr[30];
    call(c, 0x8022_8df0, c.pc + 16)
}

pub(super) fn alloc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4870))?;
    c.gpr[26] = c.gpr[3];
    c.gpr[27] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    c.gpr[29] = field;
    c.gpr[30] = 0x8034_fc98u32;
    call(c, 0x801b_4b30, c.pc + 28)
}

pub(super) fn alloc_2<const OFFSET: u32, const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG] = field;
    c.gpr[REG2] = c.gpr[3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn alloc_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[29] as i32).cmp(&0));
    c.gpr[28] = c.gpr[29];
    c.gpr[29] = 0;
    Some(if c.cr_bit(2) { 0x802b_8e28 } else { c.pc + 16 })
}

pub(super) fn find_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[4] = 0x8042_0000u32;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = 0x8042_3890u32;
    c.gpr[30] = 0;
    call(c, 0x801b_2e60, c.pc + 44)
}

pub(super) fn find_contain_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = 0;
    call(c, 0x801d_3cf0, c.pc + 24)
}

pub(super) fn find_contain_heap_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(12))?;
    let field2 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) mod table;
