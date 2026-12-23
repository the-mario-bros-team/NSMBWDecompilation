//! `daEnBossCastleLudwig_c`: 37 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase, Rec80c0ab10Holder, Rec80c0b4e0Rig, Rec80c0e150Current, RecDaEnBossCastleLudwigChainHead, RecDaEnBossCastleLudwigDropEffect, RecDaEnBossCastleLudwigExecuteStateDemoAwakeEndObject, RecDaEnBossCastleLudwigExecuteStateGoUpToAirshipContext, RecDaEnBossCastleLudwigHolderA, RecDaEnBossCastleLudwigInitializeStateAirStruggleRig, RecDaEnBossCastleLudwigPostExecuteEffect, RecDaEnBossCastleLudwigRig0, RecDaEnBossCastleLudwigRig1, RecDaEnBossCastleLudwigRig2, RecDaEnBossCastleLudwigTipEffect, RecResultOf80064610LudwigCastle};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEnBoss, DEnTorideKokoopa, DaEnBossCastleLudwig};
use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Phase handler at 0x80C0CF60
// ---------------------------------------------------------------------------

/// One-frame phase handler with a three-object vertical rig.
///
/// `// inferred:` the address falls in the Castle Morton code range, between
/// the Iggy registrar `0x80C03880` and the Castle Morton registrar
/// `0x80C10BD0`; the export itself has no boss-name string for this function.
///
/// Every frame the model is updated, the actor's physics helpers run, and the
/// bytes at `+0x580` of the three objects at `+0x1140/+0x1144/+0x1148` are
/// scaled by `0x80C574E0` (each starts as an unsigned byte, converted through
/// the `0x43300000` idiom). The class slot `+0x4C4` supplies a 16-bit selector
/// for `0x800AA620`, and `0x800B30E0` supplies the value stored at `+0x113C`.
///
/// In state 1 the function advances a hand-integrated timer: `+0x112C` grows
/// toward `0x80C574A4`, `+0x1128` accumulates it up to `+0x1124`, and on
/// completion the rig objects are copied, unlinked, and the state advances.
/// The three rig objects then receive `+0x1128 + 0x80C5B870` as their height.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0cf60`, address `0x80C0CF60`, size 636 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0cf60_FUN_80c0cf60.c`.
///
/// # Arguments
/// * `actor` - actor with the rig objects at `+0x1140..+0x1148`.
///
/// # Side effects
/// Per-frame model/physics updates, three byte scales, a list unlink at
/// `+0x119C/+0x11A0`, and height writes on the rig objects.
///
/// # Safety
/// All three rig pointers and the list links must be valid or null.
///
/// # Confidence
/// medium - every read, store and branch is exact; the rig and list roles are
/// inferred from the shapes, and the export prints one store as
/// `x - (fVar1 - fVar1)`, which is preserved.
pub unsafe fn da_en_boss_castle_ludwig_execute_state_demo_awake_end(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7474))));
    }

    let rate = platform::read_f32(crate::platform::rel(0x80C5_74E0));
    for offset in [0x1140usize, 0x1144, 0x1148] {
        let object = platform::read_u32(actor + offset) as usize;
        let current = RecDaEnBossCastleLudwigExecuteStateDemoAwakeEndObject::at(object).unk_580();
        let converted = u32_to_f64(current as u32, crate::platform::rel(0x80C5_74E8));
        RecDaEnBossCastleLudwigExecuteStateDemoAwakeEndObject::at(object).set_unk_580((rate * (converted as f32)) as i32 as u8);
    }

    let selector = vcall1(actor + DaEnBossCastleLudwig::OFFSET_VPTR, 0x4C4, actor as u32) as u16 as i16;
    platform::call2(0x800A_A620, actor as u32, selector as i32 as u32);

    // observed: `stfs f1,0x113C` straight after the call: the result is in f1.
    let elapsed = call_f32_0(0x800B_30E0);
    DaEnBossCastleLudwig::at(actor).set_disp_center_y(elapsed);

    if (DActor::at(actor as usize).action_state() as i32) == 1 {
        platform::in_frame(crate::platform::rel(0x80C0_AB10u32), || probe_tile_grid_80c0ab10(actor));

        let mut limit = DaEnBossCastleLudwig::at(actor).vertical_speed() + DaEnBossCastleLudwig::at(actor).vertical_accel();
        let ceiling = platform::read_f32(crate::platform::rel(0x80C5_74A4));
        if ceiling < limit {
            limit = ceiling;
        }

        let threshold = DaEnBossCastleLudwig::at(actor).rise_limit();
        DaEnBossCastleLudwig::at(actor).set_vertical_speed(limit);
        let next = DaEnBossCastleLudwig::at(actor).rise_height() + limit;
        DaEnBossCastleLudwig::at(actor).set_rise_height(next);

        if threshold <= next {
            DaEnBossCastleLudwig::at(actor).set_rise_height(threshold);
            DaEnBossCastleLudwig::at(actor).set_fall_speed(limit);
            // observed: the export subtracts (threshold - threshold), i.e. zero;
            // the store is kept because it is an observable write.
            DaEnBossCastleLudwig::at(actor).set_drop_height(DaEnBossCastleLudwig::at(actor).drop_height() - (threshold - threshold));

            platform::call2(crate::platform::rel(0x806F_53E0), DaEnBossCastleLudwig::at(actor).tip_effect(), 0);
            platform::call2(crate::platform::rel(0x806F_53E0), DaEnBossCastleLudwig::at(actor).holder_a(), 1);

            let source = DaEnBossCastleLudwig::at(actor).tip_effect() as usize;
            let dest = DaEnBossCastleLudwig::at(actor).holder_a() as usize;
            RecDaEnBossCastleLudwigHolderA::at(dest).set_unk_ac(RecDaEnBossCastleLudwigTipEffect::at(source).unk_ac());
            RecDaEnBossCastleLudwigHolderA::at(dest).set_unk_b0(RecDaEnBossCastleLudwigTipEffect::at(source).unk_b0());
            RecDaEnBossCastleLudwigHolderA::at(dest).set_unk_b4(RecDaEnBossCastleLudwigTipEffect::at(source).unk_b4());

            let previous = DaEnBossCastleLudwig::at(actor).prev_node() as usize;
            let following = DaEnBossCastleLudwig::at(actor).next_node() as usize;
            if previous != 0 {
                platform::write_u32(previous + 8, following as u32);
            }
            if following != 0 {
                platform::write_u32(following + 4, previous as u32);
            }
            DaEnBossCastleLudwig::at(actor).set_prev_node(0);
            DaEnBossCastleLudwig::at(actor).set_next_node(0);

            DaEnBossCastleLudwig::at(actor).set_unk_1194(((DaEnBossCastleLudwig::at(actor).unk_1194() as u32) - 1) as i32);
            platform::call2(
                0x802B_E800,
                DaEnBossCastleLudwig::at(actor).chain_head(),
                (actor + DaEnBossCastleLudwig::OFFSET_UNK_114C) as u32,
            );
            DaEnBossCastleLudwig::at(actor).set_unk_1194(((DaEnBossCastleLudwig::at(actor).unk_1194() as u32) + 1) as i32);
            DActor::at(actor as usize).set_action_state(DActor::at(actor as usize).action_state() + 1);
        }

        let height = DaEnBossCastleLudwig::at(actor).rise_height() + platform::read_f32(crate::platform::rel(0x80C5_B870));
        for offset in [0x1140usize, 0x1144, 0x1148] {
            let object = platform::read_u32(actor + offset) as usize;
            RecDaEnBossCastleLudwigExecuteStateDemoAwakeEndObject::at(object).set_unk_758(height);
        }
    }
}

/// Cancels the three effect objects stored at `+0x1140..+0x1148` and switches
/// to state 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0c650`, address `0x80C0C650`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0c650_FUN_80c0c650.c`.
///
/// # Arguments
/// * `actor` - owner of the three effect handles.
///
/// # Side effects
/// Writes `0x80C57474` to `+0x112C`; for each of the three handles it calls
/// the object's `+0xD4` class slot with the action address `0x8082FAA0`;
/// then writes state 1.
///
/// # Safety
/// The three handle slots must contain valid effect objects with a class
/// vtable at `+0x60`.
///
/// # Confidence
/// high - the loop bounds, offsets and action address are exact.
pub unsafe fn da_en_boss_castle_ludwig_initialize_state_go_up_to_airship(actor: usize) {
    DaEnBossCastleLudwig::at(actor).set_vertical_speed(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7474))));
    let mut index = 0usize;
    while index < 3 {
        let effect = platform::read_u32(actor + DaEnBossCastleLudwig::OFFSET_RIG_0 + index * 4) as usize;
        vcall2(effect + 0x60, 0xD4, effect as u32, crate::platform::rel(0x8082_FAA0));
        index += 1;
    }
    DActor::at(actor).set_action_state(1);
}

/// Plays `jump_HB2` and launches the actor from a randomly chosen rig.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b810`, address `0x80C0B810`, size 220 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b810_FUN_80c0b810.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644` and rigs
///   `+0x1140..+0x1148`.
///
/// # Side effects
/// Binds the clip, stores the `0x800B2ED0(3)` slot at `+0x1134`, copies the
/// selected rig's x into `+0xAC`, writes the launch height `+0xB0`, zeroes
/// horizontal speed and sets the vertical limit `+0xF8`.
///
/// # Safety
/// The rig array and animation must be initialized.
///
/// # Confidence
/// high - offsets, constants and store order are exact.
pub unsafe fn da_en_boss_castle_ludwig_initialize_state_air_struggle(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_B964));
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
        platform::read_f32(crate::platform::rel(0x80C5_74A4)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_74B0)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let slot = platform::call1(0x800B_2ED0, 3) as u8;
    DaEnBossCastleLudwig::at(actor).set_rig_slot((slot) as i8);
    let rig = platform::read_u32(actor + (slot as i8 as usize) * 4 + 0x1140) as usize;
    DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(RecDaEnBossCastleLudwigInitializeStateAirStruggleRig::at(rig).unk_ac()));
    DBaseActor::at(actor as usize).pos().set_y(DaEnBossCastleLudwig::at(actor).disp_center_y() + platform::read_f32(crate::platform::rel(0x80C5_B860)));

    let zero = platform::read_u32(crate::platform::rel(0x80C5_7474));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    DBaseActor::at(actor as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x80C5_B854)));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_74C0))));
}

/// Per-frame descent handler; leaves when the actor reaches the floor line.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b900`, address `0x80C0B900`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b900_FUN_80c0b900.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, class `+0x60` and controller
///   `+0x544`.
///
/// # Side effects
/// Updates model/physics, calls `0x800AA620` with class slot `+0x4C4`, plays
/// clip `0x581` through controller slot `+0x28`, and calls class slot `+0xD4`
/// when `+0xB0 <= +0x113C + 0x80C5B858`.
///
/// # Safety
/// Model, class and controller objects must be initialized.
///
/// # Confidence
/// high - the call sequence and comparison are literal.
pub unsafe fn da_en_boss_castle_ludwig_execute_state_air_struggle(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    let selector = vcall1(actor + DaEnBossCastleLudwig::OFFSET_VPTR, 0x4C4, actor as u32) as u16 as i16;
    platform::call2(0x800A_A620, actor as u32, selector as i32 as u32);
    vcall1(actor + DaEnBossCastleLudwig::OFFSET_VPTR, 0x52C, actor as u32);
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x28, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x581, 0);
    if DBaseActor::at(actor).pos().y()
        <= DaEnBossCastleLudwig::at(actor).disp_center_y() + platform::read_f32(crate::platform::rel(0x80C5_B858))
    {
        vcall2(actor + DaEnBossCastleLudwig::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_D2A4));
    }
}

/// Small state entry that plays clip `0x4C8` and starts a fall.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b9e0`, address `0x80C0B9E0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b9e0_FUN_80c0b9e0.c`.
///
/// # Arguments
/// * `actor` - actor with animation controller `+0x544`.
///
/// # Side effects
/// Calls the untranslated helper `0x80C3F840`, plays the clip through
/// controller slot `+0x24`, writes `+0x11C`, `+0xEC` and the gravity at
/// `+0x114`.
///
/// # Safety
/// `+0x544` must be a live animation controller.
///
/// # Confidence
/// medium - every store and call is exact; `0x80C3F840` has no separate
/// export and is called through its raw address.
pub unsafe fn da_en_boss_castle_ludwig_initialize_state_air_stomp(actor: usize) {
    platform::call1(crate::platform::rel(0x80C3_F840), actor as u32);
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4C8, 0);
    DBaseActor::at(actor).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7474))));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_B864))));
    DBaseActor::at(actor).set_gravity(-platform::read_f32(crate::platform::rel(0x80C5_B868)));
}

/// Recomputes the per-frame deceleration from the current horizontal speed.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0bea0`, address `0x80C0BEA0`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0bea0_FUN_80c0bea0.c`.
///
/// # Arguments
/// * `actor` - actor with speed `+0xE8`.
///
/// # Side effects
/// Clears the timer `+0x104`, writes the deceleration word `+0xF4` and stores
/// `|speed| / int_to_double(0x80C5B8A8)` at `+0x11C`.
///
/// # Safety
/// `actor` must be valid; reads only from its live fields.
///
/// # Confidence
/// high - the abs/divide chain is literal, including the `0x43300000` bias
/// read from `0x80C57490`.
pub unsafe fn da_en_boss_castle_ludwig_initialize_state_shell_atk_ed(actor: usize) {
    DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    // observed: `lha r4,0x70(r4)` - a signed halfword at 0x80C5B8A8, not a word.
    let divisor = int_to_double(read_i16(crate::platform::rel(0x80C5_B8A8)) as i32 as u32, read_f64(crate::platform::rel(0x80C5_7490)));
    DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7474))));
    DBaseActor::at(actor as usize).set_accel(DBaseActor::at(actor as usize).speed().x().abs() / divisor as f32);
}

/// Resets the actor's action counter and rebuilds the foot contact.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0c9f0`, address `0x80C0C9F0`, size 60 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0c9f0_FUN_80c0c9f0.c`.
///
/// # Arguments
/// * `actor` - actor with contact block `+0x148`.
///
/// # Side effects
/// Calls `0x800AE420`, `0x8008C380(+0x148)` and writes `+0x360 = 1`.
///
/// # Safety
/// `actor+0x148` must be a live contact object.
///
/// # Confidence
/// high - the three operations are literal.
pub unsafe fn da_en_boss_castle_ludwig_initialize_state_demo_wait(actor: usize) {
    platform::call1(0x800A_E420, actor as u32);
    platform::call1(0x8008_C380, (actor + DActor::OFFSET_CC) as u32);
    DActor::at(actor as usize).set_action_state(1);
}

/// Runs the three landing/attack states stored at `+0x360`.
///
/// State 1 descends and accelerates; state 2 hands the remaining height to the
/// target and starts the sound object; state 3 drains the height into the
/// target, fires the impact sound `0x58B` and sends class notification
/// `0x80C6D328`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0c6f0`, address `0x80C0C6F0`, size 720 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0c6f0_FUN_80c0c6f0.c`.
///
/// # Arguments
/// * `actor` - actor with the state at `+0x360`, the height pair
///   `+0x11AC/+0x11B4` and the target at `+0x11A8`.
///
/// # Side effects
/// Virtual calls on `+0x1158/+0x1168`, sound and impact calls, and several
/// `f32` writes in the `0x112C..0x11B4` block.
///
/// # Safety
/// The actor and its target/controller fields must be live whenever the
/// corresponding state runs.
///
/// # Confidence
/// medium - all branches, stores and constants are literal; the two vector
/// samples passed to `0x8006A3F0` are reconstructed from their stack slots.
pub unsafe fn da_en_boss_castle_ludwig_execute_state_go_up_to_airship(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let zero = platform::read_f32(crate::platform::rel(0x80C5_7474)); // 0.0
    let state = DActor::at(actor as usize).action_state() as i32;

    if state == 1 {
        let mut speed = DaEnBossCastleLudwig::at(actor).drop_height()
            - DaEnBossCastleLudwig::at(actor).fall_speed();
        DaEnBossCastleLudwig::at(actor).set_drop_height(speed);

        if speed - DaEnBossCastleLudwig::at(actor).bounce_threshold() < zero {
            let first = DaEnBossCastleLudwig::at(actor).holder_a() as usize;
            let second = DaEnBossCastleLudwig::at(actor).holder_b() as usize;
            vcall2(first + 0x60, 0x284, first as u32, second as u32);
            // unknown: the export prints no argument for slot `+0x280`; the
            // receiver is the second object by convention.
            vcall1(second + 0x60, 0x280, second as u32);
            // observed: +0x11AC is reloaded after the two calls.
            speed = DaEnBossCastleLudwig::at(actor).drop_height()
                + platform::read_f32(crate::platform::rel(0x80C5_7478)); // 256.0
            DaEnBossCastleLudwig::at(actor).set_drop_height(speed);
        }

        let mut fall = DaEnBossCastleLudwig::at(actor).fall_speed()
            * platform::read_f32(crate::platform::rel(0x80C5_B8C0)); // 0.98
        DaEnBossCastleLudwig::at(actor).set_fall_speed(fall);
        if fall < platform::read_f32(crate::platform::rel(0x80C5_B8C4)) {
            // 1.5
            DaEnBossCastleLudwig::at(actor).set_fall_speed(platform::read_f32(crate::platform::rel(0x80C5_B8C4)));
            DActor::at(actor as usize).set_action_state((state + 1) as u32);
        }
    } else if state == 2 {
        let mut speed = DaEnBossCastleLudwig::at(actor).drop_height()
            - DaEnBossCastleLudwig::at(actor).fall_speed();
        DaEnBossCastleLudwig::at(actor).set_drop_height(speed);

        if speed - DaEnBossCastleLudwig::at(actor).bounce_threshold() < zero {
            let target = DaEnBossCastleLudwig::at(actor).drop_effect() as usize;
            DBaseActor::at(target).pos().set_y(platform::read_f32(crate::platform::rel(0x80C5_7478)) + speed);
            DaEnBossCastleLudwig::at(actor).set_vertical_speed(f32::from_bits(DaEnBossCastleLudwig::at(actor).fall_speed().to_bits()));
            platform::call2(crate::platform::rel(0x806F_53E0), DaEnBossCastleLudwig::at(actor).unk_1178(), 0);
            DActor::at(actor as usize).set_action_state((state + 1) as u32);
        }
    } else if state == 3 {
        let drop = (DaEnBossCastleLudwig::at(actor).bounce_threshold()
            - platform::read_f32(crate::platform::rel(0x80C5_74D8))) as f64; // 11.0
        let trigger = ((platform::read_f32(crate::platform::rel(0x80C5_7498)) as f64 + drop) as f32) as f64;
        // 64.0

        let target = DaEnBossCastleLudwig::at(actor).drop_effect() as usize;
        let mut rate = (((DBaseActor::at(target).pos().y() as f64) - drop) as f32)
            / platform::read_f32(crate::platform::rel(0x80C5_74DC)); // 1000.0
        let context = object_method(0x8042_9D40, 0x18);

        DaEnBossCastleLudwig::at(actor).set_vertical_accel(rate);
        rate += DaEnBossCastleLudwig::at(actor).vertical_speed();
        if DaEnBossCastleLudwig::at(actor).fall_speed() < rate {
            rate = DaEnBossCastleLudwig::at(actor).fall_speed();
        }
        DaEnBossCastleLudwig::at(actor).set_vertical_speed(rate);

        let mut target_y = DBaseActor::at(target).pos().y() - rate;
        DBaseActor::at(target).pos().set_y(target_y);
        DaEnBossCastleLudwig::at(actor).set_drop_height(DaEnBossCastleLudwig::at(actor).drop_height() - DaEnBossCastleLudwig::at(actor).vertical_speed());

        // observed: 0x80743080 returns the target's y in f1, which 0x8066DAA0
        // hands on to 0x8066B470 (it stores f1).
        let target_y_now = crate::platform::guest_fn!(crate::platform::rel(0x8074_3080usize), fn(u32) -> f32)(target as u32);
        crate::platform::guest_fn!(crate::platform::rel(0x8066_DAA0usize), fn(u32, f32))(context as u32, target_y_now);

        target_y = DBaseActor::at(target).pos().y();
        if (target_y as f64) <= trigger {
            RecDaEnBossCastleLudwigExecuteStateGoUpToAirshipContext::at(context).set_unk_45c(1);
        }

        if (target_y as f64) <= drop {
            let sample_e0 = call_f32_0(0x800B_30E0) as f64;
            let sample_c0 = call_f32_0(0x800B_30C0) as f64;
            let sound = platform::read_u32(0x8042_9D60);

            let mut space = crate::platform::GuestLocal::new( [0u32; 2]);
            let point = crate::platform::GuestLocal::new( [sample_c0 as f32, sample_e0 as f32]);
            platform::call2(
                0x8006_A3F0,
                space.as_mut_ptr() as u32,
                point.as_ptr() as u32,
            );
            platform::call4(0x8019_8C30, sound, 0x58B, space.as_ptr() as u32, 0);

            let target_again = DaEnBossCastleLudwig::at(actor).drop_effect() as usize;
            RecDaEnBossCastleLudwigDropEffect::at(target_again).set_unk_b0(drop as f32);
            DaEnBossCastleLudwig::at(actor).set_drop_height((drop - platform::read_f32(crate::platform::rel(0x80C5_7478)) as f64) as f32);
            let again_y = crate::platform::guest_fn!(crate::platform::rel(0x8074_3080usize), fn(u32) -> f32)(target_again as u32);
            crate::platform::guest_fn!(crate::platform::rel(0x8066_DAA0usize), fn(u32, f32))(context as u32, again_y);
            class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_D328));
        }
    }
}


/// Constructs the 0x12E8-byte boss object and its two embedded arrays.
///
/// The object installs vtables `0x80C676C8`, `0x80C67D78` and `0x80C5B970`,
/// links the back-pointer `+0xEC0`, and builds two arrays with `0x802DC9A0`:
/// two elements of `0x128` bytes at `+0xEC4` (constructor [`init_array_element_80c0a250`],
/// destructor [`destroy_controller_element_80c005b0`]) and three elements of `0x10` bytes at
/// `+0x114C` (constructor `0x80C0A330`, destructor [`destroy_array_element_80c0a350`]).
/// It also initializes the phase-effect object at `+0x11BC` and zeroes
/// `+0x117C..+0x11A0` and `+0x12D0..+0x12E0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0a0d0`, address `0x80C0A0D0`, size 312 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a0d0_FUN_80c0a0d0.c`.
///
/// # Arguments
/// None; the function allocates its own object.
///
/// # Returns
/// The new object, or null when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x12E8` bytes, runs both array constructors and initializes the
/// phase-effect sub-object.
///
/// # Safety
/// Runtime allocator state must be initialized; `0x80C0A330` is not a
/// separate export entry and is called through its raw address.
///
/// # Confidence
/// medium - all stores, sizes and call arguments are literal; the element
/// roles are inferred from their constructors and destructors.
pub unsafe fn da_en_boss_castle_ludwig_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x12E8) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossCastleLudwig::OFFSET_VPTR, crate::platform::rel(0x80C6_76C8));
        DaEnBossCastleLudwig::at(this).set_self_ptr(this as u32);
        DaEnBossCastleLudwig::at(this).set_unk_ebc(crate::platform::rel(0x80C6_7D78));
        DaEnBossCastleLudwig::at(this).set_self_ptr_ec0(this as u32);
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossCastleLudwig::OFFSET_UNK_EC4) as u32,
            crate::platform::rel(0x80C0_A250usize) as u32,
            crate::platform::rel(0x80C0_05B0usize) as u32,
            0x128,
            2,
        );
        platform::write_u32(this + DaEnBossCastleLudwig::OFFSET_VPTR, crate::platform::rel(0x80C5_B970));
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossCastleLudwig::OFFSET_UNK_114C) as u32,
            crate::platform::rel(0x80C0_A330),
            crate::platform::rel(0x80C0_A350usize) as u32,
            0x10,
            3,
        );
        platform::write_u32(this + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL, 0x8035_0068);
        DaEnBossCastleLudwig::at(this).set_chain_head((this + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL) as u32);
        DaEnBossCastleLudwig::at(this).set_unk_1180(0);
        DaEnBossCastleLudwig::at(this).set_unk_118c((this + DaEnBossCastleLudwig::OFFSET_UNK_117C) as u32);
        DaEnBossCastleLudwig::at(this).set_unk_1190(0);
        DaEnBossCastleLudwig::at(this).set_unk_1194(0);
        DaEnBossCastleLudwig::at(this).set_unk_117c(crate::platform::rel(0x80C5_C028));
        DaEnBossCastleLudwig::at(this).set_prev_node(0);
        DaEnBossCastleLudwig::at(this).set_next_node(0);
        platform::write_u32(this + DaEnBossCastleLudwig::OFFSET_UNK_1198, crate::platform::rel(0x80C5_C01C));
        platform::call1(0x802D_7AA0, (this + DaEnBossCastleLudwig::OFFSET_EFFECT) as u32);
        DaEnBossCastleLudwig::at(this).set_unk_12d0(0);
        DaEnBossCastleLudwig::at(this).set_unk_12d4(0);
        DaEnBossCastleLudwig::at(this).set_unk_12d8(0);
        DaEnBossCastleLudwig::at(this).set_unk_12d9(0);
        DaEnBossCastleLudwig::at(this).set_unk_12dc(0);
        DaEnBossCastleLudwig::at(this).set_unk_12e0(0);
        platform::write_u32(this + DaEnBossCastleLudwig::OFFSET_EFFECT, 0x8031_0ED8);
    }
    this
}

/// Initializes one 0x128-byte element of the array at `+0xEC4`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0a250`, address `0x80C0A250`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a250_FUN_80c0a250.c`.
///
/// # Arguments
/// * `this` - element storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802D7AA0`, writes vtable `0x80329958`, and zeroes
/// `+0x114..+0x124`.
///
/// # Safety
/// `this` must point to writable storage of at least `0x128` bytes.
///
/// # Confidence
/// medium - the export prints the `0x802D7AA0` call without its receiver; the
/// receiver is inferred from the sibling constructors that always pass the
/// sub-object address.
pub unsafe fn init_array_element_80c0a250(this: usize) -> usize {
    platform::call1(0x802D_7AA0, this as u32);
    FBase::at(this).set_id(0x8032_9958);
    DBaseActor::at(this).set_gravity(0.0);
    DBaseActor::at(this).set_fall_speed_limit(0.0);
    platform::write_u8(this + DBaseActor::OFFSET_ACCEL, 0);
    DBaseActor::at(this).set_unk_11d_u8(0);
    DBaseActor::at(this).set_flags_120(0);
    platform::write_u32(this + DBaseActor::OFFSET_DRAW_ENABLED, 0);
    this
}

/// Destroys one 0x10-byte element of the array at `+0x114C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0a350`, address `0x80C0A350`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a350_FUN_80c0a350.c`.
///
/// # Arguments
/// * `this` - element to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802BE7C0(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live element.
///
/// # Confidence
/// high - guard and calls are literal.
pub unsafe fn destroy_array_element_80c0a350(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x802B_E7C0, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Spawns the three rig effects at `+0x1140..+0x1148`.
///
/// The nine-word offset table is built from the constants at
/// `0x80C57474/80/84` and the scale `0x80C5B83C`; each effect is placed at
/// `+0x1118/+0x111C/+0x1120` plus one triplet, stores its handle in the rig
/// array, and receives the height `+0x1128 + 0x80C5B870` at `+0x758`. The
/// per-rig z offsets `0x80C5B874/78/7C` are written to `+0x750`, all three
/// rigs play clip `0x8082F9E0`, and the first two are linked to the third's
/// `+0x6A0` block through `+0x74C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0a6f0`, address `0x80C0A6F0`, size 412 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a6f0_FUN_80c0a6f0.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the owner from
///   the incoming `r3` (`mr r27,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the boss actor; the incoming `r3`.
///
/// # Side effects
/// Creates three effects, writes the rig array `+0x1140..+0x1148` and their
/// `+0x750/+0x758/+0x74C` fields, and calls each rig's class slot `+0xD4`.
///
/// # Safety
/// The object must be live and the effect factory must accept the
/// five-argument form.
///
/// # Confidence
/// high - the offset table, stores and call order are exact.
pub unsafe fn spawn_three_rig_actors_80c0a6f0(actor: usize) {
    let spread = platform::read_f32(crate::platform::rel(0x80C5_7480)) * platform::read_f32(crate::platform::rel(0x80C5_B83C));
    let mut offsets = [
        -spread,
        platform::read_f32(crate::platform::rel(0x80C5_7484)),
        platform::read_f32(crate::platform::rel(0x80C5_7474)),
        platform::read_f32(crate::platform::rel(0x80C5_7474)),
        platform::read_f32(crate::platform::rel(0x80C5_7484)),
        platform::read_f32(crate::platform::rel(0x80C5_7474)),
        spread,
        platform::read_f32(crate::platform::rel(0x80C5_7484)),
        platform::read_f32(crate::platform::rel(0x80C5_7474)),
    ];

    let mut index = 0usize;
    while index < 3 {
        // `addi r5,r1,0x14`: 0x80064610 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(0x14, [
            DaEnBossCastleLudwig::at(actor).base_x() + offsets[index * 3],
            DaEnBossCastleLudwig::at(actor).base_y() + offsets[index * 3 + 1],
            DaEnBossCastleLudwig::at(actor).base_z() + offsets[index * 3 + 2],
        ]);
        let effect = platform::call5(0x8006_4610, 0xFF, 0, position.as_mut_ptr() as u32, 0, 0);
        platform::write_u32(actor + DaEnBossCastleLudwig::OFFSET_RIG_0 + index * 4, effect);
        RecResultOf80064610LudwigCastle::at(effect as usize).set_unk_758(DaEnBossCastleLudwig::at(actor).rise_height() + platform::read_f32(crate::platform::rel(0x80C5_B870)));
        index += 1;
    }

    let first = DaEnBossCastleLudwig::at(actor).rig_0() as usize;
    let second = DaEnBossCastleLudwig::at(actor).rig_1() as usize;
    let third = DaEnBossCastleLudwig::at(actor).rig_2() as usize;
    RecDaEnBossCastleLudwigRig0::at(first).set_unk_750(platform::read_u32(crate::platform::rel(0x80C5_B874)));
    RecDaEnBossCastleLudwigRig1::at(second).set_unk_750(platform::read_u32(crate::platform::rel(0x80C5_B878)));
    RecDaEnBossCastleLudwigRig2::at(third).set_unk_750(platform::read_u32(crate::platform::rel(0x80C5_B87C)));
    vcall2(first + RecDaEnBossCastleLudwigRig0::OFFSET_UNK_60, 0xD4, first as u32, crate::platform::rel(0x8082_F9E0));
    vcall2(second + RecDaEnBossCastleLudwigRig1::OFFSET_UNK_60, 0xD4, second as u32, crate::platform::rel(0x8082_F9E0));
    vcall2(third + RecDaEnBossCastleLudwigRig2::OFFSET_UNK_60, 0xD4, third as u32, crate::platform::rel(0x8082_F9E0));
    RecDaEnBossCastleLudwigRig0::at(first).set_unk_74c((third + RecDaEnBossCastleLudwigRig2::OFFSET_UNK_6A0) as u32);
    RecDaEnBossCastleLudwigRig1::at(second).set_unk_74c((third + RecDaEnBossCastleLudwigRig2::OFFSET_UNK_6A0) as u32);
}

/// Spawns effect `0x187` just above the object's position.
///
/// The stored position is `(+0x1118, 0x80C57488 + +0x111C, 0x80C5748C)` and
/// the handle is kept at `+0x11A8`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0a890`, address `0x80C0A890`, size 124 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a890_FUN_80c0a890.c`.
///
/// # Arguments
/// * `actor` - owner of the spawn position.
///
/// # Side effects
/// Calls `0x80064610(0x187, 0, &pos, 0, 0)` and writes `+0x11A8`.
///
/// # Safety
/// `actor` must be valid.
///
/// # Confidence
/// high - id, position and store are literal.
pub unsafe fn spawn_actor_187_80c0a890(actor: usize) {
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        DaEnBossCastleLudwig::at(actor).base_x().to_bits(),
        (platform::read_f32(crate::platform::rel(0x80C5_7488)) + DaEnBossCastleLudwig::at(actor).base_y()).to_bits(),
        platform::read_u32(crate::platform::rel(0x80C5_748C)),
    ]);
    let effect = platform::call5(0x8006_4610, 0x187, 0, position.as_mut_ptr() as u32, 0, 0);
    DaEnBossCastleLudwig::at(actor).set_drop_effect(effect);
}

/// Tests one collision cell and triggers the impact sound on a `0x30` result.
///
/// `// observed:` the floor grid is read from `0x80429DD0`; the query uses the
/// signed x and negated y cast to 16 bits, the object's side byte at `+0x38F`
/// and the "solid" flag 1. On result `0x30` the body clears the flag with
/// `0x80077860` and plays the surface sound `0x800925F0(0x80429EE8, pos, 2, 0)`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0ac50`, address `0x80C0AC50`, size 264 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0ac50_FUN_80c0ac50.c`.
///
/// # Arguments
/// * `x` - world x as a double.
/// * `y` - world y as a double.
/// * `actor` - owner providing the side byte `+0x38F`.
///
/// # Returns
/// `true` when the grid query returns cell id `0x30`.
///
/// # Side effects
/// Clears the solid flag of the touched cell and plays a surface sound.
///
/// # Safety
/// The grid globals and the object must be live. Two dead local assignments
/// in the export are omitted.
///
/// # Confidence
/// medium - the query arguments and result test are exact; the meaning of
/// `0x30` and of the global grids is inferred.
pub unsafe fn test_collision_cell_80c0ac50(x: f64, y: f64, actor: usize) -> bool {
    let grid = platform::read_u32(0x8042_9DD0);
    let side = DActor::at(actor).layer() as u32;
    let x_word = (x as i32) as u32 & 0xFFFF;
    let y_word = (-(y as i32)) as u32 & 0xFFFF;

    let cell = platform::call5(0x8007_75A0, grid, x_word, y_word, side, 1) as u16 as i16;
    if cell == 0x30 {
        platform::call5(0x8007_7860, grid, x_word, y_word, side, 0);
        let mut position = crate::platform::GuestLocal::new( [x as f32, y as f32, platform::read_f32(crate::platform::rel(0x80C5_749C))]);
        platform::call4(
            0x8009_25F0,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            2,
            0,
        );
    }
    cell == 0x30
}

/// Returns the duration constant selected by two class-slot queries.
///
/// The two virtual calls are slots `+0xC` and `+0x10` of the object at
/// `+0x5F8`. When both return 0 the short constant `0x80C5B88E` is used;
/// otherwise the long constant `0x80C5B88C` is returned.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b2c0`, address `0x80C0B2C0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b2c0_FUN_80c0b2c0.c`.
///
/// # Arguments
/// * `actor` - owner of the object at `+0x5F8`.
///
/// # Returns
/// The selected signed 16-bit duration constant.
///
/// # Side effects
/// Calls the two virtual slots; no stores.
///
/// # Safety
/// `+0x5F8` must hold a readable object with a vtable.
///
/// # Confidence
/// medium - the slot offsets and constants are exact; the virtual receivers
/// are printed without arguments.
pub unsafe fn select_value_by_query_80c0b2c0(actor: usize) -> i32 {
    let mut active = true;
    let probe = DEnBoss::at(actor).hit_points() as usize;
    if vcall0(probe, 0xC) == 0 && vcall0(probe, 0x10) == 0 {
        active = false;
    }
    if active {
        read_i16(crate::platform::rel(0x80C5_B88C)) as i32
    } else {
        read_i16(crate::platform::rel(0x80C5_B88E)) as i32
    }
}

/// Selects the rig object at `+0x1140/+0x1144/+0x1148` closest to `x`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b440`, address `0x80C0B440`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b440_FUN_80c0b440.c`.
///
/// # Arguments
/// * `x` - world x as a double.
/// * `actor` - owner of the three rig pointers.
///
/// # Returns
/// `0`, `1` or `2` for the closest rig, using the same abs/bound idiom as the
/// export.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// The three rig pointers must be live.
///
/// # Confidence
/// high - the three-distance selection is literal.
pub unsafe fn select_closest_rig_80c0b440(x: f64, actor: usize) -> u8 {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_7474));

    let first = DaEnBossCastleLudwig::at(actor).rig_0() as usize;
    let mut delta = x as f32 - RecDaEnBossCastleLudwigRig0::at(first).unk_ac();
    if delta <= zero {
        delta = -delta;
    }
    let mut best = platform::read_f32(crate::platform::rel(0x80C5_74A8));
    if delta < platform::read_f32(crate::platform::rel(0x80C5_74A8)) {
        best = delta;
    }

    let second = DaEnBossCastleLudwig::at(actor).rig_1() as usize;
    let mut delta = x as f32 - RecDaEnBossCastleLudwigRig1::at(second).unk_ac();
    if delta <= zero {
        delta = -delta;
    }
    let mut index = (delta < best) as u8;
    if index != 0 {
        best = delta;
    }

    let third = DaEnBossCastleLudwig::at(actor).rig_2() as usize;
    let mut delta = x as f32 - RecDaEnBossCastleLudwigRig2::at(third).unk_ac();
    if delta <= zero {
        delta = -delta;
    }
    if delta < best {
        index = 2;
    }
    index
}

/// Spawns the `Wm_ob_witchcraftup` effect and starts its scale animation.
///
/// The spawn position is `(+0x1118, +0x111C + 0x80C57480 * 0x80C5B8D0,
/// +0x1120)`. The phase-effect object at `+0x11BC` receives the name through
/// slot `+0xA0`, three scale words through slot `+0x74`, and the blend value
/// `0x80C5B8CC` through slot `+0x2C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b520`, address `0x80C0B520`, size 232 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b520_FUN_80c0b520.c`.
///
/// # Arguments
/// * `actor` - owner of the effect object at `+0x11BC`.
///
/// # Side effects
/// Spawns and configures the effect.
///
/// # Safety
/// `actor+0x11BC` must be a live effect object.
///
/// # Confidence
/// high - mirrors the translated [`spawn_witchcraft_effect_80c07870`] with a different name,
/// position source and scale table.
pub unsafe fn spawn_witchcraftup_effect_80c0b520(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DaEnBossCastleLudwig::at(actor).base_x().to_bits(),
        (DaEnBossCastleLudwig::at(actor).base_y()
            + platform::read_f32(crate::platform::rel(0x80C5_7480)) * platform::read_f32(crate::platform::rel(0x80C5_B8D0)))
        .to_bits(),
        DaEnBossCastleLudwig::at(actor).base_z().to_bits(),
    ]);
    vcall6(
        actor + DaEnBossCastleLudwig::OFFSET_EFFECT,
        0xA0,
        (actor + DaEnBossCastleLudwig::OFFSET_EFFECT) as u32,
        crate::platform::rel(0x80C5_B944), // s_Wm_ob_witchcraftup
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(0x80C5_74AC)),
        platform::read_u32(crate::platform::rel(0x80C5_74B0)),
        platform::read_u32(crate::platform::rel(0x80C5_74B0)),
    ]);
    vcall4(
        actor + DaEnBossCastleLudwig::OFFSET_EFFECT,
        0x74,
        (actor + DaEnBossCastleLudwig::OFFSET_EFFECT) as u32,
        scale.as_mut_ptr() as u32,
        0,
        3,
    );
    vcall_f64_2(
        actor + DaEnBossCastleLudwig::OFFSET_EFFECT,
        0x2C,
        platform::read_f32(crate::platform::rel(0x80C5_B8CC)) as f64,
        (actor + DaEnBossCastleLudwig::OFFSET_EFFECT) as u32,
        3,
    );
}

/// Adds the selected rig's height to the actor's y position.
///
/// The signed index byte at `+0x1134` selects one of the three rig handles at
/// `+0x1140/+0x1144/+0x1148`. The selected rig's `+0xB0` height is added to
/// the reference height at `+0x1138` and stored as the actor's new `+0xB0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b4e0`, address `0x80C0B4E0`, size 40 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b4e0_FUN_80c0b4e0.c`.
///
/// # Arguments
/// * `actor` - actor with the rig table at `+0x1134..+0x1148`.
///
/// # Side effects
/// Writes the actor's y position `+0xB0`.
///
/// # Safety
/// `actor` must be valid and the selected rig handle must be non-null.
///
/// # Confidence
/// high - the signed index scaling and both loads are literal.
pub unsafe fn set_y_from_rig_80c0b4e0(actor: usize) {
    let index = DaEnBossCastleLudwig::at(actor).rig_slot() as usize;
    let rig = platform::read_u32(actor + DaEnBossCastleLudwig::OFFSET_RIG_0 + index * 4) as usize;
    DBaseActor::at(actor).pos().set_y(DaEnBossCastleLudwig::at(actor).base_height() + Rec80c0b4e0Rig::at(rig).unk_b0());
}

/// Compares the actor's `:`-suffix name with a candidate string.
///
/// `// observed:` both strings are split with `0x802E1C40`; when each contains
/// a `:` the comparison starts one byte after it. Slot `+0x20` supplies the
/// actor's own name. `0x802E1AB4` compares the two suffixes and the result is
/// inverted, so the function returns 1 on equality.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e230`, address `0x80C0E230`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e230_FUN_80c0e230.c`.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its name.
/// * `candidate` - pointer to the C string to compare with.
///
/// # Returns
/// `1` when the suffixes are equal, `0` otherwise.
///
/// # Side effects
/// One virtual call and two string-helper calls; no stores.
///
/// # Safety
/// `this` must hold a readable vtable and `candidate` must be a C string.
///
/// # Confidence
/// medium - the flow and the `:` split are exact; the helper roles
/// (`strchr`/`strcmp` shapes) are inferred from the arguments.
pub unsafe fn compare_object_name_80c0e230(this: usize, candidate: u32) -> u32 {
    let mut candidate = candidate;
    let colon = platform::call2(0x802E_1C40, candidate, 0x3A);
    if colon != 0 {
        candidate = colon + 1;
    }
    let name = vcall1(this, 0x20, this as u32);
    let colon = platform::call2(0x802E_1C40, name, 0x3A);
    let equal = platform::call2(0x802E_1AB4, colon + 1, candidate) as i32;
    (equal == 0) as u32
}

/// Spawns the `0x188` chain effects, the `0x189` tip effect and relinks the
/// three-node list used by the `0x1118` effect rig.
///
/// The three nodes at `+0x114C`, `+0x115C` and `+0x116C` are appended to the
/// list at `+0x1188` while the count at `+0x1194` advances. Each listed node
/// then receives a `0x188` effect at `+0x0C`, laid out on a `256.0`-step line
/// from `+0x11AC`. A `0x189` effect is spawned at `+0x11A4` and two callbacks
/// (`0x806F53C0`, `0x806F53E0`) arm it. The doubly-linked pair at
/// `+0x1150`/`+0x1154` is unlinked, and the `+0x1198` node is appended.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0a910`, address `0x80C0A910`, size 504 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0a910_FUN_80c0a910.c`.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the image reads the actor from
///   the incoming `r3` (`mr r31,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the boss actor; the incoming `r3`.
///
/// # Side effects
/// Writes `+0x11AC`, `+0x11B0`, `+0x11A4`, `+0x1150`, `+0x1154` and
/// `+0x1194`; writes `+0x0C` of every listed node; spawns `0x188`/`0x189`
/// effects.
///
/// # Safety
/// The actor and every list node must be live; the `0x80064610` spawner must
/// accept the three-float position.
///
/// # Confidence
/// medium - the list walk, the three appends and the unlink are literal; the
/// `0x802BE800` list role and the paired-single staging are inferred.
pub unsafe fn spawn_chain_actors_80c0a910(actor: usize) {
    // The export stages local_68/local_64/local_60 as one three-float vector.
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut node = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    node[0] = DaEnBossCastleLudwig::at(actor).base_x();
    node[1] = DaEnBossCastleLudwig::at(actor).base_y();
    node[2] = platform::read_f32(crate::platform::rel(0x80C5_7474)); // 0.0

    let raised = platform::read_f32(crate::platform::rel(0x80C5_7478)) + DaEnBossCastleLudwig::at(actor).base_y();
    DaEnBossCastleLudwig::at(actor).set_drop_height(raised);
    DaEnBossCastleLudwig::at(actor).set_bounce_threshold(raised);

    platform::call2(
        0x802B_E800,
        (actor + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL) as u32,
        (actor + DaEnBossCastleLudwig::OFFSET_UNK_114C) as u32,
    );
    DaEnBossCastleLudwig::at(actor).set_unk_1194(DaEnBossCastleLudwig::at(actor).unk_1194() + 1);
    platform::call2(
        0x802B_E800,
        (actor + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL) as u32,
        (actor + DaEnBossCastleLudwig::OFFSET_UNK_115C) as u32,
    );
    DaEnBossCastleLudwig::at(actor).set_unk_1194(DaEnBossCastleLudwig::at(actor).unk_1194() + 1);
    platform::call2(
        0x802B_E800,
        (actor + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL) as u32,
        (actor + DaEnBossCastleLudwig::OFFSET_UNK_116C) as u32,
    );
    DaEnBossCastleLudwig::at(actor).set_unk_1194(DaEnBossCastleLudwig::at(actor).unk_1194() + 1);

    let step = platform::read_f32(crate::platform::rel(0x80C5_7478)); // 256.0
    let bias = read_f64(crate::platform::rel(0x80C5_7490)); // 2^52 + 2^31
    let mut cursor = DaEnBossCastleLudwig::at(actor).chain_head() as usize;
    let mut index = 0u32;
    while cursor != actor + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL {
        node[2] = platform::read_f32(crate::platform::rel(0x80C5_748C)); // -100.0
        let offset = int_to_double(index.wrapping_sub(1), bias) as f32;
        node[1] = (DaEnBossCastleLudwig::at(actor).drop_height()
            + (step as f64 * offset as f64) as f32) as f32;
        let effect = platform::call5(0x8006_4610, 0x188, 0, node.as_ptr() as u32, 0, 0);
        RecDaEnBossCastleLudwigChainHead::at(cursor).set_unk_c(effect);
        index += 1;
        cursor = RecDaEnBossCastleLudwigChainHead::at(cursor).unk_8() as usize;
    }

    node[1] = DaEnBossCastleLudwig::at(actor).drop_height() - platform::read_f32(crate::platform::rel(0x80C5_7478));
    node[2] = platform::read_f32(crate::platform::rel(0x80C5_748C));
    let tip = platform::call5(0x8006_4610, 0x189, 0, node.as_ptr() as u32, 0, 0);
    DaEnBossCastleLudwig::at(actor).set_tip_effect(tip);
    platform::call2(crate::platform::rel(0x806F_53C0), tip, 0);
    platform::call2(crate::platform::rel(0x806F_53E0), DaEnBossCastleLudwig::at(actor).holder_a(), 0);

    if DaEnBossCastleLudwig::at(actor).unlink_prev() != 0 {
        let link = DaEnBossCastleLudwig::at(actor).unlink_prev() as usize;
        platform::write_u32(link + 8, DaEnBossCastleLudwig::at(actor).unlink_next());
    }
    if DaEnBossCastleLudwig::at(actor).unlink_next() != 0 {
        let link = DaEnBossCastleLudwig::at(actor).unlink_next() as usize;
        platform::write_u32(link + 4, DaEnBossCastleLudwig::at(actor).unlink_prev());
    }
    DaEnBossCastleLudwig::at(actor).set_unlink_prev(0);
    DaEnBossCastleLudwig::at(actor).set_unlink_next(0);

    DaEnBossCastleLudwig::at(actor).set_unk_1194(DaEnBossCastleLudwig::at(actor).unk_1194() - 1);
    platform::call2(
        0x802B_E800,
        DaEnBossCastleLudwig::at(actor).chain_head(),
        (actor + DaEnBossCastleLudwig::OFFSET_UNK_1198) as u32,
    );
    DaEnBossCastleLudwig::at(actor).set_unk_1194(DaEnBossCastleLudwig::at(actor).unk_1194() + 1);
}

/// Probes a `3 x 8` tile grid around three holder objects and fires sound
/// `0x58A` once when any probe reports a solid tile.
///
/// The three holders live at `+0x1140`, `+0x1144` and `+0x1148`. For each
/// holder the grid starts at `holder.x - 64.0` and advances by `16.0` for eight
/// columns; every probe uses `holder.y + 16.0`. The result is OR-accumulated,
/// so one hit arms the one-shot flag at `+0x11B8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0ab10`, address `0x80C0AB10`, size 320 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0ab10_FUN_80c0ab10.c`.
/// - Removed: the `_restgpr_26` epilogue call (`0x802DCDBC`); the image reads
///   the actor from the incoming `r3` (`mr r26,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - actor with the `+0x1140` holder array and the `+0x11B8` flag.
///
/// # Side effects
/// Up to 24 `0x80C0AC50` probes; on the first hit writes `+0x11B8 = 1` and
/// plays sound `0x58A` through `0x80197BF0` with the `+0x1118` position.
///
/// # Safety
/// The three holder pointers must be live and the hit flag must be writable.
///
/// # Confidence
/// medium - the loop bounds, the `16.0`/`64.0` offsets and the sound call are
/// literal; the `0x80C0AC50` tile semantics and the GQR staging are inferred.
pub unsafe fn probe_tile_grid_80c0ab10(actor: usize) {
    let mut hit = false;

    let mut row = 0usize;
    while row < 3 {
        let holder = platform::read_u32(actor + DaEnBossCastleLudwig::OFFSET_RIG_0 + row * 4) as usize;
        let base_x = Rec80c0ab10Holder::at(holder).unk_ac() - platform::read_f32(crate::platform::rel(0x80C5_7498));
        let base_y = Rec80c0ab10Holder::at(holder).unk_b0() + platform::read_f32(crate::platform::rel(0x80C5_7480));
        let mut column = 0u32;
        loop {
            let x = base_x + platform::read_f32(crate::platform::rel(0x80C5_7480)) * column as f32;
            if call_ff_u(crate::platform::rel(0x80C0_AC50), x as f64, base_y as f64, actor as u32) != 0 {
                hit = true;
            }
            column += 1;
            if column >= 8 {
                break;
            }
        }
        row += 1;
    }

    if DaEnBossCastleLudwig::at(actor).hit_latch() == 0 && hit {
        let mut splash = crate::platform::GuestLocal::new( [0u32; 2]);
        platform::call2(
            0x8006_A4B0,
            splash.as_mut_ptr() as u32,
            (actor + DaEnBossCastleLudwig::OFFSET_BASE_X) as u32,
        );
        platform::call4(
            0x8019_7BF0,
            (actor + DEnBoss::OFFSET_SOUND) as u32,
            0x58A,
            splash.as_ptr() as u32,
            0,
        );
        DaEnBossCastleLudwig::at(actor).set_hit_latch(1);
    }
}

/// Runs the phase-2 chain update of the `0x1118` effect rig.
///
/// When the context word is `2`, the function walks the chain linked from
/// `+0x1184` to the sentinel at `+0x1188`, places every `+0x0C` effect on a
/// `256.0`-step vertical ladder, and calls its slot `+0x288`. If the three
/// `+0x394` probes all match (tags `0x80C6D4A4`, `0x80C6D2E8`, `0x80C6D328`)
/// the rig drops by `+0x11B4`; below the `+0x11B0` floor the two holders at
/// `+0x1158`/`+0x1168` exchange slots `+0x284`/`+0x280` and the rig is raised
/// by `256.0`. The context release `0x800A8D90` runs on every path.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0add0`, address `0x80C0ADD0`, size 508 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0add0_FUN_80c0add0.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The old `call_u64` split the
///   helper's fake `r3:r4` return **reversed**: `r3` is the actor (`mr r25,r3`,
///   `lwz r12,0x394(r25)`) and `r4` is the mode (`cmpwi cr0,r4,2`,
///   `mr r26,r4`). They are now the explicit parameters `actor`/`mode`.
///
/// # Arguments
/// * `actor` - the effect-rig context object; the incoming `r3`.
/// * `mode` - the context word compared against `2`; the incoming `r4`.
///
/// # Side effects
/// Writes `+0x11AC` and the `+0xAC/+0xB0/+0xB4` position of every chained
/// effect; calls virtual slots `+0x28`, `+0x18`, `+0x284`, `+0x280`, `+0x288`
/// and `0x800A8D90`.
///
/// # Safety
/// The context object must be live and every chain node must own a valid
/// effect object.
///
/// # Confidence
/// medium - every field, tag and call is literal.
pub unsafe fn da_en_boss_castle_ludwig_post_execute(actor: usize, mode: u32) {
    if mode == 2 {
        // observed: the second and third calls in this same export print the
        // receiver argument `(actor + 0x394)`; the first drops it.
        let list = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
        if vcall2(list, 0x18, list as u32, crate::platform::rel(0x80C6_D4A4)) != 0 {
            let list = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
            if vcall2(list, 0x18, list as u32, crate::platform::rel(0x80C6_D2E8)) != 0 {
                let list = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
                if vcall2(list, 0x18, list as u32, crate::platform::rel(0x80C6_D328)) != 0 {
                    let height = DaEnBossCastleLudwig::at(actor).drop_height()
                        - DaEnBossCastleLudwig::at(actor).fall_speed();
                    DaEnBossCastleLudwig::at(actor).set_drop_height(height);
                    if height - DaEnBossCastleLudwig::at(actor).bounce_threshold()
                        < platform::read_f32(crate::platform::rel(0x80C5_7474))
                    {
                        let first = DaEnBossCastleLudwig::at(actor).holder_a() as usize;
                        let second = DaEnBossCastleLudwig::at(actor).holder_b() as usize;
                        vcall2(first + 0x60, 0x284, first as u32, second as u32);
                        let second = DaEnBossCastleLudwig::at(actor).holder_b() as usize;
                        vcall1(second + 0x60, 0x280, second as u32);
                        DaEnBossCastleLudwig::at(actor).set_drop_height(DaEnBossCastleLudwig::at(actor).drop_height()
                                + platform::read_f32(crate::platform::rel(0x80C5_7478)));
                    }
                }
            }
        }

        let x = DaEnBossCastleLudwig::at(actor).base_x().to_bits();
        let z = platform::read_u32(crate::platform::rel(0x80C5_74A0)); // -3500.0
        let step = platform::read_f32(crate::platform::rel(0x80C5_7478)); // 256.0
        let bias = read_f64(crate::platform::rel(0x80C5_7490)); // 2^52 + 2^31
        let mut index = 0u32;
        let mut cursor = DaEnBossCastleLudwig::at(actor).chain_head() as usize;
        while cursor != actor + DaEnBossCastleLudwig::OFFSET_CHAIN_SENTINEL {
            let effect = RecDaEnBossCastleLudwigChainHead::at(cursor).unk_c() as usize;
            RecDaEnBossCastleLudwigPostExecuteEffect::at(effect).set_unk_ac(x);
            let offset = int_to_double(index.wrapping_sub(1), bias) as f32;
            let y = DaEnBossCastleLudwig::at(actor).drop_height()
                + (step as f64 * offset as f64) as f32;
            RecDaEnBossCastleLudwigPostExecuteEffect::at(effect).set_unk_b0(y);
            RecDaEnBossCastleLudwigPostExecuteEffect::at(effect).set_unk_b4(z);
            vcall1(effect + RecDaEnBossCastleLudwigPostExecuteEffect::OFFSET_UNK_60, 0x288, effect as u32);
            index += 1;
            cursor = RecDaEnBossCastleLudwigChainHead::at(cursor).unk_8() as usize;
        }
    }

    platform::call2(0x800A_8D90, actor as u32, mode);
}

/// Resolves five `+0x30` links and recurses on the next one.
///
/// Identical control flow to [`find_pending_chain_node_80c09ed0`]; the export differs only in the
/// relocated link addresses.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0e150`, address `0x80C0E150`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e150_FUN_80c0e150.c`.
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
/// high - the body is byte-identical to `0x80C11A70` and matches
/// [`find_pending_chain_node_80c09ed0`] instruction for instruction after relocation.
pub unsafe fn find_chain_node_before_flagged_80c0e150(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c0e150Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C0_E150u32), || find_chain_node_before_flagged_80c0e150(Rec80c0e150Current::at(current).unk_30() as usize))
    }
}

// ---------------------------------------------------------------------------
// Wave 24 - actor constructor, aim clamp, collision/contact setup, the last
// name comparators and the remaining release wrappers
// ---------------------------------------------------------------------------

/// Clears an object through the base teardown, then releases it if asked.
///
/// `0x8015F800(this, 0)` runs whenever `this` is non-null. The allocator
/// release `0x802B9280(this)` runs only when `free_it` is positive. This is the
/// shared shape of the remaining 88/92-byte release wrappers in the module.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0df20`, address `0x80C0DF20`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0df20_FUN_80c0df20.c`.
///
/// # Arguments
/// * `this` - object to release, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free_it > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object whose base teardown is valid.
///
/// # Confidence
/// high - the comma expression and both guards are literal.
pub unsafe fn destroy_object_80c0df20(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0df80`, address `0x80C0DF80`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0df80_FUN_80c0df80.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn destroy_object_80c0df80(this: usize, free_it: i32) -> usize {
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
/// `FUN_80c0e2f0`, address `0x80C0E2F0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e2f0_FUN_80c0e2f0.c`.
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
pub unsafe fn call_interface_slot_18_80c0e2f0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0e320`, address `0x80C0E320`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e320_FUN_80c0e320.c`.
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
pub unsafe fn call_interface_slot_24_80c0e320(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the fixed address of the module-image word `DAT_80c7027c`.
///
/// `// inferred:` first of the 9-entry 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060`; the previous inventory entry is `FUN_80c0df80`
/// at `0x80C0DF80` (92 bytes); the next is `FUN_80c0dff0` at `0x80C0DFF0` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c0dfe0` at `0x80C0DFE0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0dfe0_FUN_80c0dfe0.c`
///
/// # Returns
/// `0x80C7027C`, the address of `DAT_80c7027c`. The export returns the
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
pub unsafe fn get_static_80c7027c_80c0dfe0() -> usize {
    crate::platform::rel(0x80C7_027C)
}

/// Returns the fixed address of the module-image word `DAT_80c7023c`.
///
/// `// inferred:` entry 2 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0dff0` at `0x80C0DFF0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0dff0_FUN_80c0dff0.c`
///
/// # Returns
/// `0x80C7023C`, the address of `DAT_80c7023c`. The export returns the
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
pub unsafe fn get_static_80c7023c_80c0dff0() -> usize {
    crate::platform::rel(0x80C7_023C)
}

/// Returns the opaque state word `0x80358704`.
///
/// `// inferred:` entry 3 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e000` at `0x80C0E000` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e000_FUN_80c0e000.c`
///
/// # Returns
/// `0x80358704`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 10 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358704_80c0e000() -> u32 {
    0x8035_8704
}

/// Returns the opaque state word `0x803586C4`.
///
/// `// inferred:` entry 4 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e010` at `0x80C0E010` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e010_FUN_80c0e010.c`
///
/// # Returns
/// `0x803586C4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 8 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803586c4_80c0e010() -> u32 {
    0x8035_86C4
}

/// Returns the fixed address of the module-image word `DAT_80c701fc`.
///
/// `// inferred:` entry 5 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e020` at `0x80C0E020` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e020_FUN_80c0e020.c`
///
/// # Returns
/// `0x80C701FC`, the address of `DAT_80c701fc`. The export returns the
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
pub unsafe fn get_static_80c701fc_80c0e020() -> usize {
    crate::platform::rel(0x80C7_01FC)
}

/// Returns the opaque state word `0x80358584`.
///
/// `// inferred:` entry 6 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e030` at `0x80C0E030` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e030_FUN_80c0e030.c`
///
/// # Returns
/// `0x80358584`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 8 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358584_80c0e030() -> u32 {
    0x8035_8584
}

/// Returns the opaque state word `0x803583C4`.
///
/// `// inferred:` entry 7 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e040` at `0x80C0E040` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e040_FUN_80c0e040.c`
///
/// # Returns
/// `0x803583C4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 5 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803583c4_80c0e040() -> u32 {
    0x8035_83C4
}

/// Returns the fixed address of the module-image word `DAT_80c7017c`.
///
/// `// inferred:` entry 8 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e050` at `0x80C0E050` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e050_FUN_80c0e050.c`
///
/// # Returns
/// `0x80C7017C`, the address of `DAT_80c7017c`. The export returns the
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
pub unsafe fn get_static_80c7017c_80c0e050() -> usize {
    crate::platform::rel(0x80C7_017C)
}

/// Returns the fixed address of the module-image word `DAT_80c6ffbc`.
///
/// `// inferred:` entry 9 of 9 in the 12-byte constant-return run at
/// `0x80C0DFE0..0x80C0E060` (head: [`get_static_80c7027c_80c0dfe0`]).
///
/// # Original
/// - Ghidra: `FUN_80c0e060` at `0x80C0E060` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0e060_FUN_80c0e060.c`
///
/// # Returns
/// `0x80C6FFBC`, the address of `DAT_80c6ffbc`. The export returns the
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
pub unsafe fn get_static_80c6ffbc_80c0e060() -> usize {
    crate::platform::rel(0x80C6_FFBC)
}

// ---------------------------------------------------------------------------
// Handle accessor (0x80C00000 bucket, wave 117)
// ---------------------------------------------------------------------------
//
// The last untranslated entry of the `0x80C00000` bucket is the eight-byte
// accessor below. It sits just past the rig height adder `0x80C0B4E0`
// (`set_y_from_rig_80c0b4e0`), whose 40 bytes end at `0x80C0B508`; Ghidra's C export for
// `0x80C0B510` stops at `halt_baddata()`, so the body was decoded from the raw
// REL text (`lwz r3,0x770(r3)` / `b`) and the branch field was resolved from
// the REL relocation stream (module 0, `R_PPC_REL24`, addend `0x80162D00`).

/// Resolves the actor handle stored at `+0x770` through the `main.dol` lookup.
///
/// `// observed:` the raw REL text is two instructions: `lwz r3,0x770(r3)` and
/// `b 0x80162D00`. The 8-byte size in `functions.tsv` covers exactly the load
/// and the branch. The branch field carries an `R_PPC_REL24` relocation to
/// `main.dol` (module 0, addend `0x80162D00`), so the loaded word becomes the
/// single argument of `0x80162D00`, the bank lookup that selects its bucket
/// with `id & 7` and returns the node's `+0x08` descriptor word (or zero on a
/// miss; see [`crate::resource::registry::f_manager_search_base_by_id`]).
///
/// `// inferred:` `+0x770` holds a handle, not a pointer: the four callers in
/// this REL (`0x80C0B194`, `0x80C0C24C`, `0x80C0C2CC`, `0x80C0C3E4`) reach
/// this body with `bl`, and the first one clears `+0x770` right after the
/// lookup. Two of them pass the lookup result together with `this + 0x774` to
/// `0x806EEE20`, so `+0x770` and the three floats at `+0x774..+0x77C` form a
/// handle/vector pair. The same read-then-lookup chain appears inline in
/// [`send_player_position_to_linked_actor_80c191a0`] and [`send_player_position_to_linked_actor_80c43670`], which is why the shape is certain even
/// though this copy is out of line.
///
/// # Original
/// - Ghidra: `FUN_80c0b510` at `0x80C0B510` (8 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c0b510_FUN_80c0b510.c`
///
/// # Arguments
/// * `this` - object holding the handle word at `+0x770`.
///
/// # Returns
/// The descriptor word of the resolved bank node, or `0` when the handle does
/// not resolve.
///
/// # Side effects
/// None in this body. The callee reads the eight-bucket hash table at
/// `0x80377A70`.
///
/// # Safety
/// `this + 0x770` must be readable, and the loaded handle must be one the
/// `main.dol` lookup accepts.
///
/// # Confidence
/// high - both instructions decode from the raw text, the tail target is
/// relocation-backed and resolves to `0x80162D00`, and the inline siblings in
/// this file prove the `(handle) -> descriptor` shape.
pub unsafe fn forward_to_f_manager_search_base_by_id_80c0b510(this: usize) -> u32 {
    // observed: lwz r3,0x770(r3) ; b 0x80162D00 - the loaded handle is r3.
    platform::call1(0x8016_2D00, DEnTorideKokoopa::at(this).base_id())
}
