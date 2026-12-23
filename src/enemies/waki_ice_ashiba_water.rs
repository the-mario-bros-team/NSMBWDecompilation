//! `daWakiIceAshibaWater_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DaWakiIceAshibaWater};

/// First of twelve u32 words read by waki_ice_ashiba_water_advance_spawn_ring_807481b0; each value is passed to the spawn call.
const SPAWN_RING: usize = 0x8083_1750;
/// End of SPAWN_RING; the ring cursor wraps back to SPAWN_RING here (waki_ice_ashiba_water_advance_spawn_ring_807481b0).
const SPAWN_RING_END: usize = 0x8083_1780;

/// Runs one update tick of the child spawner and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807482c0` at `0x807482C0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807482c0_FUN_807482c0.c`
///
/// # Arguments
/// * `actor` - the owning object, forwarded to `0x807481B0`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Calls `0x807481B0(actor, 1)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call, its literal second argument and the constant result are
/// explicit; the callee `0x807481B0` is left untranslated because its export
/// prints the receiver through a register-save fragment.
pub unsafe fn forward_to_807481b0_807482c0(actor: usize) -> u32 {
    // unknown: 0x807481B0 walks the +0x3A0 pointer and spawns type 0x1C7;
    // see the coverage doc for why it has no body.
    abi_call2!(crate::platform::rel(0x8074_81B0), actor, 1);
    1
}

/// Advances a fixed-step spawn ring by `frames` ticks.
///
/// Each tick decrements the actor's `u16` countdown at `+0x3A4`; when it reaches
/// zero one actor (id `455`) is spawned from the current slot of the twelve-word
/// ring at `0x80831750..0x80831780`, the spawned actor receives the remaining
/// frame count, the ring cursor advances (wrapping at the end) and the countdown
/// reloads with `256`.
///
/// # Original
/// - Ghidra: `FUN_807481b0` at `0x807481B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807481b0_FUN_807481b0.c`
///
/// # Arguments
/// * `this` - actor: ring cursor `+0x3A0`, countdown `+0x3A4`, spawn anchor
///   `+0x394`.
/// * `frames` - number of ticks; the body runs while the *pre-decrement* value
///   is non-zero, so the first tick sees `frames - 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns actors through `0x80064610`, calls [`advance_ice_water_frames_80691f90`] on each spawn and
/// writes the two ring words.
///
/// # Safety
/// `this` must be a live actor; the ring array lives in this REL's BSS.
///
/// # Confidence
/// medium - every field, the counter semantics and the wrap are literal, and the
/// raw stream resolves the argument order that Ghidra inverts (`r3 = this`,
/// `r4 = frames`). Spawn id `455` is passed straight through.
pub unsafe fn waki_ice_ashiba_water_advance_spawn_ring_807481b0(this: usize, frames: i32) {
    let water = DaWakiIceAshibaWater::at(this);
    let mut remaining = frames;
    loop {
        // observed: `cmpi frames,0` / `addi frames,-1` / `bne` - the body runs
        // only when the value before the decrement is non-zero.
        let done = remaining == 0;
        remaining -= 1;
        if done {
            break;
        }

        // observed: `lhz` / `addi -1` / `sth`, then a zero-extended halfword test.
        let countdown = water.spawn_countdown().wrapping_sub(1);
        water.set_spawn_countdown(countdown);
        if countdown != 0 {
            continue;
        }

        let slot = water.ring_cursor() as usize;
        // unknown: 0x80064610(id, *slot, this+0x394, 0, 0) spawns actor 455
        // (0x1C7); it wraps 0x80064600(r7) and 0x8006CA80(id, arg, &pos, 0).
        let actor = abi_call5!(
            0x8006_4610,
            0x1C7,
            platform::read_u32(slot),
            this + STATE_MGR,
            0,
            0
        );
        if actor != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8069_1F90u32), || advance_ice_water_frames_80691f90(actor as usize, remaining));
        }

        // observed: twelve u32 slots; `addi 0x30` on the base yields the end.
        let mut next = slot + 4;
        if next == crate::platform::rel(SPAWN_RING_END) {
            next = crate::platform::rel(SPAWN_RING);
        }
        water.set_ring_cursor(next as u32);
        water.set_spawn_countdown(256);
    }
}
