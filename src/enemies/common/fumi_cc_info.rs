//! `FumiCcInfo_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B07B0
// ---------------------------------------------------------------------------

/// Returns one of three float fields selected by a mode byte.
///
/// The mode comes from `*(*(param_2 + 8) + 4) + 0x38C`. Mode `1` also looks at
/// `*(param_2 + 8) + 0x2D` and picks `+0x74` when it is `0x0B`, otherwise
/// `+0x70`; mode `2` picks `+0x78`; any other mode returns the input unchanged.
///
/// # Original
/// - Ghidra: `FUN_800b07b0` at `0x800B07B0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b07b0_FUN_800b07b0.c`
/// - observed: the `cVar1 == '\x01'` / `'\x02'` chain and the three
///   `*(float *)(*(int *)(param_2 + 4) + 0x70/0x74/0x78)` loads.
///
/// # Arguments
/// - `fallback`: value returned for any other mode.
/// - `this`: object providing the mode chain and the float record.
///
/// # Returns
/// The selected float as a double.
///
/// # Side effects
/// None; the function only reads.
///
/// # Safety
/// `this`, `*(this + 8)`, `*(*(this + 8) + 4)` and `*(this + 4)` must be
/// readable.
///
/// # Confidence
/// high - every condition, offset and load is literal.
pub unsafe fn fumi_cc_info_get_fumi_rev(fallback: f64, this: usize) -> f64 {
    let mode_owner = read_u32(this + 8) as usize;
    let mode = read_u8(read_u32(mode_owner + 4) as usize + 0x38C);
    let values = read_u32(this + 4) as usize;
    if mode == 1 {
        if read_u8(mode_owner + 0x2D) == 0x0B {
            return read_f32(values + 0x74) as f64;
        }
        return read_f32(values + 0x70) as f64;
    }
    if mode != 2 {
        return fallback;
    }
    read_f32(values + 0x78) as f64
}

// ---------------------------------------------------------------------------
// 0x80096460
// ---------------------------------------------------------------------------

/// Frees an object through the deleting destructor when a size is supplied.
///
/// # Original
/// - Ghidra: `FUN_80096460` at `0x80096460` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80096460_FUN_80096460.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }
///   return param_1;`
///
/// # Arguments
/// - `this`: object to free, or `0`.
/// - `size`: byte size; the free only happens when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, size)` (see [`DELETE_ONE`]).
///
/// # Safety
/// A non-null `this` must be a live heap object and `size` its allocation size.
///
/// # Confidence
/// high - the two guards are literal; the callee's arguments are dropped by the
/// export and restored here.
pub unsafe fn fumi_cc_info_destruct(this: usize, size: i32) -> usize {
    if this != 0 && size > 0 {
        platform::call2(DELETE_ONE, this as u32, size as u32);
    }
    this
}
