//! `daRemoSlideDoor_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Enters descriptor `0x80830898` when the camera player holds "down".
///
/// # Original
/// - Ghidra: `FUN_8072a270` at `0x8072A270` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a270_FUN_8072a270.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same camera gate as [`fn_80728550`] but the threshold is the opposite side:
/// a halfword above `0x1FFF` enters descriptor `0x80830898`.
///
/// # Safety
/// The pad table `0x80429F50` and `+0x394` must be live.
///
/// # Confidence
/// medium - the guard and the dispatch are literal; the callee role is inferred.
pub unsafe fn fn_8072a270(actor: usize) {
    let index = platform::read_u32(0x8042_9CA4) as usize;
    if index < 4 {
        let pad = platform::read_u32(0x8042_9F50 + index * 4 + 4);
        // unknown: same `0x800B5C50` halfword result as fn_80728550.
        let value = abi_call1!(0x800B_5C50, pad) as i16;
        if value > 0x1FFF {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0898));
        }
    }
}

/// Enters descriptor `0x808308D8` when the fall animation reached its last frame.
///
/// # Original
/// - Ghidra: `FUN_8072a310` at `0x8072A310` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a310_FUN_8072a310.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; animation target `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x434` with `0x8015F140` and, when the returned frame equals
/// `0x807CD3C4`, the camera player index is below 4 and that player's pad
/// halfword is below `0x1001`, enters descriptor `0x808308D8`.
///
/// # Safety
/// The pad table `0x80429F50` and `+0x394` must be live.
///
/// # Confidence
/// medium - the calls, the comparison and the guards are literal; the single
/// precision return is printed as `double` by Ghidra and modelled via
/// [`call_f32x4_u32`].
pub unsafe fn fn_8072a310(actor: usize) {
    let returned = call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(actor + 0x434),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        platform::read_f32(crate::platform::rel(0x807C_D3CC)),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        (actor + 0xAC) as u32,
    );

    if returned == platform::read_f32(crate::platform::rel(0x807C_D3C4)) {
        let index = platform::read_u32(0x8042_9CA4) as usize;
        if index < 4 {
            let pad = platform::read_u32(0x8042_9F50 + index * 4 + 4);
            let value = abi_call1!(0x800B_5C50, pad) as i16;
            if value < 0x1001 {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_08D8));
            }
        }
    }
}

/// Enters descriptor `0x80830858` when the landing animation finished.
///
/// # Original
/// - Ghidra: `FUN_8072a3e0` at `0x8072A3E0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072a3e0_FUN_8072a3e0.c`
///
/// # Arguments
/// * `actor` - live `0x438`-byte actor; animation target `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x430` with `0x8015F140` and, when the returned frame equals
/// `0x807CD3C4`, enters descriptor `0x80830858`.
///
/// # Safety
/// `+0x394` must be a live interface object.
///
/// # Confidence
/// high - the call, the equality test and the dispatch are literal.
pub unsafe fn fn_8072a3e0(actor: usize) {
    let returned = call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(actor + 0x430),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        platform::read_f32(crate::platform::rel(0x807C_D3CC)),
        platform::read_f32(crate::platform::rel(0x807C_D3C8)),
        (actor + 0xAC) as u32,
    );

    if returned == platform::read_f32(crate::platform::rel(0x807C_D3C4)) {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0858));
    }
}
