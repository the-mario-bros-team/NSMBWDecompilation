//! `daWmDokan_c`: a pipe on the world map, 1 function.
//!
//! Start at [`da_wm_dokan_ctor`] (the constructor). The fields are typed by the
//! [`DaWmDokan`] view of guest memory (`layouts/worldmap/daWmDokan_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use super::engine::*;
use crate::game::layouts::{DaWmDokan};

/// `daWmDokan_c`'s vtable.
const VTABLE: u32 = 0x8081_53A8;


/// Constructs the minimal variant of the course actor.
///
/// # Original
/// - Ghidra: `FUN_807623D0` at `0x807623D0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807623d0_FUN_807623d0.c`
///
/// # Arguments
/// - `actor`: storage for the object; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x808153A8` at `+0x60`, sets the
/// class id `+0x184` to `-1`, initialises the holder `+0x188` and the part
/// `+0x1A4`.
///
/// # Safety
/// `actor` must point to at least `0x1A8` writable bytes.
///
/// # Confidence
/// high - four calls/stores, all literal.
pub unsafe fn da_wm_dokan_ctor(actor: usize) -> usize {
    let dokan = DaWmDokan::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    dokan.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmDokan::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, dokan.heap_allocator_addr());
    abi_call1!(SMDL_CT, dokan.model_addr());
    actor
}
