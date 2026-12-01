//! `daEnKoopaDoor_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Starts a 1.0-unit animation blend and latches the actor into mode 3.
///
/// # Original
/// - Ghidra: `FUN_80ab0180` at `0x80AB0180` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0180_FUN_80ab0180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose animation holder is at `+0x584`.
///
/// # Side effects
/// Blends `1.0` on the holder through `0x801680E0`, then writes mode byte `3`
/// at `+0x5B8`.
///
/// # Safety
/// `actor` must be live and its holder at `+0x584` initialised.
///
/// # Confidence
/// high - both the blend call and the mode write are literal; `1.0` was
/// verified in the REL image at `0x80B2FA4C`.
pub unsafe fn fn_80ab0180(actor: usize) {
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2FA4C)) as f64,
        (actor + 0x584) as u32,
    );
    platform::write_u8(actor + 0x5B8, 3);
}

/// Zeroes the animation blend twice on the actor's holder.
///
/// # Original
/// - Ghidra: `FUN_80ab01c0` at `0x80AB01C0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab01c0_FUN_80ab01c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose animation holder is at `+0x584`.
///
/// # Side effects
/// Calls `0x801680E0` and `0x80168FE0` with `0.0` on the same holder.
///
/// # Safety
/// `actor` and its holder must be valid.
///
/// # Confidence
/// high - the two calls and the shared `0.0` constant are explicit
/// (`0x80B2FA44` is `0f32`).
pub unsafe fn fn_80ab01c0(actor: usize) {
    let zero = read_f32(crate::platform::rel(DAT_80B2FA44)) as f64;
    call2_f64(FN_801680E0, zero, (actor + 0x584) as u32);
    call2_f64(FN_80168FE0, zero, (actor + 0x584) as u32);
}

/// Emits effect `0x294` at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ab0270` at `0x80AB0270` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0270_FUN_80ab0270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position vector starts at `+0xAC`.
///
/// # Side effects
/// Copies the position to a stack vector and calls the effect manager at
/// `0x80429D60` with id `0x294`.
///
/// # Safety
/// `actor` must be live and the effect manager valid.
///
/// # Confidence
/// high - the id and the four-argument effect call are literal.
pub unsafe fn fn_80ab0270(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x294,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Emits effect `0x292` at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ab02c0` at `0x80AB02C0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab02c0_FUN_80ab02c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position vector starts at `+0xAC`.
///
/// # Side effects
/// Copies the position to a stack vector and calls the effect manager at
/// `0x80429D60` with id `0x292`.
///
/// # Safety
/// `actor` must be live and the effect manager valid.
///
/// # Confidence
/// high - the id and the four-argument effect call are literal.
pub unsafe fn fn_80ab02c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x292,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Tests whether the actor's controller-side object reports a `0x80353090`
/// state through the method at vtable `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80ab0310` at `0x80AB0310` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0310_FUN_80ab0310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose owner/controller object lives at `+0x394`.
///
/// # Returns
/// `1` when the inner method returns non-zero, `0` otherwise.
///
/// # Side effects
/// Two virtual calls; no stores.
///
/// # Safety
/// The chain `+0x394 -> vtable +0x28 -> object vtable +0x14` must be valid.
///
/// # Confidence
/// medium - the condition is literal, but the two object layers are only
/// identified from their method offsets.
pub unsafe fn fn_80ab0310(actor: usize) -> u32 {
    let owner = platform::read_u32(actor + 0x394) as usize;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let target = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize;
    let result = call2(test, target as u32, 0x8035_3090);
    // observed: the export computes (-result | result) >> 31, i.e. result != 0.
    (result != 0) as u32
}

/// Destructor for the `0x80AB0000`-bucket actor that owns the `+0x524..+0x60C`
/// holders.
///
/// # Original
/// - Ghidra: `FUN_80ab0360` at `0x80AB0360` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0360_FUN_80ab0360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object to tear down (may be null).
/// * `free_flag` - positive values free the allocation through `0x80162920`.
///
/// # Returns
/// `actor`, or 0 when the input was null.
///
/// # Side effects
/// Releases the animation holders at `+0x60C` and `+0x5E0`, the model holder
/// at `+0x584`, and the two object holders at `+0x544`/`+0x524`.
///
/// # Safety
/// `actor` must be a valid instance or null; the holders must have been
/// constructed.
///
/// # Confidence
/// high - every release call and offset is literal. The export prints the
/// non-null test twice; the second test is redundant and is not repeated.
pub unsafe fn fn_80ab0360(actor: usize, free_flag: i32) -> usize {
    if actor != 0 {
        call2(FN_80165E70, (actor + 0x60C) as u32, 0xFFFF_FFFF);
        call2(FN_801676A0, (actor + 0x5E0) as u32, 0xFFFF_FFFF);
        call2(FN_80168D80, (actor + 0x584) as u32, 0);
        call2(FN_80169D20, (actor + 0x544) as u32, 0xFFFF_FFFF);
        call2(FN_80069060, (actor + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, actor as u32, 0);
        if free_flag > 0 {
            call1(FN_80162920, actor as u32);
        }
    }
    actor
}

/// Allocates and constructs the `0x638`-byte descriptor object.
///
/// The base class word `0x80303658` is replaced by the real vtable
/// `0x80B548C4` after the `+0x524` transform, the `+0x544` model record, the
/// `+0x584` animation holder and the two owner interfaces at `+0x5E0` and
/// `+0x60C` (each with its own `+0x5EC`/`+0x618` animation holder) are built.
///
/// # Original
/// - Ghidra: `FUN_80aafd10` at `0x80AAFD10` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aafd10_FUN_80aafd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x638` bytes and initialises every sub-object above.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded.
///
/// # Confidence
/// high - the allocation size, both vtables and every offset are literal.
pub unsafe fn fn_80aafd10() -> usize {
    let object = call1(W125_FN_801628C0, 0x638) as usize;
    if object != 0 {
        call1(W125_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, W125_WORD_80303658);
        call1(W125_FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(W125_FN_80169CD0, (object + 0x544) as u32);
        call1(W125_FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(W125_VT_80B330E0));
        platform::write_u32(object + 0x5D0, 0);
        platform::write_u32(object + 0x60, crate::platform::rel(W125_WORD_80B548C4));
        platform::write_u32(object + 0x5DC, 0);
        platform::write_u32(object + 0x5E0, W125_WORD_803295D8);
        platform::write_u32(object + 0x5E4, 0);
        platform::write_u32(object + 0x5E8, 0);
        call1(W125_FN_8016A5E0, (object + 0x5EC) as u32);
        platform::write_u32(object + 0x5E0, W125_WORD_80329578);
        platform::write_u32(object + 0x608, 0);
        platform::write_u32(object + 0x60C, W125_WORD_803295D8);
        platform::write_u32(object + 0x610, 0);
        platform::write_u32(object + 0x614, 0);
        call1(W125_FN_8016A5E0, (object + 0x618) as u32);
        platform::write_u32(object + 0x60C, W125_WORD_80329518);
        platform::write_u32(object + 0x634, 0);
    }
    object
}

/// Releases the three holders and the body of the `0x638`-byte object.
///
/// The `+0x394`, `+0x60C` and `+0x5E0` holders are ticked through their `+0x10`
/// or `+0x14` slots, the body is released with `0x8002B180`, the collision flag
/// is cleared and the function reports success.
///
/// # Original
/// - Ghidra: `FUN_80aafe00` at `0x80AAFE00` (124 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aafe00_FUN_80aafe00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - the `0x638`-byte descriptor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs three virtual slots, releases the body and clears the collision flag.
///
/// # Safety
/// All three holders and their vtables must be live.
///
/// # Confidence
/// high - the three slots, both calls and the constant return are literal.
pub unsafe fn fn_80aafe00(object: usize) -> u32 {
    let first = platform::read_u32(object + 0x394) as usize;
    call1(
        platform::read_u32(first + 0x10) as usize,
        (object + 0x394) as u32,
    );
    let second = platform::read_u32(object + 0x60C) as usize;
    call1(
        platform::read_u32(second + 0x14) as usize,
        (object + 0x60C) as u32,
    );
    let third = platform::read_u32(object + 0x5E0) as usize;
    call1(
        platform::read_u32(third + 0x14) as usize,
        (object + 0x5E0) as u32,
    );
    call1(W125_FN_8002B180, object as u32);
    call2(W125_FN_80064F50, object as u32, 0);
    1
}
