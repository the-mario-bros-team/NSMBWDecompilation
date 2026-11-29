//! `daEnBlockCloud_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Runs the impact step and the `+0x6B8` holder slot.
///
/// # Original
/// - Ghidra: `FUN_80a1fce0` at `0x80A1FCE0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1fce0_FUN_80a1fce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is the animation holder.
///
/// # Side effects
/// Everything [`fn_80a1fa70`] does, then the `+0x1C` slot of the `+0x6B8`
/// holder.
///
/// # Safety
/// The `+0x6B8` holder must be live.
///
/// # Confidence
/// medium - the two calls are literal; the first callee's receiver is the
/// still-live `r3`, which Ghidra prints as a zero-argument call.
pub unsafe fn fn_80a1fce0(this: usize) {
    fn_80a1fa70(this);
    w131_vt(this + 0x6B8, 0x1C);
}
