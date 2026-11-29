//! `daMiniGameBalloon_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the mirror sub-object and raises one of two state events.
///
/// Steps the virtual `+0x1C` on the `+0x580` sub-object, then reads the global
/// manager state at `0x8082ED60`: when its `+0xE0` flag is set, the actor's
/// `+0xD4` virtual is dispatched with descriptor `0x8082EB30`.
///
/// # Original
/// - Ghidra: `FUN_806F68F0` at `0x806F68F0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f68f0_FUN_806f68f0.c`
///
/// # Arguments
/// * `actor` - actor with the `+0x580` mirror sub-object and vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, one possible state dispatch.
///
/// # Safety
/// `+0x580` and the vtable at `+0x60` must be live.
///
/// # Confidence
/// medium - both calls and the flag test are literal; `0x8082ED60 + 0xE0` is
/// `// inferred:` to be the same mini-game flag that [`fn_806f9250`] sets and
/// [`fn_806f9410`] clears, because the two bodies use the identical offset.
pub unsafe fn fn_806f68f0(actor: usize) {
    vmethod0(actor + 0x580, 0x1C);
    let manager = platform::read_u32(crate::platform::rel(0x8082_ED60)) as usize;
    if manager != 0 && platform::read_u8(manager + 0xE0) != 0 {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_EB30));
    }
}

/// Mirror counterpart of [`fn_806f68f0`] for the cleared flag.
///
/// # Original
/// - Ghidra: `FUN_806F6990` at `0x806F6990` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6990_FUN_806f6990.c`
///
/// # Arguments
/// * `actor` - actor with the `+0x580` mirror sub-object and vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, and the `+0xD4` dispatch with `0x8082EB70` when the
/// `0x8082ED60 + 0xE0` flag is clear.
///
/// # Safety
/// `+0x580` and the vtable at `+0x60` must be live.
///
/// # Confidence
/// medium - identical to [`fn_806f68f0`] except for the inverted flag test and
/// the event address.
pub unsafe fn fn_806f6990(actor: usize) {
    vmethod0(actor + 0x580, 0x1C);
    let manager = platform::read_u32(crate::platform::rel(0x8082_ED60)) as usize;
    if manager != 0 && platform::read_u8(manager + 0xE0) == 0 {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_EB70));
    }
}
