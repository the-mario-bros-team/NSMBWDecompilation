//! `dCollectionCoinBase_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dCollectionCoin_c` collection-coin actor in place.
///
/// Runs the base constructor `0x8006C420` (Ghidra drops its `this` argument),
/// installs class vtable `0x807D28E0` at `+0x60`, constructs the NW4R layout at
/// `+0xA0` with `0x800C8950`, and clears the byte at `+0x270`.
///
/// # Original
/// `FUN_80608b00`, `0x80608B00`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80608b00_FUN_80608b00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - pre-allocated collection-coin actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the vtable/layout fields and clears the completion flag.
///
/// # Safety
/// `actor` must be a live object with the fields listed above.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `dCollectionCoin_c` state table.
pub unsafe fn fn_80608b00(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807D_28E0));
    // unknown: 0x800C8950 is the NW4R layout constructor.
    abi_call1!(0x800C_8950, actor + 0xA0);
    platform::write_u8(actor + 0x270, 0);
    actor
}
