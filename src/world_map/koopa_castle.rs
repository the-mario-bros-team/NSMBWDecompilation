//! `daWmKoopaCastle_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the Koopa-castle door actor in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` at `+0x60`, initialises the `+0x184`
/// sub-object, replaces the vtable with `0x8081AF70`, initialises the `+0x18C`
/// render block, clears `+0x1A8`, initialises the `+0x1AC` animation, builds
/// three 0x38-byte elements at `+0x1B8` and clears the byte at `+0x284`.
///
/// # Original
/// - Ghidra: `FUN_807911f0` at `0x807911F0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807911f0_FUN_807911f0.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the vtable/field layout and runs four embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store is literal; `0x800F5FD0` is printed without its `this`
/// argument and the element constructor `0x802DC9A0` is unnamed.
pub unsafe fn fn_807911f0(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x184, 0xFFFF_FFFF);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_AF70));
    // unknown: 0x80069020 initialises the +0x18C animation holder.
    abi_call1!(0x8006_9020, object + 0x18C);
    platform::write_u32(object + 0x1A8, 0);
    // unknown: 0x8016A2F0 initialises the +0x1AC animation object.
    abi_call1!(0x8016_A2F0, object + 0x1AC);
    abi_call5!(0x802D_C9A0, object + 0x1B8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    platform::write_u8(object + 0x284, 0);
    object
}
