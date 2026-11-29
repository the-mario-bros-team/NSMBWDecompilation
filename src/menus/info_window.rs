//! `dInfoWindow_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dGameOver_c` screen object in place.
///
/// Installs class vtable `0x807D7E90` at `+0x60`, builds the layout at `+0x70`,
/// and clears the byte at `+0x220`.
///
/// # Original
/// `FUN_8061c1c0`, `0x8061C1C0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061c1c0_FUN_8061c1c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the class vtable, initialises the layout, and clears one byte.
///
/// # Safety
/// `actor` must point to the full writable object.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dGameOver_c` table.
pub unsafe fn fn_8061c1c0(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807D_7E90));
    abi_call1!(0x800C_8950, actor + 0x70);
    platform::write_u8(actor + 0x220, 0);
    actor
}
