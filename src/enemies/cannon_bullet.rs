//! `daEnCannonBullet_c`: 4 functions.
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


/// Binds the `houdai_ball` model and clip to the actor's holder chain.
///
/// # Original
/// - Ghidra: `FUN_80a313c0` at `0x80A313C0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a313c0_FUN_80a313c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model holder `+0x524`, resource `+0x540`, animation
///   holder `+0x544`.
///
/// # Side effects
/// Resets the model holder, loads `g3d/houdai_ball.brres` under the name
/// `houdai_ball`, installs the model, binds its `0x20`-byte record and
/// finishes both holder setups.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - every string, size and call argument is literal; the class that owns
/// the binder is not printed, so it is named by its model only.
pub unsafe fn fn_80a313c0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(EN87_STR_80B3CB3C) as u32,
        crate::platform::rel(EN87_STR_80B3CB24) as u32,
    );
    platform::write_u32(this + 0x540, resource);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(EN87_STR_80B3CB3C) as u32);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x544) as u32);
    call1(FN_800690E0, (this + 0x524) as u32);
}
