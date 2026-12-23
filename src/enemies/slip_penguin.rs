//! `daEnSlipPenguin_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;

/// Module data at `0x80B6_59A0`.
const VTABLE_80B659A0: usize = 0x80B6_59A0;


/// Allocates and constructs the `0x528`-byte actor whose vtable is `0x80B659A0`.
///
/// # Original
/// - Ghidra: `FUN_80aff670` at `0x80AFF670` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aff670_FUN_80aff670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Runs the base constructor on the fresh object and stores the class vtable at
/// `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be usable.
///
/// # Confidence
/// high - the `0x528` size, the `0x80094E80` receiver and the vtable word are
/// literal.
pub unsafe fn da_en_slip_penguin_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x528) as usize;
    if actor != 0 {
        let _ = call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B659A0) as u32);
    }
    actor
}
