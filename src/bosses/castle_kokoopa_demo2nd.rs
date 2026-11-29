//! `daCastleKokoopaDemo2nd_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Tests one bit of the global player mask (tail copy without a caller mask).
///
/// # Original
/// - Ghidra: `FUN_8066FC10` at `0x8066FC10` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066fc10_FUN_8066fc10.c`
///
/// # Arguments
/// * `_owner` - unused; the C takes it but never reads it.
/// * `index` - player slot, taken modulo 32 by the 32-bit shift.
///
/// # Returns
/// `1` when bit `index` of `0x80429CA8` is set, `0` otherwise.
///
/// # Safety
/// None; the global word is always mapped.
///
/// # Confidence
/// high - the mask constant and the shift are literal.
pub unsafe fn fn_8066fc10(_owner: u32, index: u32) -> u32 {
    (platform::read_u32(0x8042_9CA8) >> ((index & 0xFF) & 31)) & 1
}
