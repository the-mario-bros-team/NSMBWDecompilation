//! `daWmSwitch_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// `cobHatenaSwitch` constructor: installs the three vtables and sub-objects.
///
/// # Original
/// - Ghidra: `FUN_80782280` at `0x80782280` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782280_FUN_80782280.c`
///
/// # Arguments
/// - `actor`: freshly allocated `cobHatenaSwitch` object.
///
/// # Returns
/// `actor`, so an allocating wrapper can hand it back.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, then constructs the `+0x188`,
/// `+0x1A4`, `+0x1B0` and `+0x1F4` sub-objects and writes the vtables
/// `0x80818660`, `0x807E3E98`, `0x803295D8` and `0x80329578`.
///
/// # Safety
/// `actor` must be writable for at least `0x214` bytes.
///
/// # Confidence
/// high - every offset, vtable and call is literal; `0x800F5FD0` loses its
/// `this` in the export, as in the other constructors of this file.
pub unsafe fn fn_80782280(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8660));
    abi_call1!(0x8006_9020, actor + 0x188);
    abi_call1!(0x8016_A2F0, actor + 0x1A4);
    abi_call1!(0x8016_8D10, actor + 0x1B0);
    platform::write_u32(actor + 0x1EC, 0);
    platform::write_u32(actor + 0x1B0, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x1E8, 0x8032_95D8);
    platform::write_u32(actor + 0x1F0, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1F4);
    platform::write_u32(actor + 0x210, 0);
    platform::write_u32(actor + 0x1E8, 0x8032_9578);
    actor
}
