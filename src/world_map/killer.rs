//! `daWmKiller_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the unnamed `0x250`-byte actor next to the item family.
///
/// # Original
/// - Ghidra: `FUN_80767a60` at `0x80767A60` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80767a60_FUN_80767a60.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, installs vtable `0x80815EE0`, clears `+0x184` to `-1`,
/// initialises the manager `+0x18C`, the animation object `+0x1A8` and the
/// `0x34`-byte slot `+0x1B4` (vtable `0x807E3E98`), and clears `+0x208`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and call is literal; the class name stays
/// `// unknown:` because no string is reachable from this body.
pub unsafe fn fn_80767a60(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_5EE0));
    abi_call1!(0x8006_9020, actor + 0x18C);
    abi_call1!(0x8016_A2F0, actor + 0x1A8);
    abi_call1!(0x8016_8D10, actor + 0x1B4);
    platform::write_u32(actor + 0x1B4, crate::platform::rel(0x807E_3E98));
    platform::write_u8(actor + 0x208, 0);
    actor
}
