//! `daObjPipeLeft_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Installs environment mode `1` and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718330` at `0x80718330` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718330_FUN_80718330.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 1, 0, 0)` and writes `0x807CCDB0..0x807CCDBC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the same shape as [`fn_80718120`] with mode `1` and the next block.
pub unsafe fn fn_80718330(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 1, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDB0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDB4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDB8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDBC)));
    1
}
