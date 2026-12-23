//! `daRemoconBalanceClinch_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates the unnamed `0x3D0`-byte helper object used by `remo_lift`.
///
/// # Original
/// `FUN_806D1470`, `0x806D1470`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806d1470_FUN_806d1470.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the C signature is `int FUN_806D1470(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x3D0`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0` and installs vtable `0x807FA8D0` at
/// `+0x60`.
///
/// # Safety
/// The heap allocator `0x801628C0` and the base constructor must be available.
///
/// # Confidence
/// medium - allocation size, base constructor and vtable store are explicit;
/// the class identity, the constructor prototype and the object's role are
/// `// unknown:`.
pub unsafe fn class_init_806d1470() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3D0) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_A8D0));
    }
    object
}
