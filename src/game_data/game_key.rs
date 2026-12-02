//! `dGameKey_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B58E0
// ---------------------------------------------------------------------------

/// Allocates a `0x14`-byte state list while the allocator is locked.
///
/// The surrounding lock/unlock is the same `0x802B9170` helper the wave-71
/// masked allocator uses; the constructor is only called when the allocation
/// succeeded, and the previous lock state is restored at the end.
///
/// # Original
/// - Ghidra: `FUN_800b58e0` at `0x800B58E0` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b58e0_FUN_800b58e0.c`
/// - observed: `uVar1 = thunk_FUN_802b9170();`, `iVar2 = FUN_802b9210(0x14);`,
///   `if (iVar2 != 0) { FUN_800b5930(); }`, `thunk_FUN_802b9170(uVar1);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the list publishes itself at [`W75_G_ACTOR_LIST`].
///
/// # Side effects
/// Locks the allocator, allocates `0x14` bytes, builds four children and
/// publishes the object.
///
/// # Safety
/// The allocator must be initialised.
///
/// # Confidence
/// medium - the calls are literal, but the first `0x802B9170` argument and the
/// dropped `0x800B5930` argument are recovered from the single-translation
/// pattern (lock with 0, unlock with the saved state, constructor on `r3`).
pub unsafe fn fn_800b58e0(heap: u32) {
    // observed: `bl 0x8016E4F0` (a `b 0x802B9170` thunk) with `r3` (the heap)
    // passed straight through.
    let saved = platform::call1(0x802B_9170, heap);
    let object = platform::call1(W71_ALLOC_SMALL, 0x14);
    if object != 0 {
        // inferred: the export prints `FUN_800b5930()` without its receiver.
        crate::platform::in_frame(0x800B_5930, || fn_800b5930(object as usize));
    }
    platform::call1(0x802B_9170, saved);
}

// ---------------------------------------------------------------------------
// 0x800B5930
// ---------------------------------------------------------------------------

/// Builds the four-slot state list and publishes it globally.
///
/// The object starts with a vtable word, then holds four pointers at
/// `+0x04..+0x10`. Each slot is a `0x94`-byte child built by
/// [`fn_800b5b00`]; a failed allocation leaves the slot null.
///
/// # Original
/// - Ghidra: `FUN_800b5930` at `0x800B5930` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5930_FUN_800b5930.c`
/// - observed: `*param_1 = &DAT_80315600;`, the four-iteration loop with
///   `FUN_802b9210(0x94)`, the `puVar4 = puVar4 + 1; *puVar4 = uVar2;` store
///   (so the children start at `+0x04`) and the final
///   `*(undefined4 **)(unaff_r13 + -0x5730) = param_1;`.
///
/// # Arguments
/// - `this`: `0x14`-byte list object being constructed.
///
/// # Returns
/// `this`, so callers can keep the constructor chain.
///
/// # Side effects
/// Allocates four `0x94`-byte children and stores `this` in
/// [`W75_G_ACTOR_LIST`].
///
/// # Safety
/// `this` must provide `0x14` writable bytes and the heap must be live.
///
/// # Confidence
/// high - the vtable, stride, allocation size and publication are literal.
pub unsafe fn fn_800b5930(this: usize) -> usize {
    write_u32(this, 0x8031_5600);
    let mut index = 0u32;
    let mut slot = this;
    loop {
        let child = platform::call1(W71_ALLOC_SMALL, 0x94);
        let mut value = 0u32;
        if child != 0 {
            value = crate::platform::in_frame(0x800B_5B00, || fn_800b5b00(child as usize, index)) as u32;
        }
        index += 1;
        slot += 4;
        write_u32(slot, value);
        if index >= 4 {
            break;
        }
    }
    write_u32(W75_G_ACTOR_LIST, this as u32);
    this
}

// ---------------------------------------------------------------------------
// 0x800B5AB0
// ---------------------------------------------------------------------------

/// Releases the four children of a state list.
///
/// The child slots are re-read from `+0x04..+0x10`; every one is handed to
/// `0x800B5C60` whether or not it is null (that function's own guard decides).
///
/// # Original
/// - Ghidra: `FUN_800b5ab0` at `0x800B5AB0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5ab0_FUN_800b5ab0.c`
/// - observed: `FUN_800b5c60(*(undefined4 *)(param_1 + 4));`, `param_1 =
///   param_1 + 4;` and the four-iteration `do` loop returning 0.
///
/// # Arguments
/// - `this`: state list built by [`fn_800b5930`].
///
/// # Returns
/// `0` - the export's literal return value.
///
/// # Side effects
/// Hands four children to `0x800B5C60`.
///
/// # Safety
/// `this+0x04..+0x10` must be readable; the children may be null.
///
/// # Confidence
/// high - the stride, count and call are literal.
pub unsafe fn fn_800b5ab0(this: usize) -> u32 {
    let mut slot = this;
    let mut index = 0;
    while index < 4 {
        platform::call1(0x800B_5C60, read_u32(slot + 4));
        index += 1;
        slot += 4;
    }
    0
}
