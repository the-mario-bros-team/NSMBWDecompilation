//! `dIceInfo`: 1 function.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


/// Releases a record array and returns its base pointer.
///
/// Only a non-null pointer with a positive count reaches `0x802B9280`; the
/// pointer is returned on every path.
///
/// # Original
/// - Ghidra: `FUN_80024C20` at `0x80024C20` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024c20_FUN_80024c20.c`
///
/// # Arguments
/// - `this`: array base, returned unchanged.
/// - `count`: element count.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// May release `count` elements through `0x802B9280`.
///
/// # Safety
/// `this` must be the base of a `count`-element array accepted by the callee.
///
/// # Confidence
/// high - both guards, the `r3`/`r4` operands and the preserved return are
/// literal.
pub unsafe fn d_ice_info_destruct(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call2(FN_802B9280, p32(this), count as u32);
    }
    this
}
