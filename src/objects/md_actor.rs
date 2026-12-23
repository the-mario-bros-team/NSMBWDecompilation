//! `dMdActor_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CD770
// ---------------------------------------------------------------------------

/// Unlinks a mask object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_800cd770` at `0x800CD770` (88 bytes)
/// - Symbol: `dMdActor_c::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/800cd770_FUN_800cd770.c`
/// - observed: `if ((param_1 != 0) && (FUN_8006c7f0(param_1,0), 0 < param_2)) {
///   FUN_80162920(param_1); } return param_1;`.
///
/// # Arguments
/// - `object`: mask object, or 0.
/// - `size`: when positive, the storage is released after unlinking.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8006C7F0` (unlink) and, for a positive size, `0x80162920`.
///
/// # Safety
/// A non-null `object` must be a live mask object; `size` is its byte size.
///
/// # Confidence
/// medium - the guard and size test are literal; the two callee roles are
/// inferred from the same idiom in `stage_object_delete`.
pub unsafe fn destroy_800cd770(object: usize, size: i32) -> usize {
    if object != 0 {
        let _ = platform::call2(W71_UNLINK, object as u32, 0);
        if size > 0 {
            // observed: `bl 0x80162920` (`fBase_c::operator delete`), not 0x802B9280.
            let _ = platform::call1(0x8016_2920, object as u32);
        }
    }
    object
}
