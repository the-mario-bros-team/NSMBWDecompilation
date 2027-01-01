//! Checked E1 handlers shared by sound, layout and EGG.
use super::*;

pub(super) fn setup_call<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = value;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn test_branch<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn setup_call_2<const OFFSET: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    let sample2 = fmuls(sample, c.fpr[REG][0]);
    c.fpr[0] = [sample; 2];
    c.fpr[1] = [sample2; 2];
    call(c, 0x802d_cc4c, c.pc + 12)
}

pub(super) fn inspect_return<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const OFFSET6: u32,
    const OFFSET7: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    paired(c, true, false)?;
    let field = word(m, c.gpr[1].wrapping_add(OFFSET))?;
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(OFFSET2))?;
    let field2 = word(m, c.gpr[1].wrapping_add(OFFSET3))?;
    let field3 = word(m, c.gpr[1].wrapping_add(OFFSET4))?;
    let field4 = word(m, c.gpr[1].wrapping_add(OFFSET5))?;
    let field5 = word(m, c.gpr[1].wrapping_add(OFFSET6))?;
    let value = c.gpr[1].wrapping_add(OFFSET7);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    c.fpr[31] = restored31.0;
    Some(c.lr & !3)
}

pub(super) fn inspect_branch<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG2] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_branch_2<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_call<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const OFFSET6: u32,
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(OFFSET3), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(OFFSET4), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(OFFSET5), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(OFFSET6), 4, c.gpr[28])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[REG];
    c.gpr[REG2] = c.gpr[REG3];
    call(c, 0x801b_1140, c.pc + 40)
}

pub(super) fn store_call_2<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    call(c, TARGET, c.pc + 24)
}

pub(super) fn test_branch_2<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&(c.gpr[REG2] as i32)));
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 8 })
}

pub(super) fn store_call_3<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const REG5: usize,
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
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[REG];
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = c.gpr[REG5];
    call(c, TARGET, c.pc + 40)
}

pub(super) fn store_branch<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(OFFSET))?,
    ));
    let value2 = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 24 })
}

pub(super) fn setup_next<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG2] = value;
    Some(TARGET)
}

pub(super) fn test_branch_3<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    c.gpr[REG2] = c.gpr[REG3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_call_4<const REG: usize, const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[1].wrapping_add(8), 4, c.gpr[31])?;
    let value = c.gpr[REG].wrapping_add(OFFSET);
    let value2 = c.gpr[1].wrapping_add(8);
    let value3 = c.gpr[3].wrapping_add(OFFSET2);
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = value3;
    call(c, 0x8022_9160, c.pc + 24)
}

pub(super) fn inspect_branch_3<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const OFFSET2: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    let value2 = c.gpr[REG2].wrapping_add(1);
    let field = word(m, c.gpr[REG3].wrapping_add(OFFSET2))?;
    compare(c, value2.cmp(&field));
    c.gpr[0] = field;
    c.gpr[REG2] = value2;
    c.gpr[REG] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 20 })
}

pub(super) fn inspect_branch_4<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, c.gpr[REG2].cmp(&field));
    c.gpr[0] = field;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_branch_5<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[REG2] = c.gpr[3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn setup_call_3<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const REG5: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = value;
    c.gpr[REG5] = value;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn store_call_5<
    const REG: usize,
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[REG].wrapping_add(OFFSET);
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET2), 4, value)?;
    let value2 = c.gpr[REG].wrapping_add(OFFSET3);
    let value3 = c.gpr[1].wrapping_add(OFFSET2);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value2;
    c.gpr[4] = value3;
    c.gpr[5] = c.gpr[29];
    call(c, 0x8022_9160, c.pc + 24)
}

pub(super) fn inspect_branch_6<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG2] = field;
    c.gpr[REG3] = c.gpr[3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn store_return<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[13].wrapping_sub(OFFSET), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn store_call_6<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[30] = c.gpr[5];
    call(c, TARGET, c.pc + 44)
}

pub(super) fn test_branch_4<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, c.gpr[REG].cmp(&c.gpr[REG2]));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn setup_call_4<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG2] = value;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn inspect_next<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(OFFSET))?;
    c.gpr[0] = field;
    Some(TARGET)
}

pub(super) fn inspect_branch_7<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG2] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_call<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    c.gpr[REG2] = field;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn inspect_call_2<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(OFFSET))?;
    c.ctr = c.gpr[12];
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0;
    c.gpr[5] = field;
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn setup_call_5<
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
    c.gpr[REG3] = c.gpr[REG4];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn setup_call_6<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 3;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn inspect_call_3<const OFFSET: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[30].wrapping_add(OFFSET))?;
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[REG];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn test_branch_5<
    const REG: usize,
    const REG2: usize,
    const OFFSET: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(1);
    let value2 = c.gpr[REG2].wrapping_add(OFFSET);
    compare(c, (value as i32).cmp(&3i32));
    c.gpr[REG] = value;
    c.gpr[REG2] = value2;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn test_branch_6<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(1);
    let value2 = c.gpr[REG2].wrapping_add(4);
    compare(c, (value as i32).cmp(&4i32));
    c.gpr[REG] = value;
    c.gpr[REG2] = value2;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 16 })
}

pub(super) fn store_branch_2<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(OFFSET))?,
    ));
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 32 })
}

pub(super) fn inspect_branch_8<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    compare(c, (field as i32).cmp(&4i32));
    c.gpr[0] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_branch_9<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_call_7<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    c.gpr[4] = 1;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn setup_call_8<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 2;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn test_branch_7<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    Some(if c.cr_bit(2) { c.lr & !3 } else { c.pc + 8 })
}

pub(super) fn inspect_return_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(12))?;
    let field2 = word(m, c.gpr[1].wrapping_add(8))?;
    let field3 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field3;
    c.gpr[0] = field3;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[30];
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn store_return_2<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(OFFSET), 1, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn test_branch_8<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&0));
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 8 })
}

pub(super) fn test_branch_9<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, c.gpr[3].cmp(&64u32));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn setup_call_9<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[3] = value;
    c.gpr[REG2] = c.gpr[REG3];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn test_branch_10<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, 1i32.cmp(&0));
    c.gpr[REG] = 1;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_return_3<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(OFFSET))?;
    let field2 = word(m, c.gpr[1].wrapping_add(OFFSET2))?;
    let field3 = word(m, c.gpr[1].wrapping_add(OFFSET3))?;
    let field4 = word(m, c.gpr[1].wrapping_add(OFFSET4))?;
    let value = c.gpr[1].wrapping_add(OFFSET5);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 1;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn inspect_return_4<const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(36))?;
    let field2 = word(m, c.gpr[1].wrapping_add(28))?;
    let field3 = word(m, c.gpr[1].wrapping_add(24))?;
    let field4 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[REG];
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn inspect_branch_10<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (c.gpr[REG2] as i32).cmp(&(field as i32)));
    c.gpr[REG3] = field;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_next_2<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0;
    Some(TARGET)
}

pub(super) fn test_branch_11<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&1i32));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn test_branch_12<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&2i32));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn test_branch_13<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&4i32));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn setup_return<const REG: usize, const OFFSET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG] = value;
    Some(c.lr & !3)
}

pub(super) fn setup_branch<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = c.gpr[3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn setup_call_10<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(OFFSET);
    c.gpr[3] = 1;
    c.gpr[11] = value;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn inspect_return_5<const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(28))?;
    let field2 = word(m, c.gpr[1].wrapping_add(24))?;
    let field3 = word(m, c.gpr[1].wrapping_add(20))?;
    let field4 = word(m, c.gpr[1].wrapping_add(16))?;
    let field5 = word(m, c.gpr[1].wrapping_add(36))?;
    let value = c.gpr[1].wrapping_add(32);
    c.lr = field5;
    c.gpr[0] = field5;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[REG];
    c.gpr[28] = field4;
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn store_call_7<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[REG] = c.gpr[3];
    call(c, TARGET, c.pc + 28)
}

pub(super) fn store_call_8<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    call(c, TARGET, c.pc + 32)
}

pub(super) fn inspect_return_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(12))?;
    let field2 = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn setup_next_3<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[3].wrapping_sub(OFFSET);
    c.gpr[3] = value;
    Some(TARGET)
}

pub(super) fn test_branch_14<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&3i32));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_branch_11<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[REG2] = 1;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn inspect_branch_12<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG2] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn test_branch_15<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    c.gpr[REG2] = 0;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_call_9<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[30] = c.gpr[4];
    call(c, TARGET, c.pc + 36)
}

pub(super) fn setup_call_11<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = c.gpr[REG2];
    call(c, TARGET, c.pc + 8)
}

pub(super) fn setup_call_12<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 40;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn test_branch_16<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_branch_13<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG2] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_return_3<const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let value = c.gpr[13].wrapping_sub(OFFSET);
    fields.stage(m, c.gpr[13].wrapping_sub(OFFSET2), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    Some(c.lr & !3)
}

pub(super) fn inspect_next_2<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    c.gpr[REG2] = field;
    Some(TARGET)
}

pub(super) fn inspect_branch_14<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[3] = field;
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_next_4<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 1;
    Some(TARGET)
}

pub(super) fn setup_branch_2<
    const OFFSET: u32,
    const REG: usize,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    float_order(c, c.fpr[REG][0], sample);
    c.fpr[REG2] = [sample; 2];
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_branch_3<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[REG])?);
    let value = c.gpr[27].wrapping_add(1);
    let sample2 = fadds(sample, c.fpr[1][0]);
    fields.stage(m, c.gpr[REG], 4, fp::double_to_single(sample2.to_bits()))?;
    let value2 = c.gpr[REG].wrapping_add(4);
    fields.commit(m);
    compare(c, (value as i32).cmp(&3i32));
    c.gpr[27] = value;
    c.gpr[REG] = value2;
    c.fpr[0] = [sample2; 2];
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 28 })
}

pub(super) fn setup_next_5<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0;
    c.gpr[REG2] = 0;
    Some(TARGET)
}

pub(super) fn inspect_branch_15<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, field.cmp(&c.gpr[REG2]));
    c.gpr[REG3] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_return_4<const OFFSET: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    fields.stage(
        m,
        c.gpr[3].wrapping_add(OFFSET),
        4,
        fp::double_to_single(c.fpr[REG][0].to_bits()),
    )?;
    fields.commit(m);
    Some(c.lr & !3)
}

pub(super) fn inspect_return_7<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(OFFSET))?;
    let value = field.wrapping_neg();
    let value2 = value | field;
    let value3 = value2.rotate_left(1) & 1;
    c.gpr[0] = value2;
    c.gpr[3] = value3;
    Some(c.lr & !3)
}

pub(super) fn test_branch_17<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    c.gpr[REG2] = c.gpr[REG];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_branch_4<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.commit(m);
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[31] = c.gpr[3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 28 })
}

pub(super) fn test_branch_18<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_call_4<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    let field2 = word(m, field.wrapping_add(OFFSET))?;
    c.ctr = field2;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 16)
}

pub(super) fn inspect_call_5<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const REG5: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    let field2 = word(m, field.wrapping_add(OFFSET))?;
    c.ctr = field2;
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = c.gpr[REG5];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn store_branch_5<
    const OFFSET: u32,
    const REG: usize,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(OFFSET), 4, c.gpr[REG])?;
    fields.commit(m);
    compare(c, (c.gpr[REG2] as i32).cmp(&0));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_call_6<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const REG5: usize,
    const REG6: usize,
    const REG7: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    let field2 = word(m, field.wrapping_add(OFFSET))?;
    c.ctr = field2;
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = c.gpr[REG5];
    c.gpr[REG6] = c.gpr[REG7];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn setup_return_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(c.lr & !3)
}

pub(super) fn setup_call_13<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[3] = value;
    c.gpr[REG2] = value;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn store_call_10<
    const OFFSET: u32,
    const REG: usize,
    const REG2: usize,
    const OFFSET2: u32,
    const REG3: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET), 4, c.gpr[REG])?;
    let value = c.gpr[REG2].wrapping_add(OFFSET2);
    let value2 = c.gpr[1].wrapping_add(OFFSET);
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = c.gpr[REG3];
    call(c, 0x8022_9160, c.pc + 20)
}

pub(super) fn store_branch_6<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const OFFSET6: u32,
    const OFFSET7: u32,
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(OFFSET3), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(OFFSET4), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(OFFSET5), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(OFFSET6), 4, c.gpr[28])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(OFFSET7))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[REG];
    c.gpr[29] = c.gpr[REG2];
    c.gpr[30] = c.gpr[REG3];
    c.gpr[31] = c.gpr[REG4];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 56 })
}

pub(super) fn test_branch_19<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, c.gpr[REG].cmp(&c.gpr[REG2]));
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_return_8<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const OFFSET6: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(OFFSET))?;
    let field2 = word(m, c.gpr[1].wrapping_add(OFFSET2))?;
    let field3 = word(m, c.gpr[1].wrapping_add(OFFSET3))?;
    let field4 = word(m, c.gpr[1].wrapping_add(OFFSET4))?;
    let field5 = word(m, c.gpr[1].wrapping_add(OFFSET5))?;
    let value = c.gpr[1].wrapping_add(OFFSET6);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 1;
    c.gpr[28] = field5;
    c.gpr[29] = field4;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn inspect_return_9<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const OFFSET5: u32,
    const REG: usize,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(OFFSET))?;
    let field2 = word(m, c.gpr[1].wrapping_add(OFFSET2))?;
    let field3 = word(m, c.gpr[1].wrapping_add(OFFSET3))?;
    let field4 = word(m, c.gpr[1].wrapping_add(OFFSET4))?;
    let value = c.gpr[1].wrapping_add(OFFSET5);
    c.lr = field4;
    c.gpr[0] = field4;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[REG];
    c.gpr[29] = field3;
    c.gpr[30] = field2;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn store_call_11<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    call(c, TARGET, c.pc + 32)
}

pub(super) fn inspect_next_3<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG2] = value;
    c.gpr[REG3] = field;
    Some(TARGET)
}

pub(super) fn inspect_call_7<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    let value = c.gpr[REG].wrapping_sub(OFFSET);
    c.gpr[3] = value;
    c.gpr[REG] = field;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn setup_call_14<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 0;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn inspect_call_8<const OFFSET: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    c.gpr[REG] = field;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn store_branch_7<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<3>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from(u8::from_be_bytes(
        fields.read(m, c.gpr[13].wrapping_sub(OFFSET))?,
    ));
    let value2 = field as i8 as i32 as u32;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[1] = value;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 28 })
}

pub(super) fn setup_call_15<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const OFFSET2: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    let value2 = c.gpr[REG2].wrapping_add(OFFSET2);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = 1;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn inspect_next_4<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[REG2] = field;
    c.gpr[REG3] = value;
    Some(TARGET)
}

pub(super) fn store_return_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn test_branch_20<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_sub(OFFSET);
    compare(c, (c.gpr[REG2] as i32).cmp(&8i32));
    c.gpr[REG3] = value;
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 12 })
}

pub(super) fn test_branch_21<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, c.gpr[3].cmp(&c.gpr[REG]));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_return_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 1;
    Some(c.lr & !3)
}

pub(super) fn store_branch_8<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const REG: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(OFFSET3), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(OFFSET4), 4, c.gpr[30])?;
    fields.commit(m);
    compare(c, (c.gpr[REG] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 36 })
}

pub(super) fn store_call_12<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const OFFSET2: u32,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[REG].wrapping_add(OFFSET), 4, c.gpr[REG2])?;
    let value = c.gpr[REG3].wrapping_add(OFFSET2);
    fields.commit(m);
    c.gpr[REG4] = value;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn setup_call_16<
    const OFFSET: u32,
    const REG: usize,
    const OFFSET2: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[1].wrapping_add(OFFSET);
    let value2 = c.gpr[REG].wrapping_add(OFFSET2);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn inspect_branch_16<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (c.gpr[REG2] as i32).cmp(&(field as i32)));
    c.gpr[REG3] = field;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_next_6<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = c.gpr[REG2];
    Some(TARGET)
}

pub(super) fn test_branch_22<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&(c.gpr[REG2] as i32)));
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_branch_17<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[0] = field;
    c.gpr[REG2] = c.gpr[3];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn setup_branch_3<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.ctr = c.ctr.wrapping_sub(1);
    c.gpr[REG] = value;
    Some(if c.ctr != 0 { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_branch_18<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const OFFSET2: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    let value2 = c.gpr[REG2].wrapping_add(1);
    let field = word(m, c.gpr[REG3].wrapping_add(OFFSET2))?;
    compare(c, (value2 as i32).cmp(&(field as i32)));
    c.gpr[0] = field;
    c.gpr[REG] = value;
    c.gpr[REG2] = value2;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 20 })
}

pub(super) fn setup_call_17<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    available(c)?;
    c.gpr[3] = c.gpr[REG];
    c.fpr[REG2][0] = c.fpr[REG3][0];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn inspect_call_9<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    c.gpr[REG2] = c.gpr[REG3];
    c.gpr[REG4] = field;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn setup_call_18<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    c.gpr[4] = c.gpr[REG2];
    c.gpr[5] = c.gpr[REG3];
    call(c, TARGET, c.pc + 16)
}

pub(super) fn inspect_branch_19<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const OFFSET2: u32,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    let value2 = c.gpr[REG2].wrapping_add(1);
    let field = word(m, c.gpr[REG3].wrapping_add(OFFSET2))?;
    compare(c, (value2 as i32).cmp(&(field as i32)));
    c.gpr[REG4] = field;
    c.gpr[REG2] = value2;
    c.gpr[REG] = value;
    Some(if c.cr_bit(0) { TARGET } else { c.pc + 20 })
}

pub(super) fn inspect_branch_20<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = u32::from(half(m, c.gpr[REG].wrapping_add(56))?);
    compare(c, field.cmp(&1u32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn test_branch_23<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, 1i32.cmp(&0));
    c.gpr[REG] = 1;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_call_19<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].wrapping_add(OFFSET);
    c.gpr[3] = value;
    c.gpr[REG2] = 1;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn store_call_13<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[REG].wrapping_add(OFFSET), 4, c.gpr[REG2])?;
    fields.commit(m);
    c.gpr[REG3] = c.gpr[REG4];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn test_branch_24<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&1i32));
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn inspect_call_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29])?;
    let field2 = word(m, field.wrapping_add(8))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = 0xffff_ffffu32;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn store_call_14<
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
    let mut fields = Edits::<11>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    let value2 = value.wrapping_add(OFFSET3);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(OFFSET4))?;
    SavedFloat(c.fpr[30]).stage(&mut fields, m, value.wrapping_add(OFFSET5))?;
    SavedFloat(c.fpr[29]).stage(&mut fields, m, value.wrapping_add(OFFSET3))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, TARGET, c.pc + 44)
}

pub(super) fn setup_call_20<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(OFFSET);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(OFFSET2))?;
    let restored30 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(OFFSET3))?;
    let restored29 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(OFFSET))?;
    c.gpr[11] = value;
    c.fpr[29] = restored29.0;
    c.fpr[30] = restored30.0;
    c.fpr[31] = restored31.0;
    call(c, TARGET, c.pc + 32)
}

pub(super) fn store_return_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[3], 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn inspect_branch_21<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, c.gpr[REG2].cmp(&field));
    c.gpr[0] = field;
    c.gpr[REG3] = c.gpr[REG4];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn store_call_15<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    paired(c, false, true)?;
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    let value2 = value.wrapping_add(OFFSET3);
    SavedFloat(c.fpr[31]).stage(&mut fields, m, value.wrapping_add(OFFSET3))?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[11] = value2;
    call(c, TARGET, c.pc + 28)
}

pub(super) fn setup_call_21<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    paired(c, true, false)?;
    let value = c.gpr[1].wrapping_add(OFFSET);
    let restored31 = SavedFloat::read(&Edits::<0>::new(), m, c.gpr[1].wrapping_add(OFFSET))?;
    c.gpr[11] = value;
    c.fpr[31] = restored31.0;
    call(c, TARGET, c.pc + 16)
}

pub(super) fn setup_branch_4<
    const OFFSET: u32,
    const REG: usize,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    float_order(c, c.fpr[REG][0], sample);
    c.fpr[REG2] = [sample; 2];
    Some(if !c.cr_bit(1) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_branch_22<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(OFFSET))?;
    compare(c, (field as i32).cmp(&1i32));
    c.gpr[0] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_call_22<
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
    call(c, TARGET, c.pc + 12)
}

pub(super) fn store_next<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[REG].wrapping_add(OFFSET), 4, c.gpr[REG2])?;
    fields.commit(m);
    Some(TARGET)
}

pub(super) fn store_branch_9<const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[1].wrapping_add(OFFSET))?);
    let sample2 = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET2), 2, c.gpr[0])?;
    fields.commit(m);
    float_order(c, sample, sample2);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.fpr[0] = [sample2; 2];
    c.fpr[17] = [sample; 2];
    Some(c.pc + 20)
}

pub(super) fn store_branch_10<const OFFSET: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(0x4574))?);
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET), 2, c.gpr[0])?;
    fields.commit(m);
    float_order(c, c.fpr[REG][0], sample);
    if c.cr_bit(0) {
        c.cr |= 1 << 29;
    }
    c.fpr[0] = [sample; 2];
    Some(c.pc + 16)
}

pub(super) fn inspect_branch_23<
    const REG: usize,
    const REG2: usize,
    const REG3: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG].wrapping_add(8))?;
    compare(c, c.gpr[REG2].cmp(&field));
    c.gpr[REG3] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn test_branch_25<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let value = c.gpr[REG].rotate_left(29) & 0x1fff_ffff;
    compare(c, (value as i32).cmp(&0));
    c.ctr = value;
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_branch_5<const OFFSET: u32, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    float_order(c, c.fpr[REG][0], sample);
    if c.cr_bit(1) {
        c.cr |= 1 << 29;
    }
    c.fpr[0] = [sample; 2];
    Some(c.pc + 12)
}

pub(super) fn setup_return_3<const REG: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[REG];
    Some(c.lr & !3)
}

pub(super) fn store_return_7<const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(OFFSET), 4, 0u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(OFFSET2), 4, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn test_branch_26<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&0));
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 16 })
}

pub(super) fn inspect_call_11<const OFFSET: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[REG];
    call(c, TARGET, c.pc + 12)
}

pub(super) fn inspect_branch_24<const REG: usize, const REG2: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    compare(c, field.cmp(&c.gpr[REG2]));
    c.gpr[REG] = field;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn inspect_branch_25<const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[30].wrapping_add(OFFSET))?;
    let value = field & 1;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn test_branch_27<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    compare(c, (c.gpr[REG] as i32).cmp(&(0xffff_ffffu32 as i32)));
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 8 })
}

pub(super) fn store_call_16<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const OFFSET2: u32,
    const REG3: usize,
    const REG4: usize,
    const REG5: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[REG].wrapping_add(OFFSET), 4, 0u32)?;
    let value = c.gpr[REG2].wrapping_add(OFFSET2);
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[REG3] = c.gpr[REG4];
    c.gpr[REG5] = value;
    call(c, TARGET, c.pc + 20)
}

pub(super) fn inspect_branch_26<const OFFSET: u32, const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(OFFSET))?;
    compare(c, (field as i32).cmp(&0));
    c.gpr[REG] = field;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn store_branch_11<
    const OFFSET: u32,
    const OFFSET2: u32,
    const OFFSET3: u32,
    const OFFSET4: u32,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(OFFSET), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(OFFSET);
    fields.stage(m, value.wrapping_add(OFFSET2), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(OFFSET3), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(OFFSET4), 4, c.gpr[30])?;
    fields.commit(m);
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[31] = c.gpr[4];
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 36 })
}

pub(super) fn inspect_call_12<const OFFSET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[13].wrapping_sub(0x4838))?;
    let field2 = word(m, field)?;
    let field3 = word(m, field2.wrapping_add(OFFSET))?;
    c.ctr = field3;
    c.gpr[3] = field;
    c.gpr[12] = field3;
    call(c, c.ctr & !3, c.pc + 20)
}

pub(super) fn inspect_branch_27<const REG: usize, const OFFSET: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = byte(m, c.gpr[REG].wrapping_add(OFFSET))?;
    let value = field & 8;
    compare(c, (value as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn setup_call_23<const OFFSET: u32, const OFFSET2: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    available(c)?;
    let sample = single(word(m, c.gpr[2].wrapping_sub(OFFSET))?);
    let value = c.gpr[31].wrapping_add(OFFSET2);
    c.gpr[3] = value;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[7] = 0;
    c.gpr[8] = 0;
    c.fpr[1] = [sample; 2];
    c.fpr[2][0] = sample;
    c.fpr[3][0] = sample;
    call(c, 0x801c_6ff0, c.pc + 40)
}

pub(super) fn setup_call_24<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[REG] = 1;
    call(c, TARGET, c.pc + 8)
}

pub(super) fn setup_call_25(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 128;
    c.gpr[4] = 0;
    c.gpr[5] = 4;
    call(c, 0x801c_5570, c.pc + 16)
}

pub(super) fn store_call_17<
    const OFFSET: u32,
    const REG: usize,
    const REG2: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[30].wrapping_add(OFFSET), 4, c.gpr[3])?;
    fields.commit(m);
    c.gpr[4] = c.gpr[REG];
    c.gpr[REG2] = c.gpr[30];
    call(c, TARGET, c.pc + 16)
}

pub(super) fn setup_call_26<const REG: usize, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    c.gpr[4] = c.gpr[REG];
    c.gpr[5] = 32;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn store_call_18<
    const REG: usize,
    const OFFSET: u32,
    const OFFSET2: u32,
    const REG2: usize,
    const REG3: usize,
    const REG4: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[REG] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET), 4, value)?;
    let sample = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(OFFSET2))?,
    ));
    let sample2 = fsubs(sample, c.fpr[REG2][0]);
    let sample3 = fmuls(c.fpr[REG3][0], sample2);
    let sample4 = fmuls(c.fpr[REG4][0], sample3);
    fields.commit(m);
    c.gpr[0] = value;
    c.fpr[0] = [sample3; 2];
    c.fpr[1] = [sample4; 2];
    call(c, TARGET, c.pc + 28)
}

pub(super) fn store_call_19<
    const REG: usize,
    const OFFSET: u32,
    const REG2: usize,
    const OFFSET2: u32,
    const REG3: usize,
    const REG4: usize,
    const REG5: usize,
    const TARGET: u32,
>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    available(c)?;
    let value = c.gpr[REG] ^ 0x8000_0000;
    fields.stage(m, c.gpr[1].wrapping_add(OFFSET), 4, value)?;
    let sample = fmuls(c.fpr[REG2][0], c.fpr[1][0]);
    let sample2 = f64::from_bits(u64::from_be_bytes(
        fields.read(m, c.gpr[1].wrapping_add(OFFSET2))?,
    ));
    let sample3 = fsubs(sample2, c.fpr[REG3][0]);
    let sample4 = fmuls(c.fpr[REG4][0], sample3);
    let sample5 = fmuls(c.fpr[REG5][0], sample4);
    fields.commit(m);
    c.gpr[0] = value;
    c.fpr[0] = [sample4; 2];
    c.fpr[1] = [sample5; 2];
    c.fpr[26] = [sample; 2];
    call(c, TARGET, c.pc + 32)
}
