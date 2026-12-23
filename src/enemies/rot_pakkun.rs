//! `daEnRotPakkun_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnRotPakkun};

/// Class vtable stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B6_3CD8;


/// Allocates and constructs the adjacent `0x588`-byte actor.
///
/// Installs class vtable `0x80B63CD8`, resets the model holder at `+0x524`,
/// clears the resource word at `+0x540` and initialises the holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80af6310` at `0x80AF6310` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af6310_FUN_80af6310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x588` bytes and runs the base constructor plus two sub-object
/// initialisers.
///
/// # Safety
/// The allocator and each initialiser must be callable.
///
/// # Confidence
/// high - allocation size, vtable and all four stores are literal.
pub unsafe fn da_en_rot_pakkun_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x588) as usize;
    let pakkun = DaEnRotPakkun::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, pakkun.model_block_addr());
        pakkun.set_model(0);
        call1(MDL_CT, pakkun.model_holder_addr());
    }
    base
}


/// Empty hook left in the `daEnRotBlock_c` state machine.
///
/// # Original
/// - Ghidra: `FUN_80af63d0` at `0x80AF63D0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af63d0_FUN_80af63d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the body is literally empty.
pub unsafe fn noop_80af63d0() {}
