//! `daEnRailPolyIce_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// --- 136c.8 `0x80AED170` sized free helper of the `0x80AE0000` bucket --------

/// Releases one allocation when both the pointer and the count are live.
///
/// Unlike [`free_when_flagged_80aba5b0`] this variant has no separate first call: a non-null
/// `state` with a positive `mode` goes straight to `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80aed170` at `0x80AED170` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aed170_FUN_80aed170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: allocation to release; may be null.
/// - `mode`: positive values request the free.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// One allocator call.
///
/// # Safety
/// `state` must be null or a live heap block.
///
/// # Confidence
/// high - the two guards, the call and the returned register are literal.
pub unsafe fn free_when_flagged_80aed170(state: u32, mode: i32) -> u32 {
    if state != 0 && mode > 0 {
        let _ = call1(FN_802B9280, state);
    }
    state
}

/// Deleting destructor of the `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80aed1b0` at `0x80AED1B0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aed1b0_FUN_80aed1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor, possibly null.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F9F0(this+0x18, 0)` then, for a positive count, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live actor with a `+0x18` sub-object.
///
/// # Confidence
/// high - the `addic.` null test, the sign test and both calls are literal.
pub unsafe fn destroy_rail_poly_ice_sub_80aed1b0(this: usize, free_count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            let _ = call2(W137_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if free_count > 0 {
            let _ = call1(W137_FN_802B9280, this as u32);
        }
    }
    this
}

/// Deleting destructor of the `+0x18` sub-object, with one dead guard.
///
/// # Original
/// - Ghidra: `FUN_80aed210` at `0x80AED210` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aed210_FUN_80aed210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor, possibly null.
/// - `free_count`: signed; only a positive value frees the actor.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F9F0(this+0x18, 0)` then, for a positive count, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live actor with a `+0x18` sub-object.
///
/// # Confidence
/// high - the only difference from [`destroy_rail_poly_ice_sub_80aed1b0`] is the second `beq` at
/// `0x80AED234`, which re-tests the same `CR0` and is never taken.
pub unsafe fn destroy_rail_poly_ice_sub_80aed210(this: usize, free_count: i32) -> usize {
    if this != 0 {
        // observed: `0x80AED234` repeats the `0x80AED230` `beq` on the same
        // compare; the live path is identical to `destroy_rail_poly_ice_sub_80aed1b0`.
        if this + 0x18 != 0 {
            let _ = call2(W137_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if free_count > 0 {
            let _ = call1(W137_FN_802B9280, this as u32);
        }
    }
    this
}

// --- 136c.9 `0x80AEDA60` deleting-destructor forwarder, `+0x18` -------------

/// Forwards to the deleting destructor `0x802DCBFC` with the `+0x18` adjust.
///
/// The raw stream stages `r5 = param_1`, `r3 = param_2`, leaves `r4 = param_2`
/// and sets the hidden `r12 = param_1 + 0x18`. The hidden register cannot be
/// passed by this translation, exactly like the four wave-152 forwarders.
///
/// # Original
/// - Ghidra: `FUN_80aeda60` at `0x80AEDA60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeda60_FUN_80aeda60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x18` sub-object is being released.
/// - `param_2`: forwarded destructor argument, used as both memory words.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x18` must be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x18` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn call_interface_slot_18_80aeda60(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 136c.10 `0x80AEDA90` deleting-destructor forwarder, `+0x0C` ------------

/// Same forwarder as [`call_interface_slot_18_80aeda60`] with the `+0x0C` sub-object adjust.
///
/// # Original
/// - Ghidra: `FUN_80aeda90` at `0x80AEDA90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aeda90_FUN_80aeda90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x0C` sub-object is being released.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x0C` must be a valid sub-object.
///
/// # Confidence
/// medium - the visible call and the `+0x0C` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn call_interface_slot_c_80aeda90(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0xc);
}

/// Deleting destructor of the two-member `+0x694` actor.
///
/// # Original
/// - Ghidra: `FUN_80aedac0` at `0x80AEDAC0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aedac0_FUN_80aedac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524`/`+0x544`/`+0x584` are the model, record and
///   clip holders, `+0x694` is the embedded sub-object with the `+0x6B0` and
///   `+0x6EC` members.
/// - `flag`: the deleting flag; only `flag > 0` frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the two embedded members, the three holders, the base object, and
/// deletes the storage when `flag > 0`.
///
/// # Safety
/// A non-null `this` must be a live instance; the `addic.`/`beq` guards are
/// compile-time sub-object null tests that are never false at run time.
///
/// # Confidence
/// high - every guard and all seven calls are literal; the two consecutive
/// `beq` after the single `cmpi` are the two inlined `if (this)` copies and are
/// reproduced as the same test.
pub unsafe fn destroy_rail_poly_ice_actor_80aedac0(this: usize, flag: i32) -> usize {
    if this == 0 {
        return this;
    }

    // observed: two `beq` test the same `cr0` from one `cmpi r3,0`.
    if this != 0 {
        // observed: `addic. r31,r3,0x694` / `beq` - the inlined `if (&member)`.
        if (this as u32).wrapping_add(0x694) != 0 {
            if (this as u32).wrapping_add(0x6D4) != 0 && (this as u32).wrapping_add(0x6EC) != 0 {
                let _ = call2(W134_FN_8015F9F0, (this + 0x6EC) as u32, 0);
            }
            if (this as u32).wrapping_add(0x698) != 0 && (this as u32).wrapping_add(0x6B0) != 0 {
                let _ = call2(W134_FN_8015F9F0, (this + 0x6B0) as u32, 0);
            }
        }
        let _ = call2(W134_FN_8007F810, (this + 0x584) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80095130, this as u32, 0);
        if flag > 0 {
            let _ = call1(W134_FN_80162920, this as u32);
        }
    }
    this
}
