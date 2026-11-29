//! `daTeamPukuPuku_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Kills the owner once none of the four spawned handles resolves.
///
/// # Original
/// - Ghidra: `FUN_80742600` at `0x80742600` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742600_FUN_80742600.c`
///
/// # Arguments
/// - `actor`: owning marker actor; handle array `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x80162D00` lookups and, when all four are dead, one
/// `0x80064D10(actor, 0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the counting loop, the `== 4` gate and the kill call are literal;
/// the C prints `0x80162D00` without an argument, so the handle word is passed
/// as `// inferred:` from the only value the loop holds.
pub unsafe fn fn_80742600(actor: usize) {
    let mut dead = 0;
    for slot in 0..4 {
        let handle = platform::read_u32(actor + 0x3D0 + slot * 4);
        if handle != 0 && abi_call1!(0x8016_2D00, handle) == 0 {
            dead += 1;
        }
    }
    if dead == 4 {
        abi_call2!(0x8006_4D10, actor, 0);
    }
}
