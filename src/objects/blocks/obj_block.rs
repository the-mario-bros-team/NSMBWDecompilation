//! `daEnObjBlock_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// --- 136c.2 `0x80AD47E0` carrier acquire and switch --------------------------

/// Acquires the `0x1E9` carrier record and enters the carrier state.
///
/// [`W154_FN_80037060`] scans the `0x1E9` registry for the record whose
/// `(word >> 4) & 0xF` matches `+0x71C`, writes `+0x6BC` and the three
/// `+0x700..+0x708` offsets, and answers `1` on success. On success the actor
/// enters `0x80B76630`; on failure nothing changes.
///
/// # Original
/// - Ghidra: `FUN_80ad47e0` at `0x80AD47E0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad47e0_FUN_80ad47e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier actor; `+0x71C` the record selector and
///   `+0x6F4..+0x6FC` the reference position the helper subtracts.
///
/// # Side effects
/// May write `+0x6BC`, `+0x700..+0x708` and dispatch one BSS state object.
///
/// # Safety
/// The `0x1E9` registry must be initialised.
///
/// # Confidence
/// medium - the guard and the state word are literal; `0x80037060` has no
/// export row, so its `0x1E9` scan is decoded from the `main.dol` image and the
/// role of the matched record is inferred from the caller family.
pub unsafe fn fn_80ad47e0(this: usize) {
    if call1(W154_FN_80037060, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B76630));
    }
}

// --- 136c.3 `0x80AD4850` carrier acquire, `0x1C0` variant --------------------

/// Acquires the `0x1C0` carrier record and enters the carrier state.
///
/// The same shape as [`fn_80ad47e0`], but the scan helper is
/// [`W154_FN_80037110`]: it matches `word >> 24` against `+0x71C`, writes
/// `+0x6BC`, `+0x70C` and `+0x720`, and answers `1` on success.
///
/// # Original
/// - Ghidra: `FUN_80ad4850` at `0x80AD4850` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4850_FUN_80ad4850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier actor; `+0x71C` the record selector.
///
/// # Side effects
/// May write `+0x6BC`, `+0x70C`, `+0x720` and dispatch one BSS state object.
///
/// # Safety
/// The `0x1C0` registry must be initialised.
///
/// # Confidence
/// medium - the guard and the state word are literal; `0x80037110` is decoded
/// from the `main.dol` image and the record role is inferred from the caller.
pub unsafe fn fn_80ad4850(this: usize) {
    if call1(W154_FN_80037110, this as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B76630));
    }
}

// --- 136c.4 `0x80AD48C0` carrier mode dispatch -------------------------------

/// Runs one of the two carrier steps selected by `+0x84C`.
///
/// Mode `4` runs [`fn_80ad4000`] (the `+0x664/+0x662` kill gate); every other
/// value runs [`fn_80ad3d50`] (the bubble step). `0x80021780` validates the
/// actor afterwards.
///
/// # Original
/// - Ghidra: `FUN_80ad48c0` at `0x80AD48C0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad48c0_FUN_80ad48c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the carrier actor; `+0x84C` the mode word.
///
/// # Side effects
/// Whichever step runs plus the post-step validator.
///
/// # Safety
/// The actor must be fully constructed; both callees are already translated.
///
/// # Confidence
/// high - the `== 4` select, both call targets and the shared tail are literal.
pub unsafe fn fn_80ad48c0(this: usize) {
    if platform::read_u32(this + 0x84C) == 4 {
        fn_80ad4000(this);
    } else {
        fn_80ad3d50(this);
    }
    call1(W133_FN_80021780, this as u32);
}
