//! Checked E1 voice handlers.
use super::*;

pub(super) fn pop_task<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[28].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[30] = c.gpr[3];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn pop_task_2<const OFFSET: u32, const OFFSET2: u32, const OFFSET3: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[28].wrapping_add(OFFSET))?;
    let value = c.gpr[28].wrapping_add(OFFSET2);
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET3), 4, field)?;
    let value2 = c.gpr[1].wrapping_add(OFFSET3);
    let value3 = field.wrapping_sub(4);
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = field;
    c.gpr[29] = value3;
    call(c, 0x8022_90c0, c.pc + 24)
}

pub(super) fn get_next_task<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(OFFSET))?;
    let value = field.wrapping_sub(4);
    c.gpr[4] = field;
    c.gpr[30] = value;
    call(c, 0x801b_1180, c.pc + 12)
}

pub(super) fn get_next_task_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(36))?;
    let field2 = word(m, c.gpr[1].wrapping_add(28))?;
    let field3 = word(m, c.gpr[1].wrapping_add(24))?;
    let field4 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn execute_task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[29].wrapping_add(36), 4, c.gpr[3])?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(12))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[12] = field2;
    c.gpr[31] = 0;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn cancel_task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[25].wrapping_add(0u32);
    let field = word(m, value.wrapping_add(4))?;
    let value2 = value.wrapping_add(4);
    c.gpr[0] = value2;
    c.gpr[3] = value;
    c.gpr[4] = field;
    c.gpr[27] = 0;
    c.gpr[29] = 0;
    c.gpr[31] = 0;
    Some(0x8028_038c)
}

pub(super) fn cancel_task_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[25].wrapping_add(c.gpr[31]);
    let field = word(m, value.wrapping_add(4))?;
    let value2 = value.wrapping_add(4);
    c.gpr[0] = value2;
    c.gpr[3] = value;
    c.gpr[4] = field;
    Some(0x8028_038c)
}

pub(super) fn wait_task(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[30].wrapping_add(40), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[31] = c.gpr[3];
    Some(0x8028_0404)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[3].wrapping_add(0x318), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(0x31c), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(0x31d), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn create(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(0x31d))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = c.gpr[6];
    Some(if c.cr_bit(2) { 0x8028_058c } else { c.pc + 56 })
}

pub(super) fn create_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30].wrapping_add(c.gpr[31]);
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = 0x8028_0600u32;
    c.gpr[5] = c.gpr[28];
    c.gpr[6] = value;
    c.gpr[7] = c.gpr[31];
    c.gpr[8] = c.gpr[29];
    c.gpr[9] = 0;
    call(c, 0x801b_5130, c.pc + 36)
}

pub(super) fn create_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[28].wrapping_add(0x318), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[28].wrapping_add(0x31c), 1, 0u32)?;
    fields.stage(m, c.gpr[28].wrapping_add(0x31d), 1, 1u32)?;
    fields.commit(m);
    c.gpr[0] = 1;
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = 0;
    call(c, 0x801b_5860, c.pc + 28)
}

pub(super) fn thread_func(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(0x8028_0634)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<9>::new();
    available(c)?;
    let value = c.gpr[3].wrapping_add(68);
    let value2 = c.gpr[3].wrapping_add(140);
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 4, 0x8034_f274u32)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(44),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(48),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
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
    fields.commit(m);
    compare(c, value.cmp(&value2));
    c.gpr[0] = 0;
    c.gpr[4] = value2;
    c.gpr[5] = 0x8034_f274u32;
    c.gpr[6] = value;
    c.fpr[0] = [sample; 2];
    c.fpr[1] = [sample2; 2];
    Some(if !c.cr_bit(0) { 0x8028_06e0 } else { c.pc + 72 })
}

pub(super) fn construct_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[4].wrapping_add(23);
    let value2 = value.wrapping_sub(c.gpr[6]);
    let value3 = value2.checked_div(24u32).unwrap_or(0);
    c.ctr = value3;
    c.gpr[0] = 24;
    c.gpr[4] = value3;
    Some(if !c.cr_bit(0) { 0x8028_06e0 } else { c.pc + 24 })
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    fields.stage(m, c.gpr[6], 4, fp::double_to_single(c.fpr[1][0].to_bits()))?;
    fields.stage(
        m,
        c.gpr[6].wrapping_add(4),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[6].wrapping_add(8),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[6].wrapping_add(12),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[6].wrapping_add(16),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[6].wrapping_add(20),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    let value = c.gpr[6].wrapping_add(24);
    fields.commit(m);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[6] = value;
    Some(if c.ctr != 0 { 0x8028_06c0 } else { c.pc + 32 })
}

pub(super) fn construct_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<16>::new();
    fields.stage(m, c.gpr[3].wrapping_add(148), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(156), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(157), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(158), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(159), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(162), 2, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(252), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(0x100), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(32), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(36), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(40), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn stop_finished(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(156))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x8028_08f4 } else { c.pc + 36 })
}

pub(super) fn stop_finished_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(12))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[3] = field;
    c.gpr[31] = 0;
    Some(if c.cr_bit(2) { 0x8028_08c0 } else { c.pc + 16 })
}

pub(super) fn stop_finished_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[30].wrapping_add(158), 1, 0u32)?;
    fields.stage(m, c.gpr[30].wrapping_add(157), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field3 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(8))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn calc(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[3].wrapping_add(162))?);
    let value = field & 4;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8028_09cc } else { c.pc + 12 })
}

pub(super) fn calc_2<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = c.gpr[REG2];
    c.gpr[REG3] = 0;
    c.gpr[REG4] = 0;
    Some(TARGET)
}

pub(super) fn calc_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = byte(m, c.gpr[31].wrapping_add(161))?;
    let sample = single(word(m, c.gpr[31].wrapping_add(228))?);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.fpr[31] = [sample; 2];
    Some(if !c.cr_bit(2) { 0x8028_0970 } else { c.pc + 16 })
}

pub(super) fn calc_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[25].wrapping_add(48))?);
    let sample2 = fmuls(c.fpr[31][0], sample);
    let value = c.gpr[31].wrapping_add(c.gpr[26]);
    c.gpr[27] = value;
    c.gpr[30] = 0;
    c.fpr[0] = [sample; 2];
    c.fpr[31] = [sample2; 2];
    Some(0x8028_099c)
}

pub(super) fn calc_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(c.gpr[26]);
    c.gpr[27] = value;
    c.gpr[30] = 0;
    Some(0x8028_099c)
}

pub(super) fn calc_6(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.gpr[4] = 0;
    c.fpr[1][0] = c.fpr[31][0];
    call(c, 0x8026_38a0, c.pc + 12)
}

pub(super) fn calc_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[25].wrapping_add(24);
    let value2 = c.gpr[26].wrapping_add(4);
    let value3 = c.gpr[29].wrapping_add(1);
    let field = word(m, c.gpr[31].wrapping_add(144))?;
    compare(c, (value3 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[25] = value;
    c.gpr[26] = value2;
    c.gpr[29] = value3;
    Some(if c.cr_bit(0) { 0x8028_0958 } else { c.pc + 24 })
}

pub(super) fn calc_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 0xffff_fffb;
    fields.stage(m, c.gpr[31].wrapping_add(162), 2, value)?;
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(162))?,
    ));
    let value2 = field2 & 8;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_09ec } else { c.pc + 24 })
}

pub(super) fn calc_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 8;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8028_09ec } else { c.pc + 12 })
}

pub(super) fn calc_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 0xffff_fff7;
    fields.stage(m, c.gpr[31].wrapping_add(162), 2, value)?;
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(162))?,
    ));
    let value2 = field2 & 16;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_0a14 } else { c.pc + 24 })
}

pub(super) fn calc_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 0xffff_ffef;
    fields.stage(m, c.gpr[31].wrapping_add(162), 2, value)?;
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(162))?,
    ));
    let value2 = field2 & 32;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_0a9c } else { c.pc + 24 })
}

pub(super) fn calc_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 32;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8028_0a9c } else { c.pc + 12 })
}

pub(super) fn calc_13<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0;
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = 0;
    Some(TARGET)
}

pub(super) fn calc_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(180))?);
    let sample2 = single(word(m, c.gpr[27].wrapping_add(64))?);
    let sample3 = fadds(sample, sample2);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample3; 2];
    call(c, 0x8028_3940, c.pc + 16)
}

pub(super) fn calc_15(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(c.gpr[26]);
    c.gpr[25] = value;
    c.gpr[29] = 0;
    c.gpr[30] = c.gpr[3];
    Some(0x8028_0a6c)
}

pub(super) fn calc_16(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30] & 0xffff;
    c.gpr[4] = value;
    call(c, 0x8026_3b90, c.pc + 8)
}

pub(super) fn calc_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(24);
    let value2 = c.gpr[26].wrapping_add(4);
    let value3 = c.gpr[28].wrapping_add(1);
    let field = word(m, c.gpr[31].wrapping_add(144))?;
    compare(c, (value3 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[26] = value2;
    c.gpr[27] = value;
    c.gpr[28] = value3;
    Some(if c.cr_bit(0) { 0x8028_0a30 } else { c.pc + 24 })
}

pub(super) fn calc_18(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 0xffff_ffdf;
    fields.stage(m, c.gpr[31].wrapping_add(162), 2, value)?;
    let field2 = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[31].wrapping_add(162))?,
    ));
    let value2 = field2 & 0x100;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_0b0c } else { c.pc + 24 })
}

pub(super) fn calc_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 0x100;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8028_0b0c } else { c.pc + 12 })
}

pub(super) fn calc_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[31].wrapping_add(162))?);
    let value = field & 128;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8028_0b78 } else { c.pc + 12 })
}

pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[30].wrapping_add(162))?);
    let value = field & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[31] = 0;
    Some(if c.cr_bit(2) { 0x8028_0c94 } else { c.pc + 16 })
}

pub(super) fn update_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[30].wrapping_add(162))?);
    let value = field & 2;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x8028_0cec } else { c.pc + 12 })
}

pub(super) fn update_3<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = c.gpr[REG2];
    c.gpr[REG3] = 0;
    Some(TARGET)
}

pub(super) fn free<const REG: usize, const REG2: usize, const REG3: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0;
    c.gpr[REG2] = c.gpr[REG3];
    Some(TARGET)
}

pub(super) fn free_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[28].wrapping_add(12), 4, c.gpr[30])?;
    let value = c.gpr[28].wrapping_add(4);
    let value2 = c.gpr[26].wrapping_add(1);
    let field = u32::from_be_bytes(fields.read(m, c.gpr[24].wrapping_add(144))?);
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[26] = value2;
    c.gpr[28] = value;
    Some(if c.cr_bit(0) { 0x8028_10f0 } else { c.pc + 24 })
}

pub(super) fn free_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[24].wrapping_add(140), 4, 0u32)?;
    fields.commit(m);
    c.gpr[30] = 0;
    call(c, 0x8028_2ef0, c.pc + 12)
}

pub(super) fn free_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[24].wrapping_add(156), 1, c.gpr[30])?;
    fields.commit(m);
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_1180, c.pc + 12)
}

pub(super) fn stop(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[3] = field;
    c.gpr[4] = 0;
    Some(if c.cr_bit(2) { 0x8028_13f8 } else { c.pc + 16 })
}

pub(super) fn stop_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[27].wrapping_add(158), 1, 0u32)?;
    fields.stage(m, c.gpr[27].wrapping_add(160), 1, 0u32)?;
    let value = c.gpr[1].wrapping_add(32);
    fields.stage(m, c.gpr[27].wrapping_add(159), 1, 0u32)?;
    fields.stage(m, c.gpr[27].wrapping_add(157), 1, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[11] = value;
    call(c, 0x802d_cdc0, c.pc + 32)
}

pub(super) fn set_volume<const REG: usize, const OFFSET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[REG].wrapping_add(OFFSET))?);
    float_order(c, c.fpr[1][0], sample);
    c.fpr[0] = [sample; 2];
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn set_volume_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let field = u32::from(half(m, c.gpr[3].wrapping_add(162))?);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(232),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    let value = field | 8;
    fields.stage(m, c.gpr[3].wrapping_add(162), 2, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn set_ve_volume(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(236))?);
    float_order(c, c.fpr[2][0], sample);
    c.fpr[0] = [sample; 2];
    Some(if !c.cr_bit(2) { 0x8028_1534 } else { c.pc + 12 })
}

pub(super) fn set_ve_volume_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    available(c)?;
    let field = u32::from(half(m, c.gpr[3].wrapping_add(162))?);
    fields.stage(
        m,
        c.gpr[3].wrapping_add(236),
        4,
        fp::double_to_single(c.fpr[2][0].to_bits()),
    )?;
    let value = field | 8;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(240),
        4,
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    fields.stage(m, c.gpr[3].wrapping_add(162), 2, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn set_pan_mode<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(OFFSET))?;
    compare(c, (c.gpr[4] as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 12 })
}

pub(super) fn set_biquad_filter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let field = byte(m, c.gpr[3].wrapping_add(165))?;
    compare(c, (c.gpr[4] as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[5] = 0;
    c.fpr[2][0] = c.fpr[1][0];
    Some(if c.cr_bit(2) { 0x8028_164c } else { c.pc + 20 })
}

pub(super) fn set_biquad_filter_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(184))?);
    float_order(c, c.fpr[2][0], sample);
    c.fpr[0] = [sample; 2];
    Some(if c.cr_bit(2) { 0x8028_1660 } else { c.pc + 12 })
}

pub(super) fn set_remote_filter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[4] as i32).cmp(&127i32));
    Some(if !c.cr_bit(1) { 0x8028_1690 } else { c.pc + 8 })
}

pub(super) fn set_remote_filter_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = ((c.gpr[4] as i32) >> 31) as u32;
    let value2 = c.gpr[4] & !value;
    let field = byte(m, c.gpr[3].wrapping_add(164))?;
    carry(c, (c.gpr[4] as i32) < 0 && c.gpr[4] & 0x7fff_ffff != 0);
    compare(c, (value2 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[4] = value2;
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 20 })
}

pub(super) fn set_main_send(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    let sample3 = fadds(c.fpr[1][0], sample);
    float_order(c, sample3, sample2);
    c.fpr[0] = [sample2; 2];
    c.fpr[1] = [sample3; 2];
    c.fpr[2] = [sample; 2];
    Some(if !c.cr_bit(0) { 0x8028_1728 } else { c.pc + 20 })
}

pub(super) fn set_fx_send<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[4].rotate_left(2) & 0xffff_fffc;
    let value2 = c.gpr[3].wrapping_add(value);
    let sample = single(word(m, value2.wrapping_add(OFFSET))?);
    float_order(c, c.fpr[1][0], sample);
    c.gpr[0] = value;
    c.gpr[4] = value2;
    c.fpr[0] = [sample; 2];
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 20 })
}

pub(super) fn set_voice_out_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    available(c)?;
    let value = c.gpr[4].wrapping_mul(24);
    let sample = single(word(m, c.gpr[5])?);
    let sample2 = single(word(m, c.gpr[5].wrapping_add(4))?);
    let sample3 = single(word(m, c.gpr[5].wrapping_add(8))?);
    let value2 = c.gpr[3].wrapping_add(value);
    let sample4 = single(word(m, c.gpr[5].wrapping_add(12))?);
    fields.stage(
        m,
        value2.wrapping_add(44),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[5].wrapping_add(16))?,
    ));
    fields.stage(
        m,
        value2.wrapping_add(48),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample6 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[5].wrapping_add(20))?,
    ));
    fields.stage(
        m,
        value2.wrapping_add(52),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        value2.wrapping_add(56),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    fields.stage(
        m,
        value2.wrapping_add(60),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    fields.stage(
        m,
        value2.wrapping_add(64),
        4,
        fp::double_to_single(sample6.to_bits()),
    )?;
    let field = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(162))?,
    ));
    let value3 = field | 60;
    fields.stage(m, c.gpr[3].wrapping_add(162), 2, value3)?;
    fields.commit(m);
    c.gpr[0] = value3;
    c.gpr[4] = value2;
    c.fpr[0] = [sample6; 2];
    c.fpr[1] = [sample5; 2];
    c.fpr[2] = [sample4; 2];
    c.fpr[3] = [sample3; 2];
    Some(c.lr & !3)
}

pub(super) fn set_priority(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 15;
    call(c, 0x8026_27c0, c.pc + 8)
}

pub(super) fn calc_ax_ve(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(232))?);
    let sample3 = fmuls(sample, sample2);
    c.gpr[26] = c.gpr[3];
    c.fpr[0] = [sample2; 2];
    c.fpr[31] = [sample3; 2];
    call(c, 0x8026_0860, c.pc + 20)
}

pub(super) fn calc_ax_ve_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fmuls(c.fpr[31][0], c.fpr[1][0]);
    c.gpr[28] = 0;
    c.gpr[30] = 0;
    c.gpr[31] = c.gpr[26];
    c.fpr[31] = [sample; 2];
    Some(0x8028_1d44)
}

pub(super) fn calc_ax_ve_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[31].wrapping_add(44))?);
    let value = c.gpr[26].wrapping_add(c.gpr[30]);
    let sample2 = single(word(m, c.gpr[26].wrapping_add(240))?);
    let sample3 = fmuls(c.fpr[31][0], sample);
    let sample4 = single(word(m, c.gpr[26].wrapping_add(236))?);
    let sample5 = fmuls(sample3, sample2);
    let sample6 = fmuls(sample3, sample4);
    c.gpr[27] = 0;
    c.gpr[29] = value;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample2; 2];
    c.fpr[2] = [sample3; 2];
    c.fpr[29] = [sample6; 2];
    c.fpr[30] = [sample5; 2];
    Some(0x8028_1d2c)
}

pub(super) fn calc_ax_ve_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[1][0] = c.fpr[30][0];
    c.fpr[2][0] = c.fpr[29][0];
    call(c, 0x8026_3a70, c.pc + 12)
}

pub(super) fn calc_ax_ve_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[31].wrapping_add(24);
    let value2 = c.gpr[30].wrapping_add(4);
    let value3 = c.gpr[28].wrapping_add(1);
    let field = word(m, c.gpr[26].wrapping_add(144))?;
    compare(c, (value3 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[28] = value3;
    c.gpr[30] = value2;
    c.gpr[31] = value;
    Some(if c.cr_bit(0) { 0x8028_1ce8 } else { c.pc + 24 })
}

pub(super) fn calc_ax_mix(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[25] = c.gpr[3];
    c.gpr[28] = 0;
    c.gpr[29] = 0;
    c.gpr[31] = c.gpr[3];
    Some(0x8028_1e44)
}

pub(super) fn calc_ax_mix_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(24);
    let value2 = c.gpr[1].wrapping_add(8);
    c.gpr[3] = c.gpr[25];
    c.gpr[4] = c.gpr[28];
    c.gpr[5] = c.gpr[27];
    c.gpr[6] = value;
    c.gpr[7] = value2;
    call(c, 0x8028_21e0, c.pc + 24)
}

pub(super) fn calc_ax_mix_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[25].wrapping_add(188))?;
    let value = c.gpr[29] | c.gpr[3];
    let value2 = value.wrapping_neg();
    let value3 = value2 | value;
    let value4 = value3.rotate_left(1) & 1;
    compare(c, field.cmp(&1u32));
    c.gpr[0] = value3;
    c.gpr[3] = value;
    c.gpr[4] = field;
    c.gpr[29] = value4;
    Some(if c.cr_bit(1) { 0x8028_1e10 } else { c.pc + 28 })
}

pub(super) fn reset_delta(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(c.gpr[31]);
    c.gpr[28] = 0;
    c.gpr[30] = value;
    Some(0x8028_1eb8)
}

pub(super) fn calc_mix_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<38>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(0x160), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(0x160);
    let sample = single(u32::from_be_bytes(
        fields.read(m, c.gpr[2].wrapping_sub(0x4574))?,
    ));
    fields.stage(m, value.wrapping_add(0x164), 4, c.lr)?;
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(0x150))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(0x140))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(0x130))?;
    SavedFloat(c.fpr[28]).stage(&mut fields, m, value.wrapping_add(0x120))?;
    SavedFloat(c.fpr[27]).stage(&mut fields, m, value.wrapping_add(0x110))?;
    SavedFloat(c.fpr[26]).stage(&mut fields, m, value.wrapping_add(0x100))?;
    SavedFloat(c.fpr[25]).stage(&mut fields, m, value.wrapping_add(240))?;
    SavedFloat(c.fpr[24]).stage(&mut fields, m, value.wrapping_add(224))?;
    SavedFloat(c.fpr[23]).stage(&mut fields, m, value.wrapping_add(208))?;
    SavedFloat(c.fpr[22]).stage(&mut fields, m, value.wrapping_add(192))?;
    SavedFloat(c.fpr[21]).stage(&mut fields, m, value.wrapping_add(176))?;
    SavedFloat(c.fpr[20]).stage(&mut fields, m, value.wrapping_add(160))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.fpr[2] = [sample; 2];
    c.fpr[3][0] = sample;
    c.fpr[4][0] = sample;
    c.fpr[5][0] = sample;
    c.fpr[6][0] = sample;
    Some(c.pc + 128)
}

pub(super) fn calc_mix_param_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<16>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_add(144), 8, c.fpr[19][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(152),
        4,
        fp::double_to_single(c.fpr[19][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(156),
        4,
        fp::double_to_single(c.fpr[19][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(128), 8, c.fpr[18][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(136),
        4,
        fp::double_to_single(c.fpr[18][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(140),
        4,
        fp::double_to_single(c.fpr[18][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(112), 8, c.fpr[17][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(120),
        4,
        fp::double_to_single(c.fpr[17][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(124),
        4,
        fp::double_to_single(c.fpr[17][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(96), 8, c.fpr[16][0].to_bits())?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(104),
        4,
        fp::double_to_single(c.fpr[16][0].to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(108),
        4,
        fp::double_to_single(c.fpr[16][1].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(92), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[1].wrapping_add(88), 4, c.gpr[30])?;
    fields.stage(m, c.gpr[1].wrapping_add(84), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[1].wrapping_add(80), 4, c.gpr[28])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(188))?);
    let value = field & 1;
    fields.commit(m);
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    c.gpr[8] = field;
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[5];
    c.gpr[30] = c.gpr[6];
    c.gpr[31] = c.gpr[7];
    Some(if c.cr_bit(2) { 0x8028_22dc } else { c.pc + 76 })
}

pub(super) fn calc_mix_param_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = c.gpr[5].wrapping_mul(24);
    let sample = single(word(m, c.gpr[3].wrapping_add(200))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(192))?);
    let sample3 = single(word(m, c.gpr[3].wrapping_add(196))?);
    let value2 = c.gpr[3].wrapping_add(value);
    let sample4 = single(word(m, value2.wrapping_add(60))?);
    let sample5 = fadds(sample, sample4);
    float_order(c, sample5, c.fpr[6][0]);
    c.gpr[0] = value;
    c.gpr[6] = value2;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample3; 2];
    c.fpr[4] = [sample5; 2];
    Some(if !c.cr_bit(0) { 0x8028_22d4 } else { c.pc + 36 })
}

pub(super) fn calc_mix_param_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(200))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(192))?);
    let sample3 = single(word(m, c.gpr[3].wrapping_add(196))?);
    let value = c.gpr[3].wrapping_add(c.gpr[0]);
    let sample4 = single(word(m, value.wrapping_add(60))?);
    let sample5 = fadds(sample, sample4);
    float_order(c, sample5, c.fpr[6][0]);
    c.gpr[6] = value;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[3] = [sample3; 2];
    c.fpr[4] = [sample5; 2];
    Some(if !c.cr_bit(0) { 0x8028_22d4 } else { c.pc + 32 })
}

pub(super) fn calc_mix_param_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[3].wrapping_add(204))?);
    let sample2 = single(word(m, c.gpr[3].wrapping_add(208))?);
    let sample3 = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    float_order(c, c.fpr[3][0], sample3);
    c.fpr[0] = [sample3; 2];
    c.fpr[5] = [sample; 2];
    c.fpr[6] = [sample2; 2];
    Some(if !c.cr_bit(1) { 0x8028_22ec } else { c.pc + 20 })
}

pub(super) fn calc_mix_param_6<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    let sample2 = fmuls(c.fpr[2][0], c.fpr[REG][0]);
    float_order(c, c.fpr[REG2][0], sample);
    c.fpr[0][0] = c.fpr[REG][0];
    c.fpr[1] = [sample; 2];
    c.fpr[REG3] = [sample2; 2];
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 20 })
}

pub(super) fn calc_mix_param_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    let sample2 = fmuls(c.fpr[2][0], c.fpr[4][0]);
    float_order(c, c.fpr[5][0], sample);
    c.fpr[0] = [sample; 2];
    c.fpr[1][0] = c.fpr[4][0];
    c.fpr[30] = [sample2; 2];
    Some(if !c.cr_bit(1) { 0x8028_233c } else { c.pc + 20 })
}

pub(super) fn calc_mix_param_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let value = 2u32.checked_shl(0u32 & 63).unwrap_or(0);
    let sample = fmuls(c.fpr[2][0], c.fpr[6][0]);
    let value2 = c.gpr[8] & value;
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[6] = 2;
    c.fpr[0] = [sample2; 2];
    c.fpr[1][0] = c.fpr[6][0];
    c.fpr[28] = [sample; 2];
    Some(if c.cr_bit(2) { 0x8028_23a0 } else { c.pc + 32 })
}

pub(super) fn calc_mix_param_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(64),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    let value = c.gpr[6].checked_shl(1u32 & 63).unwrap_or(0);
    let value2 = c.gpr[8] & value;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_23c0 } else { c.pc + 20 })
}

pub(super) fn calc_mix_param_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(68),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    let value = c.gpr[6].checked_shl(2u32 & 63).unwrap_or(0);
    let value2 = c.gpr[8] & value;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_23e0 } else { c.pc + 20 })
}

pub(super) fn calc_mix_param_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(72),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    let value = c.gpr[6].checked_shl(3u32 & 63).unwrap_or(0);
    let value2 = c.gpr[8] & value;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    Some(if c.cr_bit(2) { 0x8028_2400 } else { c.pc + 20 })
}

pub(super) fn calc_mix_param_12(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(76),
        4,
        fp::double_to_single(c.fpr[0][0].to_bits()),
    )?;
    fields.stage(m, c.gpr[1].wrapping_add(40), 4, 0u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(44), 1, 0u32)?;
    fields.stage(m, c.gpr[1].wrapping_add(45), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(248))?);
    fields.commit(m);
    compare(c, field.cmp(&8u32));
    c.gpr[0] = field;
    c.gpr[7] = 0;
    Some(if c.cr_bit(1) { 0x8028_24cc } else { c.pc + 32 })
}

pub(super) fn calc_mix_param_13(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = c.gpr[0].rotate_left(2) & 0xffff_fffc;
    let field = word(m, 0x8034_f250u32.wrapping_add(value))?;
    c.ctr = field;
    c.gpr[0] = value;
    c.gpr[6] = field;
    Some(field & !3)
}

pub(super) fn calc_mix_param_14(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(140))?;
    compare(c, (field as i32).cmp(&1i32));
    c.gpr[6] = field;
    Some(if !c.cr_bit(1) { 0x8028_256c } else { c.pc + 12 })
}

pub(super) fn calc_mix_param_15(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    compare(c, (c.gpr[6] as i32).cmp(&2i32));
    c.fpr[16] = [sample; 2];
    Some(if !c.cr_bit(2) { 0x8028_2590 } else { c.pc + 12 })
}

pub(super) fn calc_mix_param_16(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4550))?);
    compare(c, (c.gpr[4] as i32).cmp(&1i32));
    c.fpr[16] = [sample; 2];
    Some(if !c.cr_bit(2) { 0x8028_2590 } else { c.pc + 12 })
}

pub(super) fn calc_mix_param_17(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4578))?);
    c.fpr[16] = [sample; 2];
    call(c, 0x8026_0860, c.pc + 8)
}

pub(super) fn calc_mix_param_18(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&2i32));
    Some(if !c.cr_bit(2) { 0x8028_25d8 } else { c.pc + 8 })
}

pub(super) fn calc_mix_param_19(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    available(c)?;
    let value = c.gpr[29].wrapping_mul(24);
    let sample = single(word(m, c.gpr[28].wrapping_add(172))?);
    let sample2 = fadds(sample, c.fpr[16][0]);
    let value2 = c.gpr[28].wrapping_add(value);
    let sample3 = single(word(m, value2.wrapping_add(52))?);
    let sample4 = fadds(sample2, sample3);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(36),
        4,
        fp::double_to_single(sample4.to_bits()),
    )?;
    let sample5 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[28].wrapping_add(176))?,
    ));
    let sample6 = single(u32::from_be_bytes(fields.read(m, value2.wrapping_add(56))?));
    let sample7 = fadds(sample5, sample6);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(32),
        4,
        fp::double_to_single(sample7.to_bits()),
    )?;
    let sample8 = single(u32::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(36))?,
    ));
    let value3 = c.gpr[1].wrapping_add(40);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value3;
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample8; 2];
    call(c, 0x8028_37c0, c.pc + 56)
}

pub(super) fn calc_mix_param_20(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(36))?);
    let value = c.gpr[1].wrapping_add(40);
    let sample2 = -sample;
    c.gpr[3] = value;
    c.fpr[0] = [sample; 2];
    c.fpr[27][0] = c.fpr[1][0];
    c.fpr[1][0] = sample2;
    call(c, 0x8028_37c0, c.pc + 20)
}

pub(super) fn calc_mix_param_21(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(32))?);
    let value = c.gpr[1].wrapping_add(40);
    c.gpr[3] = value;
    c.fpr[26][0] = c.fpr[1][0];
    c.fpr[1] = [sample; 2];
    call(c, 0x8028_38a0, c.pc + 16)
}

pub(super) fn calc_mix_param_22(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4558))?);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(32))?);
    let value = c.gpr[1].wrapping_add(40);
    let sample3 = fsubs(sample, sample2);
    c.gpr[3] = value;
    c.fpr[0] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    c.fpr[24][0] = c.fpr[1][0];
    c.fpr[1] = [sample3; 2];
    call(c, 0x8028_38a0, c.pc + 24)
}

pub(super) fn calc_mix_param_23(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x454c))?);
    c.fpr[16][0] = c.fpr[1][0];
    c.fpr[1] = [sample; 2];
    call(c, 0x8028_3760, c.pc + 12)
}

pub(super) fn calc_mix_param_24(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let sample = fadds(c.fpr[27][0], c.fpr[26][0]);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4568))?);
    let sample3 = fmuls(sample2, sample);
    c.fpr[0] = [sample2; 2];
    c.fpr[2] = [sample; 2];
    c.fpr[17][0] = c.fpr[1][0];
    c.fpr[25] = [sample3; 2];
    call(c, 0x8026_0860, c.pc + 20)
}

pub(super) fn calc_mix_param_25(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    available(c)?;
    let sample = fmuls(c.fpr[28][0], c.fpr[27][0]);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    let sample3 = fmuls(c.fpr[28][0], c.fpr[26][0]);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(28),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample4 = fmuls(c.fpr[31][0], c.fpr[27][0]);
    let sample5 = fmuls(c.fpr[31][0], c.fpr[26][0]);
    let sample6 = fmuls(c.fpr[30][0], c.fpr[27][0]);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(24),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample7 = fmuls(c.fpr[30][0], c.fpr[26][0]);
    let sample8 = fmuls(c.fpr[29][0], c.fpr[27][0]);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(20),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    let sample9 = fmuls(c.fpr[29][0], c.fpr[26][0]);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(16),
        4,
        fp::double_to_single(sample.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(12),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(8),
        4,
        fp::double_to_single(sample2.to_bits()),
    )?;
    fields.commit(m);
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample; 2];
    c.fpr[2] = [sample2; 2];
    c.fpr[18] = [sample9; 2];
    c.fpr[19] = [sample8; 2];
    c.fpr[20] = [sample7; 2];
    c.fpr[21] = [sample6; 2];
    c.fpr[22] = [sample5; 2];
    c.fpr[23] = [sample4; 2];
    Some(0x8028_27c0)
}

pub(super) fn calc_mix_param_26(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(64))?);
    let sample2 = single(word(m, c.gpr[1].wrapping_add(68))?);
    let sample3 = fmuls(c.fpr[25][0], sample);
    let sample4 = single(word(m, c.gpr[1].wrapping_add(72))?);
    let sample5 = fmuls(c.fpr[25][0], sample2);
    let sample6 = single(word(m, c.gpr[1].wrapping_add(76))?);
    let sample7 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    let sample8 = fmuls(c.fpr[25][0], sample4);
    let sample9 = fmuls(c.fpr[25][0], sample6);
    fields.stage(
        m,
        c.gpr[1].wrapping_add(48),
        4,
        fp::double_to_single(sample3.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(52),
        4,
        fp::double_to_single(sample5.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(56),
        4,
        fp::double_to_single(sample8.to_bits()),
    )?;
    fields.stage(
        m,
        c.gpr[1].wrapping_add(60),
        4,
        fp::double_to_single(sample9.to_bits()),
    )?;
    fields.commit(m);
    float_order(c, c.fpr[23][0], sample7);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.fpr[0] = [sample7; 2];
    c.fpr[1] = [sample9; 2];
    c.fpr[2] = [sample8; 2];
    c.fpr[3] = [sample5; 2];
    c.fpr[4] = [sample3; 2];
    Some(c.pc + 60)
}

pub(super) fn calc_mix_param_27<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[3].cmp(&0xffffu32));
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 8 })
}

pub(super) fn calc_mix_param_28(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[3] & 0xffff;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    fields.stage(m, c.gpr[30], 2, value)?;
    fields.commit(m);
    float_order(c, c.fpr[22][0], sample);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.gpr[0] = value;
    c.fpr[0] = [sample; 2];
    Some(c.pc + 20)
}

pub(super) fn calc_mix_param_29(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    fields.stage(m, c.gpr[30], 2, c.gpr[0])?;
    fields.commit(m);
    float_order(c, c.fpr[22][0], sample);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.fpr[0] = [sample; 2];
    Some(c.pc + 16)
}

pub(super) fn calc_mix_param_30(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[3] & 0xffff;
    let sample = single(word(m, c.gpr[1].wrapping_add(28))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    fields.stage(m, c.gpr[30].wrapping_add(2), 2, value)?;
    fields.commit(m);
    float_order(c, sample, sample2);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.gpr[0] = value;
    c.fpr[0] = [sample2; 2];
    c.fpr[17] = [sample; 2];
    Some(c.pc + 24)
}

pub(super) mod table;
