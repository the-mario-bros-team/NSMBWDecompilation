//! `daBottomBGForCastleLudwig_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates the `0x768`-byte screen, constructs it and installs the derived
/// vtable.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f5250` at `0x806F5250` (76 bytes)
/// - Symbol: `daBottomBGForCastleLudwig_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5250_FUN_806f5250.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x768` bytes, runs [`construct_castle_ludwig_background_806f52b0`] and overwrites `+0x60` with
/// the derived vtable `0x80801598`.
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// medium - the allocation, the extra vtable store and the return are literal;
/// Ghidra drops the constructor argument, which is the freshly allocated object.
pub unsafe fn class_init_806f5250() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x768) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806F_52B0u32), || construct_castle_ludwig_background_806f52b0(object));
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_1598));
    }
    object
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_806f5a30` at `0x806F5A30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f5a30_FUN_806f5a30.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn call_member_544_slot_14_806f5a30(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}
