//! `daIceAshibaWater_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Clears the per-frame record and switches to the reach state when it is hit.
///
/// # Original
/// - Ghidra: `FUN_80692030` at `0x80692030` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692030_FUN_80692030.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; record `+0x1EC`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the `+0x1EC` record and may select the state descriptor
/// `0x8082AFD0`.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - the call, gate and state address are literal, but the descriptor
/// at `0x8082AFD0` is filled at runtime, so its state name is unknown.
pub unsafe fn fn_80692030(actor: usize) {
    abi_call2!(0x8006_FA40, actor + 0x1EC, 0);
    if fn_80691c30(actor) {
        // unknown: state descriptor; `0x8082AFD0` holds the name at runtime.
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AFD0));
    }
}

/// Moves the hand along X, then selects the down state.
///
/// # Original
/// - Ghidra: `FUN_806920B0` at `0x806920B0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806920b0_FUN_806920b0.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; position `+0xAC`, speed `+0xE8`, limit `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0xAC`, may select `0x8082B010`, clears `+0x1EC` and may select
/// `0x8082B050` when the position drops to the limit.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - the arithmetic and both gates are literal; Ghidra drops the
/// `this` argument of `0x80691CA0` and the descriptor names are unknown.
pub unsafe fn fn_806920b0(actor: usize) {
    platform::write_f32(
        actor + 0xAC,
        platform::read_f32(actor + 0xAC) + platform::read_f32(actor + 0xE8),
    );
    // inferred: Ghidra prints `0x80691CA0()` with no arguments.
    if fn_80691ca0(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B010));
    }
    abi_call2!(0x8006_FA40, actor + 0x1EC, 0);
    if platform::read_f32(actor + 0xAC) <= platform::read_f32(actor + 0x4F8) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B050));
    }
}

/// Moves the hand along X, then selects the reach state on the way up.
///
/// # Original
/// - Ghidra: `FUN_80692170` at `0x80692170` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692170_FUN_80692170.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; position `+0xAC`, speed `+0xE8`, limit `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0xAC`, may select `0x8082AFD0`, clears `+0x1EC` and may select
/// `0x8082B050` when the position drops to the limit.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - same body as [`fn_806920b0`] with the upward gate; the `this`
/// argument of `0x80691C30` is dropped by Ghidra.
pub unsafe fn fn_80692170(actor: usize) {
    platform::write_f32(
        actor + 0xAC,
        platform::read_f32(actor + 0xAC) + platform::read_f32(actor + 0xE8),
    );
    // inferred: Ghidra prints `0x80691C30()` with no arguments.
    if fn_80691c30(actor) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_AFD0));
    }
    abi_call2!(0x8006_FA40, actor + 0x1EC, 0);
    if platform::read_f32(actor + 0xAC) <= platform::read_f32(actor + 0x4F8) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B050));
    }
}

/// Ends the down phase once the hand reaches the world floor.
///
/// # Original
/// - Ghidra: `FUN_80692230` at `0x80692230` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80692230_FUN_80692230.c`
///
/// # Arguments
/// - `actor`: `daHandLight_c`; height `+0xB0`, reach `+0x4FC`, stepping flag
///   `+0x506`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the hand down, clears `+0x1EC`, and then either kills the actor
/// through `0x80162510` or selects the state descriptor `0x8082B090`,
/// depending on the stepping flag.
///
/// # Safety
/// `actor` and the world pointer at `0x80429DD0` must be readable.
///
/// # Confidence
/// medium - the gate and both branches are literal; the `this` argument of
/// `0x80691CA0` and of `0x80162510` are dropped by Ghidra and are inferred.
pub unsafe fn fn_80692230(actor: usize) {
    fn_80691ca0(actor);
    abi_call2!(0x8006_FA40, actor + 0x1EC, 0);
    let world = platform::read_u32(0x8042_9DD0) as usize;
    if platform::read_f32(actor + 0xB0) + platform::read_f32(actor + 0x4FC)
        <= platform::read_f32(world + 0x9003C)
    {
        if platform::read_u8(actor + 0x506) == 0 {
            abi_call1!(0x8016_2510, actor);
        } else {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B090));
        }
    }
}
