//! `dSequenceBG_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `dSelectPlayer_c` screen object.
///
/// Installs the class vtable at `+0x60`, constructs the NW4R layout object at
/// `+0x74`, and clears the state byte at `+0x27C`.
///
/// # Original
/// `FUN_8063FFA0`, `0x8063FFA0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063ffa0_FUN_8063ffa0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `screen` - zeroed screen storage.
///
/// # Returns
/// The same `screen` pointer.
///
/// # Side effects
/// Calls `0x8006C420`, writes the vtable at `+0x60`, constructs the layout at
/// `+0x74` with `0x800C8950`, and clears `+0x27C`.
///
/// # Safety
/// `screen` must be writable for at least `0x280` bytes and zeroed enough for
/// the layout constructor.
///
/// # Confidence
/// high - every store and both calls are explicit; the class name comes from
/// the adjacent `dSelectPlayer_c` registration strings.
pub unsafe fn fn_8063ffa0(screen: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, screen);
    platform::write_u32(screen + 0x60, crate::platform::rel(0x807E_1A08));
    abi_call1!(0x800C_8950, screen + 0x74);
    platform::write_u8(screen + 0x27C, 0);
    screen
}
