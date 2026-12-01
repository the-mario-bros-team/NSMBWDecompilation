//! `daEnBossCastleIggy_c`: 18 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_80c00d50(actor: usize) {
    let rider = platform::read_u32(actor + 0xE80) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(rider + 0x6E4)));

    platform::call1(0x800E_81E0, (actor + 0xF5C) as u32);
    let offset = call_f64_f64_u32(
        0x800E_85A0,
        platform::read_f32(actor + 0xF5C) as f64,
        (actor + 0xEB0) as u32,
    );

    let rider_y = platform::read_f32(rider + 0x6E8);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7228))));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y((rider_y as f64 + offset) as f32);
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
pub unsafe fn fn_80c00ea0(actor: usize) {
    call_f64_2(
        0x800E_81C0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + 0xF5C) as u32,
        0,
    );
    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x566, 0);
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
pub unsafe fn fn_80c00ff0(actor: usize) {
    platform::call2(0x8016_A1A0, (actor + 0x604) as u32, 0);

    let mut effect = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call3(
        0x8016_8230,
        (actor + 0x604) as u32,
        0,
        effect.as_mut_ptr() as u32,
    );
    effect[2] = platform::read_u32(crate::platform::rel(0x80C5_7230));

    vcall6(
        actor + 0xD44,
        0xA0,
        (actor + 0xD44) as u32,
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
pub unsafe fn fn_80c01120(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    let rotation = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16),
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
        (actor + 0x7C) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = rotation[1];
    platform::call2(
        0x8016_EDD0,
        (actor + 0x7C) as u32,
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
        (actor + 0x7C) as u32,
        matrix.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    angle[0] = rotation[0];
    platform::call2(
        0x8016_ECB0,
        (actor + 0x7C) as u32,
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
        (actor + 0x7C) as u32,
        matrix2.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    angle[0] = rotation[2];
    platform::call2(
        0x8016_EEF0,
        (actor + 0x7C) as u32,
        angle.as_mut_ptr() as u32,
    );

    platform::call2(0x8016_A170, (actor + 0x604) as u32, (actor + 0x7C) as u32);
    platform::call2(0x8016_A150, (actor + 0x604) as u32, (actor + 0xDC) as u32);
    platform::call2(0x8016_A1A0, (actor + 0x604) as u32, 0);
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
pub unsafe fn fn_80c012e0(actor: usize) {
    let rider = platform::read_u32(actor + 0xE84) as usize;

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = platform::read_f32(rider + 0xAC);
    position[1] = platform::read_f32(rider + 0xB0);
    position[2] = platform::read_f32(crate::platform::rel(0x80C5_7230));

    vcall6(
        actor + 0xF78,
        0xA0,
        (actor + 0xF78) as u32,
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

    let vtable = platform::read_u32(actor + 0xF78) as usize;
    let function = platform::read_u32(vtable + 0x74) as usize;
    platform::call4(
        function,
        (actor + 0xF78) as u32,
        args.as_ptr() as u32,
        0,
        3,
    );
    vcall_f64_2(
        actor + 0xF78,
        0x2C,
        platform::read_f32(crate::platform::rel(0x80C5_7234)) as f64,
        (actor + 0xF78) as u32,
        3,
    );
}

/// Repeats the sled wait action and re-checks the rider's hurt flag.
///
/// Sends action `0xD4` with the string at `0x80C6C958`, resyncs the transform
/// through [`fn_80c00d50`], and re-enters [`fn_80c00ea0`] when the rider's flag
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
/// Calls action slot `+0xD4`, [`fn_80c00d50`] and possibly [`fn_80c00ea0`].
///
/// # Safety
/// `actor` must be a live sled actor.
///
/// # Confidence
/// high - exact sequence; the action string's text is not in the export.
pub unsafe fn fn_80c013e0(actor: usize) {
    vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_C958));
    fn_80c00d50(actor);

    let rider = platform::read_u32(actor + 0xE80) as usize;
    if platform::read_u8(rider + 0x6F8) != 0 {
        fn_80c00ea0(actor);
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
pub unsafe fn fn_80c01440(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_94EC)));
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + 0x644) as u32,
    );

    let stop = platform::read_f32(crate::platform::rel(0x80C5_71F8));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(stop);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(stop);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(stop);

    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x49B, 0);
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
pub unsafe fn fn_80c01500(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    fn_80c00d50(actor);

    let rider = platform::read_u32(actor + 0xE80) as usize;
    if platform::read_u8(rider + 0x6F8) != 0 {
        fn_80c00ea0(actor);
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_C9D8));
    }

    if platform::read_u8(actor + 0xF6C) != 0 {
        let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32);
        crate::game::layouts::DActor::at(actor as usize).set_facing(facing as u8);
    }

    vcall1(actor + 0x60, 0x480, actor as u32);
    platform::call1(0x800A_A400, actor as u32);

    let mut hit = platform::call1(crate::platform::rel(0x80C0_0B30), actor as u32);
    if hit == 0
        || platform::read_u16(actor + 0xEAC) != 0
        || vcall0(platform::read_u32(actor + 0x5F8) as usize, 0x0C) != 0
    {
        hit = platform::call1(crate::platform::rel(0x80C0_0B30), actor as u32);
        if hit != 0 && platform::read_u16(actor + 0xEAE) == 0 {
            vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_C998));
        }
    } else {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_CA54));
    }
}

/// Poses the model on `sled_prov` and plays clip `0x49C`.
///
/// Same bind ritual as [`fn_80c01440`], with flag 1 and no velocity write.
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
pub unsafe fn fn_80c01650(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_94F8)));
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + 0x644) as u32,
    );
    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x49C, 0);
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
pub unsafe fn fn_80c016e0(actor: usize) {
    let converted = u32_to_f64(platform::read_u16(actor + 0xEAC) as u32, crate::platform::rel(0x80C5_7240));
    let delta = platform::read_f32(crate::platform::rel(0x80C5_71C8)) * platform::read_f32(crate::platform::rel(0x80C5_7238));

    let reload = platform::read_f32(crate::platform::rel(0x80C5_71CC)) as i32 as i16;
    platform::write_u16(actor + 0xEAE, reload as u16);

    let next = (converted as f32 + delta) as i32 as i16;
    platform::write_u16(actor + 0xEAC, next as u16);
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
pub unsafe fn fn_80c01750(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    fn_80c00d50(actor);

    let rider = platform::read_u32(actor + 0xE80) as usize;
    if platform::read_u8(rider + 0x6F8) != 0 {
        fn_80c00ea0(actor);
    }

    if platform::read_u8(actor + 0xF6C) != 0 {
        let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32);
        crate::game::layouts::DActor::at(actor as usize).set_facing(facing as u8);
    }

    vcall1(actor + 0x60, 0x480, actor as u32);
    platform::call1(0x800A_A400, actor as u32);

    if platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0 {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_C918));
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
pub unsafe fn fn_80c01810(actor: usize) {
    let rider = platform::read_u32(actor + 0xE80) as usize;
    let side = platform::call1(crate::platform::rel(0x8070_A6E0), rider as u32);

    let mut name = crate::platform::rel(0x80C5_9504u32); // s_sled_quickstB
    if crate::game::layouts::DActor::at(actor as usize).facing() as u32 != side {
        name = crate::platform::rel(0x80C5_9514); // s_sled_quickstA
    }

    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + 0x600) as u32, name));
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + 0x644) as u32,
    );

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32);
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing as u8);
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
pub unsafe fn fn_80c018d0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    fn_80c00d50(actor);

    let rider = platform::read_u32(actor + 0xE80) as usize;
    if platform::read_u8(rider + 0x6F8) != 0 {
        fn_80c00ea0(actor);
    }

    vcall1(actor + 0x60, 0x480, actor as u32);
    platform::call1(0x800A_A400, actor as u32);

    if platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0 {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_C958));
    }

    if platform::call1(crate::platform::rel(0x80C0_0B30), actor as u32) != 0
        && platform::read_u16(actor + 0xEAC) == 0
    {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_CA54));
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
pub unsafe fn fn_80c02770(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_9524)));
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
        (actor + 0x644) as u32,
    );

    let rider = platform::read_u32(actor + 0xE84) as usize;
    platform::write_u8(rider + 0x6EC, 1);

    if vcall0(platform::read_u32(actor + 0x5F8) as usize, 0x14) != 0 {
        platform::write_u8(rider + 0x6ED, 1);
    }

    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
    platform::write_u16(actor + 0x500, 300);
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
pub unsafe fn fn_80c02850(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    fn_80c00d50(actor);

    let rider = platform::read_u32(actor + 0xE80) as usize;
    if platform::read_u8(rider + 0x6F8) != 0 {
        fn_80c00ea0(actor);
    }

    match crate::game::layouts::DActor::at(actor as usize).action_state() as i32 {
        1 => {
            if platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new(
                    platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_9538)));
                platform::call4(
                    0x8016_51F0,
                    (actor + 0x644) as u32,
                    (actor + 0x604) as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
                    (actor + 0x604) as u32,
                    (actor + 0x644) as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
                    (actor + 0x644) as u32,
                );
                crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
            }
        }
        2 => {
            fn_80c00ff0(actor);
            let rider2 = platform::read_u32(actor + 0xE84) as usize;
            if platform::read_u8(rider2 + 0x791) == 0
                && platform::read_u16(actor + 0x500) == 0
            {
                let mut clip = crate::platform::GuestLocal::new(
                    platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_9550)));
                platform::call4(
                    0x8016_51F0,
                    (actor + 0x644) as u32,
                    (actor + 0x604) as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_71F8)) as f64,
                    (actor + 0x604) as u32,
                    (actor + 0x644) as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_722C)) as f64,
                    (actor + 0x644) as u32,
                );
                vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x50C, 0);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(3);
            }
        }
        3 => {
            if call_f64_1(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x80C5_7264)) as f64,
                (actor + 0x644) as u32,
            ) != 0
            {
                vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x49D, 0);
                vcall1(actor + 0x60, 0x9C, actor as u32);
            }
            if platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0 {
                vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_C918));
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
pub unsafe fn fn_80c02b20(actor: usize) {
    platform::call0(0x800A_E500);
    platform::call1(0x8008_C330, (actor + 0x148) as u32);
}

/// Two-state sled follow-up: effect spawn then hit-confirm.
///
/// State 1 plays the witchcraft effect through [`fn_80c012e0`], then asks the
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
pub unsafe fn fn_80c02dc0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    fn_80c00d50(actor);

    match crate::game::layouts::DActor::at(actor as usize).action_state() as i32 {
        1 => {
            fn_80c012e0(actor);

            let rider = platform::read_u32(actor + 0xE84) as usize;
            let holder = platform::read_u32(rider + 0x394) as usize;
            let linked = vcall0(holder, 0x28) as usize;

            let vtable = platform::read_u32(linked) as usize;
            let function = platform::read_u32(vtable + 0x18) as usize;
            if platform::call2(function, linked as u32, crate::platform::rel(0x8082_F6F0)) != 0 {
                crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
            }
        }
        2 => {
            let rider = platform::read_u32(actor + 0xE84) as usize;
            let current = u32_to_f64(platform::read_u8(rider + 0x61C) as u32, crate::platform::rel(0x80C5_7240));
            let scaled = platform::read_f32(crate::platform::rel(0x80C5_7268)) * (current as f32);
            let value = scaled as u32;

            platform::write_u8(rider + 0x61C, value as u8);
            platform::call2(0x800B_95B0, (rider + 0x674) as u32, value & 0xFF);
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
pub unsafe fn fn_80c00b30(actor: usize) -> u32 {
    let first = platform::call1(0x8005_F900, 0) as usize;

    let mut best_x = platform::read_f32(first + 0xAC);
    let mut best_y = platform::read_f32(first + 0xB0);
    let mut best_z = platform::read_f32(first + 0xB4);

    platform::write_i32(actor + 0x764, 0);

    let mut index = 1u32;
    while index < 4 {
        let player = platform::call1(0x8005_F900, index) as usize;
        if player != 0 {
            let px = platform::read_f32(player + 0xAC);
            let py = platform::read_f32(player + 0xB0);
            let pz = platform::read_f32(player + 0xB4);

            let dx_new = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - px;
            let dy_new = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - py;
            let dz_new = crate::game::layouts::DBaseActor::at(actor as usize).pos().z() - pz;
            let dx_best = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - best_x;
            let dy_best = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - best_y;
            let dz_best = crate::game::layouts::DBaseActor::at(actor as usize).pos().z() - best_z;

            if dz_new * dz_new + dx_new * dx_new + dy_new * dy_new
                < dz_best * dz_best + dx_best * dx_best + dy_best * dy_best
            {
                platform::write_i32(actor + 0x764, index as i32);
                best_x = px;
                best_y = py;
                best_z = pz;
            }
        }
        index += 1;
    }

    let owner = platform::read_u32(actor + 0xE84) as usize;
    let relative_y = best_y - crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
    let relative_x = best_x - crate::game::layouts::DBaseActor::at(actor as usize).pos().x();

    let inside;
    if platform::read_i32(owner + 0x6DC) == 0 {
        let mode = platform::read_u32(owner + 0x6E0);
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
        let mode = platform::read_u32(owner + 0x6E0);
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
