//! `daJrClownForJrCDemo_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises a `0xDE8`-byte object in place and installs `0x807F22E0`.
///
/// # Original
/// `FUN_806A15F0`, `0x806a15f0`, 60 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a15f0_FUN_806a15f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`fn_806a15c0`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls [`fn_806992e0`] to run the common base initialiser, then replaces the
/// vtable at `+0x60` with `0x807F22E0`.
///
/// # Safety
/// `actor` must point to a whole writable object.
///
/// # Confidence
/// high - the delegated base call and the final vtable are explicit.
pub unsafe fn fn_806a15f0(actor: usize) -> usize {
    fn_806992e0(actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_22E0));
    actor
}
