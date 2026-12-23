//! `daFloorJrB_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaFloorJrB};
use crate::game::bases::*;

/// Allocates and constructs the `0x8A8`-byte derived board actor.
///
/// The base builder [`fn_80683750`] runs first (vtable `0x807ED3E8`), then the
/// derived vtable `0x807ED83C` is stored at `+0x60`. This is the heap twin of
/// the in-place constructor [`fn_80684a30`], which uses `0x807EDB10` instead.
///
/// # Original
/// - Ghidra: `FUN_806842D0` at `0x806842D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806842d0_FUN_806842d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x8A8` bytes, builds the base object with [`fn_80683750`], and
/// overwrites `+0x60` with `0x807ED83C`.
///
/// # Safety
/// The allocator and [`fn_80683750`] must be initialised.
///
/// # Confidence
/// high - the size `0x8A8`, the callee `0x80683750` (`0x806842F4 - 0xBA4`), the
/// vtable `0x807F0000 - 0x27C4` and the null test are literal.
pub unsafe fn fn_806842d0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x8A8) as usize;
    if object != 0 {
        platform::in_frame(crate::platform::rel(0x8068_3750u32), || fn_80683750(object));
        platform::write_u32(object + DaFloorJrB::OFFSET_VPTR, crate::platform::rel(0x807E_D83C));
    }
    object
}
