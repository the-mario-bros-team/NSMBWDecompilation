//! `daWmSmallCloud_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the larger `+0x1B8`-array class in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80779900` at `0x80779900` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80779900_FUN_80779900.c`
///
/// # Arguments
/// * `actor` - writable storage for the full object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs `0x800F5FD0`, writes `-1` at `+0x184`, installs vtable `0x8081_7F48` at
/// `+0x60`, initialises `+0x18C`, clears `+0x1A8`, constructs `+0x1AC` and
/// builds the 1-element array at `+0x1B8` (element constructor `0x806F0060`,
/// destructor `0x8064B270`, stride `0x38`).
///
/// # Safety
/// `actor` must be aligned and at least `0x1F0` bytes large.
///
/// # Confidence
/// high - identical shape to [`fn_8075a6c0`]; the vtable, offsets, size `0x38`
/// and count `1` are literal.
pub unsafe fn fn_80779900(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_7F48));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1AC);
    // unknown: 0x802DC9A0 is the static array builder; the per-element
    // constructor 0x806F0060 and destructor 0x8064B270 are address-only.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}
