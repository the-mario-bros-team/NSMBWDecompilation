//! `dStockItemShadow_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dStockItem_c` object in place.
///
/// Runs base constructor `0x8006C420`, installs class vtable `0x807E2D58` at
/// `+0x60`, initialises the layout at `+0x70` and clears the byte at `+0x260`.
///
/// # Original
/// `FUN_806449e0`, `0x806449E0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806449e0_FUN_806449e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Writes the class vtable, calls `0x800C8950(actor + 0x70)` and clears
/// `+0x260`.
///
/// # Safety
/// `actor` must point to at least `0x261` writable bytes and the base
/// constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dStockItem_c` table and vtable family.
pub unsafe fn fn_806449e0(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807E_2D58));
    abi_call1!(0x800C_8950, actor + 0x70);
    platform::write_u8(actor + 0x260, 0);
    actor
}
