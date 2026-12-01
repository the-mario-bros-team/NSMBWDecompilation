//! `daEnBossCastleLemmy_c`: 7 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Phase entry for a fall/landing action: converts the horizontal speed into a
/// per-frame deceleration over at most `0x50` frames, arms the `+0x500` timer
/// and switches the state counter to 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c08390`, address `0x80C08390`, size 184 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c08390_FUN_80c08390.c`.
///
/// # Arguments
/// * `actor` - actor with speed at `+0xE8`, deceleration at `+0x11C`, timer at
///   `+0x500`, state at `+0x360` and a stored handle at `+0x764`.
///
/// # Side effects
/// `0x80C662C6` is the frame budget (default `0x50` when not positive);
/// `|+0xE8| / budget` is written to `+0x11C`, then the constant
/// `0x80C57390` is written to `+0xF4`, back to `+0x11C`, and to `+0xE8`. The
/// handle from `0x800AA2A0(actor)` goes to `+0x764`.
///
/// # Safety
/// `actor` must be valid; the looked-up constants must be readable.
///
/// # Confidence
/// medium - the arithmetic and stores are exact; the meaning of the
/// `0x80C662C6` budget and of the `+0x764` handle is inferred.
pub unsafe fn fn_80c08390(actor: usize) {
    let mut frames = 0x50u32;
    if read_i16(crate::platform::rel(0x80C6_62C6)) > 0 {
        frames = read_i16(crate::platform::rel(0x80C6_62C6)) as u32;
    }
    let divisor = int_to_double(frames, read_f64(crate::platform::rel(0x80C5_73B0))) as f32;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    let deceleration = crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() / divisor;
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(deceleration);
    let handle = platform::call1(0x800A_A2A0, actor as u32);
    platform::write_u32(actor + 0x764, handle);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    platform::write_u16(actor + 0x500, platform::read_u16(crate::platform::rel(0x80C5_ACF0)));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Two-state handler that waits for a sub-object's animation value and then
/// scales that sub-object's `+0x89D` byte.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c08dc0`, address `0x80C08DC0`, size 280 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c08dc0_FUN_80c08dc0.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, model at `+0x604` and
///   state counter at `+0x360`.
///
/// # Side effects
/// Ground contact zeroes the vertical velocity. State 1 calls [`fn_80c07870`]
/// and advances when the `+0x658` slot returns an object whose `+0x8A0`
/// equals `0x80C573BC`. State 2 multiplies the byte at `+0x89D` by
/// `0x80C573D4` after lifting it through the `0x43300000` integer-to-double
/// idiom with bias `0x80C573D8`.
///
/// # Safety
/// The `+0x658` slot must return a valid sub-object in both states.
///
/// # Confidence
/// medium - branches and arithmetic are exact; the sub-object role is
/// inferred, and the effect spawner is translated in wave 6 as
/// [`fn_80c07870`].
pub unsafe fn fn_80c08dc0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x80C5_7390)));
    }

    let state = platform::read_i32(actor + 0x360);
    if state == 1 {
        platform::call1(crate::platform::rel(0x80C0_7870), actor as u32);
        let sub = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
        if sub != 0 && platform::read_f32(sub + 0x8A0) == platform::read_f32(crate::platform::rel(0x80C5_73BC))
        {
            platform::write_u32(actor + 0x360, (state as u32) + 1);
        }
    } else if state == 2 {
        let sub = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
        let current = platform::read_u8(sub + 0x89D) as u32;
        let lifted = int_to_double(current, read_f64(crate::platform::rel(0x80C5_73D8))) as f32;
        let scaled = platform::read_f32(crate::platform::rel(0x80C5_73D4)) * lifted;
        platform::write_u8(sub + 0x89D, scaled as i32 as i8 as u8);
    }
}

/// Binds the `throw_ed_wait` clip, clears motion and enters state `0x1E`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c07990`, address `0x80C07990`, size 220 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c07990_FUN_80c07990.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604` and animation `+0x644`.
///
/// # Side effects
/// Rebinds the animation, calls class slot `+0x658`, stops the returned phase
/// object through slot `+0xD4`, zeroes `+0xE8/+0xEC/+0xF0` and stores
/// `0x001E` at `+0x500`.
///
/// # Safety
/// The model and animation objects must be initialized.
///
/// # Confidence
/// high - clip name, offsets and call sequence are exact.
pub unsafe fn fn_80c07990(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_AD6C));
    platform::call1(0x8016_8080, (actor + 0x644) as u32);
    let mut args = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        args.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7398)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_73BC)) as f64,
        (actor + 0x644) as u32,
    );

    let phase = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
    if phase != 0 {
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_9BB0));
    }

    let zero = platform::read_u32(crate::platform::rel(0x80C5_7390));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    platform::write_u16(actor + 0x500, 0x1E);
}

/// Per-frame handler that applies gravity, probes the floor and dispatches
/// either the witchcraft effect or the phase's knock-down transition.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c07a80`, address `0x80C07A80`, size 272 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c07a80_FUN_80c07a80.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, class `+0x60` and probe `+0x1EC`.
///
/// # Side effects
/// Updates the model and physics, zeroes `+0xEC` when the floor probe hits,
/// writes the phase scale `+0x8A4` and may call `0x806B4ED0`, class slot
/// `+0xD4`, or [`fn_80c07870`].
///
/// # Safety
/// The model, class vtable and phase object returned by slot `+0x658` must be
/// readable.
///
/// # Confidence
/// high - every store, branch and call is literal.
pub unsafe fn fn_80c07a80(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    }

    let phase = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
    if phase != 0 {
        if platform::read_u16(actor + 0x500) == 0 {
            platform::write_f32(phase + 0x8A4, platform::read_f32(crate::platform::rel(0x80C5_73BC)));
        }
        if platform::read_f32(crate::platform::rel(0x80C5_73BC)) <= platform::read_f32(phase + 0x8A0) {
            let other = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
            if platform::read_u8(other + 0x89D) == 0 {
                platform::call2(crate::platform::rel(0x806B_4ED0), phase as u32, 1);
                vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_FAF4));
            }
        } else {
            fn_80c07870(actor);
        }
    }
}

/// Binds the `jump_st` clip, resets horizontal motion and derives the facing
/// byte from the relative x position.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c07b90`, address `0x80C07B90`, size 244 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c07b90_FUN_80c07b90.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`.
///
/// # Side effects
/// Rebinds the animation, sets `+0xFF8 = 1`, clears `+0xFFC`, writes the
/// facing byte at `+0x348`, zeroes `+0xE8/+0xEC/+0xF0` and may store
/// `0x80C573C8` at `+0xEC` and notify class slot `+0xD4`.
///
/// # Safety
/// The model, animation and class vtable must be initialized.
///
/// # Confidence
/// high - clip name, fields and call order are exact.
pub unsafe fn fn_80c07b90(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_AD80));
    let mut args = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        args.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_73B8)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_73BC)) as f64,
        (actor + 0x644) as u32,
    );

    let zero = platform::read_u32(crate::platform::rel(0x80C5_7390));
    platform::write_u8(actor + 0xFF8, 1);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    platform::write_u32(actor + 0xFFC, 0);
    crate::game::layouts::DActor::at(actor as usize).set_facing((platform::read_f32(actor + 0xE84) < crate::game::layouts::DBaseActor::at(actor as usize).pos().x()) as u8);

    let phase = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
    if phase != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_73C8))));
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_9C30));
    }
}

/// Jump/landing handler with side-aware heading correction.
///
/// While `+0xFF8` is clear the horizontal speed remains the stored
/// `+0x1000`; after the jump it is forced to zero. When the clip finishes and
/// `+0xFF8` is set, the class's `+0x678` and `+0x520` slots produce the signed
/// heading at `+0x1004`, scaled by the side table at `0x8042C1A0`. The body
/// then always calls [`fn_80c077c0`] and may rebind `jump_st` when the phase
/// reports `+0x8B4`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c081b0`, address `0x80C081B0`, size 480 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c081b0_FUN_80c081b0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, class `+0x60`.
///
/// # Side effects
/// Calls `0x80C38900`, `0x80169020`, class slots `+0x674/+0x678/+0x520`,
/// `0x80670FA0`, and writes the heading, speed, clip and phase fields listed
/// above.
///
/// # Safety
/// Model, animation and class vtable must be live; `0x80C38900` is
/// untranslated and called through its raw address.
///
/// # Confidence
/// medium - every store and branch is exact; the side table's values and the
/// role of `0x80C38900` are not claimed.
pub unsafe fn fn_80c081b0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    if platform::read_u8(actor + 0xFF8) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(actor + 0x1000)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    }
    vcall1(actor + 0x60, 0x674, actor as u32);
    platform::call1(crate::platform::rel(0x80C3_8900), actor as u32);

    if platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0
        && platform::read_u8(actor + 0xFF8) != 0
    {
        vcall1(actor + 0x60, 0x678, actor as u32);
        let scale = vcall1(actor + 0x60, 0x520, actor as u32) as u16 as i16;
        let side = platform::read_u8(0x8042_C1A0 + crate::game::layouts::DActor::at(actor as usize).facing() as usize) as i8;
        platform::write_u16(actor + 0x1004, (side as i32 * scale as i32) as u16);

        let phase = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
        if phase != 0 {
            vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_9C70));
            platform::write_u16(phase + 0x8A8, 0);
        }
    }

    fn_80c077c0(
        platform::read_f32(crate::platform::rel(0x80C5_AD20)) as f64,
        actor,
        actor + 0x102,
        read_i16(actor + 0x1004) as i32,
    );

    let phase = vcall1(actor + 0x60, 0x658, actor as u32) as usize;
    if phase != 0 && platform::read_u8(phase + 0x8B4) != 0 {
        platform::call1(crate::platform::rel(0x8067_0FA0), phase as u32);
        let clip = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_AD80));
        let mut args = crate::platform::GuestLocal::new( [clip]);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            args.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_73B8)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_73BC)) as f64,
            (actor + 0x644) as u32,
        );
        platform::write_u8(actor + 0xFF8, 1);
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_D09C));
    }
}

/// Clears the `+0x89D` byte of the object returned by vtable slot `+0x658`.
///
/// The actor vtable lives at `+0x60`; slot `+0x658` returns the child object
/// whose `+0x89D` flag is cleared.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c08d80`, address `0x80C08D80`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c08d80_FUN_80c08d80.c`.
///
/// # Arguments
/// * `this` - actor with the class vtable at `+0x60`.
///
/// # Side effects
/// One virtual call and one byte store.
///
/// # Safety
/// The vtable at `+0x60` and the returned child must be readable and writable.
///
/// # Confidence
/// medium - the slot, receiver and store are literal; the export prints the
/// virtual call with no arguments, so the receiver is supplied from the ABI.
pub unsafe fn fn_80c08d80(this: usize) {
    let child = vcall1(this + 0x60, 0x658, this as u32) as usize;
    platform::write_u8(child + 0x89D, 0);
}
