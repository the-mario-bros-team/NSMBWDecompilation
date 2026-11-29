//! `daManhole_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Clamps the `+0xB4` value, advances the `+0x104` angle and runs the two base
/// functions.
///
/// # Original
/// - Ghidra: `FUN_806efa90` at `0x806efa90` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efa90_FUN_806efa90.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40` and `0x8006CDE0`, clamps `+0xB4` to `0x807CBFE8` and adds
/// `0x800` to the `+0x104` angle.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the clamp and angle step are literal; the export drops the `this`
/// argument of `0x8006CD40`, which is restored here.
pub unsafe fn fn_806efa90(this: usize) {
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, this);
    abi_call1!(0x8006_CDE0, this);
    let limit = platform::read_f32(crate::platform::rel(0x807C_BFE8));
    if limit <= platform::read_f32(this + 0xB4) {
        platform::write_f32(this + 0xB4, limit);
    }
    platform::write_u16(this + 0x104, platform::read_u16(this + 0x104).wrapping_add(0x800));
}

/// Caches the current position in `+0x448` and resets the motion fields.
///
/// # Original
/// - Ghidra: `FUN_806ef9e0` at `0x806EF9E0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef9e0_FUN_806ef9e0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC..+0xB4`, aim point `+0x438..+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position into `+0x448..+0x450`, calls `0x801611C0` with the
/// horizontal deltas, and writes `+0x114`, `+0xF4`, `+0xF8`, `+0xFC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the three position word copies, the `fsubs` deltas, the two-float
/// `0x801611C0` call (`f1 = dy`, `f2 = dx`, as in `FUN_806b9800`) and the four
/// constants `0x807CBFE0 = -0.1875`, `0x807CBFDC = 0.0`, `0x807CBFE4 = -8.0`
/// are literal.
pub unsafe fn fn_806ef9e0(this: usize) {
    platform::write_u32(this + 0x448, platform::read_u32(this + 0xAC));
    platform::write_u32(this + 0x44C, platform::read_u32(this + 0xB0));
    platform::write_u32(this + 0x450, platform::read_u32(this + 0xB4));

    let dx = platform::read_f32(this + 0x438) - platform::read_f32(this + 0xAC);
    let dy = platform::read_f32(this + 0x43C) - platform::read_f32(this + 0xB0);
    // observed: the z delta is materialised on the stack but `0x801611C0`
    // only consumes the two horizontal components.
    let _dz = platform::read_f32(this + 0x440) - platform::read_f32(this + 0xB4);
    call_f32x2(0x8016_11C0, dy, dx);

    platform::write_f32(this + 0x114, -0.1875);
    platform::write_f32(this + 0xF4, 0.0);
    platform::write_f32(this + 0xF8, -8.0);
    platform::write_f32(this + 0xFC, 0.0);
}
