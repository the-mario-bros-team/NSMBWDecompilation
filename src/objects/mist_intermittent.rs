//! `daMistIntermittent_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaMistIntermittent};


/// Advances the two-phase alternating timer used by the `+0x394` object.
///
/// Phase `0` counts `+0x394` down; when it reaches zero the timer reloads
/// `+0x398` with `0x78` and switches to phase `1`. Phase `1` counts `+0x398`
/// down and, at zero, reloads `+0x394` with `0x78` and switches back to phase
/// `0`.
///
/// # Original
/// - Ghidra: `FUN_806ff390` at `0x806F_F390` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff390_FUN_806ff390.c`
///
/// # Arguments
/// * `this` - owner; phase `+0x39C`, counters `+0x394`/`+0x398`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements one counter and may rewrite both counters and the phase.
///
/// # Safety
/// `this + 0x394..+0x3A0` must be writable.
///
/// # Confidence
/// high - every load, `addic.`/`bgtlr` early exit, the `0x78` reload and both
/// phase ids are literal; any other phase value returns immediately.
pub unsafe fn advance_alternating_timer_806ff390(this: usize) {
    let phase = DaMistIntermittent::at(this).unk_39c();
    if phase == 0 {
        let remaining = DaMistIntermittent::at(this).unk_394() - 1;
        DaMistIntermittent::at(this).set_unk_394((remaining as u32) as i32);
        if remaining > 0 {
            return;
        }
        DaMistIntermittent::at(this).set_unk_398(0x78);
        DaMistIntermittent::at(this).set_unk_39c(1);
        return;
    }
    if phase != 1 {
        return;
    }
    let remaining = DaMistIntermittent::at(this).unk_398() - 1;
    DaMistIntermittent::at(this).set_unk_398((remaining as u32) as i32);
    if remaining > 0 {
        return;
    }
    DaMistIntermittent::at(this).set_unk_394(0x78);
    DaMistIntermittent::at(this).set_unk_39c(0);
}

/// Releases a wire-mesh object through its own pair of helpers.
///
/// Same shape as [`delete_state_80681480`] but with a different callee pair: it calls
/// `0x800642B0(this, 0)` when `this` is non-null and `0x80162920(this, 0)` when
/// `count` is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ff3f0` at `0x806FF3F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff3f0_FUN_806ff3f0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `count` - release size; the second helper runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two release calls on the wire-mesh allocator.
///
/// # Safety
/// `this` must be null or a live wire-mesh object.
///
/// # Confidence
/// high - the guard, both calls and the `li r4,0` are literal; the wire-mesh
/// role is inferred from the callee pair used by the wave-11 analysis.
pub unsafe fn destruct_and_fbase_delete_when_flagged_806ff3f0(this: usize, count: i32) -> usize {
    if this != 0 {
        // unknown: 0x800642B0(this, 0) is the first release step.
        abi_call2!(0x8006_42B0, this, 0);
        if count > 0 {
            // unknown: 0x80162920(this, 0) is the mesh allocator's free entry.
            abi_call2!(0x8016_2920, this, 0);
        }
    }
    this
}
