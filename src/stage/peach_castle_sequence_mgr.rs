//! `daPeachCastleSequenceMgr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daPeachCastleBlock_c` actor (`0x398` bytes).
///
/// `0x801628C0` allocates the object and `0x80720630` performs the actual
/// construction (base actor `0x80064110`, vtable `0x80809F38`, and the
/// `0x80162B00(0x168, actor, 0, 0)` sub-object stored at `0x808301F8`).
///
/// # Original
/// `FUN_807205D0`, `0x807205D0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807205d0_FUN_807205d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the C signature is `void` and the constructed pointer is not
/// returned.
///
/// # Side effects
/// Allocates memory and calls `0x80720630`, which publishes the object to the
/// global `0x808301F8`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// medium - the allocation and call are explicit; Ghidra drops the `r3`
/// argument, which is restored here from the callee's body.
pub unsafe fn fn_807205d0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x398) as usize;
    if actor != 0 {
        // observed: the C prints `FUN_80720630()` with no arguments, but the
        // callee's body uses its first argument as the newly allocated object.
        abi_call1!(crate::platform::rel(0x8072_0630), actor);
    }
    actor // r3: the new actor (the constructor returns it), or 0
}
