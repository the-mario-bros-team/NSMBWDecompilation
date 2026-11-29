//! `daLiftSpinRotationSync_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Binds the actor whose `+0x6F8` key matches `+0x6FC` and selects state
/// `0x8082DEE8` on the interface object at `+0x394`.
///
/// Runs the key search [`fn_806e0dc0`]; when it finds a partner, copies its
/// first word into `+0x700` through [`fn_806e0e20`] and dispatches virtual
/// `+0x18` of the `+0x394` interface with the state descriptor `0x8082DEE8`.
///
/// # Original
/// - Ghidra: `FUN_806e0ea0` at `0x806E0EA0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0ea0_FUN_806e0ea0.c`
///
/// # Arguments
/// * `this` - actor built by [`fn_806e08a0`]; key word at `+0x6FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks actor kind `0x1F7`, writes `+0x700`, and calls the `+0x394`
/// interface's virtual `+0x18` with `0x8082DEE8`.
///
/// # Safety
/// `this` must be live and the `+0x394` interface constructed.
///
/// # Confidence
/// high - both call targets are already-translated neighbours, and the
/// `lwz r12,0x394` / `lwz r12,0x18(r12)` / `addi r3,r31,916` /
/// `addi r4,r4,-8472` sequence is the exact `vmethod1` shape.
pub unsafe fn fn_806e0ea0(this: usize) {
    let found = fn_806e0dc0(this);
    if found != 0 {
        fn_806e0e20(this, found);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DEE8));
    }
}
