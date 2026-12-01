//! `daEnBlur_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and initialises block D's `0x540`-byte actor.
///
/// Shortest constructor in the run: `0x801628C0(0x540)`, the base actor
/// constructor `0x80094E80`, the class vtable `0x80B3AC00` at `+0x60` and the
/// render-list holder `+0x524` (`0x80069020`). The rest of the class lives in
/// the unexported code that follows this constructor, so no name is printed
/// and none is invented.
///
/// # Original
/// - Ghidra: `FUN_80a25f30` at `0x80A25F30` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25f30_FUN_80a25f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocator takes the size.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x540` bytes, writes one vtable and initialises one holder.
///
/// # Safety
/// The allocator and the holder constructor must be callable.
///
/// # Confidence
/// high - the size, the vtable and both calls are literal.
pub unsafe fn fn_80a25f30() -> usize {
    let actor = call1(FN_801628C0, 0x540) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W76_VT_540_ACTOR));
        call1(FN_80069020, (actor + 0x524) as u32);
    }
    actor
}
