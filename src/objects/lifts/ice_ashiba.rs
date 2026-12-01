//! `daIceAshiba_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates `0x508` bytes and constructs an unnamed actor, replacing the
/// vtable once.
///
/// # Original
/// `FUN_80691450`, `0x80691450`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/80691450_FUN_80691450.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the intermediate vtable `0x80306F78` at `+0x60`, initialises the
/// accessor at `+0x3D0`, zeroes `+0x3EC`, creates the model holder at `+0x3F0`
/// and the helper at `+0x3FC`, then writes the final vtable `0x807EFCFC` at
/// `+0x60`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - both vtable writes are preserved in order; the class name is
/// `// unknown:`.
pub unsafe fn fn_80691450() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x508) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, 0x8030_6F78);
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_A2F0, object + 0x3F0);
        abi_call1!(0x8007_F7A0, object + 0x3FC);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_FCFC));
    }
    object
}
