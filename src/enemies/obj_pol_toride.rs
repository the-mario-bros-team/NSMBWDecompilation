//! `daEnObjPolToride_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocating constructor of the plain `0x4C30`-byte instance.
///
/// The shared header is built exactly as in [`da_en_op_c_class_init`]; the only
/// difference is the final vtable `0x80B5D74C` and the absence of any extra
/// array after the `+0x6F8` container.
///
/// # Original
/// - Ghidra: `FUN_80ad7ea0` at `0x80AD7EA0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad7ea0_FUN_80ad7ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4C30` bytes and initialises the shared header.
///
/// # Safety
/// The allocator and every sub-object initialiser must be callable.
///
/// # Confidence
/// high - the size, every offset and both vtable stores are literal.
pub unsafe fn da_en_obj_pol_toride_c_class_init() -> usize {
    let actor = call1(EN80_FN_801628C0, 0x4C30) as usize;
    if actor != 0 {
        call1(EN80_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5C250));
        call1(EN80_FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(EN80_FN_8016A2F0, (actor + 0x544) as u32);
        platform::write_u32(actor + 0x560, 0);
        platform::write_u32(actor + 0x564, crate::platform::rel(EN80_PTR_80B575B8));
        platform::write_u32(actor + 0x568, crate::platform::rel(EN80_PTR_80B56E48));
        platform::write_u32(actor + 0x56C, crate::platform::rel(EN80_PTR_80B575E8));
        platform::write_u32(actor + 0x570, crate::platform::rel(EN80_PTR_80B57600));
        platform::write_u32(actor + 0x574, (actor + 0x564) as u32);
        platform::write_u32(actor + 0x578, 0);
        call4(
            EN80_FN_8015FC90,
            (actor + 0x57C) as u32,
            (actor + 0x568) as u32,
            (actor + 0x56C) as u32,
            EN80_CB_80377A04,
        );
        platform::write_u32(actor + 0x564, crate::platform::rel(EN80_PTR_80B57588));
        call1(EN80_FN_8007F7A0, (actor + 0x5DC) as u32);
        call1(EN80_FN_80069020, (actor + 0x6DC) as u32);
        call5(
            EN80_FN_802DC9A0,
            (actor + 0x6F8) as u32,
            crate::platform::rel(EN65_FN_80AD5050),
            crate::platform::rel(EN65_FN_80AD51C0),
            0x2290,
            2,
        );
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5D74C));
    }
    actor
}
