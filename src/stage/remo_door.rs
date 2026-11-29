//! `daRemoDoor_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 72 - `0x8072` bucket
//
// Four neighbouring actors that earlier waves left between their translated
// constructors:
//
// 1. `0x430`-byte actor (built by [`fn_80728260`], model loaded by
//    [`fn_807282d0`]) - two "camera player holds up" guards and the two sound
//    cues that follow them (`0x28D` / `0x28E`).
// 2. `0x5F8`-byte `remo_lift_soroban` actor (built by [`fn_80728bf0`]) - the
//    model/animation pass at `+0x430`/`+0x468`, the `change_mark_A` bind, the
//    per-player camera checks and the height accumulator `+0x5E4..+0x5F2`.
// 3. `0x438`-byte `obj_door` actor (built by [`fn_80729fb0`]) - its release
//    wrapper and four state handlers.
// 4. `0x5A8`-byte actor (built by [`fn_8072a8e0`]) - its release wrapper and
//    the rider-slot flag flip over the +0x584 records.
//
// `0x802DCBFC`, the unresolved indirect-jump stub that sits between the release
// wrapper and the constructor of each family, is left untranslated for the same
// reason as in waves 3 and 71: only the hidden `r12` this-adjust is observable.
// ---------------------------------------------------------------------------

/// Enters descriptor `0x808306D8` when the camera player holds "up".
///
/// # Original
/// - Ghidra: `FUN_80728550` at `0x80728550` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728550_FUN_80728550.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the camera's followed-player index `0x80429CA4` and that player's pad
/// record `0x80429F50[index + 1]`. When the index is below 4 and
/// `0x800B5C50(record)` leaves a signed halfword above `0x1FFF`, dispatches
/// virtual slot `+0x18` on `+0x394` with descriptor `0x808306D8`.
///
/// # Safety
/// The pad table `0x80429F50` and the interface object `+0x394` must be live.
///
/// # Confidence
/// medium - the guard, the table read and the dispatch are literal; the identity
/// of `0x800B5C50` and the meaning of the `0x1FFF` threshold are inferred.
pub unsafe fn fn_80728550(actor: usize) {
    // inferred: 0x80429CA4 is the index of the player the camera follows
    // (see the note in `game::stage`); the four-pointer pad array is
    // 0x80429F50.
    let index = platform::read_u32(0x8042_9CA4) as usize;
    if index < 4 {
        let pad = platform::read_u32(0x8042_9F50 + index * 4 + 4);
        // unknown: 0x800B5C50 returns a halfword that the guard compares; the
        // export loses the result register (`extraout_var`).
        let value = abi_call1!(0x800B_5C50, pad) as i16;
        if value > 0x1FFF {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_06D8));
        }
    }
}

/// Queues sound cue `0x28D` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_807285d0` at `0x807285D0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807285d0_FUN_807285d0.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; position triple at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Packs the position with `0x8006A4B0` into a 16-byte stack record and calls
/// `0x80198C30(sound_manager, 0x28D, record, 0)`.
///
/// # Safety
/// The sound manager `0x80429D60` must be initialised.
///
/// # Confidence
/// high - the cue id, the packer and the manager global are literal.
pub unsafe fn fn_807285d0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x28D,
        position.as_ptr() as u32,
        0
    );
}

/// Steps the halfword angle `+0x102` and enters descriptor `0x80830718` at the
/// clamp limit.
///
/// # Original
/// - Ghidra: `FUN_80728630` at `0x80728630` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728630_FUN_80728630.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; halfword angle at `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x400` to `+0x102`, clamps any negative result to `-0x8000`, and when
/// the clamped value is exactly `-0x8000`, the camera player index is below 4
/// and `0x800B5C50(record)` leaves a halfword below `0x1001`, dispatches
/// descriptor `0x80830718` on `+0x394`.
///
/// # Safety
/// The pad table `0x80429F50` and the interface object `+0x394` must be live.
///
/// # Confidence
/// medium - the arithmetic, the clamp and both guards are literal; the role of
/// `0x800B5C50` is inferred.
pub unsafe fn fn_80728630(actor: usize) {
    let mut angle = (platform::read_u16(actor + 0x102) as i16).wrapping_add(0x400);
    if angle < 0 {
        angle = -0x8000;
    }
    platform::write_u16(actor + 0x102, angle as u16);

    if angle == -0x8000 {
        let index = platform::read_u32(0x8042_9CA4) as usize;
        if index < 4 {
            let pad = platform::read_u32(0x8042_9F50 + index * 4 + 4);
            // unknown: same halfword result as in fn_80728550.
            let value = abi_call1!(0x800B_5C50, pad) as i16;
            if value < 0x1001 {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0718));
            }
        }
    }
}

/// Queues sound cue `0x28E` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_807286e0` at `0x807286E0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807286e0_FUN_807286e0.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; position triple at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`fn_807285d0`] with cue `0x28E`.
///
/// # Safety
/// The sound manager `0x80429D60` must be initialised.
///
/// # Confidence
/// high - body is byte-for-byte [`fn_807285d0`] with a different cue id.
pub unsafe fn fn_807286e0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x28E,
        position.as_ptr() as u32,
        0
    );
}
