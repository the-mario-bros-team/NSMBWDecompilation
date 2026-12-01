//! `daIceLump_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Rebinds the model and latches the owner record for the current state.
///
/// # Original
/// - Ghidra: `FUN_80694110` at `0x80694110` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694110_FUN_80694110.c`
///
/// # Arguments
/// - `actor`: actor with flags `+0x4`, owner slot `+0x590`, latched record
///   `+0x594`, model `+0x3F0` and animation block `+0x474`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `-1` to `+0x590`, latches the first word of the record returned by
/// `0x80693F00` into `+0x594`, resets `+0x474` and binds it with scale `1.0`.
///
/// # Safety
/// `actor` must be live and both model blocks constructed.
///
/// # Confidence
/// medium - all stores and calls are literal, but `0x80693F00` is not
/// reconstructed and its return record layout is inferred from the single
/// word load.
pub unsafe fn fn_80694110(actor: usize) {
    platform::write_i32(actor + 0x590, -1);
    if platform::read_u32(actor + 4) & 0xF != 0 {
        let record = platform::call2(crate::platform::rel(0x8069_3F00), actor as u32, platform::read_u32(actor + 4) & 0xF) as usize;
        if record != 0 {
            platform::write_u32(actor + 0x594, platform::read_u32(record));
        }
    }
    abi_call3!(0x8016_7B60, actor + 0x474, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        1.0,
        (actor + 0x3F0) as u32,
        (actor + 0x474) as u32,
    );
}

/// Releases the animation block and runs the follow-up step for flag `0x4`.
///
/// # Original
/// - Ghidra: `FUN_806941A0` at `0x806941A0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806941a0_FUN_806941a0.c`
///
/// # Arguments
/// - `actor`: actor with animation block `+0x474` and flags `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases `+0x474` and, when bit `0x4` of `+0x584` is set, calls
/// `0x80693BE0`.
///
/// # Safety
/// `actor` must be live and the animation block constructed.
///
/// # Confidence
/// high - the slot, the mask and the conditional call are literal.
pub unsafe fn fn_806941a0(actor: usize) {
    vmethod0(actor + 0x474, 0x14);
    if platform::read_u32(actor + 0x584) & 4 != 0 {
        abi_call1!(crate::platform::rel(0x8069_3BE0), actor);
    }
}
