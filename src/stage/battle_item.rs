//! `daBattleItem_c`: 5 functions.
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
    crate::platform::in_frame(crate::platform::rel(0x8064_CF50u32), || fn_8064cf50(this, 0));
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
    crate::platform::in_frame(crate::platform::rel(0x8064_CF50u32), || fn_8064cf50(this, 1));
}


/// Destroys a resource owner, then releases it when the count is positive.
///
/// Same 22-instruction shape as [`fn_80649fd0`]; the shipped image carries one
/// copy per owning class.
///
/// # Original
/// - Ghidra: `FUN_8064d460` at `0x8064D460` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d460_FUN_8064d460.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800` and `0x802B9280`.
///
/// # Confidence
/// high - the two callees and both guards are literal.
pub unsafe fn fn_8064d460(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064d580` at `0x8064D580` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d580_FUN_8064d580.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8064d580(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064d5b0` at `0x8064D5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d5b0_FUN_8064d5b0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064d5b0` at `0x8064D5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064d5b0_FUN_8064d5b0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_8064d5b0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
