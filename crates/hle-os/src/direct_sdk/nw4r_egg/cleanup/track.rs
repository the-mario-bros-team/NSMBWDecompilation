//! SeqTrack::Close, destructor and pool return. Each list walk starts
//! from the current head after the thread lock has been acquired.
use super::*;

const CHANNELS: u32 = 200;
const NEXT: u32 = 212;

pub(super) fn destructor(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr.copy_within(3..5, 30);
    let track = c.gpr[3] as i32;
    branch(c, track.cmp(&0), track == 0, 0x8026_f51c, 36)
}

pub(super) fn base_destructor(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 0;
    call(c, 0x8027_2e30, c.pc + 8)
}

pub(super) fn return_track<const SIZE: u32, const R: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let track = c.gpr[R];
    let target = pop::<SIZE, R>(c, m)?;
    c.gpr[3] = track;
    Some(target)
}

pub(super) fn remove_player(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let track = c.gpr[4];
    let player = track.wrapping_add(196);
    m.ram(player, 4)?;
    push::<16, 30>(c, m)?;
    m.write_u32(player, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr.copy_within(3..5, 30);
    branch(c, (track as i32).cmp(&0), track == 0, 0x8026_f600, 44)
}

pub(super) fn destroy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let destructor = Dispatch::read(m, c.gpr[31], 8)?;
    c.gpr[4] = u32::MAX;
    destructor.invoke_at(c, 24)
}

pub(super) fn begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr.copy_within(3..5, 29);
    let track = c.gpr[3] as i32;
    branch(c, track.cmp(&0), track == 0, 0x8027_2f14, 40)
}

pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let vtable = 0x8034_f050;
    store(m, c.gpr[3], vtable)?;
    c.gpr[4] = vtable;
    call(c, SOUND_THREAD, c.pc + 16)
}

pub(super) fn close(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 30>(c, m)?;
    c.gpr[30] = c.gpr[3];
    call(c, SOUND_THREAD, c.pc + 28)
}

pub(super) fn first<const R: usize, const TEST: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[31] = word(m, c.gpr[R].wrapping_add(CHANNELS))?;
    Some(TEST)
}

pub(super) fn more<const ADVANCE: bool, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    if ADVANCE {
        c.gpr[31] = word(m, c.gpr[31].wrapping_add(NEXT))?;
    }
    let channel = c.gpr[31] as i32;
    branch(
        c,
        channel.cmp(&0),
        channel != 0,
        TARGET,
        if ADVANCE { 12 } else { 8 },
    )
}

pub(super) fn clear<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[R].wrapping_add(CHANNELS), 0)?;
    c.gpr[31] = 0;
    call(c, SOUND_THREAD, c.pc + 12)
}

pub(super) fn closed<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[R].wrapping_add(5), c.gpr[31])?;
    call(c, SOUND_THREAD, c.pc + 8)
}
