//! `daEnCastleDoor_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocating constructor of the `0x5E0`-byte `obj_door_shiroboss` actor.
///
/// # Original
/// - Ghidra: `FUN_80a31980` at `0x80A31980` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31980_FUN_80a31980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size `0x5E0` is fixed.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Runs the base actor constructor, the three holder initialisers and installs
/// the `+0x584` and final class vtables.
///
/// # Safety
/// The allocator `0x801628C0` and the engine's construction path must be
/// usable.
///
/// # Confidence
/// high - the size, both vtable words and every initialiser are literal.
pub unsafe fn fn_80a31980() -> usize {
    let base = call1(FN_801628C0, 0x5E0) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, EN87_WORD_80303658 as u32);
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        call1(FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(EN87_VT_80B330E0) as u32);
        platform::write_u32(base + 0x5D0, 0);
        platform::write_u32(base + 0x60, crate::platform::rel(EN87_VT_80B3CE88) as u32);
    }
    base
}

/// Binds the `obj_door_shiroboss` clip to the door's animation holder.
///
/// # Original
/// - Ghidra: `FUN_80a31ae0` at `0x80A31AE0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31ae0_FUN_80a31ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model `+0x540`, animation holder `+0x544`, blend
///   holder `+0x584`.
///
/// # Side effects
/// Looks up `obj_door_shiroboss`, attaches it, then applies two `0.0` blends.
///
/// # Safety
/// `this` and its model must be valid.
///
/// # Confidence
/// high - the string, the lookup, the attach and both blend rates are literal.
pub unsafe fn fn_80a31ae0(this: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(EN87_STR_80B3CE74) as u32);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BEE4)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BEE4)) as f64,
        (this + 0x584) as u32,
    );
}

/// Switches the door clip to rate `1.0` and arms the `+0x5B8` phase byte.
///
/// # Original
/// - Ghidra: `FUN_80a31c40` at `0x80A31C40` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31c40_FUN_80a31c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; blend holder `+0x584`, phase byte `+0x5B8`.
///
/// # Side effects
/// One clip-rate call and one byte store.
///
/// # Safety
/// The `+0x584` holder must be initialised.
///
/// # Confidence
/// high - the rate word and the store are literal.
pub unsafe fn fn_80a31c40(this: usize) {
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BEEC)) as f64,
        (this + 0x584) as u32,
    );
    platform::write_u8(this + 0x5B8, 3);
}

/// Stops both layers of the door clip at rate `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a31c80` at `0x80A31C80` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31c80_FUN_80a31c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; blend holder `+0x584`.
///
/// # Side effects
/// Two blend calls with the `0.0` rate.
///
/// # Safety
/// The `+0x584` holder must be initialised.
///
/// # Confidence
/// high - both calls and the rate word are literal.
pub unsafe fn fn_80a31c80(this: usize) {
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BEE4)) as f64,
        (this + 0x584) as u32,
    );
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(EN87_FLOAT_80B2BEE4)) as f64,
        (this + 0x584) as u32,
    );
}

/// Requests sound `0x291` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a31d60` at `0x80A31D60` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31d60_FUN_80a31d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the position block is `+0xAC`.
///
/// # Side effects
/// Copies the position to the stack and calls the sound manager
/// `0x80198C30` with id `0x291`.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the id, the position copy and the call are literal.
pub unsafe fn fn_80a31d60(this: usize) {
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(FN_80198C30, sound, 0x291, point.as_ptr() as u32, 0);
}

/// Requests sound `0x28F` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a31db0` at `0x80A31DB0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31db0_FUN_80a31db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the position block is `+0xAC`.
///
/// # Side effects
/// Copies the position to the stack and calls the sound manager
/// `0x80198C30` with id `0x28F`.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the only difference from [`fn_80a31d60`] is the sound id.
pub unsafe fn fn_80a31db0(this: usize) {
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(FN_80198C30, sound, 0x28F, point.as_ptr() as u32, 0);
}

/// Reports whether the object at `+0x394` resolves to a specific actor type.
///
/// # Original
/// - Ghidra: `FUN_80a31e00` at `0x80A31E00` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31e00_FUN_80a31e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the object chain starts at `+0x394`.
///
/// # Returns
/// `1` when the type comparison `0x80353090` reports a match, else `0`.
///
/// # Side effects
/// Two virtual calls; no stores.
///
/// # Safety
/// `+0x394` must hold an object with callable slots `+0x28` and (on its result)
/// `+0x14`.
///
/// # Confidence
/// medium - the two slots, the type token and the `!= 0` reduction are literal;
/// the export prints the first call without arguments, so the `+0x394` object
/// is passed as its receiver.
pub unsafe fn fn_80a31e00(this: usize) -> u32 {
    let object = platform::read_u32(this + 0x394) as usize;
    let vtable = platform::read_u32(object) as usize;
    let resolve = platform::read_u32(vtable + 0x28) as usize;
    let inner = call1(resolve, object as u32) as usize;
    let inner_vtable = platform::read_u32(inner) as usize;
    let compare = platform::read_u32(inner_vtable + 0x14) as usize;
    let equal = call2(compare, inner as u32, EN87_WORD_80353090 as u32);
    (equal != 0) as u32
}

/// Full destructor of the `0x5E0`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80a31e50` at `0x80A31E50` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31e50_FUN_80a31e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; may be zero.
/// - `free_flag`: positive values release the allocation as well.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the `+0x584`, `+0x544` and `+0x524` holders and the base object;
/// frees the allocation when `free_flag > 0`.
///
/// # Safety
/// Every holder must be initialised when `this` is non-zero.
///
/// # Confidence
/// medium - all five calls and the `0xFFFFFFFF` arguments are literal; the
/// holder roles are inferred from the constructor that initialises them.
pub unsafe fn fn_80a31e50(this: usize, free_flag: i32) -> u32 {
    if this != 0 {
        if this + 0x584 != 0 {
            call2(FN_80168D80, (this + 0x584) as u32, 0);
        }
        call2(FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, this as u32, 0);
        if free_flag > 0 {
            call1(FN_80162920, this as u32);
        }
    }
    this as u32
}
