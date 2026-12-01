//! `daRotDokanCannon_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the armed-arm countdown and releases the actor at its end.
///
/// # Original
/// - Ghidra: `FUN_80732010` at `0x80732010` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732010_FUN_80732010.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; timer `+0x9D0`, animator `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x9D0`, resets at the value `3`, and at zero calls the burst
/// body `0x807318F0` when [`fn_80731f30`] reports the actor is on screen, then
/// switches the animator to descriptor `0x80830CA0`.
///
/// # Safety
/// `actor` must be live; the untranslated bodies `0x80731FB0` and `0x80731780`
/// must match their exports.
///
/// # Confidence
/// high - both counters, the three calls and the descriptor are literal.
pub unsafe fn fn_80732010(actor: usize) {
    // 0x80731FB0 takes no argument in the export, but reads the actor in r3;
    // it is called by address.
    if platform::call1(crate::platform::rel(0x8073_1FB0), actor as u32) == 0 {
        let timer = platform::read_i32(actor + 0x9D0);
        if timer != 0 {
            platform::write_i32(actor + 0x9D0, timer - 1);
        }
        if platform::read_i32(actor + 0x9D0) == 3 {
            fn_80731c60(actor);
        }
        if platform::read_i32(actor + 0x9D0) == 0 {
            if fn_80731f30(actor) != 0 {
                abi_call1!(crate::platform::rel(0x8073_18F0), actor);
            }
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0CA0));
        }
        abi_call1!(crate::platform::rel(0x8073_1780), actor);
    }
}

/// Sweeps the arm angle upward while the countdown sits at zero.
///
/// # Original
/// - Ghidra: `FUN_807320F0` at `0x807320F0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807320f0_FUN_807320f0.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; timer `+0x9D0`, sweep `+0x9E2`, base angle
///   `+0x9D6`, arm angle `+0x9D4`, four arm offsets `+0x9DA..+0x9E0`,
///   direction byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to `+0x9E2` (capped at `0x2600`), rewrites the arm angle and
/// its four `0x4000`-spaced offsets, and switches to descriptor `0x80830CE0`
/// once the raw sweep exceeded `0x25FF`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the clamp, the direction branch, the four negated offsets and the
/// descriptor are literal.
pub unsafe fn fn_807320f0(actor: usize) {
    if platform::call1(crate::platform::rel(0x8073_1FB0), actor as u32) == 0 {
        let timer = platform::read_i32(actor + 0x9D0);
        if timer != 0 {
            platform::write_i32(actor + 0x9D0, timer - 1);
        }
        if platform::read_i32(actor + 0x9D0) == 0 {
            let raw = platform::read_u16(actor + 0x9E2).wrapping_add(0x200);
            platform::write_u16(actor + 0x9E2, raw);
            if raw > 0x25FF {
                platform::write_u16(actor + 0x9E2, 0x2600);
            }
            let base = platform::read_u16(actor + 0x9D6) as i16;
            let sweep = platform::read_u16(actor + 0x9E2) as i16;
            let angle = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
                base.wrapping_add(sweep)
            } else {
                base.wrapping_sub(sweep)
            };
            platform::write_u16(actor + 0x9D4, angle as u16);
            platform::write_u16(actor + 0x9DA, (0i16).wrapping_sub(angle) as u16);
            platform::write_u16(
                actor + 0x9DC,
                (0i16).wrapping_sub(angle.wrapping_add(0x4000)) as u16,
            );
            platform::write_u16(
                actor + 0x9DE,
                (0i16).wrapping_sub(angle.wrapping_add(-0x8000)) as u16,
            );
            platform::write_u16(
                actor + 0x9E0,
                (0i16).wrapping_sub(angle.wrapping_add(-0x4000)) as u16,
            );
            if raw > 0x25FF {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0CE0));
            }
        }
        abi_call1!(crate::platform::rel(0x8073_1780), actor);
    }
}

/// Sweeps the arm angle back toward `0x2000`.
///
/// # Original
/// - Ghidra: `FUN_80732230` at `0x80732230` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732230_FUN_80732230.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; sweep `+0x9E2`, base angle `+0x9D6`, arm
///   angle `+0x9D4`, four arm offsets `+0x9DA..+0x9E0`, direction byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x200` from `+0x9E2`; when the result falls under `0x2001` the
/// sweep is pinned to `0x2000` and the animator switches to `0x80830C60`.
/// The arm angle and its four offsets are then rebuilt as in
/// [`fn_807320f0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the clamp, the descriptor and the four offsets are literal.
pub unsafe fn fn_80732230(actor: usize) {
    if platform::call1(crate::platform::rel(0x8073_1FB0), actor as u32) == 0 {
        let raw = platform::read_u16(actor + 0x9E2).wrapping_sub(0x200);
        platform::write_u16(actor + 0x9E2, raw);
        if raw < 0x2001 {
            platform::write_u16(actor + 0x9E2, 0x2000);
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0C60));
        }
        let base = platform::read_u16(actor + 0x9D6) as i16;
        let sweep = platform::read_u16(actor + 0x9E2) as i16;
        let angle = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            base.wrapping_add(sweep)
        } else {
            base.wrapping_sub(sweep)
        };
        platform::write_u16(actor + 0x9D4, angle as u16);
        platform::write_u16(actor + 0x9DA, (0i16).wrapping_sub(angle) as u16);
        platform::write_u16(
            actor + 0x9DC,
            (0i16).wrapping_sub(angle.wrapping_add(0x4000)) as u16,
        );
        platform::write_u16(
            actor + 0x9DE,
            (0i16).wrapping_sub(angle.wrapping_add(-0x8000)) as u16,
        );
        platform::write_u16(
            actor + 0x9E0,
            (0i16).wrapping_sub(angle.wrapping_add(-0x4000)) as u16,
        );
        abi_call1!(crate::platform::rel(0x8073_1780), actor);
    }
}
