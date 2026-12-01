//! `daMtHanachan_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daMiniGameWireMeshMgrObj_c` manager (`0x3D0` bytes).
///
/// Allocates the object, runs the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument), and installs class vtable `0x80803930` at `+0x60`.
///
/// # Original
/// `FUN_806ff7b0`, `0x806FF7B0`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff7b0_FUN_806ff7b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new manager, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and writes the vtable.
///
/// # Safety
/// The allocator `0x801628C0` and base constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daMiniGameWireMeshMgrObj_c` state table.
pub unsafe fn fn_806ff7b0() -> usize {
    let manager = abi_call1!(0x8016_28C0, 0x3D0) as usize;
    if manager != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, manager);
        platform::write_u32(manager + 0x60, crate::platform::rel(0x8080_3930));
    }
    manager
}

/// Returns the class-name constant `0x80377A04` for the wire-mesh manager.
///
/// # Original
/// `FUN_806ff900`, `0x806FF900`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff900_FUN_806ff900.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn fn_806ff900() -> u32 {
    0x8037_7A04
}
