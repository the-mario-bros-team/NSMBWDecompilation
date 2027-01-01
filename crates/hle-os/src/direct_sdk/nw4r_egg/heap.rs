//! Checked E1 heap handlers.
use super::*;

pub(super) fn become_current_heap(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[3] = 0x8042_3890u32;
    c.gpr[31] = 0x8042_0000u32;
    call(c, 0x801b_2e60, c.pc + 40)
}

pub(super) fn become_current_heap_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[13].wrapping_sub(0x4870))?;
    let value = c.gpr[31].wrapping_add(0x3890);
    fields.stage(m, c.gpr[13].wrapping_sub(0x4870), 4, c.gpr[29])?;
    fields.commit(m);
    c.gpr[3] = value;
    c.gpr[30] = field;
    call(c, 0x801b_2f40, c.pc + 16)
}

pub(super) fn become_current_heap_without_lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4870))?);
    fields.stage(m, c.gpr[13].wrapping_sub(0x4870), 4, c.gpr[3])?;
    let value2 = c.gpr[13].wrapping_sub(0x4870);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = value2;
    c.gpr[4] = 4;
    c.gpr[31] = field;
    call(c, 0x801a_c4a0, c.pc + 36)
}

pub(super) fn nw(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 4;
    c.gpr[5] = 0;
    Some(0x802b_8cc0)
}

pub(super) fn nw_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[4];
    let original = c.gpr[4];
    c.gpr[4] = c.gpr[5];
    c.gpr[5] = original;
    Some(0x802b_8cc0)
}

pub(super) fn construct(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31], 4, 0x8034_fd60u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x8034_fd60u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn create<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(3);
    let value2 = c.gpr[3].wrapping_add(c.gpr[4]);
    let value3 = value2 & 0xffff_fffc;
    let value4 = value & 0xffff_fffc;
    compare(c, value4.cmp(&value3));
    c.gpr[0] = value;
    c.gpr[4] = value2;
    c.gpr[27] = value4;
    c.gpr[29] = c.gpr[3];
    c.gpr[3] = value3;
    c.gpr[30] = 0;
    Some(if c.cr_bit(1) { TARGET } else { c.pc + 32 })
}

pub(super) fn create_2<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_sub(c.gpr[27]);
    compare(c, value.cmp(&60u32));
    c.gpr[4] = value;
    Some(if !c.cr_bit(0) { TARGET } else { c.pc + 12 })
}

pub(super) fn create_3<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(56);
    let value2 = c.gpr[4].wrapping_sub(56);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    call(c, TARGET, c.pc + 12)
}

pub(super) fn create_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x484c))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[12] = field;
    c.gpr[27] = c.gpr[3];
    c.gpr[30] = c.gpr[3];
    Some(if c.cr_bit(2) { 0x802b_9408 } else { c.pc + 28 })
}

pub(super) fn create_5(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[27] = c.gpr[3];
    c.gpr[28] = c.gpr[4];
    c.gpr[29] = c.gpr[5];
    c.gpr[31] = 0;
    Some(if !c.cr_bit(2) { 0x802b_9460 } else { c.pc + 24 })
}

pub(super) fn create_6<const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(0x0001_0000);
    compare(c, value.cmp(&0xffffu32));
    c.gpr[0] = value;
    Some(if !c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn create_7<const REG: usize, const REG2: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[REG])?;
    let field2 = word(m, field.wrapping_add(20))?;
    c.ctr = field2;
    c.gpr[3] = c.gpr[REG];
    c.gpr[4] = c.gpr[REG2];
    c.gpr[5] = 4;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 28)
}

pub(super) fn expanded_heap_alloc_checked(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<5>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    let field = u32::from(u16::from_be_bytes(
        fields.read(m, c.gpr[3].wrapping_add(28))?,
    ));
    let value2 = field & 1;
    fields.commit(m);
    compare(c, (value2 as i32).cmp(&0));
    c.gpr[0] = value2;
    c.gpr[1] = value;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = c.gpr[5];
    Some(if c.cr_bit(2) { 0x802b_95dc } else { c.pc + 48 })
}

pub(super) fn expanded_heap_alloc_checked_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[29].wrapping_add(16))?;
    c.gpr[3] = field;
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = c.gpr[31];
    call(c, 0x801d_4460, c.pc + 16)
}

pub(super) fn expanded_heap_init_allocator<const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(16))?;
    c.gpr[6] = c.gpr[3];
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = field;
    Some(TARGET)
}

pub(super) fn construct_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31], 4, 0x8034_fd90u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x8034_fd90u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn create_8(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[27];
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = 56;
    call(c, 0x802b_9220, c.pc + 16)
}

pub(super) fn create_9<const TARGET: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, c.gpr[31])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x484c))?);
    fields.commit(m);
    compare(c, (field as i32).cmp(&0));
    c.gpr[12] = field;
    c.gpr[30] = c.gpr[3];
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 24 })
}

pub(super) fn forward_window_to_sink(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(8), 4, c.gpr[30])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[3].wrapping_add(16))?);
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[30] = c.gpr[3];
    c.gpr[3] = field;
    call(c, 0x801d_5020, c.pc + 32)
}

pub(super) fn forward_window_to_sink_2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3].wrapping_add(56);
    compare(c, value.cmp(&56u32));
    c.gpr[31] = value;
    Some(if !c.cr_bit(1) { 0x802b_9a68 } else { c.pc + 12 })
}

pub(super) fn forward_window_to_sink_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    let field2 = word(m, c.gpr[30].wrapping_add(20))?;
    let field3 = word(m, field.wrapping_add(32))?;
    c.ctr = field3;
    c.gpr[4] = field2;
    c.gpr[5] = c.gpr[31];
    c.gpr[12] = field3;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn calc_heap_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    call(c, 0x801d_54a0, c.pc + 16)
}

pub(super) fn calc_heap_size_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let value = c.gpr[3].wrapping_add(60);
    let value2 = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value2;
    c.gpr[3] = value;
    Some(c.lr & !3)
}

pub(super) fn construct_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31], 4, 0x8034_fdf0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(12))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[1].wrapping_add(20))?);
    let value = c.gpr[1].wrapping_add(16);
    fields.commit(m);
    c.lr = field2;
    c.gpr[0] = field2;
    c.gpr[1] = value;
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = 0x8034_fdf0u32;
    c.gpr[31] = field;
    Some(c.lr & !3)
}

pub(super) fn create_10(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[27].wrapping_add(56);
    let value2 = c.gpr[4].wrapping_sub(56);
    c.gpr[3] = value;
    c.gpr[4] = value2;
    c.gpr[5] = 0;
    call(c, 0x801d_4b80, c.pc + 16)
}

pub(super) fn create_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, value.wrapping_add(16), 4, c.gpr[28])?;
    fields.commit(m);
    compare(c, (c.gpr[4] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[28] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    c.gpr[31] = 0;
    Some(if !c.cr_bit(2) { 0x802b_a034 } else { c.pc + 48 })
}

pub(super) fn get_min_size_for_create(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 128;
    Some(c.lr & !3)
}

pub(super) fn construct_4(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_fe20u32)?;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = 0x8034_fe20u32;
    c.gpr[31] = c.gpr[3];
    call(c, 0x802b_8f30, c.pc + 36)
}

pub(super) fn construct_5<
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
    Some(if c.cr_bit(2) { TARGET } else { c.pc + 12 })
}

pub(super) fn construct_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<6>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(32), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(32);
    fields.stage(m, value.wrapping_add(36), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(28), 4, c.gpr[31])?;
    fields.stage(m, value.wrapping_add(24), 4, c.gpr[30])?;
    fields.stage(m, value.wrapping_add(20), 4, c.gpr[29])?;
    fields.stage(m, c.gpr[3], 4, 0x8034_fe30u32)?;
    fields.commit(m);
    compare(c, (c.gpr[7] as i32).cmp(&0));
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[8] = 0x8034_fe30u32;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[5];
    c.gpr[31] = c.gpr[6];
    Some(if !c.cr_bit(2) { 0x802b_a3ec } else { c.pc + 56 })
}

pub(super) fn construct_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    let field = word(m, c.gpr[13].wrapping_sub(0x4870))?;
    let value = c.gpr[4] & 0xffff_ffe0;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, field)?;
    fields.stage(m, c.gpr[3].wrapping_add(56), 4, value)?;
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = value;
    c.gpr[4] = 32;
    c.gpr[5] = field;
    c.gpr[7] = field;
    call(c, 0x802b_8cc0, c.pc + 32)
}

pub(super) fn construct_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[29].wrapping_add(52), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(4))?);
    fields.commit(m);
    c.gpr[3] = 0x318u32;
    c.gpr[4] = 32;
    c.gpr[5] = field;
    call(c, 0x802b_8cc0, c.pc + 20)
}

pub(super) fn construct_9(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    let field = word(m, c.gpr[29].wrapping_add(56))?;
    let field2 = word(m, c.gpr[29].wrapping_add(52))?;
    fields.stage(m, c.gpr[29].wrapping_add(8), 4, c.gpr[3])?;
    let value = field2.wrapping_add(field);
    fields.commit(m);
    c.gpr[0] = field2;
    c.gpr[4] = 0x802b_a860u32;
    c.gpr[5] = c.gpr[29];
    c.gpr[6] = value;
    c.gpr[7] = field;
    c.gpr[8] = c.gpr[31];
    c.gpr[9] = 1;
    call(c, 0x801b_5130, c.pc + 40)
}

pub(super) fn construct_10(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[29].wrapping_add(60), 4, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[29].wrapping_add(4))?);
    fields.stage(m, c.gpr[29].wrapping_add(64), 4, 0u32)?;
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[30];
    c.gpr[5] = field;
    call(c, 0x802b_a800, c.pc + 28)
}

pub(super) fn find_thread(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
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
    c.gpr[3] = 0;
    c.gpr[31] = 0x8042_0000u32;
    Some(0x802b_a5f4)
}

pub(super) fn find_thread_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[1].wrapping_add(20))?;
    let field2 = word(m, c.gpr[1].wrapping_add(12))?;
    let field3 = word(m, c.gpr[1].wrapping_add(8))?;
    let value = c.gpr[1].wrapping_add(16);
    c.lr = field;
    c.gpr[0] = field;
    c.gpr[1] = value;
    c.gpr[3] = 0;
    c.gpr[30] = field3;
    c.gpr[31] = field2;
    Some(c.lr & !3)
}

pub(super) fn switch_thread_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[30].wrapping_add(64), 4, c.gpr[29])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[30])?);
    let field2 = u32::from_be_bytes(fields.read(m, field.wrapping_add(16))?);
    fields.commit(m);
    c.ctr = field2;
    c.gpr[3] = c.gpr[30];
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 24)
}

pub(super) fn set_common_mesg_queue(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<4>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(48), 4, c.gpr[4])?;
    let value2 = c.gpr[4].rotate_left(2) & 0xffff_fffc;
    fields.commit(m);
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[4] = 4;
    c.gpr[31] = c.gpr[3];
    c.gpr[3] = value2;
    call(c, 0x802b_8cc0, c.pc + 36)
}

pub(super) fn set_common_mesg_queue_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(44), 4, c.gpr[3])?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(48))?);
    let value = c.gpr[31].wrapping_add(12);
    fields.commit(m);
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = value;
    c.gpr[5] = field;
    call(c, 0x801b_2390, c.pc + 20)
}

pub(super) fn set_common_mesg_queue_3(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_38a8u32;
    c.gpr[4] = c.gpr[31];
    call(c, 0x8022_8df0, c.pc + 16)
}

pub(super) fn thread_start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3])?;
    let field2 = word(m, field.wrapping_add(12))?;
    c.ctr = field2;
    c.gpr[12] = field2;
    Some(field2 & !3)
}

pub(super) fn init_memory(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = 0x8034_fe48u32;
    c.gpr[31] = c.gpr[3];
    call(c, 0x801a_be90, c.pc + 16)
}

pub(super) fn init_memory_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<7>::new();
    let value = c.gpr[28].wrapping_add(31);
    let value2 = c.gpr[30].wrapping_add(31);
    let value3 = value & 0xffff_ffe0;
    let value4 = c.gpr[29] & 0xffff_ffe0;
    let value5 = c.gpr[3] & 0xffff_ffe0;
    let value6 = value2 & 0xffff_ffe0;
    fields.stage(m, c.gpr[31].wrapping_add(44), 4, 0x8000_0000u32)?;
    fields.stage(m, c.gpr[31].wrapping_add(48), 4, value3)?;
    fields.stage(m, c.gpr[31].wrapping_add(4), 4, value3)?;
    fields.stage(m, c.gpr[31].wrapping_add(8), 4, value4)?;
    fields.stage(m, c.gpr[31].wrapping_add(12), 4, value6)?;
    fields.stage(m, c.gpr[31].wrapping_add(16), 4, value5)?;
    let field = u32::from_be_bytes(fields.read(m, 0x8000_0028u32)?);
    fields.stage(m, c.gpr[31].wrapping_add(20), 4, field)?;
    fields.commit(m);
    c.gpr[0] = field;
    c.gpr[3] = value4;
    c.gpr[4] = 0x8000_0000u32;
    c.gpr[5] = value3;
    c.gpr[28] = value4;
    c.gpr[29] = value5;
    call(c, 0x801a_bef0, c.pc + 68)
}

pub(super) fn init_memory_3(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[31].wrapping_add(12))?;
    let field2 = word(m, c.gpr[31].wrapping_add(16))?;
    let field3 = word(m, c.gpr[31].wrapping_add(4))?;
    let value = field2.wrapping_sub(field);
    let field4 = word(m, c.gpr[31].wrapping_add(8))?;
    let value2 = field4.wrapping_sub(field3);
    compare(c, value.cmp(&0x0400_0000u32));
    c.gpr[0] = 0x0400_0000u32;
    c.gpr[3] = field3;
    c.gpr[4] = value2;
    c.gpr[28] = field;
    c.gpr[29] = value;
    Some(if c.cr_bit(0) { 0x802b_a940 } else { c.pc + 36 })
}

pub(super) fn init_memory_4(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[28].wrapping_add(c.gpr[29]);
    c.gpr[5] = 0;
    c.gpr[26] = value;
    c.gpr[30] = 0;
    call(c, 0x802b_9360, c.pc + 16)
}

pub(super) fn init_memory_5(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(24), 4, c.gpr[3])?;
    fields.stage(m, c.gpr[3].wrapping_add(52), 4, c.gpr[27])?;
    fields.commit(m);
    c.gpr[0] = c.gpr[27];
    c.gpr[3] = c.gpr[28];
    c.gpr[4] = c.gpr[29];
    c.gpr[5] = 0;
    call(c, 0x802b_9360, c.pc + 28)
}

pub(super) fn init_memory_6(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(28), 4, c.gpr[3])?;
    let value = c.gpr[27].wrapping_add(12);
    fields.stage(m, c.gpr[3].wrapping_add(52), 4, value)?;
    fields.commit(m);
    compare(c, (c.gpr[30] as i32).cmp(&0));
    c.gpr[0] = value;
    Some(if c.cr_bit(2) { 0x802b_a9a0 } else { c.pc + 20 })
}

pub(super) fn init_memory_7(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<1>::new();
    fields.stage(m, c.gpr[31].wrapping_add(32), 4, 0u32)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(52))?);
    let field2 = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(24))?);
    fields.commit(m);
    c.gpr[0] = 0;
    c.gpr[3] = field;
    c.gpr[4] = field2;
    c.gpr[5] = 0;
    call(c, 0x802b_9430, c.pc + 24)
}

pub(super) fn init_memory_8(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[31].wrapping_add(36), 4, c.gpr[3])?;
    let value = c.gpr[27].wrapping_add(40);
    fields.stage(m, c.gpr[3].wrapping_add(52), 4, value)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[31].wrapping_add(36))?);
    fields.commit(m);
    c.gpr[0] = value;
    c.gpr[3] = field;
    call(c, 0x802b_9170, c.pc + 20)
}

pub(super) fn pre_retrace_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<2>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    let field = u32::from_be_bytes(fields.read(m, c.gpr[13].wrapping_sub(0x4838))?);
    let field2 = u32::from_be_bytes(fields.read(m, field)?);
    let field3 = u32::from_be_bytes(fields.read(m, field2.wrapping_add(16))?);
    fields.commit(m);
    c.ctr = field3;
    c.gpr[0] = c.lr;
    c.gpr[1] = value;
    c.gpr[3] = field;
    c.gpr[12] = field3;
    call(c, c.ctr & !3, c.pc + 32)
}

pub(super) fn pre_retrace_callback_2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = word(m, c.gpr[3].wrapping_add(4))?;
    let field2 = word(m, field.wrapping_add(28))?;
    c.ctr = field2;
    c.gpr[12] = field2;
    call(c, c.ctr & !3, c.pc + 16)
}

pub(super) fn construct_11(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mut fields = Edits::<12>::new();
    fields.stage(m, c.gpr[1].wrapping_sub(16), 4, c.gpr[1])?;
    let value = c.gpr[1].wrapping_sub(16);
    fields.stage(m, value.wrapping_add(20), 4, c.lr)?;
    fields.stage(m, value.wrapping_add(12), 4, c.gpr[31])?;
    fields.stage(m, c.gpr[3].wrapping_add(4), 4, 0x8034_feb8u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(8), 1, c.gpr[4])?;
    fields.stage(m, c.gpr[3].wrapping_add(9), 1, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(12), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(16), 4, 0u32)?;
    fields.stage(m, c.gpr[3].wrapping_add(20), 4, 0x8080_80ffu32)?;
    fields.stage(m, c.gpr[3].wrapping_add(24), 4, 0x00ff_ffffu32)?;
    fields.stage(m, c.gpr[3].wrapping_add(28), 4, 0u32)?;
    fields.stage(m, c.gpr[3], 1, 3u32)?;
    fields.commit(m);
    c.gpr[0] = 3;
    c.gpr[1] = value;
    c.gpr[5] = 0x00ff_ffffu32;
    c.gpr[6] = 0x8080_80ffu32;
    c.gpr[7] = 0;
    c.gpr[8] = 0x8034_feb8u32;
    c.gpr[31] = c.gpr[3];
    call(c, 0x8023_31a0, c.pc + 92)
}

pub(super) fn construct_12(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x802b_ac30u32;
    call(c, 0x801b_c3e0, c.pc + 12)
}

pub(super) mod table;
