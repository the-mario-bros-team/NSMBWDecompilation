//! `daEnObakeDoor_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocating constructor of the `obj_obake_door` actor (`0x5E0` bytes).
///
/// # Original
/// - Ghidra: `FUN_80ad2a20` at `0x80AD2A20` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2a20_FUN_80ad2a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x5E0` bytes, runs the base constructor, installs the
/// intermediate vtable `0x80303658`, initialises the `+0x524` model block, the
/// `+0x544` animation holder, the `+0x584` pool, and finally stores the class
/// vtable `0x80B5B7D8` at `+0x60`.
///
/// # Safety
/// The allocator and the base constructors must be available.
///
/// # Confidence
/// high - size, offsets and vtable stores are literal.
pub unsafe fn da_en_obake_door_c_class_init() -> usize {
    let base = call1(EN65_FN_801628C0, 0x5E0) as usize;
    if base != 0 {
        call1(EN65_FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, EN65_VT_80303658);
        call1(EN65_FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(EN65_FN_80169CD0, (base + 0x544) as u32);
        call1(EN65_FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(EN65_VT_80B330E0));
        platform::write_u32(base + 0x5D0, 0);
        platform::write_u32(base + 0x60, crate::platform::rel(EN65_VT_80B5B7D8));
    }
    base
}

/// Binds the `s_obj_obake_door` clip into the `+0x584` holder.
///
/// The clip handle is looked up by name into a one-word local array, then
/// passed to the four-argument binder `0x801651F0` together with the `+0x544`
/// animation object. Two timing calls with `0.0` follow.
///
/// # Original
/// - Ghidra: `FUN_80ad2b80` at `0x80AD2B80` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2b80_FUN_80ad2b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; animation object at `+0x544`, holder at `+0x584`.
///
/// # Side effects
/// Writes the looked-up clip into the local, binds it, then sets timing on the
/// `+0x544` and `+0x584` objects.
///
/// # Safety
/// Both holders must be initialised and the model block at `+0x540` valid.
///
/// # Confidence
/// high - the string, the offsets and the two `double` calls are literal;
/// the binder's argument roles are inferred from the call shape.
pub unsafe fn fn_80ad2b80(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 4]);
    clip[0] = call2(
        EN65_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN65_STR_80B5B7C8),
    );
    call4(
        EN65_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_ptr() as u32,
        1,
    );
    call3_f64(
        EN65_FN_80169F80,
        platform::read_f32(crate::platform::rel(EN65_DAT_80B308C4)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN65_FN_801680E0,
        platform::read_f32(crate::platform::rel(EN65_DAT_80B308C4)) as f64,
        (this + 0x584) as u32,
    );
}

/// Applies the `1.0` timing and sets the `+0x5B8` mode byte to `3`.
///
/// # Original
/// - Ghidra: `FUN_80ad2c80` at `0x80AD2C80` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2c80_FUN_80ad2c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; holder at `+0x584`, mode byte at `+0x5B8`.
///
/// # Side effects
/// One `0x801680E0` call and one byte store.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - the constant `0x80B308C8` is `1.0` and both writes are literal.
pub unsafe fn fn_80ad2c80(this: usize) {
    call2_f64(
        EN65_FN_801680E0,
        platform::read_f32(crate::platform::rel(EN65_DAT_80B308C8)) as f64,
        (this + 0x584) as u32,
    );
    platform::write_u8(this + 0x5B8, 3);
}

/// Neutralises the `+0x584` holder with two `0.0` timing calls.
///
/// # Original
/// - Ghidra: `FUN_80ad2cc0` at `0x80AD2CC0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2cc0_FUN_80ad2cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; holder at `+0x584`.
///
/// # Side effects
/// Calls `0x801680E0` and `0x80168FE0`.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - two literal `double` calls with the `0.0` word.
pub unsafe fn fn_80ad2cc0(this: usize) {
    call2_f64(
        EN65_FN_801680E0,
        platform::read_f32(crate::platform::rel(EN65_DAT_80B308C4)) as f64,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN65_FN_80168FE0,
        platform::read_f32(crate::platform::rel(EN65_DAT_80B308C4)) as f64,
        (this + 0x584) as u32,
    );
}

/// Plays sound id `0x28D` at the actor position.
///
/// A 20-byte stack copy of `+0xAC..+0xC0` is made by `0x8006A4B0` and passed
/// to the sound request `0x80198C30(manager, 0x28D, &copy, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80ad2d60` at `0x80AD2D60` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2d60_FUN_80ad2d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; source position at `+0xAC`.
///
/// # Side effects
/// Emits one sound request.
///
/// # Safety
/// The manager word `0x80429D60` and the position must be valid.
///
/// # Confidence
/// high - the buffer size, the id and the four arguments are literal.
pub unsafe fn fn_80ad2d60(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    call2(
        EN65_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        EN65_FN_80198C30,
        platform::read_u32(EN65_DAT_80429D60),
        0x28D,
        position.as_ptr() as u32,
        0,
    );
}

/// Full destructor of the `obj_obake_door` actor.
///
/// # Original
/// - Ghidra: `FUN_80ad2e10` at `0x80AD2E10` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2e10_FUN_80ad2e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor to tear down.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the `+0x584` pool (`0x80168D80`), the `+0x544` animation holder
/// (`0x80169D20`) and the `+0x524` model block, runs the base teardown
/// `0x80095130` and may release the allocation.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - the guard, the four teardown calls and the release are literal.
pub unsafe fn fn_80ad2e10(this: usize, flags: i32) -> usize {
    if this != 0 {
        if this + 0x584 != 0 {
            call2(EN65_FN_80168D80, (this + 0x584) as u32, 0);
        }
        call2(EN65_FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(EN65_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(EN65_FN_80095130, this as u32, 0);
        if flags > 0 {
            call1(EN65_FN_80162920, this as u32);
        }
    }
    this
}
