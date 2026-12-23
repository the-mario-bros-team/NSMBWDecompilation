//! `daEnPairObjChildToride_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates the gate and installs the `0x80B5E600` variant vtable.
///
/// `0x801628C0(0x4BA0)` supplies the storage, [`da_en_pair_obj_child_da_en_pair_obj_child_c`] builds the body
/// and the class vtable is then overwritten with `0x80B5E600`. That is the only
/// difference from [`alloc_oneway_gate_actor`]; both allocators share the same
/// constructor.
///
/// # Original
/// - Ghidra: `FUN_80adb550` at `0x80ADB550` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adb550_FUN_80adb550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x4BA0` bytes and constructs the gate.
///
/// # Safety
/// The allocator and the constructor must be callable.
///
/// # Confidence
/// high - the size, the constructor call and the vtable store are literal.
pub unsafe fn da_en_pair_obj_child_toride_c_class_init() -> usize {
    let actor = call1(W95_FN_801628C0, 0x4BA0) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x80AD_AB80u32), || da_en_pair_obj_child_da_en_pair_obj_child_c(actor));
        platform::write_u32(actor + 0x60, crate::platform::rel(W95_VT_80B5E600));
    }
    actor
}
