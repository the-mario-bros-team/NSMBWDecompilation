//! `daObjPipeDown_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Installs one of the four environment modes and its float block.
///
/// # Original
/// - Ghidra: `FUN_80718120` at `0x80718120` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718120_FUN_80718120.c`
///
/// # Arguments
/// * `this` - object receiving the mode and the four floats.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x80045590(this, 3, 0, 0)` and writes `0x807CCDA0..0x807CCDAC` to
/// `+0x320`, `+0x324`, `+0x318` and `+0x31C`.
///
/// # Safety
/// `this` must be writable over `+0x318..+0x324`.
///
/// # Confidence
/// high - the mode argument, the four `lfs`/`stfs` pairs and the constant return
/// are literal.
pub unsafe fn fn_80718120(this: usize) -> u32 {
    abi_call4!(0x8004_5590, this, 3, 0, 0);
    platform::write_f32(this + 0x320, platform::read_f32(crate::platform::rel(0x807C_CDA0)));
    platform::write_f32(this + 0x324, platform::read_f32(crate::platform::rel(0x807C_CDA4)));
    platform::write_f32(this + 0x318, platform::read_f32(crate::platform::rel(0x807C_CDA8)));
    platform::write_f32(this + 0x31C, platform::read_f32(crate::platform::rel(0x807C_CDAC)));
    1
}
