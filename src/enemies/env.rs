//! `daEnEnv_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x548`-byte actor of the seventh shell.
///
/// `0x801628C0(0x548)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B45E88` at `+0x60` and the model holder at `+0x524`
/// (`0x80069020`). No model archive is opened here, so the class name is not
/// recoverable from this run.
///
/// # Original
/// - Ghidra: `FUN_80a558a0` at `0x80A558A0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a558a0_FUN_80a558a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x548` bytes, runs the base constructor, installs one vtable and
/// initialises one model holder.
///
/// # Safety
/// The allocator, base constructor and holder constructor must be callable;
/// the result is heap memory owned by the actor list.
///
/// # Confidence
/// medium - the size, vtable and offsets are literal; the base constructor's
/// receiver is only implicit in `r3`.
pub unsafe fn fn_80a558a0() -> usize {
    let actor = call1(FN_801628C0, 0x548) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W106_VT_80B45E88));
        call1(FN_80069020, (actor + 0x524) as u32);
    }
    actor
}
