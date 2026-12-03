//! `daEnCannonBullet_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Normaliser of the `obj_door_shiroboss` state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a31800` at `0x80A31800` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31800_FUN_80a31800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value runs the second callback.
///
/// # Returns
/// The same `descriptor`, as a word.
///
/// # Side effects
/// Resets the name fields through `0x8015F800` and may free through
/// `0x802B9280`.
///
/// # Safety
/// `descriptor` must be writable when non-zero.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal; the
/// body is the same skeleton as [`fn_80a35b10`].
pub unsafe fn fn_80a31800(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Deleting-destructor forwarder; the first of this block's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80a31920` at `0x80A31920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31920_FUN_80a31920.c`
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
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a31920(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80a31920`].
///
/// # Original
/// - Ghidra: `FUN_80a31950` at `0x80A31950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31950_FUN_80a31950.c`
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
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// medium - byte-identical to [`fn_80a31920`]; the hidden operand is not
/// modelled.
pub unsafe fn fn_80a31950(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
