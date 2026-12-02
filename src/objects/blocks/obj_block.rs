//! `daEnObjBlock_c`: 6 functions.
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
        crate::platform::in_frame(crate::platform::rel(0x80AD_4000u32), || fn_80ad4000(this));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80AD_3D50u32), || fn_80ad3d50(this));
    }
    call1(W133_FN_80021780, this as u32);
}


/// Deleting-destructor forwarder of the `0x4C30` container at `0x80AD4DC0`.
///
/// # Original
/// - Ghidra: `FUN_80ad4dc0` at `0x80AD4DC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4dc0_FUN_80ad4dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and may call the heap release `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard, the base-destructor call and the flag test are literal.
pub unsafe fn fn_80ad4dc0(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN65_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN65_FN_802B9280, this as u32);
        }
    }
    this
}

/// Argument-swapping forwarder at `0x80AD4EE0`.
///
/// # Original
/// - Ghidra: `FUN_80ad4ee0` at `0x80AD4EE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4ee0_FUN_80ad4ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn fn_80ad4ee0(first: u32, second: u32) {
    interface_call(first as usize, second, 0x18);
}

/// Second argument-swapping forwarder at `0x80AD4F10`.
///
/// # Original
/// - Ghidra: `FUN_80ad4f10` at `0x80AD4F10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad4f10_FUN_80ad4f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - identical literal reshuffle; target role unknown.
pub unsafe fn fn_80ad4f10(first: u32, second: u32) {
    interface_call(first as usize, second, 0x24);
}
