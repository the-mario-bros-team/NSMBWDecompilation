//! `daWmCastle_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `cobCastle` object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8075ede0` at `0x8075ede0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ede0_FUN_8075ede0.c`
///
/// # Arguments
/// * `actor` - writable storage for the whole object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, stores `-1` at `+0x184`, installs
/// vtable `0x80814CA8` at `+0x60`, opens the render block at `+0x18C`, clears
/// the container word `+0x1A8`, resets the model `+0x1AC` with `0x8016A2F0`,
/// builds four 0x38-byte `cobCastleOpen` door slots at `+0x1B8` with
/// `0x802DC9A0` (callbacks `0x806F0060`/`0x8064B270`) and clears `+0x2B4`.
///
/// # Safety
/// `actor` must point to writable storage for the whole class and the render
/// globals must be initialised.
///
/// # Confidence
/// high - the vtable, the slot stride, the element count and every store are
/// literal; the two callbacks are recorded by address only.
pub unsafe fn fn_8075ede0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4CA8));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1AC);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        4
    );
    platform::write_u32(actor + 0x2B4, 0);
    actor
}
