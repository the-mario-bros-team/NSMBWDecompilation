//! `daWmPakkun_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the walking-piranha actor in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` at `+0x60`, initialises `+0x184`,
/// replaces the vtable with `0x8081B350`, installs the second vtable
/// `0x8081B448` with a back-pointer at `+0x6E8`/`+0x6EC`, initialises the
/// `+0x6F0` render block and the `+0x70C` motion holder, builds five 0x38-byte
/// elements at `+0x74C`, and clears `+0x864`.
///
/// # Original
/// - Ghidra: `FUN_80793030` at `0x80793030` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80793030_FUN_80793030.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes both vtables and runs four embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store is literal; `0x800F5FD0` is printed without its `this`
/// argument and `+0x864` is only known to be cleared here and set by the
/// loader.
pub unsafe fn fn_80793030(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(0x800F_5FD0, object);
    platform::write_u32(object + 0x60, 0x8031_BF68);
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8081_B350));
    platform::write_u32(object + 0x6E8, crate::platform::rel(0x8081_B448));
    platform::write_u32(object + 0x6EC, object as u32);
    // unknown: 0x80069020 initialises the +0x6F0 render block.
    abi_call1!(0x8006_9020, object + 0x6F0);
    // unknown: 0x80169CD0 initialises the +0x70C motion holder.
    abi_call1!(0x8016_9CD0, object + 0x70C);
    abi_call5!(0x802D_C9A0, object + 0x74C, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 5);
    platform::write_u32(object + 0x864, 0);
    object
}
