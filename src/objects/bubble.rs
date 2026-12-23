//! `daBubble_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates and constructs the `0x3D8`-byte `lift_zen_kaiten` elevator.
///
/// # Original
/// - Ghidra: `FUN_80668480` at `0x80668480` (76 bytes)
/// - Symbol: `daBubble_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668480_FUN_80668480.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator refuses.
///
/// # Side effects
/// Installs vtable `0x807E85E0` at `+0x60`; the variant fields at
/// `+0x318..+0x324` and the model array at `+0x418` are filled by
/// [`init_cage_block_variant_806687a0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the allocation, base constructor and vtable store are literal.
pub unsafe fn class_init_80668480() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3D8) as usize;
    if actor != 0 {
        // observed: Ghidra drops 0x80066FC0's `this`.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_85E0));
    }
    actor
}
