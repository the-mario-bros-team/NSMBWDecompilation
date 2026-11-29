//! `daWmSurrender_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// `cobSurrender` prop (0x807A13B0..0x807A1B30)
//
// The actor is visible only as the resource strings `cobSurrender`,
// `cobSurrenderAppear` and `cobSurrenderFlap` plus the `flag02` effect at
// `0x8081C170`. It owns one BRRES (`g3d/model.brres`), one animation object at
// `+0x1A8` and two 0x38-byte clip slots at `+0x1E8`/`+0x220`.
// ---------------------------------------------------------------------------

/// Constructs the `cobSurrender` prop actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_807a13b0` at `0x807a13b0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a13b0_FUN_807a13b0.c`
///
/// # Arguments
/// * `actor` - writable actor storage; the C treats it as fully built after
///   this call.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, stores `-1` at `+0x184`,
/// installs vtable `0x8081C178`, initialises the resource block at `+0x188`,
/// clears `+0x1A4`, builds the animation object at `+0x1A8` and creates the
/// two-slot callback table at `+0x1E8`.
///
/// # Safety
/// `actor` must be aligned, writable, and large enough for the animation and
/// callback blocks (`+0x220` and beyond).
///
/// # Confidence
/// high - the vtable, every offset and the callback geometry are literal.
pub unsafe fn fn_807a13b0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; the export
    // loses its `this`, which the r3 calling convention supplies.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_C178));
    // unknown: 0x80069020 constructs the resource/accessor block at +0x188.
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A8);
    // unknown: 0x802DC9A0 builds a two-slot callback table (`0x38`-byte nodes)
    // from the animation-start and animation-update callbacks.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    actor
}
