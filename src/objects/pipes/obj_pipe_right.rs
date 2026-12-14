//! `daObjPipeRight_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Installs environment mode `0` and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718540` at `0x80718540` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718540_FUN_80718540.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 0, 0, 0)` and writes `0x807CCDC0..0x807CCDCC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the same shape as [`fn_80718120`] with mode `0`.
pub unsafe fn fn_80718540(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 0, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDC0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDC4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDC8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDCC)));
    1
}
