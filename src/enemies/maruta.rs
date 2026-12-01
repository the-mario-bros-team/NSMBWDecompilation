//! `daEnMaruta_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `lift_maruta` lift actor (`0x5E8` bytes).
///
/// Installs class vtable `0x80B58720` at `+0x60`, initialises the resource
/// holder at `+0x524`, the animation holder at `+0x544`, and the twelve-slot
/// table at `+0x550` (`0xC`-byte stride) through `0x802DC9A0`. The slot count
/// at `+0x5E0` and the "moving" latch at `+0x5E2` start at zero.
///
/// # Original
/// - Ghidra: `FUN_80ac0660` at `0x80AC0660` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0660_FUN_80ac0660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x5E8` bytes and runs four sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size and offset is literal; the base-actor constructor's
/// `this` argument is inferred from the sibling constructors (Ghidra shows no
/// visible argument).
pub unsafe fn fn_80ac0660() -> usize {
    let base = call1(FN_801628C0, 0x5E8) as usize;
    if base != 0 {
        // inferred: the base-actor constructor takes the instance in r3, as in
        // every sibling constructor; the export shows no visible argument.
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(VT_80B58720));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A2F0, (base + 0x544) as u32);
        call5(
            FN_802DC9A0,
            (base + 0x550) as u32,
            crate::platform::rel(LB_80AC0700) as u32,
            crate::platform::rel(FN_80AC0710) as u32,
            0xC,
            0xC,
        );
        platform::write_u16(base + 0x5E0, 0);
        platform::write_u8(base + 0x5E2, 0);
    }
    base
}
