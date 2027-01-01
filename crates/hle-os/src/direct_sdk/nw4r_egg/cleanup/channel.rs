//! Channel teardown, envelope hold/decay and pending voice parameters.
//! The E1 envelope has a hold phase between attack and decay.
use super::*;

const PAUSED: u32 = 53;
const ACTIVE: u32 = 54;
const ALLOCATED: u32 = 55;
const MANAGER: u32 = 0x803f_c958;

pub(super) fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let sp = c.gpr[1];
    let pair = SavedFloat::read(&Edits::<0>::new(), m, sp.wrapping_add(48))?;
    m.ram(sp.wrapping_add(32), 16)?;
    for r in 28..32 {
        c.gpr[r] = word(m, sp.wrapping_add(32 + 4 * (r as u32 - 28))).unwrap();
    }
    c.fpr[31] = pair.0;
    c.lr = c.gpr[0];
    c.gpr[1] = sp.wrapping_add(64);
    Some(c.lr & !3)
}

pub(super) fn detach(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[30];
    let callback = word(m, channel.wrapping_add(192))?;
    let mut fields = Edits::<3>::new();
    fields.stage(m, channel.wrapping_add(VOICE), 4, 0u32)?;
    fields.stage(m, channel.wrapping_add(PAUSED), 1, 0u8)?;
    fields.stage(m, channel.wrapping_add(ACTIVE), 1, 0u8)?;
    fields.commit(m);
    c.gpr[12] = callback;
    c.gpr[0] = 0;
    branch(c, (callback as i32).cmp(&0), callback == 0, 0x8026_8200, 28)
}

pub(super) fn release_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[13].wrapping_sub(18808);
    m.ram(flag, 1)?;
    put(m, c.gpr[30].wrapping_add(ALLOCATED), 0)?;
    let initialized = byte(m, flag).unwrap() as i8 as i32;
    c.gpr[7] = 0;
    c.gpr[0] = initialized as u32;
    branch(c, initialized.cmp(&0), initialized != 0, 0x8026_8280, 20)
}

pub(super) fn remove(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[31] = MANAGER;
    c.gpr[3] = MANAGER + 4;
    c.gpr[4] = c.gpr[30].wrapping_add(216);
    call(c, 0x8022_9190, c.pc + 20)
}

pub(super) fn recycle(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31];
    c.gpr[4] = c.gpr[30];
    call(c, 0x8026_db00, c.pc + 12)
}

pub(super) fn begin_release(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[3];
    m.ram(channel, 4)?;
    push::<16, 31>(c, m)?;
    let state = word(m, channel).unwrap() as i32;
    c.gpr[31] = channel;
    c.gpr[0] = state as u32;
    branch(c, state.cmp(&4), state == 4, 0x8026_86ec, 32)
}

pub(super) fn lower_priority(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[4];
    c.gpr[4] = 1;
    call(c, 0x8028_1820, c.pc + 12)
}

pub(super) fn released(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let channel = c.gpr[31];
    let mut fields = Edits::<2>::new();
    fields.stage(m, channel, 4, 4u32)?;
    fields.stage(m, channel.wrapping_add(PAUSED), 1, 0u8)?;
    // The stack can alias either field. Restore it after the writes.
    m.ram(c.gpr[1], 24)?;
    fields.commit(m);
    pop::<16, 31>(c, m)
}

pub(super) fn hold(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let env = c.gpr[3];
    let value = single(word(m, c.gpr[2].wrapping_sub(18404))?);
    let duration = half(m, env.wrapping_add(22))?;
    let mut fields = Edits::<3>::new();
    fields.stage(
        m,
        env.wrapping_add(4),
        4,
        fp::double_to_single(value.to_bits()),
    )?;
    fields.stage(m, env, 4, 1u32)?;
    fields.stage(m, env.wrapping_add(24), 2, duration)?;
    fields.commit(m);
    c.fpr[0] = [value; 2];
    c.gpr[0] = duration.into();
    c.gpr[4] = 1;
    Some(0x8026_9894)
}

pub(super) fn remaining(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ticks = i32::from(half(m, c.gpr[3].wrapping_add(24))?);
    let elapsed = c.gpr[4] as i32;
    c.gpr[6] = ticks as u32;
    branch(c, elapsed.cmp(&ticks), elapsed >= ticks, 0x8026_97d4, 12)
}

pub(super) fn decay(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let env = c.gpr[3];
    let mut fields = Edits::<2>::new();
    fields.stage(m, env.wrapping_add(24), 2, 0u16)?;
    fields.stage(m, env, 4, 2u32)?;
    fields.commit(m);
    c.gpr[5] = 0;
    c.gpr[4] = c.gpr[4].wrapping_sub(c.gpr[6]);
    c.gpr[0] = 2;
    compare(c, std::cmp::Ordering::Equal);
    Some(c.pc + 32)
}

pub(super) fn voice_param(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let voice = c.gpr[3];
    let dirty = voice.wrapping_add(162);
    let flags = half(m, dirty)? | 4;
    store(
        m,
        voice.wrapping_add(228),
        fp::double_to_single(c.fpr[1][0].to_bits()),
    )?;
    m.write_u16(dirty, flags).unwrap();
    c.gpr[0] = flags.into();
    Some(c.lr & !3)
}
