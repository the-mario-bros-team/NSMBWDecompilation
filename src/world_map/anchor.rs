//! `daWmAnchor_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `da2DPlayer_c` actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, stores `-1` at `+0x184`,
/// installs vtable `0x80814310`, initialises the model instance at `+0x188`,
/// clears `+0x1A4`, builds the animation object at `+0x1A8`, and creates the
/// animation slot at `+0x1B4` with callbacks `0x806F0060`/`0x8064B270`.
///
/// # Original
/// `FUN_8075A6C0`, `0x8075A6C0`, 124 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a6c0_FUN_8075a6c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable `da2DPlayer_c` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x8016A2F0`, `0x802DC9A0` and writes the
/// fields listed above.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - the vtable and all offsets are explicit; the base-constructor `this`
/// at `0x800F5FD0` is reconstructed from the call shape shared by all 52 call
/// sites in the export.
pub unsafe fn fn_8075a6c0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is a shared actor base constructor; all 52 call
    // sites in the export lose its `this`, so the actor is passed explicitly.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4310));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}
