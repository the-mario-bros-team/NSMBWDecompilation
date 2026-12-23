//! `daWakiLift_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use crate::game::layouts::{DBase};

/// Class vtable installed at +0x60 by da_waki_lift_c_class_init.
const CLASS_VT: usize = 0x807F_C9E0;

/// Allocates and constructs the `0x3A8`-byte actor with vtable `0x807FC9E0`.
///
/// Requests `0x3A8` bytes from `0x801628C0`; on success runs the base actor
/// constructor `0x80064110` and stores the derived vtable at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_806e1780` at `0x806E1780` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e1780_FUN_806e1780.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory; calls `0x80064110`; writes `+0x60`.
///
/// # Safety
/// The allocator `0x801628C0` and the base constructor must be initialised.
///
/// # Confidence
/// high - `li r3,0x3A8`, the `mr r31,r3`/`beq` guard, the argument-less
/// `bl 0x80064110` (the actor is the incoming `r3`, as in [`da_yoshi_fire_c_class_init`]) and
/// `lis r3,0x8080; addi r3,r3,-13856` = `0x807FC9E0` are literal.
pub unsafe fn da_waki_lift_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3A8) as usize;
    let fbase = DBase::at(actor as usize);
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110; the new
        // object is still in r3 and the sibling constructors pass it.
        abi_call1!(0x8006_4110, actor);
        fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
    }
    actor
}
