//! `daWmIsland_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the `WS` actor: base object, vtable and three animation slots.
///
/// # Original
/// - Ghidra: `FUN_80765d90` at `0x80765D90` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765d90_FUN_80765d90.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the `0x8006C6D0` base constructor, installs vtable `0x80815BB8`,
/// initialises the manager `+0x128`, the animation manager `+0x144`, the
/// animation object `+0x184` (vtable `0x807E3E98`) and the three `0x34`-byte
/// animation slots `+0x1BC`, `+0x1E8` and `+0x214`, and clears the bytes
/// `+0x1C0`, `+0x1C4`, `+0x1E4`, `+0x1EC`, `+0x1F0`, `+0x210`, `+0x218`,
/// `+0x21C`, `+0x23C`, `+0x240` and `+0x274`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and callee address is literal; only the class
/// name is `// unknown:`.
pub unsafe fn fn_80765d90(actor: usize) -> usize {
    abi_call1!(0x8006_C6D0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_5BB8));
    abi_call1!(0x8006_9020, actor + 0x128);
    abi_call1!(0x8016_9CD0, actor + 0x144);
    abi_call1!(0x8016_8D10, actor + 0x184);
    platform::write_u32(actor + 0x1C0, 0);
    platform::write_u32(actor + 0x184, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x1BC, 0x8032_95D8);
    platform::write_u32(actor + 0x1C4, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1C8);
    platform::write_u32(actor + 0x1E4, 0);
    platform::write_u32(actor + 0x1BC, 0x8032_9578);
    platform::write_u32(actor + 0x1E8, 0x8032_95D8);
    platform::write_u32(actor + 0x1EC, 0);
    platform::write_u32(actor + 0x1F0, 0);
    abi_call1!(0x8016_A5E0, actor + 0x1F4);
    platform::write_u32(actor + 0x210, 0);
    platform::write_u32(actor + 0x1E8, 0x8032_9518);
    platform::write_u32(actor + 0x214, 0x8032_95D8);
    platform::write_u32(actor + 0x218, 0);
    platform::write_u32(actor + 0x21C, 0);
    abi_call1!(0x8016_A5E0, actor + 0x220);
    platform::write_u32(actor + 0x23C, 0);
    platform::write_u32(actor + 0x214, 0x8032_9548);
    platform::write_u32(actor + 0x240, 0);
    platform::write_u8(actor + 0x274, 0);
    actor
}
