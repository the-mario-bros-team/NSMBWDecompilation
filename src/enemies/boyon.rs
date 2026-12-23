//! `daEnBoyon_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;

/// Vtable of daEnBoyon_c, stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B3_BD70;


/// Allocates and constructs one `daEnBounceBall_c` actor (size `0x528`).
///
/// The constructor is deliberately minimal: allocate, run the base actor
/// constructor, and install class vtable `0x80B3BD70` at `+0x060`.
///
/// # Original
/// - Ghidra: `FUN_80a2d2d0` at `0x80A2D2D0` (76 bytes)
/// - Extent: `0x80A2D2D0..0x80A2D31C` (76 bytes), closing `blr` at `0x80A2D318`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d2d0_FUN_80a2d2d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and vtable are explicit; the class label comes from
/// the adjacent `daEnBounceBall_c` state table.
pub unsafe fn alloc_bounce_ball_actor() -> usize {
    let base = call1(F_BASE_NW, 0x528) as usize;
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
    }
    base
}
