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
pub unsafe fn da_peach_castle_sequence_mgr_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x398) as usize;
    if actor != 0 {
        // observed: the C prints `FUN_80720630()` with no arguments, but the
        // callee's body uses its first argument as the newly allocated object.
        abi_call1!(crate::platform::rel(0x8072_0630), actor);
    }
    actor // r3: the new actor (the constructor returns it), or 0
}

/// Finishes the in-place constructor and publishes the helper object.
///
/// # Original
/// - Ghidra: `FUN_80720630` at `0x80720630` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720630_FUN_80720630.c`
///
/// # Arguments
/// * `this` - object whose class vtable is installed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x80064110`, installs the class vtable `0x80809F38` at `+0x60`, then
/// stores `0x80162B00(0x168, this, 0, 0)` in the global `0x808301F8`. This is the
/// in-place tail that [`da_peach_castle_sequence_mgr_c_class_init`] reaches after its `0x398`-byte allocation.
///
/// # Safety
/// `this` must be a zeroed object at least `0x168` bytes long.
///
/// # Confidence
/// high - the vtable, the size and the global are literal; the allocator role of
/// `0x80162B00` is `// observed:` from this store and the wave-30 note.
pub unsafe fn peach_castle_sequence_mgr_finish_construct(this: usize) -> usize {
    platform::call1(0x8006_4110, this as u32);
    platform::write_u32(this + crate::game::layouts::DaPeachCastleSequenceMgrObj::OFFSET_VPTR, crate::platform::rel(0x8080_9F38));
    platform::write_u32(crate::platform::rel(0x8083_01F8), abi_call4!(0x8016_2B00, 0x168, this, 0, 0));
    this
}
