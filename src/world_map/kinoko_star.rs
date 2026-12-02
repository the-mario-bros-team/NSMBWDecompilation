//! `daWmKinokoStar_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs one actor subclass on top of the shared `0x8076B3F0` base.
///
/// The body is the same three stores as [`fn_8076b210`] with a different class
/// vtable: the base constructor runs first, then `+0x60` receives
/// `0x808167E8` and the `+0x290` word is cleared.
///
/// # Original
/// - Ghidra: `FUN_8076c090` at `0x8076C090` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076c090_FUN_8076c090.c`
/// - Raw words: `bl 0x8076B3F0`, `lis r3,0x8081` + `addi r3,r3,26600`
///   (`0x808167E8`), `stw r3,0x60(r31)`, `stw r0,0x290(r31)`, `mr r3,r31`.
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor`, so the caller can chain the result.
///
/// # Side effects
/// Runs [`fn_8076b3f0`], installs vtable `0x8081_67E8` and clears `+0x290`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the base call, the vtable word and the two stores are literal; the
/// shape is byte-for-byte the sibling [`fn_8076b210`] with a different vtable.
pub unsafe fn fn_8076c090(actor: usize) -> usize {
    crate::platform::in_frame(crate::platform::rel(0x8076_B3F0u32), || fn_8076b3f0(actor));
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_67E8));
    platform::write_u32(actor + 0x290, 0);
    actor
}
