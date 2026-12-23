//! `daShipWindow_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState};
use crate::game::bases::*;


/// Constructs a `daShipGear_c` actor.
///
/// Allocates `0x3D0` bytes with `0x801628C0`, runs the shared base constructor
/// `0x80066FC0`, and installs vtable `0x8080DA60` at `+0x60`.
///
/// # Original
/// `FUN_807352C0`, `0x807352C0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/807352c0_FUN_807352c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls `0x80066FC0`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the size, base constructor and vtable are explicit; the class name
/// comes from the adjacent `daShipGear_c::StateID_Move` registration string.
pub unsafe fn da_ship_window_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x3D0) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8080_DA60));
    }
    actor
}
