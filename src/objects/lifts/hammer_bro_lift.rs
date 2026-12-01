//! `daEnLiftHammerBros_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `jump_st` clip to the actor's second holder and resets its scale.
///
/// # Original
/// - Ghidra: `FUN_80ab9030` at `0x80AB9030` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9030_FUN_80ab9030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with model holder `+0x540`, clip holder `+0x544` and the
///   second holder at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Attaches the `jump_st` clip, applies the blend and rate constants
/// (`0x80B2FEE0` = `0.0`, `0x80B2FF08` = `1.0`) and writes `+0xE8..+0xF0`.
///
/// # Safety
/// Both holders and the animation bank must be initialised.
///
/// # Confidence
/// high - the clip name at `0x80B56468`, the two constants and every store are
/// literal.
pub unsafe fn fn_80ab9030(actor: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B5_6468)); // "jump_st"
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_FEE0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(FN_801680E0, read_f32(crate::platform::rel(0x80B2_FF08)) as f64, (actor + 0x584) as u32);

    let value = read_f32(crate::platform::rel(0x80B2_FEE0));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(value);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(value);
}


/// Normaliser of the `0x548`-byte `lift_trampoline` actor block.
///
/// Runs the engine name callback `0x8015F800` on the descriptor and, for a
/// positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80ab98b0` at `0x80AB98B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab98b0_FUN_80ab98b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn fn_80ab98b0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80ab99d0` at `0x80AB99D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab99d0_FUN_80ab99d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80ab99d0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second, byte-identical copy of [`fn_80ab99d0`].
///
/// # Original
/// - Ghidra: `FUN_80ab9a00` at `0x80AB9A00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9a00_FUN_80ab9a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80ab99d0`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn fn_80ab9a00(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}
