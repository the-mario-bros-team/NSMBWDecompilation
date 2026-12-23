//! `daEnBossCastleIggy_c`: 46 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c00500This, Rec80c04930Node, RecDaEnBossCastleIggyUnkE80, RecDaEnBossCastleIggyUnkE84, RecResultOf80064610IggyCastle};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossCastleIggy};
use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Castle Iggy sled actor: transform, effects and damage (0x80C00D50..0x80C012E0)
// ---------------------------------------------------------------------------
//
// `// inferred:` the clip names `sled_wait`, `sled_prov`, `sled_quickstA/B`,
// `sled_damage_down*` and the effect names `Wm_ig_dizzy` / `Wm_ob_witchcraft`
// identify this family as the Castle Iggy sled fight. The rider/sled sub-object
// pointers at `+0xE80`/`+0xE84` are exact; their roles are inferred from the
// fields they expose.

/// Copies the rider's x, advances the offset accumulator and rebuilds y.
///
/// The actor's x is replaced by the x of the object at `+0xE80`. The helper
/// `0x800E81E0` advances the accumulator at `+0xF5C`, `0x800E85A0` converts it
/// to a vertical offset against the buffer at `+0xEB0`, and the result is added
/// to the rider's height at `+0x6E8`. z is forced to the constant at
/// `0x80C57228`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00d50`, address `0x80C00D50`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00d50_FUN_80c00d50.c`.
///
/// # Arguments
/// * `actor` - sled actor whose rider object is live.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0xB4`; calls `0x800E81E0` and `0x800E85A0`.
///
/// # Safety
/// `actor` and the rider pointer at `actor+0xE80` must be valid.
///
/// # Confidence
/// high - every load, store and call is present; only the accumulator's
/// internal meaning is inferred.
pub unsafe fn follow_spawned_actor_with_y_offset_80c00d50(actor: usize) {
    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(RecDaEnBossCastleIggyUnkE80::at(rider).unk_6e4()));

    platform::call1(0x800E_81E0, (actor + DaEnBossCastleIggy::OFFSET_UNK_F5C) as u32);
    let offset = call_f64_f64_u32(
        0x800E_85A0,
        DaEnBossCastleIggy::at(actor).unk_f5c() as f64,
        (actor + DaEnBossCastleIggy::OFFSET_UNK_EB0) as u32,
    );

    let rider_y = RecDaEnBossCastleIggyUnkE80::at(rider).unk_6e8();
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7228))));
    DBaseActor::at(actor as usize).pos().set_y((rider_y as f64 + offset) as f32);
}

/// Plays the shared sled "hurt" reaction.
///
/// Resets the offset accumulator with the rate at `0x80C5722C` and asks the
/// animation controller at `+0x544` to play clip `0x566`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00ea0`, address `0x80C00EA0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00ea0_FUN_80c00ea0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Calls `0x800E81C0` and animation-controller slot `+0x24`.
///
/// # Safety
/// `actor+0xF5C` and the controller at `actor+0x544` must be initialized.
///
/// # Confidence
/// high - exact call sequence and constants.
pub unsafe fn restart_offset_anim_and_play_sound_566_80c00ea0(actor: usize) {
    call_f64_2(
        0x800E_81C0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + DaEnBossCastleIggy::OFFSET_UNK_F5C) as u32,
        0,
    );
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x566, 0);
}

/// Spawns the `Wm_ig_dizzy` effect at the model's current transform.
///
/// The model is reset, the effect argument block is read from `0x80168230`
/// and its third word is overwritten with `0x80C57230`, then the effect
/// controller at `+0xD44` is called through slot `+0xA0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00ff0`, address `0x80C00FF0`, size 124 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00ff0_FUN_80c00ff0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Calls `0x8016A1A0`, `0x80168230` and effect slot `+0xA0`.
///
/// # Safety
/// The model at `actor+0x604` and the effect object at `actor+0xD44` must be
/// initialized.
///
/// # Confidence
/// medium - the call and stores are exact; the argument block's third word is
/// an inferred scale/colour component.
pub unsafe fn spawn_dizzy_effect_80c00ff0(actor: usize) {
    platform::call2(0x8016_A1A0, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, 0);

    let mut effect = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call3(
        0x8016_8230,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        0,
        effect.as_mut_ptr() as u32,
    );
    effect[2] = platform::read_u32(crate::platform::rel(0x80C5_7230));

    vcall6(
        actor + DaEnBossCastleIggy::OFFSET_UNK_D44,
        0xA0,
        (actor + DaEnBossCastleIggy::OFFSET_UNK_D44) as u32,
        crate::platform::rel(0x80C5_94CC), // s_Wm_ig_dizzy
        0,
        effect.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Rebuilds the model transform from the actor position and Euler angles.
///
/// The position and the three 16-bit angles at `+0x100..+0x104` are copied to
/// the stack, `0x80064AF0` applies them, and the result is written into the
/// transform at `+0x7C` three times: once for the heading, once for the pitch
/// (against `0x80C5721C`) and once for roll (against `0x80C57220`). The model
/// is then given the new transform and a copy of `+0xDC`, and reset.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c01120`, address `0x80C01120`, size 308 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c01120_FUN_80c01120.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Calls `0x80064AF0`, `0x801C0BD0`, `0x801C0540`, `0x8016EDD0`,
/// `0x8016ECB0`, `0x8016EEF0`, `0x8016A170`, `0x8016A150`, `0x8016A1A0`.
///
/// # Safety
/// `actor+0x7C` must be a writable transform and `actor+0x604` a live model.
///
/// # Confidence
/// high - the stack arrays, call order and stores match the export exactly;
/// only the two matrix-builder prototypes are inferred from their arguments.
pub unsafe fn rebuild_model_transform_80c01120(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor as usize).pos().x(),
        DBaseActor::at(actor as usize).pos().y(),
        DBaseActor::at(actor as usize).pos().z(),
    ]);
    let rotation = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor as usize).angle().x() as u16),
        (DBaseActor::at(actor as usize).angle().y() as u16),
        (DBaseActor::at(actor as usize).angle().z() as u16),
    ]);

    platform::call3(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1,
    );

    call_fff_u(
        0x801C_0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = rotation[1];
    platform::call2(
        0x8016_EDD0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_mut_ptr() as u32,
    );

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call_fff_u(
        0x801C_0BD0,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_721C)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        matrix.as_mut_ptr() as u32,
    );
    platform::call3(
        0x801C_0540,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        matrix.as_ptr() as u32,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    angle[0] = rotation[0];
    platform::call2(
        0x8016_ECB0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_mut_ptr() as u32,
    );

    let mut matrix2 = crate::platform::GuestLocal::new( [0u32; 12]);
    call_fff_u(
        0x801C_0BD0,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_7220)) as f64,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        matrix2.as_mut_ptr() as u32,
    );
    platform::call3(
        0x801C_0540,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        matrix2.as_ptr() as u32,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    angle[0] = rotation[2];
    platform::call2(
        0x8016_EEF0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_mut_ptr() as u32,
    );

    platform::call2(0x8016_A170, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    platform::call2(0x8016_A150, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    platform::call2(0x8016_A1A0, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, 0);
}

/// Plays the `Wm_ob_witchcraft` effect and starts its animation.
///
/// Reads the rider position from `+0xE84`, spawns the effect through the
/// object at `+0xF78` (slot `+0xA0`), samples two float values from the rider
/// with `0x8070C320`, and forwards them to effect slots `+0x74` and `+0x2C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c012e0`, address `0x80C012E0`, size 216 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c012e0_FUN_80c012e0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Spawns an effect, samples the rider twice, starts the effect animation.
///
/// # Safety
/// `actor+0xE84` must point to the rider and `actor+0xF78` to the effect
/// controller.
///
/// # Confidence
/// medium - the effect name, slot offsets and call order are exact; the two
/// sampled values' meaning is inferred.
pub unsafe fn play_witchcraft_effect_80c012e0(actor: usize) {
    let rider = DaEnBossCastleIggy::at(actor).unk_e84() as usize;

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = DBaseActor::at(rider).pos().x();
    position[1] = DBaseActor::at(rider).pos().y();
    position[2] = platform::read_f32(crate::platform::rel(0x80C5_7230));

    vcall6(
        actor + DaEnBossCastleIggy::OFFSET_EFFECT,
        0xA0,
        (actor + DaEnBossCastleIggy::OFFSET_EFFECT) as u32,
        crate::platform::rel(0x80C5_94D8), // s_Wm_ob_witchcraft
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut args = crate::platform::GuestLocal::new( [0f32; 3]);
    args[0] = call_f32_1(crate::platform::rel(0x8070_C320), rider as u32);
    args[1] = call_f32_1(crate::platform::rel(0x8070_C320), rider as u32);
    args[2] = platform::read_f32(crate::platform::rel(0x80C5_722C));

    let vtable = DaEnBossCastleIggy::at(actor).effect() as usize;
    let function = platform::read_u32(vtable + 0x74) as usize;
    platform::call4(
        function,
        (actor + DaEnBossCastleIggy::OFFSET_EFFECT) as u32,
        args.as_ptr() as u32,
        0,
        3,
    );
    vcall_f64_2(
        actor + DaEnBossCastleIggy::OFFSET_EFFECT,
        0x2C,
        platform::read_f32(crate::platform::rel(0x80C5_7234)) as f64,
        (actor + DaEnBossCastleIggy::OFFSET_EFFECT) as u32,
        3,
    );
}

/// Repeats the sled wait action and re-checks the rider's hurt flag.
///
/// Sends action `0xD4` with the string at `0x80C6C958`, resyncs the transform
/// through [`follow_spawned_actor_with_y_offset_80c00d50`], and re-enters [`restart_offset_anim_and_play_sound_566_80c00ea0`] when the rider's flag
/// at `+0x6F8` is set.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c013e0`, address `0x80C013E0`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c013e0_FUN_80c013e0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Calls action slot `+0xD4`, [`follow_spawned_actor_with_y_offset_80c00d50`] and possibly [`restart_offset_anim_and_play_sound_566_80c00ea0`].
///
/// # Safety
/// `actor` must be a live sled actor.
///
/// # Confidence
/// high - exact sequence; the action string's text is not in the export.
pub unsafe fn da_en_boss_castle_iggy_execute_state_driving_st(actor: usize) {
    vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_C958));
    platform::in_frame(crate::platform::rel(0x80C0_0D50u32), || follow_spawned_actor_with_y_offset_80c00d50(actor));

    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    if RecDaEnBossCastleIggyUnkE80::at(rider).unk_6f8() != 0 {
        platform::in_frame(crate::platform::rel(0x80C0_0EA0u32), || restart_offset_anim_and_play_sound_566_80c00ea0(actor));
    }
}

/// Poses the model on the `sled_wait` clip and stops all movement.
///
/// Looks up `sled_wait` on the model root at `+0x600`, binds it through
/// `0x801651F0` with flag 0, applies the two blend values, writes the stop
/// constant `0x80C571F8` to `+0xE8/+0xEC/+0xF0`, and plays clip `0x49B`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c01440`, address `0x80C01440`, size 168 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c01440_FUN_80c01440.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Binds an animation clip and overwrites the three float fields at
/// `+0xE8..+0xF0`.
///
/// # Safety
/// The model root, model and animation objects must be initialized.
///
/// # Confidence
/// high - exact clip name, flags and stores.
pub unsafe fn da_en_boss_castle_iggy_initialize_state_driving(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_94EC)));
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let stop = platform::read_f32(crate::platform::rel(0x80C5_71F8));
    DBaseActor::at(actor as usize).speed().set_x(stop);
    DBaseActor::at(actor as usize).speed().set_y(stop);
    DBaseActor::at(actor as usize).speed().set_z(stop);

    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x49B, 0);
}

/// Per-frame chase/attack state that chooses between three follow-up actions.
///
/// After the model update, transform sync and hurt re-entry, the actor's facing
/// is refreshed from `0x80096240` when `+0xF6C` is set. The class slot `+0x480`
/// and `0x800AA400` run every frame. The function then evaluates
/// `0x80C00B30(actor)`, the 16-bit counters at `+0xEAC`, and virtual slot
/// `+0x0C` of the object at `+0x5F8`: a hit sends `0x80C6C998`, a miss sends
/// `0x80C6CA54`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c01500`, address `0x80C01500`, size 324 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c01500_FUN_80c01500.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Per-frame model update, action selection, and a probe through
/// `*(actor+0x5F8)` slot `+0x0C`.
///
/// # Safety
/// `actor+0x5F8` must hold a valid object with a vtable.
///
/// # Confidence
/// medium - the branch structure is exact, but `0x80C00B30` is untranslated and
/// the probe's return meaning is inferred from the two action strings.
pub unsafe fn da_en_boss_castle_iggy_execute_state_driving(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::in_frame(crate::platform::rel(0x80C0_0D50u32), || follow_spawned_actor_with_y_offset_80c00d50(actor));

    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    if RecDaEnBossCastleIggyUnkE80::at(rider).unk_6f8() != 0 {
        platform::in_frame(crate::platform::rel(0x80C0_0EA0u32), || restart_offset_anim_and_play_sound_566_80c00ea0(actor));
        vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_C9D8));
    }

    if DaEnBossCastleIggy::at(actor).follow_facing() != 0 {
        let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);
        DActor::at(actor as usize).set_facing(facing as u8);
    }

    vcall1(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0x480, actor as u32);
    platform::call1(0x800A_A400, actor as u32);

    let mut hit = platform::call1(crate::platform::rel(0x80C0_0B30), actor as u32);
    if hit == 0
        || DaEnBossCastleIggy::at(actor).damage_timer() != 0
        || vcall0(DEnBoss::at(actor).hit_points() as usize, 0x0C) != 0
    {
        hit = platform::call1(crate::platform::rel(0x80C0_0B30), actor as u32);
        if hit != 0 && DaEnBossCastleIggy::at(actor).damage_cooldown() == 0 {
            vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_C998));
        }
    } else {
        vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_CA54));
    }
}

/// Poses the model on `sled_prov` and plays clip `0x49C`.
///
/// Same bind ritual as [`da_en_boss_castle_iggy_initialize_state_driving`], with flag 1 and no velocity write.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c01650`, address `0x80C01650`, size 144 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c01650_FUN_80c01650.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Binds an animation clip and plays sound/animation id `0x49C`.
///
/// # Safety
/// The model root, model and animation objects must be initialized.
///
/// # Confidence
/// high - exact clip name, flag and id.
pub unsafe fn da_en_boss_castle_iggy_initialize_state_funny_action(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_94F8)));
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x49C, 0);
}

/// Advances the two 16-bit sled damage timers.
///
/// `+0xEAC` grows by `0x80C571C8 * 0x80C57238` and `+0xEAE` is reloaded from
/// `0x80C571CC`. Both values are truncated through `int` before the 16-bit
/// store, matching the export.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c016e0`, address `0x80C016E0`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c016e0_FUN_80c016e0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Writes `+0xEAC` and `+0xEAE` only.
///
/// # Safety
/// `actor` must be readable and writable.
///
/// # Confidence
/// high - the conversion idiom and both stores are exact.
pub unsafe fn da_en_boss_castle_iggy_finalize_state_funny_action(actor: usize) {
    let converted = u32_to_f64(DaEnBossCastleIggy::at(actor).damage_timer() as u32, crate::platform::rel(0x80C5_7240));
    let delta = platform::read_f32(crate::platform::rel(0x80C5_71C8)) * platform::read_f32(crate::platform::rel(0x80C5_7238));

    let reload = platform::read_f32(crate::platform::rel(0x80C5_71CC)) as i32 as i16;
    DaEnBossCastleIggy::at(actor).set_damage_cooldown(reload as u16);

    let next = (converted as f32 + delta) as i32 as i16;
    DaEnBossCastleIggy::at(actor).set_damage_timer(next as u16);
}

/// Continues the sled attack until the current clip finishes.
///
/// Runs the model update, transform sync and hurt re-entry, refreshes facing
/// from `0x80096240`, then sends the end action `0x80C6C918` when
/// `0x80169020` reports the clip finished.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c01750`, address `0x80C01750`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c01750_FUN_80c01750.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Per-frame updates and one possible action dispatch.
///
/// # Safety
/// `actor` must be a live sled actor with its model/animation objects.
///
/// # Confidence
/// high - exact call order and branch.
pub unsafe fn da_en_boss_castle_iggy_execute_state_funny_action(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::in_frame(crate::platform::rel(0x80C0_0D50u32), || follow_spawned_actor_with_y_offset_80c00d50(actor));

    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    if RecDaEnBossCastleIggyUnkE80::at(rider).unk_6f8() != 0 {
        platform::in_frame(crate::platform::rel(0x80C0_0EA0u32), || restart_offset_anim_and_play_sound_566_80c00ea0(actor));
    }

    if DaEnBossCastleIggy::at(actor).follow_facing() != 0 {
        let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);
        DActor::at(actor as usize).set_facing(facing as u8);
    }

    vcall1(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0x480, actor as u32);
    platform::call1(0x800A_A400, actor as u32);

    if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0 {
        vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_C918));
    }
}

/// Selects and binds the quick-step clip for the current facing.
///
/// Reads the rider's side through `0x8070A6E0`; if it differs from the byte at
/// `+0x348` the actor uses `sled_quickstA`, otherwise `sled_quickstB`. After
/// binding, the facing byte is refreshed through `0x80096240`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c01810`, address `0x80C01810`, size 172 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c01810_FUN_80c01810.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Binds one of two clips and writes `+0x348`.
///
/// # Safety
/// The rider and the model objects must be initialized.
///
/// # Confidence
/// high - both names, the comparison and the stores are exact.
pub unsafe fn da_en_boss_castle_iggy_initialize_state_topple(actor: usize) {
    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    let side = platform::call1(crate::platform::rel(0x8070_A6E0), rider as u32);

    let mut name = crate::platform::rel(0x80C5_9504u32); // s_sled_quickstB
    if DActor::at(actor as usize).facing() as u32 != side {
        name = crate::platform::rel(0x80C5_9514); // s_sled_quickstA
    }

    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, name));
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    DActor::at(actor as usize).set_facing(facing as u8);
}

/// Ends the sled quick-step and re-checks the hit result.
///
/// Runs the transform sync and hurt checks, sends `0x80C6C958` when the clip
/// ends, and sends `0x80C6CA54` when `0x80C00B30(actor)` reports a contact and
/// the timer at `+0xEAC` is zero.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c018d0`, address `0x80C018D0`, size 220 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c018d0_FUN_80c018d0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Per-frame updates and up to two action dispatches.
///
/// # Safety
/// `actor` must be a live sled actor.
///
/// # Confidence
/// medium - the flow is exact; `0x80C00B30` remains untranslated, so its
/// return is used only as the export uses it.
pub unsafe fn da_en_boss_castle_iggy_execute_state_topple(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::in_frame(crate::platform::rel(0x80C0_0D50u32), || follow_spawned_actor_with_y_offset_80c00d50(actor));

    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    if RecDaEnBossCastleIggyUnkE80::at(rider).unk_6f8() != 0 {
        platform::in_frame(crate::platform::rel(0x80C0_0EA0u32), || restart_offset_anim_and_play_sound_566_80c00ea0(actor));
    }

    vcall1(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0x480, actor as u32);
    platform::call1(0x800A_A400, actor as u32);

    if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0 {
        vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_C958));
    }

    if platform::call1(crate::platform::rel(0x80C0_0B30), actor as u32) != 0
        && DaEnBossCastleIggy::at(actor).damage_timer() == 0
    {
        vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_CA54));
    }
}

/// Enters the sled damage-down reaction.
///
/// Binds `sled_damage_down`, sets the rider's `+0x6EC` flag, probes virtual
/// slot `+0x14` of the object at `+0x5F8` and sets `+0x6ED` when the probe is
/// non-zero. The state becomes 1, the heading is cleared and the 300-frame
/// timer at `+0x500` is armed.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c02770`, address `0x80C02770`, size 196 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c02770_FUN_80c02770.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Binds a clip, writes rider flags, state, heading and timer.
///
/// # Safety
/// `actor+0xE84` and `actor+0x5F8` must hold valid objects.
///
/// # Confidence
/// medium - the stores are exact; the two virtual-probe semantics are inferred
/// from the sibling damage handlers.
pub unsafe fn da_en_boss_castle_iggy_initialize_state_upside_down(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_9524)));
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let rider = DaEnBossCastleIggy::at(actor).unk_e84() as usize;
    RecDaEnBossCastleIggyUnkE84::at(rider).set_unk_6ec(1);

    if vcall0(DEnBoss::at(actor).hit_points() as usize, 0x14) != 0 {
        RecDaEnBossCastleIggyUnkE84::at(rider).set_unk_6ed(1);
    }

    DActor::at(actor as usize).set_action_state(1);
    DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    DEn::at(actor).set_timer_0(300);
}

/// Three-state sled damage/wait/recovery sequence.
///
/// State 1 waits for `sled_damage_down` to finish and switches to
/// `sled_damage_down_wait`. State 2 runs the rider's dizzy effect and, once the
/// rider's `+0x791` flag and the `+0x500` timer are clear, switches to
/// `sled_damage_up`, plays id `0x50C` and advances to state 3. State 3 plays id
/// `0x49D` when `0x801690E0` fires, invokes class slot `+0x9C`, and sends
/// `0x80C6C918` when the final clip ends.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c02850`, address `0x80C02850`, size 492 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c02850_FUN_80c02850.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Per-frame model update plus three animation transitions.
///
/// # Safety
/// All model, rider and controller objects must be live.
///
/// # Confidence
/// high - state numbers, clip names, ids and branch conditions are exact.
pub unsafe fn da_en_boss_castle_iggy_execute_state_upside_down(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::in_frame(crate::platform::rel(0x80C0_0D50u32), || follow_spawned_actor_with_y_offset_80c00d50(actor));

    let rider = DaEnBossCastleIggy::at(actor).unk_e80() as usize;
    if RecDaEnBossCastleIggyUnkE80::at(rider).unk_6f8() != 0 {
        platform::in_frame(crate::platform::rel(0x80C0_0EA0u32), || restart_offset_anim_and_play_sound_566_80c00ea0(actor));
    }

    match DActor::at(actor as usize).action_state() as i32 {
        1 => {
            if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new(
                    platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_9538)));
                platform::call4(
                    0x8016_51F0,
                    (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
                    (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
                    (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
                    (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
                    (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
                );
                DActor::at(actor as usize).set_action_state(2);
            }
        }
        2 => {
            platform::in_frame(crate::platform::rel(0x80C0_0FF0u32), || spawn_dizzy_effect_80c00ff0(actor));
            let rider2 = DaEnBossCastleIggy::at(actor).unk_e84() as usize;
            if RecDaEnBossCastleIggyUnkE84::at(rider2).unk_791() == 0
                && DEn::at(actor).timer_0() == 0
            {
                let mut clip = crate::platform::GuestLocal::new(
                    platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_9550)));
                platform::call4(
                    0x8016_51F0,
                    (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
                    (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
                    (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
                    (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
                    (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
                );
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x50C, 0);
                DActor::at(actor as usize).set_action_state(3);
            }
        }
        3 => {
            if call_f64_1(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x80C5_7264)) as f64,
                (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            ) != 0
            {
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x49D, 0);
                vcall1(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0x9C, actor as u32);
            }
            if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0 {
                vcall2(actor + DaEnBossCastleIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_C918));
            }
        }
        _ => {}
    }
}

/// Stops the sled's active effect and resets its effect object.
///
/// Calls the no-argument helper `0x800AE500`, then resets the object at
/// `+0x148` through `0x8008C330`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c02b20`, address `0x80C02B20`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c02b20_FUN_80c02b20.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Calls `0x800AE500` and `0x8008C330`.
///
/// # Safety
/// `actor+0x148` must be an initialized effect object.
///
/// # Confidence
/// high - exact calls and target offset.
pub unsafe fn da_en_boss_castle_iggy_finalize_state_demo_wait(actor: usize) {
    platform::call0(0x800A_E500);
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);
}

/// Two-state sled follow-up: effect spawn then hit-confirm.
///
/// State 1 plays the witchcraft effect through [`play_witchcraft_effect_80c012e0`], then asks the
/// rider's object at `+0x394` for its linked object (slot `+0x28`) and tests
/// that object's slot `+0x18` against `0x8082F6F0`; a match advances the state.
/// State 2 scales the rider's byte at `+0x61C` by `0x80C57268` and forwards it
/// to `0x800B95B0` at `+0x674`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c02dc0`, address `0x80C02DC0`, size 244 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c02dc0_FUN_80c02dc0.c`.
///
/// # Arguments
/// * `actor` - sled actor.
///
/// # Side effects
/// Writes the rider's `+0x61C` byte, advances `+0x360`, and calls
/// `0x800B95B0`.
///
/// # Safety
/// The rider's linked objects must be live; `0x8082F6F0` is compared, never
/// dereferenced.
///
/// # Confidence
/// medium - the call chain and stores are exact; the identifier comparison's
/// meaning is inferred.
pub unsafe fn da_en_boss_castle_iggy_execute_state_demo_awake_end(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::in_frame(crate::platform::rel(0x80C0_0D50u32), || follow_spawned_actor_with_y_offset_80c00d50(actor));

    match DActor::at(actor as usize).action_state() as i32 {
        1 => {
            platform::in_frame(crate::platform::rel(0x80C0_12E0u32), || play_witchcraft_effect_80c012e0(actor));

            let rider = DaEnBossCastleIggy::at(actor).unk_e84() as usize;
            // observed: `lwzu r12,0x394(r3)`: the object is embedded at `+0x394`.
            let holder = rider + RecDaEnBossCastleIggyUnkE84::OFFSET_UNK_394;
            let linked = vcall0(holder, 0x28) as usize;

            let function = object_method(linked, 0x18);
            if platform::call2(function, linked as u32, crate::platform::rel(0x8082_F6F0)) != 0 {
                DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
            }
        }
        2 => {
            let rider = DaEnBossCastleIggy::at(actor).unk_e84() as usize;
            let current = u32_to_f64(RecDaEnBossCastleIggyUnkE84::at(rider).unk_61c() as u32, crate::platform::rel(0x80C5_7240));
            let scaled = platform::read_f32(crate::platform::rel(0x80C5_7268)) * (current as f32);
            // `fctiwz` + `lwz`: a signed 32-bit conversion.
            let value = scaled as i32 as u32;

            RecDaEnBossCastleIggyUnkE84::at(rider).set_unk_61c(value as u8);
            platform::call2(0x800B_95B0, (rider + RecDaEnBossCastleIggyUnkE84::OFFSET_UNK_674) as u32, value & 0xFF);
        }
        _ => {}
    }
}

/// Selects the nearest of the four players and gates an attack by a side test.
///
/// The function stores the winner index at `+0x764` (zero when player 0 is
/// nearest). It then compares the winner relative to the actor against the
/// `-16.0`/`0.0`/`64.0` gate table and returns `1` when the side condition
/// holds.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c00b30`, address `0x80C00B30`, size 544 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00b30_FUN_80c00b30.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`mr r27,r3`) and returns the `li r3,1`/`li r3,0` word
///   the old epilogue call carried as its argument.
///
/// # Arguments
/// * `actor` - the boss actor; the incoming `r3`.
///
/// # Returns
/// `1` when the nearest player lies in the selected side band, `0` otherwise.
///
/// # Side effects
/// Writes `+0x764` and reads player positions through `0x8005F900(index)`.
///
/// # Safety
/// The four player slots must be readable (or null).
///
/// # Confidence
/// high - the distance comparison, the branch tree and all four constants are
/// literal; the exported GQR staging is a compiler spill and is not modelled.
pub unsafe fn da_en_boss_castle_iggy_fun_80_b1_d450(actor: usize) -> u32 {
    let first = platform::call1(0x8005_F900, 0) as usize;

    let mut best_x = DBaseActor::at(first).pos().x();
    let mut best_y = DBaseActor::at(first).pos().y();
    let mut best_z = DBaseActor::at(first).pos().z();

    DEnTorideKokoopa::at(actor).set_look_player_no(0);

    let mut index = 1u32;
    while index < 4 {
        let player = platform::call1(0x8005_F900, index) as usize;
        if player != 0 {
            let px = DBaseActor::at(player).pos().x();
            let py = DBaseActor::at(player).pos().y();
            let pz = DBaseActor::at(player).pos().z();

            let dx_new = DBaseActor::at(actor as usize).pos().x() - px;
            let dy_new = DBaseActor::at(actor as usize).pos().y() - py;
            let dz_new = DBaseActor::at(actor as usize).pos().z() - pz;
            let dx_best = DBaseActor::at(actor as usize).pos().x() - best_x;
            let dy_best = DBaseActor::at(actor as usize).pos().y() - best_y;
            let dz_best = DBaseActor::at(actor as usize).pos().z() - best_z;

            if dz_new * dz_new + dx_new * dx_new + dy_new * dy_new
                < dz_best * dz_best + dx_best * dx_best + dy_best * dy_best
            {
                DEnTorideKokoopa::at(actor).set_look_player_no((index as i32) as u32);
                best_x = px;
                best_y = py;
                best_z = pz;
            }
        }
        index += 1;
    }

    let owner = DaEnBossCastleIggy::at(actor).unk_e84() as usize;
    let relative_y = best_y - DBaseActor::at(actor as usize).pos().y();
    let relative_x = best_x - DBaseActor::at(actor as usize).pos().x();

    let inside;
    if RecDaEnBossCastleIggyUnkE84::at(owner).unk_6dc() == 0 {
        let mode = RecDaEnBossCastleIggyUnkE84::at(owner).unk_6e0();
        if mode.wrapping_sub(2) < 2 {
            inside = platform::read_f32(crate::platform::rel(0x80C5_7220)) < relative_y
                && relative_x < platform::read_f32(crate::platform::rel(0x80C5_71F8));
        } else if mode == 0 || mode == 5 {
            inside = relative_y < platform::read_f32(crate::platform::rel(0x80C5_7224))
                && platform::read_f32(crate::platform::rel(0x80C5_71F8)) < relative_x;
        } else {
            inside = false;
        }
    } else {
        let mode = RecDaEnBossCastleIggyUnkE84::at(owner).unk_6e0();
        if mode == 0 || mode == 5 {
            inside = platform::read_f32(crate::platform::rel(0x80C5_7220)) < relative_y
                && platform::read_f32(crate::platform::rel(0x80C5_71F8)) < relative_x;
        } else if mode.wrapping_sub(2) < 2 {
            inside = relative_y < platform::read_f32(crate::platform::rel(0x80C5_7224))
                && relative_x < platform::read_f32(crate::platform::rel(0x80C5_71F8));
        } else {
            inside = false;
        }
    }

    inside as u32
}


// ---------------------------------------------------------------------------
// Iggy actor methods and shared state destructors (0x80C046D0..0x80C04C10)
// ---------------------------------------------------------------------------

/// Shared state-object destructor: clear the base sub-object, then free if the
/// caller asked for it.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c046d0`, address `0x80C046D0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c046d0_FUN_80c046d0.c`.
///
/// # Arguments
/// * `this` - state object; null is accepted.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` (base teardown), then, when `free_it > 0`,
/// calls `0x802B9280(this)` (release).
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - control flow and constants are exact; callee roles are inferred.
pub unsafe fn clear_state_object_80c046d0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Compares the object-name text after the first `:` with a candidate name.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04a10`, address `0x80C04A10`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04a10_FUN_80c04a10.c`.
///
/// # Arguments
/// * `object` - object with a vtable; slot `+0x20` returns a C string.
/// * `name` - candidate name string.
///
/// # Returns
/// `true` when the two strings match; the comparison receives `name` after its
/// own first `:` if one exists.
///
/// # Side effects
/// Calls `0x802E1C40` twice (`:` search, `// inferred:` `strchr`) and
/// `0x802E1AB4` once (`// inferred:` `strcmp`), plus virtual slot `+0x20`.
///
/// # Safety
/// `object` must be valid and its vtable slot `+0x20` must return a readable
/// C string; `name` must be a readable C string.
///
/// # Confidence
/// medium - the call pattern is exact, but the string-helper names are inferred.
pub unsafe fn compare_name_suffix_80c04a10(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let slot = object_method(object, 0x20);
    let lhs_text = platform::call1(slot, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// StateID registrars (one per boss)
// ---------------------------------------------------------------------------

/// Registers Iggy's 18 `daEnBossCastleIggy_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c03880`, address `0x80C03880`, size 3,660 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c03880_FUN_80c03880.c`.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Registers five 0x30-byte states with vtable `0x80C5A200` and runner
/// [`clear_state_object_80c046d0`], twelve 0x34-byte action states with vtable `0x80C5A1CC` and
/// runner `0x80C04730`, and one final 0x30-byte state with `0x80C5A200`.
/// Every state name is one of the `daEnBossCastleIggy_c::StateID_*` strings.
///
/// # Safety
/// All synthetic-BSS state/descriptor/node addresses must be writable and the
/// `main.dol` helpers must be present.
///
/// # Confidence
/// high - 18 complete blocks with contiguous descriptors and recovered names.
pub unsafe fn register_iggy_states_80c03880() {
    // observed: s_daEnBossCastleIggy_c__StateID_Dr_80c59ee0
    register_state(crate::platform::rel(0x80C6C918), crate::platform::rel(0x80C59C58), crate::platform::rel(0x80C5A200), 0, crate::platform::rel(0x80C0_46D0usize), crate::platform::rel(0x80C6C908), crate::platform::rel(0x80C59EE0));
    // observed: s_daEnBossCastleIggy_c__StateID_Dr_80c59f0c
    register_state(crate::platform::rel(0x80C6C958), crate::platform::rel(0x80C59C7C), crate::platform::rel(0x80C5A200), 0, crate::platform::rel(0x80C0_46D0usize), crate::platform::rel(0x80C6C948), crate::platform::rel(0x80C59F0C));
    // observed: s_daEnBossCastleIggy_c__StateID_Fu_80c59f34
    register_state(crate::platform::rel(0x80C6C998), crate::platform::rel(0x80C59CA0), crate::platform::rel(0x80C5A200), 0, crate::platform::rel(0x80C0_46D0usize), crate::platform::rel(0x80C6C988), crate::platform::rel(0x80C59F34));
    // observed: s_daEnBossCastleIggy_c__StateID_To_80c59f60
    register_state(crate::platform::rel(0x80C6C9D8), crate::platform::rel(0x80C59CC4), crate::platform::rel(0x80C5A200), 0, crate::platform::rel(0x80C0_46D0usize), crate::platform::rel(0x80C6C9C8), crate::platform::rel(0x80C59F60));
    // observed: s_daEnBossCastleIggy_c__StateID_Up_80c59f88
    register_state(crate::platform::rel(0x80C6CA18), crate::platform::rel(0x80C59CE8), crate::platform::rel(0x80C5A200), 0, crate::platform::rel(0x80C0_46D0usize), crate::platform::rel(0x80C6CA08), crate::platform::rel(0x80C59F88));
    // observed: s_daEnBossCastleIggy_c__StateID_At_80c59fb4
    register_state(crate::platform::rel(0x80C6CA54), crate::platform::rel(0x80C59D0C), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C04840), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CA48), crate::platform::rel(0x80C59FB4));
    // observed: s_daEnBossCastleIggy_c__StateID_At_80c59fe0
    register_state(crate::platform::rel(0x80C6CA94), crate::platform::rel(0x80C59D30), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C04830), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CA88), crate::platform::rel(0x80C59FE0));
    // observed: s_daEnBossCastleIggy_c__StateID_At_80c5a00c
    register_state(crate::platform::rel(0x80C6CAD4), crate::platform::rel(0x80C59D54), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C04820), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CAC8), crate::platform::rel(0x80C5A00C));
    // observed: s_daEnBossCastleIggy_c__StateID_At_80c5a038
    register_state(crate::platform::rel(0x80C6CB14), crate::platform::rel(0x80C59D78), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C04810), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CB08), crate::platform::rel(0x80C5A038));
    // observed: s_daEnBossCastleIggy_c__StateID_At_80c5a060
    register_state(crate::platform::rel(0x80C6CB54), crate::platform::rel(0x80C59D9C), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C04800), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CB48), crate::platform::rel(0x80C5A060));
    // observed: s_daEnBossCastleIggy_c__StateID_Fi_80c5a088
    register_state(crate::platform::rel(0x80C6CB94), crate::platform::rel(0x80C59DC0), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C047F0), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CB88), crate::platform::rel(0x80C5A088));
    // observed: s_daEnBossCastleIggy_c__StateID_St_80c5a0b0
    register_state(crate::platform::rel(0x80C6CBD4), crate::platform::rel(0x80C59DE4), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C047E0), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CBC8), crate::platform::rel(0x80C5A0B0));
    // observed: s_daEnBossCastleIggy_c__StateID_Sl_80c5a0d8
    register_state(crate::platform::rel(0x80C6CC14), crate::platform::rel(0x80C59E08), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C047D0), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CC08), crate::platform::rel(0x80C5A0D8));
    // observed: s_daEnBossCastleIggy_c__StateID_Fu_80c5a100
    register_state(crate::platform::rel(0x80C6CC54), crate::platform::rel(0x80C59E2C), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C047C0), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CC48), crate::platform::rel(0x80C5A100));
    // observed: s_daEnBossCastleIggy_c__StateID_Di_80c5a128
    register_state(crate::platform::rel(0x80C6CC94), crate::platform::rel(0x80C59E50), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C047B0), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CC88), crate::platform::rel(0x80C5A128));
    // observed: s_daEnBossCastleIggy_c__StateID_De_80c5a150
    register_state(crate::platform::rel(0x80C6CCD4), crate::platform::rel(0x80C59E74), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C047A0), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CCC8), crate::platform::rel(0x80C5A150));
    // observed: s_daEnBossCastleIggy_c__StateID_De_80c5a178
    register_state(crate::platform::rel(0x80C6CD14), crate::platform::rel(0x80C59E98), crate::platform::rel(0x80C5A1CC), crate::platform::rel(0x80C04790), crate::platform::rel(0x80C04730), crate::platform::rel(0x80C6CD08), crate::platform::rel(0x80C5A178));
    // observed: s_daEnBossCastleIggy_c__StateID_De_80c5a1a0
    register_state(crate::platform::rel(0x80C6CD58), crate::platform::rel(0x80C59EBC), crate::platform::rel(0x80C5A200), 0, crate::platform::rel(0x80C0_46D0usize), crate::platform::rel(0x80C6CD48), crate::platform::rel(0x80C5A1A0));
}

/// Iggy-family destructor variant: clear the base actor, then free if asked.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c003c0`, address `0x80C003C0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c003c0_FUN_80c003c0.c`.
///
/// # Arguments
/// * `this` - actor object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A8B10(this, 0)` (base teardown), then `0x80162920(this)` when
/// `free_it > 0`. The body is identical to [`destroy_object_80c04c10`].
///
/// # Safety
/// `this` must be null or a valid actor.
///
/// # Confidence
/// high - exact control flow and callees.
pub unsafe fn destroy_iggy_actor_80c003c0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Iggy action-state teardown runner (12 action states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04730`, address `0x80C04730`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04730_FUN_80c04730.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - `-1` (the list-teardown argument) or a positive free flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Clears through `0x8015F800`, releases through `0x802B9280` when positive.
/// The body is byte-for-byte the same shape as [`clear_state_object_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical control flow to the already-translated runner at
/// `0x80C046D0`; the role is proven by the Iggy registrar.
pub unsafe fn forward_80c04730(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Recursively resolves an object chain, stopping at the first element whose
/// vtable slot `+0x0C` returns non-zero.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c04930`, address `0x80C04930`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04930_FUN_80c04930.c`.
///
/// # Arguments
/// * `this` - object with a `+0x30` link to the next chain element.
///
/// # Returns
/// The last element inspected (or the recursive result when five links fail).
///
/// # Side effects
/// Performs up to five virtual calls through `(*(this + 0x30))->vtable[+0xC]`
/// and then recurses on the next `+0x30` link.
///
/// # Safety
/// Every `+0x30` link must be null-terminated before the recursion reaches an
/// unmapped object; each vtable slot must be valid code.
///
/// # Confidence
/// high - the chain order and the `== 0` tests are exact, and each probe loads
/// the receiver itself: `lwz r3,[node+0x30]` (`0x80C04944`, `0x80C04964`, ...)
/// before `mtspr CTR; bcctrl`, so the slot is called with `r3 = object`.
pub unsafe fn resolve_chain_probe_80c04930(this: usize) -> usize {
    // observed: the receiver is the object loaded from `+0x30`, so the probe
    // passes it explicitly in `r3`.
    let mut node = this;
    let mut probe = chain_probe(node);
    if probe == 0 {
        node = Rec80c04930Node::at(node).unk_30() as usize;
        probe = chain_probe(node);
        if probe == 0 {
            node = Rec80c04930Node::at(node).unk_30() as usize;
            probe = chain_probe(node);
            if probe == 0 {
                node = Rec80c04930Node::at(node).unk_30() as usize;
                probe = chain_probe(node);
                if probe == 0 {
                    node = Rec80c04930Node::at(node).unk_30() as usize;
                    probe = chain_probe(node);
                    if probe == 0 {
                        node = platform::in_frame(crate::platform::rel(0x80C0_4930u32), || resolve_chain_probe_80c04930(Rec80c04930Node::at(node).unk_30() as usize));
                    }
                }
            }
        }
    }
    node
}

/// Boss-actor constructor used by the Iggy family: allocate `0x10A8` bytes and
/// install the two nested controller/state blocks.
///
/// The object carries the actor vtable `0x80C59570`, the Iggy sub-object vtable
/// `0x80C5F838` at `+0xE74`, a second embedded object with vtable `0x80C59B9C`
/// at `+0xEB0`, a six-element controller array with 0x18-byte elements at
/// `+0xECC`, and a model/animation block at `+0xF5C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00240`, address `0x80C00240`, size 252 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00240_FUN_80c00240.c`.
///
/// # Arguments
/// None. The size `0x10A8` is the literal passed to the allocator
/// `0x801628C0`.
///
/// # Returns
/// The new actor, or 0 when the allocator returned null.
///
/// # Side effects
/// Writes the vtable words and the zero-initialized fields listed above, stores
/// the state-id factory address `0x80350068` at `+0xEBC`, and registers the
/// element constructor/destructor pair [`init_controller_element_80c00500`]/[`destroy_controller_element_80c00550`] with
/// `0x802DC9A0`.
///
/// # Safety
/// The allocation must succeed and the returned block must be at least 0x10A8
/// bytes; the controller constructor writes into it.
///
/// # Confidence
/// high - every store and the allocation size are literal in the export; the
/// role is inferred from the sibling Iggy factory.
pub unsafe fn da_en_boss_castle_iggy_c_class_init() -> usize {
    let actor = platform::call1(0x8016_28C0, 0x10A8) as usize;
    if actor != 0 {
        platform::call1(0x800A_88A0, actor as u32);
        DaEnBossCastleIggy::at(actor).set_unk_e74(crate::platform::rel(0x80C5_F838));
        DaEnBossCastleIggy::at(actor).set_self_ptr(actor as u32);
        platform::write_u32(actor + DaEnBossCastleIggy::OFFSET_VPTR, crate::platform::rel(0x80C5_9570));
        DaEnBossCastleIggy::at(actor).set_unk_ebc(0x8035_0068);
        DaEnBossCastleIggy::at(actor).set_unk_eb8((actor + DaEnBossCastleIggy::OFFSET_UNK_EBC) as u32);
        DaEnBossCastleIggy::at(actor).set_unk_eb4(0);
        DaEnBossCastleIggy::at(actor).set_unk_ec0((actor + DaEnBossCastleIggy::OFFSET_UNK_EB0) as u32);
        DaEnBossCastleIggy::at(actor).set_unk_ec4(0);
        DaEnBossCastleIggy::at(actor).set_unk_ec8(0);
        platform::write_u32(actor + DaEnBossCastleIggy::OFFSET_UNK_EB0, crate::platform::rel(0x80C5_9B9C));
        platform::call5(
            0x802D_C9A0,
            (actor + DaEnBossCastleIggy::OFFSET_UNK_ECC) as u32,
            crate::platform::rel(0x80C0_0500usize) as u32,
            crate::platform::rel(0x80C0_0550usize) as u32,
            0x18,
            6,
        );
        platform::call1(0x800E_8130, (actor + DaEnBossCastleIggy::OFFSET_UNK_F5C) as u32);
        platform::call1(0x802D_7AA0, (actor + DaEnBossCastleIggy::OFFSET_EFFECT) as u32);
        DaEnBossCastleIggy::at(actor).set_unk_108c(0);
        DaEnBossCastleIggy::at(actor).set_unk_1090(0);
        DaEnBossCastleIggy::at(actor).set_unk_1094(0);
        DaEnBossCastleIggy::at(actor).set_unk_1095(0);
        DaEnBossCastleIggy::at(actor).set_unk_1098(0);
        DaEnBossCastleIggy::at(actor).set_unk_109c(0);
        DaEnBossCastleIggy::at(actor).set_effect(0x8031_0ED8);
    }
    actor
}

/// Release wrapper paired with [`da_en_boss_castle_iggy_c_class_init`]: free the block when the caller
/// asks for it.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00380`, address `0x80C00380`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00380_FUN_80c00380.c`.
///
/// # Arguments
/// * `this` - actor block, or null.
/// * `free_it` - positive means "release".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280` with no arguments when both guards pass.
///
/// # Safety
/// `this` must be null or an allocation from [`da_en_boss_castle_iggy_c_class_init`].
///
/// # Confidence
/// medium - the guards are exact, but the export prints a no-argument release
/// call (the same pattern as [`free_when_flagged_80c00200`]).
pub unsafe fn free_when_flagged_80c00380(this: usize, free_it: i32) -> usize {
    if this != 0 && free_it > 0 {
        // the export shows `func_0x802b9280();`, but r3 still holds `this`
        // (as in the sibling release helpers).
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Constructs one element of the 0x18-byte controller array created by
/// [`da_en_boss_castle_iggy_c_class_init`]: vtable `0x80C59B90`, two cleared words, then a small
/// sub-object at `+0x0C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00500`, address `0x80C00500`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00500_FUN_80c00500.c`.
///
/// # Arguments
/// * `this` - element storage, at least 0x18 bytes.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Writes `+0x00/+0x04/+0x08` and constructs the sub-object at `+0x0C`
/// through `0x800E8300`.
///
/// # Safety
/// `this..this+0x18` must be writable.
///
/// # Confidence
/// high - the three stores and the sub-object call are literal.
pub unsafe fn init_controller_element_80c00500(this: usize) -> usize {
    Rec80c00500This::at(this).set_unk_4(0);
    Rec80c00500This::at(this).set_unk_8(0);
    Rec80c00500This::at(this).set_unk_0(crate::platform::rel(0x80C5_9B90));
    platform::call1(0x800E_8300, (this + Rec80c00500This::OFFSET_UNK_C) as u32);
    this
}

/// Destroys one controller-array element: clear the sub-object through
/// `0x802BE7C0`, then release the storage when `free_it > 0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00550`, address `0x80C00550`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00550_FUN_80c00550.c`.
///
/// # Arguments
/// * `this` - element, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x802BE7C0(this, 0)` always runs for a non-null element; `0x802B9280(this)`
/// runs only when `free_it > 0`.
///
/// # Safety
/// `this` must be null or an element from [`init_controller_element_80c00500`].
///
/// # Confidence
/// high - the comma expression in the export makes the call order explicit.
pub unsafe fn destroy_controller_element_80c00550(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x802B_E7C0, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Second controller-element destructor variant: reset the vtable to
/// `0x80329958`, tear the element down, then release it.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c005b0`, address `0x80C005B0`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c005b0_FUN_80c005b0.c`.
///
/// # Arguments
/// * `this` - element, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Writes the vtable word, calls `0x8016D4B0()`, then `0x802D7B20(this, 0)`,
/// and finally `0x802B9280(this)` when positive.
///
/// # Safety
/// `this` must be null or a valid controller element.
///
/// # Confidence
/// high - the stores and calls are literal; the export repeats the null test
/// before `0x802D7B20`, which is preserved as an outer guard.
pub unsafe fn destroy_controller_element_80c005b0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::write_u32(this, 0x8032_9958);
        platform::call1(0x8016_D4B0, this as u32);
        // observed: the export re-tests the same pointer before this call.
        platform::call2(0x802D_7B20, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Spawns effect id `0x10D` at the stored position `+0xE94..+0xE9C` and keeps
/// it in the rider/sled slot `+0xE84`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00900`, address `0x80C00900`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00900_FUN_80c00900.c`.
///
/// # Arguments
/// * `actor` - owner; reads the three words at `+0xE94`, `+0xE98`, `+0xE9C`.
///
/// # Side effects
/// Calls the effect factory `0x80064610(0x10D, 0, &pos, 0, 0)`, stores the
/// result at `+0xE84`, and copies the factory's (possibly updated) position
/// back into the new effect at `+0x62C/+0x630/+0x634`.
///
/// # Safety
/// `actor` must be a valid actor; the factory must accept the five-argument
/// form shown in the export.
///
/// # Confidence
/// high - id, offsets and store order are exact; the effect role is inferred
/// from the sibling spawners and the `+0xE80/+0xE84` rider/sled slots.
pub unsafe fn spawn_actor_10d_80c00900(actor: usize) {
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut pos = crate::platform::GuestLocal::at_frame(8, [
        DaEnBossCastleIggy::at(actor).unk_e94(),
        DaEnBossCastleIggy::at(actor).unk_e98(),
        DaEnBossCastleIggy::at(actor).unk_e9c(),
    ]);
    let effect =
        platform::call5(0x8006_4610, 0x10D, 0, pos.as_mut_ptr() as u32, 0, 0) as usize;
    DaEnBossCastleIggy::at(actor).set_unk_e84(effect as u32);
    RecResultOf80064610IggyCastle::at(effect).set_unk_62c(pos[0]);
    RecResultOf80064610IggyCastle::at(effect).set_unk_630(pos[1]);
    RecResultOf80064610IggyCastle::at(effect).set_unk_634(pos[2]);
}

/// Spawns effect id `0x10C` at the stored position `+0xE94..+0xE9C` and keeps
/// it in the sled slot `+0xE80`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c00980`, address `0x80C00980`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00980_FUN_80c00980.c`.
///
/// # Arguments
/// * `actor` - owner; reads the three words at `+0xE94`, `+0xE98`, `+0xE9C`.
///
/// # Side effects
/// Calls `0x80064610(0x10C, 0, &pos, 0, 0)` and stores the handle at `+0xE80`.
/// Unlike [`spawn_actor_10d_80c00900`] it does not copy the position into the effect.
///
/// # Safety
/// `actor` must be a valid actor.
///
/// # Confidence
/// high - id and destination offsets are exact.
pub unsafe fn spawn_actor_10c_80c00980(actor: usize) {
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut pos = crate::platform::GuestLocal::at_frame(8, [
        DaEnBossCastleIggy::at(actor).unk_e94(),
        DaEnBossCastleIggy::at(actor).unk_e98(),
        DaEnBossCastleIggy::at(actor).unk_e9c(),
    ]);
    let effect =
        platform::call5(0x80064610, 0x10C, 0, pos.as_mut_ptr() as u32, 0, 0) as usize;
    DaEnBossCastleIggy::at(actor).set_unk_e80(effect as u32);
}








// ---------------------------------------------------------------------------
// Wave 19 - object teardown, scene-phase handlers, collision probes and
// clip/aim helpers (0x80C00630..0x80C56390)
// ---------------------------------------------------------------------------

/// Clears the base vtable and runs the two teardown stages of a state object.
///
/// The object receives the `0x80329958` vtable, the base teardown, a cleared
/// second pointer, and, when `free_it` is positive, the block release.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c00630`, address `0x80C00630`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c00630_FUN_80c00630.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release the block after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Writes vtable `0x80329958` at `+0`; calls `0x8016D4B0`, `0x802D7B20(this, 0)`
/// and, when releasing, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a valid state object with a writable first word.
///
/// # Confidence
/// medium - the order and the release test are literal; `0x8016D4B0` is
/// printed without arguments, so its receiver is recovered by convention.
pub unsafe fn clear_vtable_and_teardown_80c00630(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::write_u32(this, 0x8032_9958);
        // unknown: the export prints `func_0x8016d4b0();`; the receiver is the
        // object by the destructor convention used by this family.
        platform::call1(0x8016_D4B0, this as u32);
        if this != 0 {
            platform::call2(0x802D_7B20, this as u32, 0);
        }
        if 0 < free_it {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// `0x802DCBFC` destructor adapters (first twenty-five of the run)
// ---------------------------------------------------------------------------
//
// Each adapter is a 48-byte body that builds the dispatcher's `r12` descriptor
// from its first argument (`mr r5,r3`, `mr r3,r4`, `addi r12,r5,K`,
// `bl 0x802DCBFC`). Wave 246 models that hidden operand with the shared
// `game::bases::interface_call` helper, so `param_1 + K` is the
// `{self_adjust, index, table}` descriptor and `param_2` is the receiver. The
// first twenty-five are converted here; their literal offsets alternate
// `0x18`/`0x24`. The nineteen siblings that follow still use the older
// `platform::call3` transcription and remain `partial`.

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04ad0`, address `0x80C04AD0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04ad0_FUN_80c04ad0.c`.
///
/// # Arguments
/// * `param_1` - state object base (the first C argument).
/// * `param_2` - forwarded destructor argument; the C passes it twice.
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
pub unsafe fn call_interface_slot_18_80c04ad0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04b00`, address `0x80C04B00`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04b00_FUN_80c04b00.c`.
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
pub unsafe fn call_interface_slot_24_80c04b00(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// ---------------------------------------------------------------------------
// Castle Iggy and Castle Roy state-id factories (24 bodies, 288 bytes)
// ---------------------------------------------------------------------------
//
// These are the two complete state-id factory tables. The twelve Castle Iggy
// entries are called by the Iggy registrar [`register_iggy_states_80c03880`]; the twelve Castle
// Roy entries are called by the Roy registrar [`register_roy_states_80c146b0`]. In both
// registrars the shape is:
//
//     uVar = FUN_80cNNNNN();   // one of the bodies below
//     ...                      // state name and descriptor copy
//     state[0x30] = uVar;
//
// `// observed:` every body is exactly twelve bytes, the export contains a
// single `return` of a constant, and the owning registrar calls each address
// exactly once and stores the result in the state's `+0x30` word. No body
// reads or writes memory.
//
// `// inferred:` the returned word is a state id or descriptor. Twenty entries
// return an id in `main.dol` data (`0x8035....`); four entries return the
// address of a word in this REL's BSS (`0x80C6...`/`0x80C7...`). The export
// does not contain the pointed-to data, so no meaning is claimed for it.

/// Returns the opaque Castle Iggy state id `0x80358704`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04790`, address `0x80C04790`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04790_FUN_80c04790.c`.
///
/// # Returns
/// `0x80358704`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c04790() -> u32 {
    0x8035_8704
}

/// Returns the opaque Castle Iggy state id `0x803586C4`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c047a0`, address `0x80C047A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c047a0_FUN_80c047a0.c`.
///
/// # Returns
/// `0x803586C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803586c4_80c047a0() -> u32 {
    0x8035_86C4
}

/// Returns the opaque Castle Iggy state id `0x803576F4`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c047b0`, address `0x80C047B0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c047b0_FUN_80c047b0.c`.
///
/// # Returns
/// `0x803576F4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c047b0() -> u32 {
    0x8035_76F4
}

/// Returns the opaque Castle Iggy state id `0x803583C4`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c047c0`, address `0x80C047C0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c047c0_FUN_80c047c0.c`.
///
/// # Returns
/// `0x803583C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803583c4_80c047c0() -> u32 {
    0x8035_83C4
}

/// Returns the opaque Castle Iggy state id `0x80358484`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c047d0`, address `0x80C047D0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c047d0_FUN_80c047d0.c`.
///
/// # Returns
/// `0x80358484`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358484_80c047d0() -> u32 {
    0x8035_8484
}

/// Returns the opaque Castle Iggy state id `0x80358444`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c047e0`, address `0x80C047E0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c047e0_FUN_80c047e0.c`.
///
/// # Returns
/// `0x80358444`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358444_80c047e0() -> u32 {
    0x8035_8444
}

/// Returns the opaque Castle Iggy state id `0x80358404`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c047f0`, address `0x80C047F0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c047f0_FUN_80c047f0.c`.
///
/// # Returns
/// `0x80358404`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358404_80c047f0() -> u32 {
    0x8035_8404
}

/// Returns the opaque Castle Iggy state id `0x80358384`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04800`, address `0x80C04800`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04800_FUN_80c04800.c`.
///
/// # Returns
/// `0x80358384`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358384_80c04800() -> u32 {
    0x8035_8384
}

/// Returns the opaque Castle Iggy state id `0x80358344`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04810`, address `0x80C04810`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04810_FUN_80c04810.c`.
///
/// # Returns
/// `0x80358344`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358344_80c04810() -> u32 {
    0x8035_8344
}

/// Returns the opaque Castle Iggy state id `0x80358304`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04820`, address `0x80C04820`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04820_FUN_80c04820.c`.
///
/// # Returns
/// `0x80358304`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358304_80c04820() -> u32 {
    0x8035_8304
}

/// Returns the opaque Castle Iggy state id `0x803582C4`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04830`, address `0x80C04830`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04830_FUN_80c04830.c`.
///
/// # Returns
/// `0x803582C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803582c4_80c04830() -> u32 {
    0x8035_82C4
}

/// Returns the opaque Castle Iggy state id `0x80358284`.
///
/// `// inferred:` state-id factory; [`register_iggy_states_80c03880`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c04840`, address `0x80C04840`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c04840_FUN_80c04840.c`.
///
/// # Returns
/// `0x80358284`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358284_80c04840() -> u32 {
    0x8035_8284
}
