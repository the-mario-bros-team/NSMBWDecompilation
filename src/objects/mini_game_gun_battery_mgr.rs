//! `daMiniGameGunBatteryMgr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Allocates the `0x398`-byte object and constructs it.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f8a70` at `0x806F8A70` (48 bytes)
/// - Symbol: `daMiniGameGunBatteryMgr_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8a70_FUN_806f8a70.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Calls the allocator `0x801628C0` and, on success, [`construct_gun_battery_mgr_806f8ad0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// high - the size and the constructor call are explicit.
pub unsafe fn class_init_806f8a70() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806F_8AD0u32), || construct_gun_battery_mgr_806f8ad0(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Constructs the `0x398`-byte object in place and registers its global
/// manager.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f8ad0` at `0x806F8AD0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f8ad0_FUN_806f8ad0.c`
///
/// # Arguments
/// - `this`: zeroed `0x398`-byte object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the base constructor `0x80064110`, installs vtable `0x80802530` at
/// `+0x60`, and stores `0x80162B00(0x164, this, 0, 0)` in the global
/// `0x8082ED60`.
///
/// # Safety
/// `this` must be a zeroed object of at least `0x398` bytes.
///
/// # Confidence
/// high - the vtable, the size and the global are literal; the same idiom is
/// recorded for [`peach_castle_sequence_mgr_finish_construct`].
pub unsafe fn construct_gun_battery_mgr_806f8ad0(this: usize) -> usize {
    platform::call1(0x8006_4110, this as u32);
    platform::write_u32(this + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_2530));
    platform::write_u32(crate::platform::rel(0x8082_ED60), abi_call4!(0x8016_2B00, 0x164, this, 0, 0));
    this
}
