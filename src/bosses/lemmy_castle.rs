//! `daEnBossCastleLemmy_c`: 26 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c09ed0Current, RecDaEnBossCastleLemmyExecuteStateChaseLstPhase, RecDaEnBossCastleLemmyExecuteStateDemoAwakeEndSub, RecDaEnBossCastleLemmyExecuteStateFillAirOther, RecDaEnBossCastleLemmyExecuteStateFillAirPhase, RecDaEnBossCastleLemmyFinalizeStateDemoAwakeEndChild};
use crate::game::layouts::{DActor, DBaseActor, DEn, DEnTorideKokoopa, DaEnBossCastleLemmy};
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
pub unsafe fn da_en_boss_castle_lemmy_initialize_state_chase_ed(actor: usize) {
    let mut frames = 0x50u32;
    if read_i16(crate::platform::rel(0x80C6_62C6)) > 0 {
        frames = read_i16(crate::platform::rel(0x80C6_62C6)) as u32;
    }
    let divisor = int_to_double(frames, read_f64(crate::platform::rel(0x80C5_73B0))) as f32;
    DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    let deceleration = DBaseActor::at(actor as usize).speed().x().abs() / divisor;
    DBaseActor::at(actor as usize).set_accel(deceleration);
    let handle = platform::call1(0x800A_A2A0, actor as u32);
    DEnTorideKokoopa::at(actor).set_look_player_no(handle);
    DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    DEn::at(actor).set_timer_0(platform::read_u16(crate::platform::rel(0x80C5_ACF0)));
    DActor::at(actor as usize).set_action_state(1);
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
/// Ground contact zeroes the vertical velocity. State 1 calls [`spawn_witchcraft_effect_80c07870`]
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
/// [`spawn_witchcraft_effect_80c07870`].
pub unsafe fn da_en_boss_castle_lemmy_execute_state_demo_awake_end(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    }

    let state = DActor::at(actor).action_state() as i32;
    if state == 1 {
        platform::call1(crate::platform::rel(0x80C0_7870), actor as u32);
        let sub = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
        if sub != 0 && RecDaEnBossCastleLemmyExecuteStateDemoAwakeEndSub::at(sub).unk_8a0() == platform::read_f32(crate::platform::rel(0x80C5_73BC))
        {
            DActor::at(actor).set_action_state((state as u32) + 1);
        }
    } else if state == 2 {
        let sub = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
        let current = RecDaEnBossCastleLemmyExecuteStateDemoAwakeEndSub::at(sub).unk_89d() as u32;
        // observed: no `xoris` and the bias at 0x80C573D8 is 0x4330000000000000,
        // so the byte converts unsigned.
        let lifted = u32_to_f64(current, crate::platform::rel(0x80C5_73D8)) as f32;
        let scaled = platform::read_f32(crate::platform::rel(0x80C5_73D4)) * lifted;
        RecDaEnBossCastleLemmyExecuteStateDemoAwakeEndSub::at(sub).set_unk_89d(scaled as i32 as i8 as u8);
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
pub unsafe fn da_en_boss_castle_lemmy_initialize_state_fill_air(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_AD6C));
    platform::call1(0x8016_8080, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
    let mut args = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        args.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7398)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_73BC)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let phase = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 {
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_9BB0));
    }

    let zero = platform::read_u32(crate::platform::rel(0x80C5_7390));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    DEn::at(actor).set_timer_0(0x1E);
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
/// `+0xD4`, or [`spawn_witchcraft_effect_80c07870`].
///
/// # Safety
/// The model, class vtable and phase object returned by slot `+0x658` must be
/// readable.
///
/// # Confidence
/// high - every store, branch and call is literal.
pub unsafe fn da_en_boss_castle_lemmy_execute_state_fill_air(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    }

    let phase = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 {
        if DEn::at(actor).timer_0() == 0 {
            RecDaEnBossCastleLemmyExecuteStateFillAirPhase::at(phase).set_unk_8a4(platform::read_f32(crate::platform::rel(0x80C5_73BC)));
        }
        // observed: tested as `+0x8A0 < 1.0` (taken to 0x80C07870), so a NaN
        // takes this branch.
        if !(RecDaEnBossCastleLemmyExecuteStateFillAirPhase::at(phase).unk_8a0() < platform::read_f32(crate::platform::rel(0x80C5_73BC))) {
            let other = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
            if RecDaEnBossCastleLemmyExecuteStateFillAirOther::at(other).unk_89d() == 0 {
                platform::call2(crate::platform::rel(0x806B_4ED0), phase as u32, 1);
                vcall2(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_FAF4));
            }
        } else {
            platform::in_frame(crate::platform::rel(0x80C0_7870u32), || spawn_witchcraft_effect_80c07870(actor));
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
pub unsafe fn da_en_boss_castle_lemmy_initialize_state_chase_st(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_AD80));
    let mut args = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        args.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_73B8)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_73BC)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let zero = platform::read_u32(crate::platform::rel(0x80C5_7390));
    DaEnBossCastleLemmy::at(actor).set_x_speed_frozen(1);
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    DaEnBossCastleLemmy::at(actor).set_unk_ffc(0);
    DActor::at(actor as usize).set_facing((DaEnBossCastleLemmy::at(actor).anchor_x() < DBaseActor::at(actor as usize).pos().x()) as u8);

    let phase = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_73C8))));
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_9C30));
    }
}

/// Jump/landing handler with side-aware heading correction.
///
/// While `+0xFF8` is clear the horizontal speed remains the stored
/// `+0x1000`; after the jump it is forced to zero. When the clip finishes and
/// `+0xFF8` is set, the class's `+0x678` and `+0x520` slots produce the signed
/// heading at `+0x1004`, scaled by the side table at `0x8042C1A0`. The body
/// then always calls [`step_heading_toward_target_80c077c0`] and may rebind `jump_st` when the phase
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
pub unsafe fn da_en_boss_castle_lemmy_execute_state_chase_lst(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    if DaEnBossCastleLemmy::at(actor).x_speed_frozen() == 0 {
        DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(DaEnBossCastleLemmy::at(actor).chase_speed_x()));
    } else {
        DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7390))));
    }
    vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x674, actor as u32);
    platform::call1(crate::platform::rel(0x80C3_8900), actor as u32);

    if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0
        && DaEnBossCastleLemmy::at(actor).x_speed_frozen() != 0
    {
        vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x678, actor as u32);
        let scale = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
        let side = platform::read_u8(0x8042_C1A0 + DActor::at(actor as usize).facing() as usize) as i8;
        DaEnBossCastleLemmy::at(actor).set_unk_1004(((side as i32 * scale as i32) as u16) as i16);

        let phase = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
        if phase != 0 {
            vcall2(phase + RecDaEnBossCastleLemmyExecuteStateChaseLstPhase::OFFSET_UNK_60, 0xD4, phase as u32, crate::platform::rel(0x8082_9C70));
            RecDaEnBossCastleLemmyExecuteStateChaseLstPhase::at(phase).set_unk_8a8(0);
        }
    }

    step_heading_toward_target_80c077c0(
        platform::read_f32(crate::platform::rel(0x80C5_AD20)) as f64,
        actor,
        actor + DBaseActor::OFFSET_ANGLE + 0x2,
        DaEnBossCastleLemmy::at(actor).unk_1004() as i32,
    );

    let phase = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 && RecDaEnBossCastleLemmyExecuteStateChaseLstPhase::at(phase).unk_8b4() != 0 {
        platform::call1(crate::platform::rel(0x8067_0FA0), phase as u32);
        let clip = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_AD80));
        let mut args = crate::platform::GuestLocal::new( [clip]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            args.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_73B8)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_73BC)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        DaEnBossCastleLemmy::at(actor).set_x_speed_frozen(1);
        vcall2(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_D09C));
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
pub unsafe fn da_en_boss_castle_lemmy_finalize_state_demo_awake_end(this: usize) {
    let child = vcall1(this + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, this as u32) as usize;
    RecDaEnBossCastleLemmyFinalizeStateDemoAwakeEndChild::at(child).set_unk_89d(0);
}


/// Spawns the `Wm_ob_witchcraft` effect and starts its animation.
///
/// The position comes from the object returned by class slot `+0x658` of the
/// actor, plus the z constant at `0x80C573C0`. The effect object at `+0x1008`
/// receives the name (`0x80C5AD58`) through slot `+0xA0`, two sampled floats
/// through slot `+0x74`, and the blend value `0x80C573C4` through slot `+0x2C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c07870`, address `0x80C07870`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c07870_FUN_80c07870.c`.
///
/// # Arguments
/// * `actor` - owner of the effect object at `+0x1008`.
///
/// # Side effects
/// Spawns and configures the witchcraft effect.
///
/// # Safety
/// Class slot `+0x658` must return a readable object and `+0x1008` must be a
/// live effect object.
///
/// # Confidence
/// medium - the effect name and every call are literal; the two slot-`+0x288`
/// queries are printed without their argument, so they are translated as
/// no-argument calls.
pub unsafe fn spawn_witchcraft_effect_80c07870(actor: usize) {
    let source = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(source).pos().x(),
        DBaseActor::at(source).pos().y(),
        platform::read_f32(crate::platform::rel(0x80C5_73C0)),
    ]);
    vcall6(
        actor + DaEnBossCastleLemmy::OFFSET_EFFECT_1008,
        0xA0,
        (actor + DaEnBossCastleLemmy::OFFSET_EFFECT_1008) as u32,
        crate::platform::rel(0x80C5_AD58), // s_Wm_ob_witchcraft
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let source = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    // observed: r3 is still `source` (the 0x658 result) at each 0x288 call.
    let first = vcall_f64_arg1(source + DActor::OFFSET_VPTR, 0x288, source as u32) as f32;
    let source = vcall1(actor + DaEnBossCastleLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    let second = vcall_f64_arg1(source + DActor::OFFSET_VPTR, 0x288, source as u32) as f32;

    let mut pair = crate::platform::GuestLocal::new( [first, second, platform::read_f32(crate::platform::rel(0x80C5_73BC))]);
    vcall4(
        actor + DaEnBossCastleLemmy::OFFSET_EFFECT_1008,
        0x74,
        (actor + DaEnBossCastleLemmy::OFFSET_EFFECT_1008) as u32,
        pair.as_mut_ptr() as u32,
        0,
        3,
    );
    vcall_f64_2(
        actor + DaEnBossCastleLemmy::OFFSET_EFFECT_1008,
        0x2C,
        platform::read_f32(crate::platform::rel(0x80C5_73C4)) as f64,
        (actor + DaEnBossCastleLemmy::OFFSET_EFFECT_1008) as u32,
        3,
    );
}

/// Constructs the 0x1138-byte boss object with two embedded sub-objects.
///
/// The image brackets the allocation with the `0x802DCD74`/`0x802DCDC0`
/// register-save pair; neither call passes a meaningful value in. When
/// allocation succeeds the body writes the class vtables `0x80C663E0`,
/// `0x80C66A50` and `0x80C5AD98`, links `+0xEC0` to the object itself,
/// initializes the sub-objects at `+0xEC4` and `+0x1008` with `0x802D7AA0`,
/// and zeroes the state bytes and words listed below.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c06b80`, address `0x80C06B80`, size 208 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06b80_FUN_80c06b80.c`.
/// - Removed: the unused `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The image ends `mr r3,r29` /
///   `bl _restgpr_27`, so the allocation is the return value.
///
/// # Arguments
/// None; the function allocates its own object.
///
/// # Returns
/// The newly allocated object, or `0` when `0x801628C0` failed.
///
/// # Side effects
/// Allocates `0x1138` bytes, writes the two class vtables and the sub-object
/// vtables `0x80310ED8`, and clears `+0xFD8..+0xFE8`, `+0x111C..+0x112C`.
///
/// # Safety
/// Runtime allocator state must be initialized.
///
/// # Confidence
/// medium - all stores and calls are literal; the two vtables and the
/// sub-object roles are inferred from the sibling constructors.
pub unsafe fn da_en_boss_castle_lemmy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x1138) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossCastleLemmy::OFFSET_VPTR, crate::platform::rel(0x80C6_63E0));
        DaEnBossCastleLemmy::at(this).set_unk_e74(0);
        DaEnBossCastleLemmy::at(this).set_unk_ebc(crate::platform::rel(0x80C6_6A50));
        DaEnBossCastleLemmy::at(this).set_self_ptr(this as u32);
        platform::call1(0x802D_7AA0, (this + DaEnBossCastleLemmy::OFFSET_EFFECT_EC4) as u32);
        DaEnBossCastleLemmy::at(this).set_unk_fd8(0);
        DaEnBossCastleLemmy::at(this).set_unk_fdc(0);
        DaEnBossCastleLemmy::at(this).set_unk_fe0(0);
        DaEnBossCastleLemmy::at(this).set_unk_fe1(0);
        DaEnBossCastleLemmy::at(this).set_unk_fe4(0);
        DaEnBossCastleLemmy::at(this).set_unk_fe8(0);
        platform::write_u32(this + DaEnBossCastleLemmy::OFFSET_EFFECT_EC4, 0x8031_0ED8);
        platform::write_u32(this + DaEnBossCastleLemmy::OFFSET_VPTR, crate::platform::rel(0x80C5_AD98));
        platform::call1(0x802D_7AA0, (this + DaEnBossCastleLemmy::OFFSET_EFFECT_1008) as u32);
        DaEnBossCastleLemmy::at(this).set_unk_111c(0);
        DaEnBossCastleLemmy::at(this).set_unk_1120(0);
        DaEnBossCastleLemmy::at(this).set_unk_1124(0);
        DaEnBossCastleLemmy::at(this).set_unk_1125(0);
        DaEnBossCastleLemmy::at(this).set_unk_1128(0);
        DaEnBossCastleLemmy::at(this).set_unk_112c(0);
        platform::write_u32(this + DaEnBossCastleLemmy::OFFSET_EFFECT_1008, 0x8031_0ED8);
    }
    this
}

/// Destroys the 0x1138-byte boss object.
///
/// The sub-object at `+0xEC4` is reset to vtable `0x80329958` and torn down
/// with `0x8016D4B0`/`0x802D7B20`, then the object is released with
/// `0x800A8B10` and, when `free_it > 0`, `0x80162920`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c06c90`, address `0x80C06C90`, size 152 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06c90_FUN_80c06c90.c`.
///
/// # Arguments
/// * `this` - object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Writes the sub-object vtable, calls `0x8016D4B0`, `0x802D7B20`,
/// `0x800A8B10` and optionally `0x80162920`.
///
/// # Safety
/// `this` must be null or a live object from [`da_en_boss_castle_lemmy_c_class_init`].
///
/// # Confidence
/// high - the store and both teardown calls match the sibling destructors;
/// only `0x8016D4B0` is printed without its receiver.
pub unsafe fn destroy_boss_object_80c06c90(this: usize, free_it: i32) -> usize {
    if this != 0 {
        let sub = this + DaEnBossCastleLemmy::OFFSET_EFFECT_EC4;
        platform::write_u32(sub, 0x8032_9958);
        // observed: the export prints this call with no argument; the receiver
        // is the sub-object address passed in `r3`.
        platform::call1(0x8016_D4B0, sub as u32);
        platform::call2(0x802D_7B20, sub as u32, 0);
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Spawns three small effects around the object's `+0xE84..+0xE8C` position.
///
/// The first two calls use id `0x1F` and store their results at `+0xFF0` and
/// `+0xFF4`; the third uses id `0x20` and discards the handle. The z word of
/// every position comes from the same constant `0x80C57390`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c06eb0`, address `0x80C06EB0`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06eb0_FUN_80c06eb0.c`.
///
/// # Arguments
/// * `actor` - owner; reads `+0xE84/+0xE88/+0xE8C`.
///
/// # Side effects
/// Calls the effect factory `0x80064610` three times and writes `+0xFF0` and
/// `+0xFF4`.
///
/// # Safety
/// `actor` must be valid and the effect factory must accept the five-argument
/// form printed by the export.
///
/// # Confidence
/// high - ids, offsets and store order are exact.
pub unsafe fn spawn_three_side_actors_80c06eb0(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x80C5_8590));
    let x = DaEnBossCastleLemmy::at(actor).anchor_x();
    let y = DaEnBossCastleLemmy::at(actor).anchor_y();
    let z = DaEnBossCastleLemmy::at(actor).anchor_z();
    let side = platform::read_f32(crate::platform::rel(0x80C5_738C)) * scale;
    let zero = platform::read_f32(crate::platform::rel(0x80C5_7390));

    // observed: `addi r5,r1,0x18`, `0x24` and `8` for the three calls;
    // 0x80064610 keeps each slot's address in `0x80429D98`.
    let mut first = crate::platform::GuestLocal::at_frame(0x18, [
        platform::read_f32(crate::platform::rel(0x80C5_739C)) * scale + x,
        -side + y,
        zero + z,
    ]);
    let mut second = crate::platform::GuestLocal::at_frame(0x24, [
        platform::read_f32(crate::platform::rel(0x80C5_73A0)) * scale + x,
        first[1],
        first[2],
    ]);
    let effect = platform::call5(0x8006_4610, 0x1F, 0, first.as_mut_ptr() as u32, 0, 0);
    DaEnBossCastleLemmy::at(actor).set_effect_ff0(effect);
    let effect = platform::call5(0x8006_4610, 0x1F, 0, second.as_mut_ptr() as u32, 0, 0);
    DaEnBossCastleLemmy::at(actor).set_effect_ff4(effect);
    // observed: the third point reloads +0xE84/+0xE88/+0xE8C after the two spawns.
    let mut third = crate::platform::GuestLocal::at_frame(8, [
        zero + DaEnBossCastleLemmy::at(actor).anchor_x(),
        -side + DaEnBossCastleLemmy::at(actor).anchor_y(),
        zero + DaEnBossCastleLemmy::at(actor).anchor_z(),
    ]);
    platform::call5(0x8006_4610, 0x20, 0, third.as_mut_ptr() as u32, 0, 0);
}

/// Steps a 16-bit heading toward a target and reports whether it overshot.
///
/// `// observed:` the difference is formed modulo 2^32, converted with the
/// `0x43300000` idiom and bias `0x80C573B0`, multiplied by the rate and added
/// to the heading. The return value is true when the magnitude after the step
/// is below `0x80C573BC`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c077c0`, address `0x80C077C0`, size 168 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c077c0_FUN_80c077c0.c`.
///
/// # Arguments
/// * `rate` - fraction of the remaining difference applied this call.
/// * `_actor` - unused by the export.
/// * `heading` - pointer to the signed 16-bit heading.
/// * `target` - target heading as a 32-bit value.
///
/// # Returns
/// `true` when the signed magnitude is below the threshold at
/// `0x80C573BC`.
///
/// # Side effects
/// Writes the updated heading through `heading`.
///
/// # Safety
/// `heading` must point to a writable `i16`.
///
/// # Confidence
/// high - the whole body is one arithmetic chain; the bias and threshold are
/// read from their original data addresses.
pub unsafe fn step_heading_toward_target_80c077c0(rate: f64, _actor: usize, heading: usize, target: i32) -> bool {
    let current = read_i16(heading) as i32;
    let delta = u32_to_f64(((target - current) as u32) ^ 0x8000_0000, crate::platform::rel(0x80C5_73B0));
    let magnitude = delta as f32;
    let within = magnitude <= platform::read_f32(crate::platform::rel(0x80C5_7390));
    // observed: `fmuls` (rounded to single) before `fctiwz`.
    let step = ((magnitude as f64 * rate) as f32) as i32 as i16;
    platform::write_u16(heading, current.wrapping_add(step as i32) as u16);
    let signed = if within { -magnitude } else { magnitude };
    signed < platform::read_f32(crate::platform::rel(0x80C5_73BC))
}

/// Releases an object without the base teardown used by its siblings.
///
/// Unlike the later release wrappers, this body has **no** `0x8015F800` call:
/// it only tests `this` and `free_it` and then calls the allocator release.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c06c50`, address `0x80C06C50`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c06c50_FUN_80c06c50.c`.
///
/// # Arguments
/// * `this` - object to release, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged; the caller can chain the release with a store.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0` and `free_it > 0`.
///
/// # Safety
/// `this` must be null or a block that the allocator accepts.
///
/// # Confidence
/// high - the export prints `0x802B9280` without an argument, and the
/// disassembly at `0x80C06C74` shows `r3` still holding `param_1`.
pub unsafe fn free_when_flagged_80c06c50(this: usize, free_it: i32) -> usize {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// The base teardown `0x8015F800(this, 0)` runs whenever `this` is non-null;
/// the allocator release `0x802B9280` runs only for a positive `free_it`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c09cc0`, address `0x80C09CC0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c09cc0_FUN_80c09cc0.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free_it > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - the comma expression and the two guards are literal; the callee
/// roles follow the already-translated [`clear_state_object_80c046d0`].
pub unsafe fn destroy_object_80c09cc0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Resolves five `+0x30` links and recurses on the next one.
///
/// Each probed node is tested with [`chain_probe`] (`(*(node + 0x30))->slot
/// +0x0C`). The first node whose probe returns nonzero is returned. When all
/// five probes return zero the helper recurses on `*(node + 0x30)` of the last
/// probed node, so the recursion continues with the sixth link.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c09ed0`, address `0x80C09ED0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c09ed0_FUN_80c09ed0.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the five unrolled probes, the recursive argument and the returned
/// node are literal; the probe itself is the wave-3 [`chain_probe`] shape.
pub unsafe fn find_pending_chain_node_80c09ed0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c09ed0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C0_9ED0u32), || find_pending_chain_node_80c09ed0(Rec80c09ed0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Both strings are cut at the first `:` (`0x3A`); the candidate side advances
/// only when a delimiter exists, the object side always advances. The two
/// remainders are then compared with `0x802E1AB4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c09fb0`, address `0x80C09FB0`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c09fb0_FUN_80c09fb0.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - the byte flow is literal; `0x802E1C40`/`0x802E1AB4` are named as
/// `strchr`/`strcmp` from their calling shape only.
pub unsafe fn compare_name_suffix_80c09fb0(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// The last seven `0x8015F800` release wrappers
// ---------------------------------------------------------------------------
//
// All seven bodies are the same three-part shape already documented in
// `destroy_sub_object_80c067c0`: test the object, run the base teardown `0x8015F800(object, 0)`
// and release the block with `0x802B9280` only when `free_it > 0`. They return
// `this` unchanged. The 92-byte variants differ from the 88-byte ones only in
// alignment padding.

/// Destroys one state object through `0x8015F800`, then releases it if asked.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c09d20`, address `0x80C09D20`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c09d20_FUN_80c09d20.c`.
///
/// # Arguments
/// * `this` - state object to destroy; may be null.
/// * `free_it` - when positive, also release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`; may call the allocator release `0x802B9280`.
///
/// # Safety
/// `this` must be null or an object accepted by `0x8015F800`.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn destroy_state_object_80c09d20(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0a070`, address `0x80C0A070`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a070_FUN_80c0a070.c`.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c0a070(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0a0a0`, address `0x80C0A0A0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a0a0_FUN_80c0a0a0.c`.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c0a0a0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the fixed address of the module-image word `DAT_80c6fcb4`.
///
/// `// inferred:` first of the 7-entry 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0`; the previous inventory entry is `FUN_80c09d20`
/// at `0x80C09D20` (92 bytes); the next is `FUN_80c09d90` at `0x80C09D90` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c09d80` at `0x80C09D80` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09d80_FUN_80c09d80.c`
///
/// # Returns
/// `0x80C6FCB4`, the address of `DAT_80c6fcb4`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6fcb4_80c09d80() -> usize {
    crate::platform::rel(0x80C6_FCB4)
}

/// Returns the fixed address of the module-image word `DAT_80c6fd34`.
///
/// `// inferred:` entry 2 of 7 in the 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0` (head: [`get_static_80c6fcb4_80c09d80`]).
///
/// # Original
/// - Ghidra: `FUN_80c09d90` at `0x80C09D90` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09d90_FUN_80c09d90.c`
///
/// # Returns
/// `0x80C6FD34`, the address of `DAT_80c6fd34`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6fd34_80c09d90() -> usize {
    crate::platform::rel(0x80C6_FD34)
}

/// Returns the fixed address of the module-image word `DAT_80c6fcf4`.
///
/// `// inferred:` entry 3 of 7 in the 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0` (head: [`get_static_80c6fcb4_80c09d80`]).
///
/// # Original
/// - Ghidra: `FUN_80c09da0` at `0x80C09DA0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09da0_FUN_80c09da0.c`
///
/// # Returns
/// `0x80C6FCF4`, the address of `DAT_80c6fcf4`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6fcf4_80c09da0() -> usize {
    crate::platform::rel(0x80C6_FCF4)
}

/// Returns the fixed address of the module-image word `DAT_80c6fc74`.
///
/// `// inferred:` entry 4 of 7 in the 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0` (head: [`get_static_80c6fcb4_80c09d80`]).
///
/// # Original
/// - Ghidra: `FUN_80c09db0` at `0x80C09DB0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09db0_FUN_80c09db0.c`
///
/// # Returns
/// `0x80C6FC74`, the address of `DAT_80c6fc74`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6fc74_80c09db0() -> usize {
    crate::platform::rel(0x80C6_FC74)
}

/// Returns the fixed address of the module-image word `DAT_80c6fa74`.
///
/// `// inferred:` entry 5 of 7 in the 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0` (head: [`get_static_80c6fcb4_80c09d80`]).
///
/// # Original
/// - Ghidra: `FUN_80c09dc0` at `0x80C09DC0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09dc0_FUN_80c09dc0.c`
///
/// # Returns
/// `0x80C6FA74`, the address of `DAT_80c6fa74`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6fa74_80c09dc0() -> usize {
    crate::platform::rel(0x80C6_FA74)
}

/// Returns the fixed address of the module-image word `DAT_80c6fa34`.
///
/// `// inferred:` entry 6 of 7 in the 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0` (head: [`get_static_80c6fcb4_80c09d80`]).
///
/// # Original
/// - Ghidra: `FUN_80c09dd0` at `0x80C09DD0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09dd0_FUN_80c09dd0.c`
///
/// # Returns
/// `0x80C6FA34`, the address of `DAT_80c6fa34`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6fa34_80c09dd0() -> usize {
    crate::platform::rel(0x80C6_FA34)
}

/// Returns the fixed address of the module-image word `DAT_80c6f9f4`.
///
/// `// inferred:` entry 7 of 7 in the 12-byte constant-return run at
/// `0x80C09D80..0x80C09DE0` (head: [`get_static_80c6fcb4_80c09d80`]).
///
/// # Original
/// - Ghidra: `FUN_80c09de0` at `0x80C09DE0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c09de0_FUN_80c09de0.c`
///
/// # Returns
/// `0x80C6F9F4`, the address of `DAT_80c6f9f4`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c6f9f4_80c09de0() -> usize {
    crate::platform::rel(0x80C6_F9F4)
}
