//! `daEnBlockAngle_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Resolves and captures the follow target, then enters the "left ground"
/// state.
///
/// # Original
/// - Ghidra: `FUN_80a1edf0` at `0x80A1EDF0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1edf0_FUN_80a1edf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower actor.
///
/// # Side effects
/// When [`fn_80a1e7e0`] finds a target, writes the capture through
/// [`fn_80a1e880`], runs the untranslated `0x80A1E990` placement step and
/// dispatches the `+0xD4` class slot with `0x80B6F718`.
///
/// # Safety
/// The found target and the actor's class vtable must be live.
///
/// # Confidence
/// medium - the gate, the call order and the state token are literal; the
/// argument of the zero-argument `0x80A1E990` call is the still-live `r3`.
pub unsafe fn fn_80a1edf0(this: usize) {
    let target = crate::platform::in_frame(crate::platform::rel(0x80A1_E7E0u32), || fn_80a1e7e0(this));
    if target == 0 {
        return;
    }
    crate::platform::in_frame(crate::platform::rel(0x80A1_E880u32), || fn_80a1e880(this, target as usize));
    // unknown: `0x80A1E990` (560 bytes) consumes a GQR3 quantiser and stays
    // untranslated; only its receiver is provable.
    call1(crate::platform::rel(W133_FN_80A1E990), this as u32);
    w130_state_call(this, crate::platform::rel(W133_TOKEN_80B6F718));
}

/// Runs the frame handler only while the captured angle is still one of the
/// four cardinal directions.
///
/// # Original
/// - Ghidra: `FUN_80a1ee80` at `0x80A1EE80` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ee80_FUN_80a1ee80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower; `+0x71C` the captured target word, `+0x714` the
///   tracked flag, `+0x710`/`+0x712` the captured and current angles.
///
/// # Side effects
/// Calls [`fn_80a1e2a0`] when there is no target, when the tracked flag is
/// clear, or when the captured and current angles agree and are cardinal; the
/// function returns before the final validator when the angles disagree.
///
/// # Safety
/// The actor's state holder must be live (the callee dereferences it).
///
/// # Confidence
/// high - the three-arm gate, the four cardinal values (`0`, `0x4000`,
/// `0xC000`, `0x8000`) and the early return are literal.
pub unsafe fn fn_80a1ee80(this: usize) {
    if platform::read_u32(this + 0x71C) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || fn_80a1e2a0(this));
    } else if platform::read_u8(this + 0x714) == 1 {
        let captured = platform::read_u16(this + 0x712);
        if platform::read_u16(this + 0x710) != captured {
            return;
        }
        if captured == 0 || captured == 0x4000 || captured == 0xC000 || captured == 0x8000 {
            crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || fn_80a1e2a0(this));
        }
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || fn_80a1e2a0(this));
    }
    call1(W133_FN_80021780, this as u32);
}

/// Unconditional wrapper that runs the frame handler and the post-step
/// validator.
///
/// # Original
/// - Ghidra: `FUN_80a1ef30` at `0x80A1EF30` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ef30_FUN_80a1ef30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor, forwarded unchanged as `r3` to both calls.
///
/// # Side effects
/// Everything [`fn_80a1e2a0`] and `0x80021780` do.
///
/// # Safety
/// The same requirements as [`fn_80a1e2a0`].
///
/// # Confidence
/// high - the two calls and the unchanged `r3` are literal.
pub unsafe fn fn_80a1ef30(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || fn_80a1e2a0(this));
    call1(W133_FN_80021780, this as u32);
}


/// Releases a resource object and, when the count is positive, frees its
/// buffer.
///
/// # Original
/// - Ghidra: `FUN_80a1f390` at `0x80A1F390` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f390_FUN_80a1f390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object pointer; a null pointer skips both calls.
/// - `count`: when positive, the buffer is freed through `0x802B9280`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` always runs when the pointer is non-null; the free
/// only runs when `count > 0` (the comma in the export makes the release
/// unconditional).
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - the null gate, the comma-separated release and the count test are
/// literal.
pub unsafe fn fn_80a1f390(this: u32, count: i32) -> u32 {
    if this != 0 {
        call2(W133_FN_8015F800, this, 0);
        if count > 0 {
            call1(W133_FN_802B9280, this);
        }
    }
    this
}

// --- 133b.8 `0x80A1F4B0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a1f4b0` at `0x80A1F4B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f4b0_FUN_80a1f4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a1f4b0(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x18);
}

// --- 133b.9 `0x80A1F4E0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a1f4e0` at `0x80A1F4E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f4e0_FUN_80a1f4e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a1f4e0(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x24);
}
