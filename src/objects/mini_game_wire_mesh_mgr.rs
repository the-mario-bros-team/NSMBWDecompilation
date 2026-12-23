//! `daMiniGameWireMeshMgr_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;



/// Allocates `0x398` bytes, constructs the manager in them and returns it, or 0.
pub unsafe fn class_init_806fc9c0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        // unknown: 0x806FCA20 installs vtable 0x80803330 and registers the
        // global 0x8082F078; it is still untranslated, so it stays address-only.
        abi_call1!(crate::platform::rel(0x806F_CA20), object);
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Constructs one `0x166`-register object in place and stores it in the global
/// manager slot.
///
/// # Original
/// - Ghidra: `FUN_806fca20` at `0x806F_CA20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fca20_FUN_806fca20.c`
///
/// # Arguments
/// * `this` - zeroed object supplied by the caller.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor `0x8006_4110` (r3 holds `this` at the `bl`),
/// installs vtable `0x8080_3330` at `+0x60`, and stores
/// `0x8016_2B00(0x166, this, 0, 0)` in `0x8082_F078`.
///
/// # Safety
/// `this` must be a writable zeroed object and the base constructor and
/// registrar must be initialised.
///
/// # Confidence
/// high - the vtable literal, the register size `0x166`, the global address and
/// the four register arguments are all explicit; the body is the same idiom as
/// [`construct_gun_battery_mgr_806f8ad0`].
pub unsafe fn construct_wire_mesh_mgr_806fca20(this: usize) -> usize {
    // observed: the raw words still hold `this` in r3 at the `bl 0x8006_4110`.
    abi_call1!(0x8006_4110, this);
    platform::write_u32(this + crate::game::layouts::DaMiniGameWireMeshMgrObj::OFFSET_VPTR, crate::platform::rel(0x8080_3330));
    platform::write_u32(
        crate::platform::rel(0x8082_F078),
        abi_call4!(0x8016_2B00, 0x166, this as u32, 0, 0),
    );
    this
}
