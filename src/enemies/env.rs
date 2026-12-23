//! `daEnEnv_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnEnv};

/// Vtable of daEnEnv_c, stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B4_5E88;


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
pub unsafe fn da_en_env_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x548) as usize;
    let env = DaEnEnv::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, env.unk_524_addr());
    }
    actor
}
