//! `daEnOPNeedleL_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocating constructor of the `0x4D40`-byte variant of the container.
///
/// The body is the family's standard header - allocator, base constructor,
/// vtable `0x80B5C250`, the `+0x524` model block, the `+0x544` pool, four
/// words at `+0x564..+0x574` with `+0x574` pointing back at `+0x564`, the
/// `+0x57C` sub-object, the `+0x5DC` animation object, the `+0x6DC` model
/// block and the `0x2290`-element `+0x6F8` container - followed by the final
/// vtable `0x80B5D494` and the `0x4C30` node array, whose second `0xA4`-byte
/// node at `+0x4CD4` receives the holder initialiser.
///
/// # Original
/// - Ghidra: `FUN_80ad6380` at `0x80AD6380` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad6380_FUN_80ad6380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x4D40` bytes and initialises the header, the node array and the
/// two containers described above.
///
/// # Safety
/// The allocator, every sub-object initialiser and the container helper must
/// be callable.
///
/// # Confidence
/// high - the size, every offset, both vtable stores and the node address are
/// literal in the export.
pub unsafe fn da_en_op_needle_l_c_class_init() -> usize {
    let actor = call1(EN80_FN_801628C0, 0x4D40) as usize;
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
        platform::write_u32(actor + 0x60, crate::platform::rel(EN80_VT_80B5D494));
        call1(EN80_FN_8008C200, (actor + 0x4C30) as u32);
        call1(EN80_FN_800DB130, (actor + 0x4CD4) as u32);
    }
    actor
}
