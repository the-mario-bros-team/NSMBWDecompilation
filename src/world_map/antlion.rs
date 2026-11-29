//! `daWmAntlion_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructor for the 0x7A8-byte HUD/model holder.
///
/// Chains the base constructors (`0x800F5FD0`, then `0x800F6F40` on `+0x184`)
/// while swapping the vtable at `+0x60` from `0x8031BF68` to `0x80814410`, then
/// builds the four sub-objects at `+0x6E8`, `+0x704`, `+0x744` and `+0x788`,
/// installing the sub-vtables `0x807E3E98`, `0x803295D8` and `0x80329578` and
/// clearing the words at `+0x780`, `+0x784` and `+0x7A4`.
///
/// # Original
/// - Ghidra: `FUN_8075ada0` at `0x8075ADA0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ada0_FUN_8075ada0.c`
///
/// # Arguments
/// * `this` - raw storage of at least `0x7A8` bytes, zeroed by the caller.
///
/// # Returns
/// `this`, as the constructor convention requires.
///
/// # Side effects
/// Calls five constructors and writes seven words.
///
/// # Safety
/// `this` must point to `0x7A8` writable bytes; the sub-object constructors
/// expect their own storage to be untouched.
///
/// # Confidence
/// high - the vtable constants and offsets are literal and appear in the same
/// order as the store/`bl` sequence.
pub unsafe fn fn_8075ada0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, 0x8031_BF68);
    abi_call1!(0x800F_6F40, this + 0x184);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_4410));
    abi_call1!(0x8006_9020, this + 0x6E8);
    abi_call1!(0x8016_9CD0, this + 0x704);
    abi_call1!(0x8016_8D10, this + 0x744);

    platform::write_u32(this + 0x780, 0);
    platform::write_u32(this + 0x744, crate::platform::rel(0x807E_3E98));
    platform::write_u32(this + 0x77C, 0x8032_95D8);
    platform::write_u32(this + 0x784, 0);

    abi_call1!(0x8016_A5E0, this + 0x788);
    platform::write_u32(this + 0x7A4, 0);
    platform::write_u32(this + 0x77C, 0x8032_9578);

    this
}
