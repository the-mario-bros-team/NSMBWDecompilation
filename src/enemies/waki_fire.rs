//! `daWakiFire_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Drives the timer of the rectangle-gated spawner.
///
/// When the player mask at `+0x3D4` is non-zero and a masked player has left
/// the rectangle, the timer is reset to `0x1E` and the frame ends. Otherwise
/// the timer is decremented; when it reaches zero the spawn at
/// `0x80747B30` runs and its non-zero result rearms the timer.
///
/// # Original
/// - Ghidra: `FUN_80747c30` at `0x80747C30` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747c30_FUN_80747c30.c`
///
/// # Arguments
/// * `actor` - the owning object; mask `+0x3D4`, timer `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x80747AE0`, `0x80747AF0` and the spawn at `0x80747B30`.
///
/// # Safety
/// `actor` must be live and its rectangle populated.
///
/// # Confidence
/// medium - the guard, the decrement and both helpers are literal; the callee
/// `0x80747B30` is left untranslated (its export is a mangled paired-single
/// block), so only its consumed `r3` result is modelled here.
pub unsafe fn fn_80747c30(actor: usize) {
    if platform::read_i32(actor + 0x3D4) > 0 && fn_807479e0(actor) == 0 {
        fn_80747ae0(actor);
        return;
    }

    let timer = platform::read_i32(actor + 0x3D0) - 1;
    platform::write_i32(actor + 0x3D0, timer);
    if timer < 1 {
        // unknown: 0x80747B30 builds the effect position and spawns type
        // 0x11A; see the coverage doc for why it has no body.
        if abi_call1!(crate::platform::rel(0x8074_7B30), actor) != 0 {
            fn_80747af0(actor);
        }
    }
}
