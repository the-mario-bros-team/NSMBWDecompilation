//! `daMantaMgr2_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts the timer actor's clock down, or leaves on a flagged rider.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2990` at `0x806F2990` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2990_FUN_806f2990.c`
///
/// # Arguments
/// - `actor`: live timer object; timer `+0x3D0`, flags `+0x4`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While [`fn_806f2920`] reports no flagged rider it decrements `+0x3D0`; on
/// expiry it reloads `(flags >> 20) & 0xFF0` and calls `0x806F2560` and
/// `0x806F25B0`. Otherwise it posts event `0x8082E9F0`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// medium - the mask, the calls and the event are literal; the "flagged rider"
/// meaning of `+0x958` is `// inferred:` from this gate.
pub unsafe fn fn_806f2990(actor: usize) {
    if fn_806f2920(actor) == 0 {
        let timer = platform::read_i32(actor + 0x3D0) - 1;
        platform::write_i32(actor + 0x3D0, timer);
        if timer < 1 {
            platform::write_u32(
                actor + 0x3D0,
                (platform::read_u32(actor + 4) >> 0x14) & 0xFF0,
            );
            platform::call1(crate::platform::rel(0x806F_2560), actor as u32);
            abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        }
    } else {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9F0));
    }
}

/// Counts the timer actor's second clock down and then leaves.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f2a30` at `0x806F2A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2a30_FUN_806f2a30.c`
///
/// # Arguments
/// - `actor`: live timer object; timer `+0x3D4`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D4`; on expiry it calls `0x806F2560`, `0x806F25B0` and then
/// posts event `0x8082E9B0`.
///
/// # Safety
/// `actor` must be live and the global actor list initialised.
///
/// # Confidence
/// high - the countdown, the two calls and the event are literal.
pub unsafe fn fn_806f2a30(actor: usize) {
    let timer = platform::read_i32(actor + 0x3D4) - 1;
    platform::write_i32(actor + 0x3D4, timer);
    if timer < 1 {
        platform::call1(crate::platform::rel(0x806F_2560), actor as u32);
        abi_call1!(crate::platform::rel(0x806F_25B0), actor);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E9B0));
    }
}
