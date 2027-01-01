//! E1 sound-thread callbacks and sequencer shutdown. Keep the calls to
//! Lock, Unlock, Erase and FreeTrack separate. A callback may change a
//! slot or list before the caller next examines it.
use super::*;
use crate::direct_sdk::{branch, push, put, store};

mod channel;
mod table;
#[cfg(test)]
mod tests;
mod track;

pub(super) use table::lookup;

const SOUND_THREAD: u32 = 0x8027_b5f0;
const VOICE: u32 = 208;
const TRACKS: u32 = 256;
const TRACK_COUNT: i32 = 16;

// SoundThread::mMutex and mPlayerCallbackList match ogws. SeqPlayer
// uses the same 16 slots, but the E1 table starts at 0x100, not 0xb8.
fn lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    shared::setup_call_4::<3, 0x354, 3, 0x801b_2e60>(c, m)
}

fn unlock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    shared::setup_call_4::<3, 0x354, 3, 0x801b_2f40>(c, m)
}

fn remove_callback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<32, 29>(c, m)?;
    c.gpr[29] = c.gpr[3];
    c.gpr[30] = c.gpr[4];
    c.gpr[31] = c.gpr[3].wrapping_add(0x354);
    c.gpr[3] = c.gpr[31];
    call(c, 0x801b_2e60, c.pc + 44)
}

fn status<const VALUE: i32, const DEST: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = VALUE as u32;
    Some(DEST)
}

fn nonpositive<const R: usize, const DEST: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[R] as i32;
    branch(c, flag.cmp(&0), flag <= 0, DEST, 8)
}

fn valid_index<const R: usize, const DEST: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let i = c.gpr[R] as i32;
    branch(c, i.cmp(&(TRACK_COUNT - 1)), i < TRACK_COUNT, DEST, 8)
}

struct TrackRelease {
    allocator: Dispatch,
    track: u32,
}

impl TrackRelease {
    fn read(m: &Mem, player: u32, slot: u32) -> Option<Self> {
        let allocator = word(m, player.wrapping_add(244))?;
        let track = word(m, slot.wrapping_add(TRACKS))?;
        Some(Self {
            allocator: Dispatch::read(m, allocator, 16)?,
            track,
        })
    }
}

fn free_track(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let release = TrackRelease::read(m, c.gpr[24], c.gpr[29])?;
    c.gpr[4] = release.track;
    release.allocator.invoke_at(c, 24)
}

fn clear_slot(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[29].wrapping_add(TRACKS), c.gpr[30])?;
    call(c, SOUND_THREAD, c.pc + 8)
}

fn callback_link<const OFFSET: u32, const GET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[29] = c.gpr[31].wrapping_add(OFFSET);
    call(c, GET, c.pc + 8)
}

fn unregistered(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let player = c.gpr[31];
    let dispose = byte(m, player.wrapping_add(204))?;
    put(m, player.wrapping_add(205), 0)?;
    c.gpr[0] = dispose;
    branch(c, dispose.cmp(&0), dispose == 0, 0x8027_1f64, 20)
}

fn begin_slots(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(204), 0)?;
    c.gpr[0] = 0;
    c.gpr[28] = c.gpr[31];
    c.gpr[29] = 0;
    c.gpr[30] = 0;
    call(c, SOUND_THREAD, c.pc + 24)
}

fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = c.gpr[29].wrapping_add(1) as i32;
    c.gpr[29] = index as u32;
    c.gpr[28] = c.gpr[28].wrapping_add(4);
    branch(
        c,
        index.cmp(&TRACK_COUNT),
        index < TRACK_COUNT,
        0x8027_1f70,
        16,
    )
}

fn restore(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let sp = c.gpr[1];
    let mut saved = [[0.0; 2]; 5];
    let fields = Edits::<0>::new();
    for (i, pair) in saved.iter_mut().enumerate() {
        *pair = SavedFloat::read(&fields, m, sp.wrapping_add(32 + i as u32 * 16))?.0;
    }
    m.ram(sp.wrapping_add(16), 16)?;
    let target = finish::<112>(c, m)?;
    for r in 28..32 {
        c.gpr[r] = word(m, sp.wrapping_add(16 + 4 * (r as u32 - 28))).unwrap();
    }
    c.fpr[27..32].copy_from_slice(&saved);
    Some(target)
}
