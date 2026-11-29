//! `daBattleItem_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs one frame of the treasure-box actor and refreshes its two effects.
///
/// Calls the two generic actor steps `0x8006CDE0`/`0x8006CD40`, switches to the
/// state record `0x80828150` while the timer `+0xEC` is still at or below
/// `0.0`, advances the `+0x3F0` sub-object through its `+0x1C` slot, and
/// re-emits the two `treasurebox` effects through [`fn_8064cf50`].
///
/// # Original
/// - Ghidra: `FUN_8064d0a0` at `0x8064D0A0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d0a0_FUN_8064d0a0.c`
///
/// # Arguments
/// * `this` - the treasure-box actor; timer `+0xEC`, interface `+0x394`,
///   sub-object `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two actor steps, the state record dispatch, the sub-object advance and the
/// two effects re-emitted by [`fn_8064cf50`].
///
/// # Safety
/// `+0x394` and `+0x3F0` must expose live vtables with slots `+0x18`/`+0x1C`,
/// and the effect holders used by [`fn_8064cf50`] must be live.
///
/// # Confidence
/// high - the two generic calls, the `<= 0.0` test against `0x807C8630` and the
/// two vtable slots are literal.
pub unsafe fn fn_8064d0a0(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);

    // observed: `0x807C8630` is 0.0f.
    if platform::read_f32(this + 0xEC) <= platform::read_f32(crate::platform::rel(0x807C_8630)) {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_8150));
    }
    vmethod0(this + 0x3F0, 0x1C);
    fn_8064cf50(this, 0);
}

/// Tears down one attachment slot and advances the treasure-box state.
///
/// # Original
/// - Ghidra: `FUN_8064d150` at `0x8064D150` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d150_FUN_8064d150.c`
///
/// # Arguments
/// * `this` - treasure-box owner with the `+0x3F0` attachment.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x1C` of `this + 0x3F0`, then `fn_8064cf50(this, 1)`.
///
/// # Safety
/// The `+0x3F0` sub-object must be live.
///
/// # Confidence
/// high - both calls and the slot are literal.
pub unsafe fn fn_8064d150(this: usize) {
    vmethod0(this + 0x3F0, 0x1C);
    fn_8064cf50(this, 1);
}
