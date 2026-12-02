//! `daEnTorideDoor_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// ---------------------------------------------------------------------------
// 46a. Wave 66: the `obj_door_torideboss` block (`0x80B14680..0x80B15A50`) and
// the second `0x80B1C000` actor family (`0x80B1C340..0x80B1CA50`).
//
// The `EN66_` prefix keeps this pass's addresses distinct from the earlier
// `FN_`/`DAT_` constants, exactly as wave 65 used `EN65_`.
// ---------------------------------------------------------------------------

/// Allocates `0x5E0` bytes and builds the `obj_door_torideboss` actor
/// (the ride-on door of the boss arena).
///
/// The class name comes from [`fn_80b15490`], which looks up the clip string
/// `s_obj_door_torideboss`.
///
/// # Original
/// - Ghidra: `FUN_80b15330` at `0x80B15330` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15330_FUN_80b15330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x5E0` bytes, runs the base constructor, builds the model holder
/// at `+0x524`, the motion holder at `+0x544` and the animation object at
/// `+0x584`, then installs class vtable `0x80B698B0` at `+0x60`.
///
/// # Safety
/// The allocator and the three sub-object constructors must be callable.
///
/// # Confidence
/// high - allocation size, both vtables and every sub-object offset are literal.
pub unsafe fn fn_80b15330() -> usize {
    let base = call1(EN66_FN_801628C0, 0x5E0) as usize;
    if base != 0 {
        call1(EN66_FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, EN66_VT_80303658 as u32);
        call1(EN66_FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(EN66_FN_80169CD0, (base + 0x544) as u32);
        call1(EN66_FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(EN66_VT_80B330E0) as u32);
        platform::write_u32(base + 0x5D0, 0);
        // observed: the class vtable replaces the 0x80303658 placeholder last.
        platform::write_u32(base + 0x60, crate::platform::rel(EN66_VT_DOOR_TORIDE) as u32);
    }
    base
}

/// Binds the `s_obj_door_torideboss` clip to the door actor's model.
///
/// # Original
/// - Ghidra: `FUN_80b15490` at `0x80B15490` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15490_FUN_80b15490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5E0`-byte door actor.
///
/// # Side effects
/// Builds one clip-name record from the string `s_obj_door_torideboss`
/// (`0x80B6989C`), installs it on the `+0x584` animation object through
/// `0x801651F0`, then seeds the frame range and the playback rate.
///
/// # Safety
/// `this` must be a live door actor; `+0x540`, `+0x544` and `+0x584` must be
/// constructed.
///
/// # Confidence
/// medium - the clip string is literal, but the `0x80B321DC` reads are printed
/// as `(double)` casts, so the constant width is inferred.
pub unsafe fn fn_80b15490(this: usize) {
    let mut name = crate::platform::GuestLocal::new( [0u32; 4]);
    name[0] = call2(
        EN66_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN66_STR_TORIDE_DOOR) as u32,
    );
    call4(
        EN66_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        name.as_ptr() as u32,
        1,
    );
    call3_f64(
        EN66_FN_80169F80,
        read_f32(crate::platform::rel(EN66_DAT_80B321DC)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN66_FN_801680E0,
        read_f32(crate::platform::rel(EN66_DAT_80B321DC)) as f64,
        (this + 0x584) as u32,
    );
}

/// Stops the door actor's animation and arms the `+0x5B8` state byte.
///
/// # Original
/// - Ghidra: `FUN_80b155f0` at `0x80B155F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b155f0_FUN_80b155f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Sets the playback rate on `+0x584` and writes `3` to `+0x5B8`.
///
/// # Safety
/// `this` must be a live door actor.
///
/// # Confidence
/// medium - both writes are literal; the meaning of `+0x5B8` is inferred from
/// its use in the neighbouring handlers.
pub unsafe fn fn_80b155f0(this: usize) {
    call2_f64(
        EN66_FN_801680E0,
        read_f32(crate::platform::rel(EN66_DAT_80B321E4)) as f64,
        (this + 0x584) as u32,
    );
    platform::write_u8(this + 0x5B8, 3);
}

/// Resets the door actor's animation to its loop start.
///
/// # Original
/// - Ghidra: `FUN_80b15630` at `0x80B15630` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15630_FUN_80b15630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Calls the rate setter `0x801680E0` and the frame reset `0x80168FE0` on the
/// `+0x584` animation object.
///
/// # Safety
/// `this` must be a live door actor.
///
/// # Confidence
/// medium - both calls and the shared constant are literal; the callee roles
/// are inferred from the sibling helpers.
pub unsafe fn fn_80b15630(this: usize) {
    call2_f64(
        EN66_FN_801680E0,
        read_f32(crate::platform::rel(EN66_DAT_80B321DC)) as f64,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN66_FN_80168FE0,
        read_f32(crate::platform::rel(EN66_DAT_80B321DC)) as f64,
        (this + 0x584) as u32,
    );
}

/// Requests sound `0x291` at the door actor's position.
///
/// # Original
/// - Ghidra: `FUN_80b156e0` at `0x80B156E0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b156e0_FUN_80b156e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Copies the actor position at `+0xAC` into a 20-byte stack vector and calls
/// the sound manager `0x80198C30` with id `0x291`.
///
/// # Safety
/// `this` must be a live actor with a readable position vector.
///
/// # Confidence
/// high - the sound id, the vector copy and the manager call are literal.
pub unsafe fn fn_80b156e0(this: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        EN66_FN_8006A4B0,
        vector.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        EN66_FN_80198C30,
        platform::read_u32(EN66_DAT_80429D60),
        0x291,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Requests sound `0x28F` at the door actor's position.
///
/// # Original
/// - Ghidra: `FUN_80b15730` at `0x80B15730` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15730_FUN_80b15730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Same shape as [`fn_80b156e0`]; only the sound id differs.
///
/// # Safety
/// `this` must be a live actor with a readable position vector.
///
/// # Confidence
/// high - every operand is literal.
pub unsafe fn fn_80b15730(this: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        EN66_FN_8006A4B0,
        vector.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        EN66_FN_80198C30,
        platform::read_u32(EN66_DAT_80429D60),
        0x28F,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Tests the `+0x394` owner's name object against the descriptor
/// `0x80353090`.
///
/// # Original
/// - Ghidra: `FUN_80b15780` at `0x80B15780` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15780_FUN_80b15780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object carrying the owner pointer at `+0x394`.
///
/// # Returns
/// `1` when the comparison returns non-zero, `0` otherwise.
///
/// # Side effects
/// One indirect call through `+0x28` of the owner's vtable and one comparison
/// through `+0x14` of the name object's vtable.
///
/// # Safety
/// `+0x394` must address an object whose slot `+0x28` returns a name object
/// with a readable vtable.
///
/// # Confidence
/// medium - the call sequence is literal; the two vtable slot roles are
/// inferred from the sibling predicate.
pub unsafe fn fn_80b15780(this: usize) -> u32 {
    let owner = this + 0x394;
    let owner_vtable = platform::read_u32(owner) as usize;
    let get_name = platform::read_u32(owner_vtable + 0x28) as usize;
    let name_object = call1(get_name, owner as u32) as usize;
    let name_vtable = platform::read_u32(name_object) as usize;
    let compare = call2(
        platform::read_u32(name_vtable + 0x14) as usize,
        name_object as u32,
        EN66_DAT_80353090 as u32,
    );
    (compare != 0) as u32
}

/// Full destructor of the door actor.
///
/// # Original
/// - Ghidra: `FUN_80b157d0` at `0x80B157D0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b157d0_FUN_80b157d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to tear down.
/// - `flags`: if positive, the allocation is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the `+0x584` animation object, the `+0x544` motion holder and the
/// `+0x524` model holder, runs the base teardown `0x80095130` and may release
/// the memory.
///
/// # Safety
/// `this` must be null or a live door actor.
///
/// # Confidence
/// high - every teardown call and the release flag are literal.
pub unsafe fn fn_80b157d0(this: usize, flags: i32) -> usize {
    if this != 0 {
        // observed: the export tests `this + 0x584`, which is never null.
        if this + 0x584 != 0 {
            call2(EN66_FN_80168D80, (this + 0x584) as u32, 0);
        }
        call2(EN66_FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(EN66_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(EN66_FN_80095130, this as u32, 0);
        if flags > 0 {
            call1(EN66_FN_80162920, this as u32);
        }
    }
    this
}

/// Loads `g3d/test_lift.brres` into the door actor's model holder.
///
/// # Original
/// - Ghidra: `FUN_80b159a0` at `0x80B159A0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b159a0_FUN_80b159a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Resets the `+0x524` block, asks the archive at `0x8042A038` for the
/// `test_lift` file (`0x80B69B88`) with the `g3d_test_lift.brres` member
/// (`0x80B69B74`), stores the result at `+0x540` and binds it to `+0x544`
/// with a `0x20`-byte element size.
///
/// # Safety
/// The model archive must be open and `this` a live actor.
///
/// # Confidence
/// high - both strings, the archive pointer and every call argument are literal.
pub unsafe fn fn_80b159a0(this: usize) {
    call5(
        EN66_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN66_DAT_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        EN66_FN_800DF180,
        platform::read_u32(EN66_DAT_8042A038) + 4,
        crate::platform::rel(EN66_STR_TEST_LIFT) as u32,
        crate::platform::rel(EN66_STR_TEST_LIFT_BRRES) as u32,
    );
    platform::write_u32(this + 0x540, model);
    let mut name = crate::platform::GuestLocal::new( [0u32; 4]);
    name[0] = call2(
        EN66_FN_80239E30,
        (this + 0x540) as u32,
        crate::platform::rel(EN66_STR_TEST_LIFT) as u32,
    );
    call6(
        EN66_FN_8016A3A0,
        (this + 0x544) as u32,
        name.as_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(EN66_FN_80064BF0, (this + 0x544) as u32);
    call1(EN66_FN_800690E0, (this + 0x524) as u32);
}

/// Installs the `0x8007FA40` animator on the door actor and starts it.
///
/// # Original
/// - Ghidra: `FUN_80b15a50` at `0x80B15A50` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15a50_FUN_80b15a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: playback rate; the export passes its negation to the installer.
/// - `this`: the door actor.
///
/// # Side effects
/// Creates the animator at `+0x558` from the three constants at `0x80B32220`,
/// `0x80B32224` and `0x80B32228`, sets the `+0x628` count to `1` and starts the
/// animator with `0x8007F900`.
///
/// # Safety
/// `this` must be a live door actor.
///
/// # Confidence
/// medium - all arguments are literal, but the three `0x80B322xx` globals are
/// printed as `(double)` casts and their width is inferred.
pub unsafe fn fn_80b15a50(rate: f64, this: usize) {
    en66_install_animator(
        read_f32(crate::platform::rel(EN66_DAT_80B32220)) as f64,
        read_f32(crate::platform::rel(EN66_DAT_80B32224)) as f64,
        read_f32(crate::platform::rel(EN66_DAT_80B32228)) as f64,
        -rate,
        (this + 0x558) as u32,
        this as u32,
        0,
        0,
        crate::platform::rel(EN66_PTR_80B15AD0) as u32,
        3,
        0,
        0,
    );
    platform::write_u32(this + 0x628, 1);
    call1(EN66_FN_8007F900, (this + 0x558) as u32);
}

/// Places the `+0x544` holder from the position plus a `+0x550` offset.
///
/// # Original
/// - Ghidra: `FUN_80b15c60` at `0x80B15C60` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15c60_FUN_80b15c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC/+0xB0` position, `+0x550/+0x554` the planar
///   offset, `+0x104` the roll angle and `+0xDC` the holder offset vector.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Builds `+0x7C` at `(x + dx, y + dy, z)`, applies the roll, copies the matrix
/// into `+0x544` with its offset and calls the holder's slot `+0x14`.
///
/// # Safety
/// The actor and its render holder must be live.
///
/// # Confidence
/// high - the two additions are only on x/y and every call operand is literal.
pub unsafe fn fn_80b15c60(this: usize) -> u32 {
    call4_f64_f64_f64(
        W131_FN_801C0BD0,
        (read_f32(this + 0xAC) + read_f32(this + 0x550)) as f64,
        (read_f32(this + 0xB0) + read_f32(this + 0x554)) as f64,
        read_f32(this + 0xB4) as f64,
        (this + 0x7C) as u32,
    );
    w130_rotate(
        this + 0x7C,
        W131_FN_8016EEF0,
        platform::read_u16(this + 0x104),
    );
    call2(W131_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(W131_FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(W131_FN_8016A1A0, (this + 0x544) as u32, 0);
    w131_vt(this + 0x544, 0x14);
    1
}
