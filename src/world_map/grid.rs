//! `daWmGrid_c`: the grid actor of the world map, 1 function.
//!
//! Start at [`da_wm_grid_ctor`] (the constructor). The fields are typed by the
//! [`DaWmGrid`] view of guest memory (`layouts/worldmap/daWmGrid_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DaWmGrid};


/// In-place constructor: base class, class vtable, then two interface blocks.
///
/// # Original
/// - Ghidra: `FUN_80764350` at `0x80764350` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764350_FUN_80764350.c`
///
/// # Arguments
/// * `this` - storage to construct, at least `0x154` bytes plus its tail.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls the base constructor `0x800F_2710(this)`, stores the class vtable
/// `0x8081_58C0` at `+0x60`, then constructs `0x8006_9020(this + 0x138)` and
/// `0x8016_A2F0(this + 0x154)`.
///
/// # Safety
/// `this` must point at zeroed, aligned storage of the full object size.
///
/// # Confidence
/// high - every store and call is literal; the base constructor is called with
/// `r3 = this` straight from the entry register, and Ghidra's missing argument
/// on `0x80069020` is the same dropped-`r4` rendering documented for
/// [`da_wm_anchor_ctor`].
pub unsafe fn da_wm_grid_ctor(this: usize) -> usize {
    let grid = DaWmGrid::at(this);
    abi_call1!(D_WM_ACTOR_CT, this);
    platform::write_u32(this + DaWmGrid::OFFSET_VPTR, crate::platform::rel(0x8081_58C0));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x138);
    abi_call1!(SMDL_CT, this + 0x154);
    this
}
