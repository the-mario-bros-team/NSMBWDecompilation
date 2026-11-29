//! `daWmKinokoBase_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the shared base of the sibling actor.
///
/// # Original
/// - Ghidra: `FUN_8076b3f0` at `0x8076B3F0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b3f0_FUN_8076b3f0.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, installs the base vtable `0x80816538`, initialises the
/// manager at `+0x188`, the animation object at `+0x1A8`, the `0x38`-stride
/// array at `+0x1E8` with two elements, and the `+0x264` sub-object, then
/// installs the interface vtable `0x807FEF40` at `+0x258`.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, constructor call and store is literal.
pub unsafe fn fn_8076b3f0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_6538));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    platform::write_u32(actor + 0x25C, 0);
    platform::write_u32(actor + 0x258, 0x8032_95D8);
    platform::write_u32(actor + 0x260, 0);
    abi_call1!(0x8016_A5E0, actor + 0x264);
    platform::write_u32(actor + 0x280, 0);
    platform::write_u32(actor + 0x258, crate::platform::rel(0x807F_EF40));
    actor
}
