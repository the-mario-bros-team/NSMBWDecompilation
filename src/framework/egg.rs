//! `EGG`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


/// Forwards to the virtual method at slot `+0x08`.
///
/// # Original
/// - Ghidra: `FUN_80089ec0` at `0x80089EC0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80089ec0_FUN_80089ec0.c`
/// - observed: `(**(code **)(*param_1 + 8))();`
///
/// # Arguments
/// - `this`: object whose first word points at its vtable.
///
/// # Safety
/// `[this]+8` must hold a callable address.
///
/// # Confidence
/// medium - explicit slot, unrecovered indirect-jump prototype.
pub unsafe fn stage_block_vtable_call8(this: usize) {
    call_vtable_slot1(this, 8);
}
