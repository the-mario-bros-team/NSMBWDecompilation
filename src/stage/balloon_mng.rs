//! `dBalloonMng_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBalloonMng};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8006C0E0 - publish an id into the first free of five slots
// ---------------------------------------------------------------------------

/// Stores `id` into the first zero word of the five-slot table at
/// `+0x04..+0x17`, and does nothing when all five are taken.
///
/// The table is the effect-id set of the singleton at `0x80429D88`
/// (`r13 - 0x58F8`): its only caller, `0x80111FD0`, spawns an effect through
/// `0x80064610` and hands the new object's `+0` word (the registry serial) to
/// this body.
///
/// # Original
/// - Ghidra: `FUN_8006C0E0` at `0x8006C0E0` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c0e0_FUN_8006c0e0.c`
/// - observed: the loop counts five in `ctr` (`li r0,5` / `mtspr CTR` /
///   `bc 16,0` = `bdnz`), loads `0x4(r5)` while `r5` advances by four, and
///   writes `stw r4,0x4(r3+r6*4)`.
///
/// # Arguments
/// - `this`: the five-slot table owner; `+0x04` is slot `0`.
/// - `id`: registry id word written into the slot.
///
/// # Returns
/// Nothing; the second `bclr` at `0x8006C118` is the "table full" exit.
///
/// # Side effects
/// One `u32` store into `this + 4 + 4 * n`.
///
/// # Safety
/// `this + 0x04..+0x17` must be writable.
///
/// # Confidence
/// high - the bounded loop and the single store are literal.
pub unsafe fn d_balloon_mng_set_item_id(this: usize, id: u32) {
    let mut index = 0usize;
    while index < 5 {
        let slot = this + DBalloonMng::OFFSET_UNK_4 + index * 4;
        if platform::read_u32(slot) == 0 {
            platform::write_u32(slot, id);
            return;
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8006C120 - drop dead ids from the five slots, report "all full"
// ---------------------------------------------------------------------------

/// Prunes the five-slot table and reports whether every slot is occupied.
///
/// A non-zero slot is resolved through [`crate::resource::registry::f_manager_search_base_by_id`];
/// when the registry no longer knows the id the slot is cleared. Live slots are
/// then counted and the count is folded into a single bit with
/// `cntlzw(count - 5) >> 5`, which is `1` only for exactly five live ids.
///
/// # Original
/// - Ghidra: `FUN_8006C120` at `0x8006C120` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c120_FUN_8006c120.c`
/// - observed: `0x8006C158: 480F6BA9 bl 0x80162D00` - the callee takes the
///   slot word in `r3` (Ghidra shows the call without arguments), and the
///   epilogue is `addi r0,r29,-5` / `cntlzw r0,r0` / `rlwinm r3,r0,27,5,31`.
///
/// # Arguments
/// - `this`: the five-slot table owner; slots at `+0x04..+0x17`.
///
/// # Returns
/// `1` when all five slots hold ids the registry still resolves, `0`
/// otherwise.
///
/// # Side effects
/// Clears every stale slot (`0`).
///
/// # Safety
/// `this + 0x04..+0x17` must be readable and writable; the registry must be
/// initialised before the ids are resolved.
///
/// # Confidence
/// high - the loop, the reload of the slot after the write, and the
/// `cntlzw`/`rlwinm` fold are literal.
pub unsafe fn d_balloon_mng_item_max_check(this: usize) -> u32 {
    let mut live = 0u32;
    let mut index = 0usize;
    while index < 5 {
        let slot = this + DBalloonMng::OFFSET_UNK_4 + index * 4;
        let id = platform::read_u32(slot);
        if id != 0 && crate::platform::in_frame(0x8016_2D00, || crate::resource::registry::f_manager_search_base_by_id(id)) == 0 {
            platform::write_u32(slot, 0);
        }
        if platform::read_u32(slot) != 0 {
            live += 1;
        }
        index += 1;
    }
    live.wrapping_sub(5).leading_zeros() >> 5
}
