//! `daFloorJrA_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the base crumbling-board actor in place.
///
/// # Original
/// - Ghidra: `FUN_80683750` at `0x80683750` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683750_FUN_80683750.c`
///
/// # Arguments
/// * `actor` - writable storage for the base object.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the actor base constructor `0x80094E80`, writes vtable `0x807ED3E8` at
/// `+0x60`, builds the resource accessor `+0x524`, clears `+0x540`, builds the
/// model holder `+0x544`, the animation block `+0x584`, and the two-entry
/// 0x114-byte effect array at `+0x678` (`0x80641E10`/`0x80641E50`).
///
/// # Safety
/// `actor` must point to a whole writable object and the listed builders must
/// be initialised.
///
/// # Confidence
/// high - the vtable, all five helpers and the array geometry are explicit.
pub unsafe fn fn_80683750(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807E_D3E8));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    abi_call1!(0x8007_F7A0, actor + 0x584);
    // unknown: 0x802DC9A0 builds an inline array; the arguments are
    // (dest, element constructor, element destructor, stride, count).
    abi_call5!(
        0x802D_C9A0,
        actor + 0x678,
        crate::platform::rel(0x8064_1E10u32),
        crate::platform::rel(0x8064_1E50u32),
        0x114,
        2,
    );
    actor
}


/// Allocates `0x8A8` bytes and runs the constructor at `0x80683750`.
///
/// # Original
/// - Ghidra: `FUN_80683720` at `0x80683720` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683720_FUN_80683720.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x8A8)` and, when the result is non-null, calls
/// `0x80683750` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x80683750` must accept the
/// `0x8A8`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn fn_80683720() {
    let object = abi_call1!(0x8016_28C0, 0x8A8) as usize;
    if object != 0 {
        abi_call1!(crate::platform::rel(0x8068_3750), object);
    }
}
