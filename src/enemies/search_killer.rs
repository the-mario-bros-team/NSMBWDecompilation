//! `daEnSearchKiller_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Second byte-identical copy of the `0xA20`-byte `killer_mag` constructor.
///
/// The export differs from [`da_en_killer_c_class_init`] only in its symbol name; every
/// allocation size, offset and call is the same.
///
/// # Original
/// - Ghidra: `FUN_80aa63e0` at `0x80AA63E0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa63e0_FUN_80aa63e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holders.
///
/// # Safety
/// Same requirements as [`da_en_killer_c_class_init`].
///
/// # Confidence
/// high - byte-identical to [`da_en_killer_c_class_init`].
pub unsafe fn da_en_search_killer_c_class_init() -> usize {
    let this = call1(FN_801628C0, 0xA20) as usize;
    if this != 0 {
        call1(FN_80094E80, this as u32);
        platform::write_u32(this + 0x60, crate::platform::rel(W90_VTABLE_CLASS) as u32);
        call1(FN_80069020, (this + 0x524) as u32);
        platform::write_u32(this + 0x540, 0);
        call1(FN_80169CD0, (this + 0x544) as u32);
        call1(FN_80168D10, (this + 0x584) as u32);
        platform::write_u32(this + 0x584, crate::platform::rel(W90_VTABLE_80B330E0) as u32);
        platform::write_u32(this + 0x5BC, 0);
        platform::write_u32(this + 0x5C0, W90_VTABLE_803295D8 as u32);
        platform::write_u32(this + 0x5C4, 0);
        platform::write_u32(this + 0x5C8, 0);
        call1(FN_8016A5E0, (this + 0x5CC) as u32);
        platform::write_u32(this + 0x5C0, W90_VTABLE_80329548 as u32);
        platform::write_u32(this + 0x5E8, 0);
        platform::write_u32(this + 0x5EC, W90_VTABLE_803295D8 as u32);
        platform::write_u32(this + 0x5F0, 0);
        platform::write_u32(this + 0x5F4, 0);
        call1(FN_8016A5E0, (this + 0x5F8) as u32);
        platform::write_u32(this + 0x5EC, W90_VTABLE_80329518 as u32);
        platform::write_u32(this + 0x614, 0);
        call1(FN_802D7AA0, (this + 0x618) as u32);
        platform::write_u32(this + 0x618, W90_VTABLE_80329958 as u32);
        platform::write_u32(this + 0x72C, 0);
        platform::write_u32(this + 0x730, 0);
        platform::write_u8(this + 0x734, 0);
        platform::write_u8(this + 0x735, 0);
        platform::write_u32(this + 0x738, 0);
        platform::write_u32(this + 0x73C, 0);
        call1(FN_802D7AA0, (this + 0x740) as u32);
        platform::write_u32(this + 0x740, W90_VTABLE_80329958 as u32);
        platform::write_u32(this + 0x854, 0);
        platform::write_u32(this + 0x858, 0);
        platform::write_u8(this + 0x85C, 0);
        platform::write_u8(this + 0x85D, 0);
        platform::write_u32(this + 0x860, 0);
        platform::write_u32(this + 0x864, 0);
        call1(FN_800DB450, (this + 0x868) as u32);
        call1(FN_8008C200, (this + 0x8C4) as u32);
    }
    this
}
