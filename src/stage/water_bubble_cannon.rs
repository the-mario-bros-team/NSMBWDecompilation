//! `daWaterBubbleCannon_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Spawns the paired actor when the watched actor is in state `1`.
///
/// # Original
/// `FUN_80750F20`, `0x80750F20`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80750f20_FUN_80750f20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x528`-byte object; watched handle `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the handle with `0x80162D00`; when the target's state byte
/// `+0x3DC` is `1`, calls [`fn_80750db0`] to spawn type `0x17B`.
///
/// # Safety
/// `actor` must be live; `+0x520` must be `0` or a valid actor handle.
///
/// # Confidence
/// high - the null guard, resolve call and state comparison are explicit.
pub unsafe fn fn_80750f20(actor: usize) {
    let handle = platform::read_u32(actor + 0x520);
    if handle != 0 {
        let target = abi_call1!(0x8016_2D00, handle) as usize;
        if target != 0 && platform::read_u8(target + 0x3DC) == 1 {
            fn_80750db0(actor);
        }
    }
}

/// Re-acquires the matching peer actor and switches to the follow state.
///
/// # Original
/// - Ghidra: `FUN_80750EA0` at `0x80750EA0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750ea0_FUN_80750ea0.c`
///
/// # Arguments
/// * `actor` - the `0x528`-byte actor; handle `+0x518`, slot `+0x520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80750e20`] to find the partner, stores it with
/// [`fn_80750e10`] and triggers interface event `0x80831D90`.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` valid.
///
/// # Confidence
/// high - the guard, the two local calls and the event address are literal;
/// `// observed:` the export drops the `this` argument of `FUN_80750E20`, which
/// is restored here from the still-live register.
pub unsafe fn fn_80750ea0(actor: usize) {
    let partner = fn_80750e20(actor);
    if partner != 0 {
        fn_80750e10(actor, partner);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1D90));
    }
}
