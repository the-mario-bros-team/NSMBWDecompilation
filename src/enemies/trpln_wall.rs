//! `daEnTrplnWall_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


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
