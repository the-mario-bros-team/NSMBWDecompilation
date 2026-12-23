//! `dGameKey_c`: the object that owns one `dGameKeyCore_c` per controller
//! (3 functions, `0x800B58E0..0x800B5B00`).
//!
//! Start at [`game_key_read`] (`dGameKey_c::read`), called every frame; the
//! per-controller work is in [`super::game_key_core`]. Layout:
//! `layouts/ui/dGameKey_c.json`.

#![allow(unused_imports)]

use crate::game::layouts::{DGameKey, DGameKeyCore};
use crate::game::stage::*;

/// `dGameKey_c`'s vtable.
const VTABLE_GAME_KEY: u32 = 0x8031_5600;
/// Pad channels, and so cores.
const CHANNELS: u32 = 4;
/// `EGG::Heap::becomeCurrentHeap` (a branch thunk to `0x802B9170`): makes a
/// heap current and returns the previous one.
const BECOME_CURRENT_HEAP: usize = 0x8016_E4F0;

/// Creates the singleton in `heap` (`dGameKey_c::createInstance`).
///
/// # Original
/// - `0x800B58E0` (72 bytes).
///
/// # Arguments
/// - `heap`: the heap to allocate from.
///
/// # Side effects
/// Allocates the `0x14`-byte object and its four cores; the constructor
/// publishes the instance at [`W75_G_ACTOR_LIST`].
///
/// # Safety
/// The allocator must be initialised.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_create_instance(heap: u32) {
    let previous = platform::call1(BECOME_CURRENT_HEAP, heap);
    let object = platform::call1(W71_ALLOC_SMALL, DGameKey::SIZE as u32);
    if object != 0 {
        crate::platform::in_frame(0x800B_5930, || game_key_construct(object as usize));
    }
    platform::call1(BECOME_CURRENT_HEAP, previous);
}

/// Constructs the manager: one core per pad channel (null where the
/// allocation failed), then publishes it as the instance
/// (`dGameKey_c::dGameKey_c`).
///
/// # Original
/// - `0x800B5930` (124 bytes).
///
/// # Arguments
/// - `this`: `0x14` bytes of storage.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Allocates four cores and stores `this` in [`W75_G_ACTOR_LIST`].
///
/// # Safety
/// `this` must be writable and the heap live.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_construct(this: usize) -> usize {
    write_u32(this + DGameKey::OFFSET_VPTR, VTABLE_GAME_KEY);
    for channel in 0..CHANNELS {
        let memory = platform::call1(W71_ALLOC_SMALL, DGameKeyCore::SIZE as u32);
        let mut core = 0u32;
        if memory != 0 {
            core = crate::platform::in_frame(0x800B_5B00, || {
                game_key_core_construct(memory as usize, channel)
            }) as u32;
        }
        write_u32(core_slot(this, channel), core);
    }
    write_u32(W75_G_ACTOR_LIST, this as u32);
    this
}

/// Reads this frame's input into all four cores (`dGameKey_c::read`).
///
/// # Original
/// - `0x800B5AB0` (80 bytes).
///
/// # Arguments
/// - `this`: the manager.
///
/// # Returns
/// `0`.
///
/// # Safety
/// The four cores must be live; `dGameKeyCore_c::read` has no null check.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_read(this: usize) -> u32 {
    for channel in 0..CHANNELS {
        platform::call1(0x800B_5C60, read_u32(core_slot(this, channel)));
    }
    0
}

/// Address of the `channel`th core pointer.
fn core_slot(this: usize, channel: u32) -> usize {
    this + DGameKey::OFFSET_CORES + channel as usize * 4
}
