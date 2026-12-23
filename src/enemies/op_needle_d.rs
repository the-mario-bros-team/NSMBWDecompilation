//! `daEnOPNeedleD_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocating constructor of the `0x4CE0`-byte variant of the container.
///
/// Identical to [`da_en_op_needle_l_c_class_init`] up to the `+0x6F8` container; the differences
/// are the allocation size and the final vtable `0x80B5C9E4`. Only the first
/// `0xA4`-byte node at `+0x4C30` is initialised.
///
/// # Original
/// - Ghidra: `FUN_80ad6880` at `0x80AD6880` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6880_FUN_80ad6880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4CE0` bytes and initialises the shared header.
///
/// # Safety
/// The allocator and every sub-object initialiser must be callable.
///
/// # Confidence
/// high - the size, the shared header and the final vtable are literal.
pub unsafe fn da_en_op_needle_d_c_class_init() -> usize {
    let actor = call1(EN80_FN_801628C0, 0x4CE0) as usize;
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
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5C9E4));
        call1(EN80_FN_8008C200, (actor + 0x4C30) as u32);
    }
    actor
}
