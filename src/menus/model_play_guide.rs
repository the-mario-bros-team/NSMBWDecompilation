//! `dModelPlayGuide_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dModelPlayDate_c` object in place.
///
/// Runs the base constructor `0x8006C420` (Ghidra drops its `this` argument),
/// installs class vtable `0x807DB4F0` at `+0x60`, initialises the NW4R layout
/// object at `+0x70`, and clears the byte at `+0x20C`.
///
/// # Original
/// `FUN_80627940`, `0x80627940`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80627940_FUN_80627940.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Writes the class vtable, calls `0x800C8950(actor + 0x70)` (NW4R layout
/// constructor) and clears `+0x20C`.
///
/// # Safety
/// `actor` must point to at least `0x20D` writable bytes and the base
/// constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dModelPlayDate_c` table and vtable family.
pub unsafe fn fn_80627940(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807D_B4F0));
    abi_call1!(0x800C_8950, actor + 0x70);
    platform::write_u8(actor + 0x20C, 0);
    actor
}
