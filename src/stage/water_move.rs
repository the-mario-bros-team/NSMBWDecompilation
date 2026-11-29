//! `daWaterMove_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Replaces the Y coordinate at `+0xB0` with `0x80752AC0(+0xB0)`.
///
/// # Original
/// - Ghidra: `FUN_80752ca0` at `0x80752CA0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752ca0_FUN_80752ca0.c`
///
/// # Arguments
/// * `this` - the actor; Y at `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `+0xB0` with the callee's single-precision return.
///
/// # Safety
/// `this + 0xB0` must be writable; `0x80752AC0` must take one `f32` and return
/// one `f32` (the raw call sets only `f1` and reads only `f1`).
///
/// # Confidence
/// high - the load, the call and the store are literal.
pub unsafe fn fn_80752ca0(this: usize) {
    let value = platform::read_f32(this + 0xB0);
    platform::write_f32(this + 0xB0, call_f32_f32(crate::platform::rel(0x8075_2AC0), value));
}

/// Replaces the X coordinate at `+0xAC` with `0x80752AC0(+0xAC)`.
///
/// # Original
/// - Ghidra: `FUN_80752d10` at `0x80752D10` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80752d10_FUN_80752d10.c`
///
/// # Arguments
/// * `this` - the actor; X at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `+0xAC` with the callee's single-precision return.
///
/// # Safety
/// `this + 0xAC` must be writable.
///
/// # Confidence
/// high - the load, the call and the store are literal.
pub unsafe fn fn_80752d10(this: usize) {
    let value = platform::read_f32(this + 0xAC);
    platform::write_f32(this + 0xAC, call_f32_f32(crate::platform::rel(0x8075_2AC0), value));
}
