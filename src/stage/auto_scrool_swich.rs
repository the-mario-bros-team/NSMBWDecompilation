//! `daAutoScroolSwich_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Starts the `+0x704` motion and plays the `0x80827F90` animation once.
///
/// The body returns immediately when `+0x764` is non-zero; otherwise it feeds the
/// `0.0` pool word into `0x80166EF0(this + 0x704, 0)` and calls the class vtable
/// slot `+0xD4` with the `0x80827F90` animation name.
///
/// # Original
/// - Ghidra: `FUN_8064ac90` at `0x8064AC90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064ac90_FUN_8064ac90.c`
///
/// # Arguments
/// * `this` - actor; motion object `+0x704`, gate word `+0x764`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts the motion record and switches the animation.
///
/// # Safety
/// `this` must be live with a valid `+0x60` vtable; `0x80827F90` is this REL's
/// BSS, so the name reads as zero in the shipped image and must be built before
/// the call.
///
/// # Confidence
/// medium - the gate, the two arguments of `0x80166EF0` and the vtable slot are
/// literal; the animation name is a runtime-built BSS string.
pub unsafe fn fn_8064ac90(this: usize) {
    if platform::read_u32(this + 0x764) != 0 {
        return;
    }
    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_8588)), // 0.0
        (this + 0x704) as u32,
        0u32,
    );
    let vtable = platform::read_u32(this + 0x60) as usize;
    abi_call2!(ptr_at(vtable + 0xD4), this, crate::platform::rel(0x8082_7F90u32));
}
