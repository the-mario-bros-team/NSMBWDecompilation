//! `daEnItemIvy_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Runs the `0x27B` effect at the actor position and arms the attach timer.
///
/// `0x8006A4B0` copies the position into a 16-byte scratch vector,
/// `0x80198C30` starts effect `0x27B`, then `+0x6F4 = 1` and `+0x6F8 = 0x10`.
///
/// # Original
/// - Ghidra: `FUN_80a8b370` at `0x80A8B370` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b370_FUN_80a8b370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Starts an effect and writes `+0x6F4`/`+0x6F8`.
///
/// # Safety
/// The sound/effect manager at `0x80429D60` and the position must be valid.
///
/// # Confidence
/// high - four calls/stores and the effect id are explicit.
pub unsafe fn fn_80a8b370(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x27B,
        position.as_mut_ptr() as u32,
        0,
    );
    platform::write_u32(actor + 0x6F4, 1);
    platform::write_u32(actor + 0x6F8, 0x10);
}

/// Per-frame handler: animation updates, rate step, floor re-test and state
/// fallback.
///
/// The collision timer `+0x6F8` decrements first. Both animation holders
/// advance through their vtable slots (`+0x54C` `+0x1C`, `+0x5C8` `+0x14`),
/// then [`fn_80a8b300`] steps the rate. Once the timer is zero, a non-blocked
/// [`fn_80a8b230`] clears `+0x6F4`; a blocked probe with `+0x6F4 == 0` enters
/// the state record `0x80B73C38`.
///
/// # Original
/// - Ghidra: `FUN_80a8b3f0` at `0x80A8B3F0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b3f0_FUN_80a8b3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Advances two holders, writes `+0x6F8`/`+0x6F4` and may switch state.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// high - every call and the two timer paths are explicit; the export omits
/// the receiver of the first virtual call, `r3` still carries `+0x54C`.
pub unsafe fn fn_80a8b3f0(actor: usize) {
    if platform::read_u32(actor + 0x6F8) != 0 {
        platform::write_u32(actor + 0x6F8, platform::read_u32(actor + 0x6F8) - 1);
    }

    let animation_vtable = platform::read_u32(actor + 0x54C) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x54C) as u32,
    );
    let sub_vtable = platform::read_u32(actor + 0x5C8) as usize;
    call1(
        platform::read_u32(sub_vtable + 0x14) as usize,
        (actor + 0x5C8) as u32,
    );

    fn_80a8b300(actor);
    if platform::read_u32(actor + 0x6F8) == 0 {
        if fn_80a8b230(actor) == 0 {
            platform::write_u32(actor + 0x6F4, 0);
        } else if platform::read_u32(actor + 0x6F4) == 0 {
            switch_state(actor, crate::platform::rel(DESC_80B73C38));
        }
    }
}

/// Per-frame variant that advances the second holder only on a tick bit.
///
/// [`fn_80a8b300`] steps the rate, `0x80168080` advances the holder at
/// `+0x58C`, and `0x802DCC4C` (the time-base read) decides whether the
/// `+0x54C` holder advances: it is skipped when the low nibble is zero.
/// The `+0x5C8` holder always advances.
///
/// # Original
/// - Ghidra: `FUN_80a8b4d0` at `0x80A8B4D0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b4d0_FUN_80a8b4d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Writes `+0x6E4` and advances up to three holders.
///
/// # Safety
/// All holders must be live.
///
/// # Confidence
/// high - the mask and both holder calls are explicit; the export prints
/// `FUN_80a8b300()` without the actor, which `r3` still carries.
pub unsafe fn fn_80a8b4d0(actor: usize) {
    fn_80a8b300(actor);
    call1(FN_80168080, (actor + 0x58C) as u32);

    let ticks = call0_ret_u32(FN_802DCC4C);
    if (ticks & 0xF) != 0 {
        let animation_vtable = platform::read_u32(actor + 0x54C) as usize;
        call1(
            platform::read_u32(animation_vtable + 0x1C) as usize,
            (actor + 0x54C) as u32,
        );
    }
    let sub_vtable = platform::read_u32(actor + 0x5C8) as usize;
    call1(
        platform::read_u32(sub_vtable + 0x14) as usize,
        (actor + 0x5C8) as u32,
    );
}

/// Advances the two animation holders without touching the rate.
///
/// # Original
/// - Ghidra: `FUN_80a8b560` at `0x80A8B560` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8b560_FUN_80a8b560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `block_tsuta` actor.
///
/// # Side effects
/// Two virtual updates.
///
/// # Safety
/// Both holders and their vtables must be live.
///
/// # Confidence
/// high - both calls and their receivers are explicit.
pub unsafe fn fn_80a8b560(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x54C) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x1C) as usize,
        (actor + 0x54C) as u32,
    );
    let sub_vtable = platform::read_u32(actor + 0x5C8) as usize;
    call1(
        platform::read_u32(sub_vtable + 0x14) as usize,
        (actor + 0x5C8) as u32,
    );
}
