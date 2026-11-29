//! `daEnBlockAngle_c`: 3 functions.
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
    let target = fn_80a1e7e0(this);
    if target == 0 {
        return;
    }
    fn_80a1e880(this, target as usize);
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
        fn_80a1e2a0(this);
    } else if platform::read_u8(this + 0x714) == 1 {
        let captured = platform::read_u16(this + 0x712);
        if platform::read_u16(this + 0x710) != captured {
            return;
        }
        if captured == 0 || captured == 0x4000 || captured == 0xC000 || captured == 0x8000 {
            fn_80a1e2a0(this);
        }
    } else {
        fn_80a1e2a0(this);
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
    fn_80a1e2a0(this);
    call1(W133_FN_80021780, this as u32);
}
