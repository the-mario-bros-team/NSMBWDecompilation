//! `daEnCrow_c`: 26 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, CrowberHolder, CrowberReference, CrowberScene, DBaseActor, DaEnCrow};

/// Module data at `0x80B2_C9FC`.
const DATA_80B2C9FC: usize = 0x80B2_C9FC;
/// Module data at `0x80B4_2E28`.
const STR_CROW_BODY_80B42E28: usize = 0x80B4_2E28;
/// Module data at `0x80B2_C9E8`.
const DATA_80B2C9E8: usize = 0x80B2_C9E8;
/// Module data at `0x80B2_CA38`.
const DATA_80B2CA38: usize = 0x80B2_CA38;
/// Module data at `0x80B7_1070`.
const STATE_80B71070: u32 = 0x80B7_1070;
/// Module data at `0x80B2_CA3C`.
const DATA_80B2CA3C: usize = 0x80B2_CA3C;
/// Module data at `0x80B4_2E60`.
const STR_ATTACK1_80B42E60: usize = 0x80B4_2E60;
/// Module data at `0x80B4_2E58`.
const STR_ATTACK2_80B42E58: usize = 0x80B4_2E58;
/// Module data at `0x80B2_CA4C`.
const DATA_80B2CA4C: usize = 0x80B2_CA4C;
/// Module data at `0x80B2_CA50`.
const DATA_80B2CA50: usize = 0x80B2_CA50;
/// Module data at `0x80B2_CAA8`.
const DATA_80B2CAA8: usize = 0x80B2_CAA8;
/// Module data at `0x80B2_CAB0`.
const DATA_80B2CAB0: usize = 0x80B2_CAB0;
/// Module data at `0x8042_C1A0`.
const DATA_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x80B2_C9F8`.
const DATA_80B2C9F8: usize = 0x80B2_C9F8;
/// Module data at `0x80B2_C9F0`.
const DATA_80B2C9F0: usize = 0x80B2_C9F0;
/// Module data at `0x80B2_C9E0`.
const DATA_80B2C9E0: usize = 0x80B2_C9E0;
/// Module data at `0x80B2_C9B0`.
const TABLE_80B2C9B0: usize = 0x80B2_C9B0;
/// Module data at `0x80B7_10F0`.
const MSG_80B710F0: u32 = 0x80B7_10F0;
/// Module data at `0x80B7_10B0`.
const MSG_80B710B0: u32 = 0x80B7_10B0;
/// Module data at `0x80B7_1130`.
const MSG_80B71130: u32 = 0x80B7_1130;
/// Module data at `0x8035_7BF4`.
const STATE_80357BF4: u32 = 0x8035_7BF4;
/// Module data at `0x8035_7BB4`.
const STATE_80357BB4: u32 = 0x8035_7BB4;
/// Module data at `0x80B4_2E20`.
const STR_CROW_80B42E20: usize = 0x80B4_2E20;
/// Module data at `0x80B4_2E10`.
const STR_G3D_CROW_80B42E10: usize = 0x80B4_2E10;
/// Module data at `0x80B2_CA34`.
const F32_80B2CA34: usize = 0x80B2_CA34;
/// Module data at `0x80B2_C9F8`.
const F32_80B2C9F8: usize = 0x80B2_C9F8;


/// Returns the crow to its body clip and seeds the facing speed.
///
/// # Original
/// - Ghidra: `FUN_80a4b230` at `0x80A4B230` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b230_FUN_80a4b230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and writes the `+0xE8`/`+0xEC`/`+0xF0` speed triple.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip, the table index and the three stores are literal.
pub unsafe fn da_en_crow_initialize_state_appear(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let zero = read_f32(crate::platform::rel(DATA_80B2C9FC));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblData80b2c9e8::at(crate::platform::rel(DATA_80B2C9E8)).item_0((face) as usize)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
}

/// Swoop-trigger frame step of the crow.
///
/// The `+0x544` holder is advanced, the carrier position is integrated by the
/// `0x80429E00 + 0x38` minus `0x80429DD0 + 0x8FEA8` displacement, and the
/// facing byte `+0x348` selects a lateral window: facing `0` compares the
/// `0x80B2CA38` margin above the position, facing `1` below it. Inside the
/// window the `0x80A4B140` query picks a target; on success its name byte is
/// copied to `+0x5D0` and the actor enters `0x80B71070`.
///
/// # Original
/// - Ghidra: `FUN_80a4b2b0` at `0x80A4B2B0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b2b0_FUN_80a4b2b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor in its loop state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, may write `+0x5D0` and changes state through `+0xD4`.
///
/// # Safety
/// The scene objects, the vtable and the target object must be valid.
///
/// # Confidence
/// medium - the window and the state switch are literal; the callee
/// `0x80A4B140` is untranslated and its result's role is inferred.
///
/// `+0x8FEA8` is the screen's left edge that `dBg_c` saved before it last
/// moved the screen, so the difference is how far the screen went sideways.
pub unsafe fn da_en_crow_execute_state_appear(actor: usize) {
    let holder = crate::game::layouts::DaEnCrow::at(actor as usize).unk_544() as usize;
    let holder_obj = CrowberHolder::at(holder as usize);
    call1(
        holder_obj.unk_1c() as usize,
        (actor + DaEnCrow::OFFSET_UNK_544) as u32,
    );
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let scene_obj = CrowberScene::at(scene as usize);
    let reference = platform::read_u32(DAT_80429DD0) as usize;
    let reference_obj = CrowberReference::at(reference as usize);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            + (scene_obj.unk_38() - reference_obj.unk_8fea8()));

    let height = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X) as f64;
    let margin = read_f32(crate::platform::rel(DATA_80B2CA38)) as f64;
    let face = crate::game::layouts::DActor::at(actor as usize).facing();
    let inside = if face == 0 {
        ((margin + height) as f32) < crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
    } else if face == 1 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() < ((height - margin) as f32)
    } else {
        false
    };

    if inside {
        let target = call1(crate::platform::rel(W126_FN_80A4B140), actor as u32) as usize;
        if target != 0 {
            let target_vtable = platform::read_u32(target + VPTR) as usize;
            // inferred: the +0x6C slot returns the target's name byte string.
            // observed: r3 = target at the `bctrl`.
            let name = call1(platform::read_u32(target_vtable + 0x6C) as usize, target as u32) as usize;
            crate::game::layouts::DaEnCrow::at(actor as usize).set_unk_5d0(platform::read_u8(name));
            call2(
                vmethod(actor, VPTR, 0xD4),
                actor as u32,
                crate::platform::rel(STATE_80B71070),
            );
        }
    }
}

/// Enters the `attack1` clip and clears the attack counters.
///
/// # Original
/// - Ghidra: `FUN_80a4b3b0` at `0x80A4B3B0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b3b0_FUN_80a4b3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor entering its first attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `attack1` (`0x80B42E60`), clears `+0x5BC` and copies the facing
/// speed into `+0x10C`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip name and all three stores are literal.
pub unsafe fn da_en_crow_initialize_state_loop(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2CA3C)) as f64,
        actor as u32,
        crate::platform::rel(STR_ATTACK1_80B42E60) as u32,
        0,
    );
    crate::game::layouts::DaEnCrow::at(actor as usize).set_unk_5bc(0);
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(crate::game::layouts::AgTblData80b2c9e8::at(crate::platform::rel(DATA_80B2C9E8)).item_0((face) as usize)));
}

/// Second `attack2` entry: computes the pitch step and raises sound `0x1EF`.
///
/// The vertical distance between `+0xB0` and the dive reference `+0x5D8`,
/// offset by `0x80B2CA4C` and scaled by `0x80B2CA50`, is clamped into
/// `0..7` and stored at `+0x5C8`. The position is then packaged with
/// `0x8006A4B0` and handed to the sound manager as request `0x1EF`;
/// `+0x5C0` is cleared and the re-arm timer `+0x500` is armed with `0x38`.
///
/// # Original
/// - Ghidra: `FUN_80a4b650` at `0x80A4B650` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b650_FUN_80a4b650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor in its second attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies a clip, writes `+0x5C8`, `+0x5C0` and `+0x500`, raises sound
/// `0x1EF` at the actor's position.
///
/// # Safety
/// The actor, its model holders and the sound manager must be valid.
///
/// # Confidence
/// high - the clamp bounds, the request id and every store are literal.
pub unsafe fn da_en_crow_initialize_state_swoop(actor: usize) {
    let body = DBaseActor::at(actor);
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(STR_ATTACK2_80B42E58) as u32,
        0,
    );

    let level = ((crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - crate::game::layouts::DaEnCrow::at(actor as usize).unk_5d8())
        - read_f32(crate::platform::rel(DATA_80B2CA4C)))
        * read_f32(crate::platform::rel(DATA_80B2CA50));
    let level = level as i32;
    if level < 0 {
        crate::game::layouts::DaEnCrow::at(actor as usize).set_unk_5c8(0);
    } else if level < 8 {
        crate::game::layouts::DaEnCrow::at(actor as usize).set_unk_5c8(level as u16);
    } else {
        crate::game::layouts::DaEnCrow::at(actor as usize).set_unk_5c8(7);
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1EF,
        position.as_mut_ptr() as u32,
        0,
    );
    crate::game::layouts::DaEnCrow::at(actor as usize).set_unk_5c0(0);
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x38);
}

/// Enters the body clip and seeds the dive speeds.
///
/// # Original
/// - Ghidra: `FUN_80a4b9a0` at `0x80A4B9A0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b9a0_FUN_80a4b9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor entering its dive.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and writes `+0xF4`, `+0x114` and `+0x118`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the table, both constants and the three stores are literal.
pub unsafe fn da_en_crow_initialize_state_escape(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2CA3C)) as f64,
        actor as u32,
        crate::platform::rel(STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::AgTblData80b2caa8::at(crate::platform::rel(DATA_80B2CAA8)).item_0((face) as usize)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_fall_speed_limit(read_f32(crate::platform::rel(DATA_80B2CA3C)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CAB0))));
}

/// Frame handler that steers the crow with the signed side table.
///
/// The `+0x544` holder and both contact records are refreshed, the position is
/// integrated by the same scene displacement as [`da_en_crow_execute_state_appear`], and
/// `0x801611C0` computes the yaw step from `-+0xEC` and the `+0xE8` speed
/// multiplied by the signed side factor at `0x8042C1A0 + +0x348`. The step is
/// applied to `+0x100` with the `8`/`0x400` limits, the facing-selected table
/// value at `0x80B2C9F0` is applied to `+0x102` with `0x10`/`0x400`, and a
/// non-zero `+0x104` is driven back to zero with the same limits. The export
/// reaches the side factor through the `2^52 + 2^31` integer-to-double idiom.
///
/// # Original
/// - Ghidra: `FUN_80a4ba20` at `0x80A4BA20` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ba20_FUN_80a4ba20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor whose yaw/pitch triple is steered.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0x100`, `+0x102` and `+0x104`; runs three blend requests.
///
/// # Safety
/// The actor, its holders and the scene objects must be valid.
///
/// # Confidence
/// medium - every store and limit is literal; the angle helper's output is a
/// signed short and the side table's role is inferred from its sign.
pub unsafe fn da_en_crow_execute_state_escape(actor: usize) {
    let body = DBaseActor::at(actor);
    let holder = crate::game::layouts::DaEnCrow::at(actor as usize).unk_544() as usize;
    let holder_obj = CrowberHolder::at(holder as usize);
    call1(
        holder_obj.unk_1c() as usize,
        (actor + DaEnCrow::OFFSET_UNK_544) as u32,
    );
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let scene_obj = CrowberScene::at(scene as usize);
    let reference = platform::read_u32(DAT_80429DD0) as usize;
    let reference_obj = CrowberReference::at(reference as usize);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            + (scene_obj.unk_38() - reference_obj.unk_8fea8()));

    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, actor as u32);

    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    // observed: the export's CONCAT44(0x43300000, byte ^ 0x80000000) bracket
    // minus 0x80B2CA10 is the signed-byte to double idiom.
    let side = crate::game::layouts::AgTblData8042c1a0::at(DATA_8042C1A0).item_0_u8((face) as usize) as i8 as f32;
    let step = call2_f64_f64(
        C_M_ATAN2S,
        -(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(crate::platform::rel(DATA_80B2C9F8))) as f64,
        (crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * side) as f64,
    );
    let step = step as u16 as i16 as i32 as u32;
    call4(FN_8015F2E0, body.angle().addr, step, 8, 0x400);

    let target = crate::game::layouts::AgTblData80b2c9f0::at(crate::platform::rel(DATA_80B2C9F0)).item_0_u16((face) as usize) as i16 as i32 as u32;
    // observed 0x80A4BB04/0x80A4BB0C: `lha` and `lhax` both sign-extend, then a
    // signed `cmp`, so the current yaw must not be widened as `u16`.
    if target != crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as i32 as u32 {
        call4(FN_8015F2E0, (actor + DBaseActor::OFFSET_ANGLE + 2) as u32, target, 0x10, 0x400);
    }
    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) != 0 {
        call4(FN_8015F2E0, (actor + DBaseActor::OFFSET_ANGLE + 4) as u32, 0, 0x10, 0x400);
    }
}

/// Pre-attack speed step of the crow.
///
/// # Original
/// - Ghidra: `FUN_80a4bb60` at `0x80A4BB60` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bb60_FUN_80a4bb60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and copies the `0x80B2C9E0` facing entry into
/// `+0x10C`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip, the table and the single store are literal.
pub unsafe fn da_en_crow_initialize_state_escape2(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(crate::game::layouts::AgTblData80b2c9e0::at(crate::platform::rel(DATA_80B2C9E0)).item_0((face) as usize)));
}

/// Pre-attack speed step, byte-identical to [`da_en_crow_initialize_state_escape2`].
///
/// # Original
/// - Ghidra: `FUN_80a4bd00` at `0x80A4BD00` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bd00_FUN_80a4bd00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the body clip and copies the `0x80B2C9E0` facing entry into
/// `+0x10C`.
///
/// # Safety
/// The model holders must be valid.
///
/// # Confidence
/// high - the clip, the table and the single store are literal.
pub unsafe fn da_en_crow_initialize_state_escape3(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(STR_CROW_BODY_80B42E28) as u32,
        0,
    );
    let face = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(f32::from_bits(crate::game::layouts::AgTblData80b2c9e0::at(crate::platform::rel(DATA_80B2C9E0)).item_0((face) as usize)));
}

/// Escape frame step: restores the cached speed and lands the pitch.
///
/// The `+0x544` holder advances, `+0xE8` is restored from `+0x10C`, the
/// vertical speed is zeroed, the position is integrated by the scene
/// displacement, and a non-zero `+0x104` is driven back to zero through
/// `0x8015F2E0` with the `0x10`/`0x400` limits.
///
/// # Original
/// - Ghidra: `FUN_80a4bd70` at `0x80A4BD70` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bd70_FUN_80a4bd70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor leaving the attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xAC` and `+0x104`.
///
/// # Safety
/// The holders and the scene objects must be valid.
///
/// # Confidence
/// high - every store and both calls are literal.
pub unsafe fn da_en_crow_execute_state_escape3(actor: usize) {
    let holder = crate::game::layouts::DaEnCrow::at(actor as usize).unk_544() as usize;
    let holder_obj = CrowberHolder::at(holder as usize);
    call1(
        holder_obj.unk_1c() as usize,
        (actor + DaEnCrow::OFFSET_UNK_544) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).forward_speed().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B2C9FC)));
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let scene_obj = CrowberScene::at(scene as usize);
    let reference = platform::read_u32(DAT_80429DD0) as usize;
    let reference_obj = CrowberReference::at(reference as usize);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
            + (scene_obj.unk_38() - reference_obj.unk_8fea8()));

    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) != 0 {
        call4(FN_8015F2E0, (actor + DBaseActor::OFFSET_ANGLE + 4) as u32, 0, 0x10, 0x400);
    }
}

// --- 124e. `daEnCrow_c` circle-to-target steer -----------------------------

/// Steers the `daEnCrow_c` along a phase-driven circle toward the player.
///
/// Two fixed-point accumulators drive the motion: `+0x5BC` (advanced by the
/// per-index `0xD0` table while below a quarter turn) feeds the cosine of the
/// forward speed, and `+0x5C0` (advanced by the `0xE0` table, clamped to a half
/// turn) feeds the sine of the lateral velocity, negated and scaled by the
/// per-index `0xB0` table. The gate `+0x500` either banks the roll or approaches
/// the side-selected roll/pitch targets; the actor then rides the stage height
/// (`global y - reference`) on x, faces the world-space motion direction through
/// `atan2_16`, and gives up when it drifts more than `16.0` past the player on
/// its own side.
///
/// # Original
/// - Ghidra: `FUN_80a4b740` at `0x80A4B740` (604 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b740_FUN_80a4b740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow; `+0x100/0x102/0x104` the `s16` facing angles,
///   `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8`/`+0x0EC` the velocity,
///   `+0x10C` the speed, `+0x348` the side byte, `+0x500` the gate,
///   `+0x544` the matrix node (slot `0x1C`), `+0x5BC`/`+0x5C0` the two phases,
///   `+0x5C8` the table index and `+0x5D0` the `s8` player slot.
///
/// # Side effects
/// Writes both phases, the two velocity words, x, the three angles and possibly
/// the give-up message through vtable `+0xD4`; calls `0x8006CD40`, `0x8015F4F0`
/// twice, `0x801611C0` and the node's `0x1C` slot.
///
/// # Safety
/// The player slot must be live and the `0x80429E00`/`0x80429DD0` globals plus
/// the `0x8042C1A0` side table must be mapped.
///
/// # Confidence
/// high - all 151 words are accounted for. Three specification details were
/// corrected from the stream: the accumulator bounds are `0x10000000`/
/// `0x8000000`, the sine argument comes from `+0x5C0` (only the cosine uses
/// `+0x5BC`), and the two `i16` side tables run `{+, -}` not `{-, +}`.
pub unsafe fn da_en_crow_execute_state_swoop(this: usize) {
    let body = DBaseActor::at(this);
    let _ = w141_vcall0((this + DaEnCrow::OFFSET_UNK_544) as u32, 0x1C);
    let idx = crate::game::layouts::DaEnCrow::at(this as usize).unk_5c8() as usize;

    // 1. phase accumulators (top 16 bits are the turn units).
    let mut phase = crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc();
    if phase < 0x1000_0000 {
        let step = read_i16(crate::platform::rel(TABLE_80B2C9B0) + 0xD0 + 2 * idx) as i32;
        phase = phase.wrapping_add(step.wrapping_mul(0x1000) as u32);
    }
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5bc(phase);

    let step2 = read_i16(crate::platform::rel(TABLE_80B2C9B0) + 0xE0 + 2 * idx) as i32;
    let mut orbit = crate::game::layouts::DaEnCrow::at(this as usize).unk_5c0()
        .wrapping_add(step2.wrapping_mul(0x1000) as u32);
    if orbit > 0x800_0000 {
        orbit = 0x800_0000;
    }
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5c0(orbit);

    // 2. facing.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    if crate::game::layouts::DEn::at(this as usize).timer_0() != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((crate::game::layouts::DBaseActor::at(this as usize).angle().z().wrapping_sub(0x800) as u16) as i16);
    } else {
        let roll = read_i16(crate::platform::rel(TABLE_80B2C9B0) + 0xA4 + 2 * side) as i32;
        let _ = call3(S_LIB_CHASE_ANGLE, (this + DBaseActor::OFFSET_ANGLE + 4) as u32, roll as u32, 0x200);
        let pitch = read_i16(crate::platform::rel(TABLE_80B2C9B0) + 0xA8 + 2 * side) as i32;
        let _ = call3(S_LIB_CHASE_ANGLE, (this + DBaseActor::OFFSET_ANGLE + 2) as u32, pitch as u32, 0x400);
    }

    // 3. velocity from the two phases.
    let theta = (phase >> 12) as u16 as f32 * crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_94_f32();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() * w141_cos16(theta));
    let lateral = read_f32(crate::platform::rel(TABLE_80B2C9B0) + 0xB0 + 4 * idx);
    let theta2 = (orbit >> 12) as u16 as f32 * crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_94_f32();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-lateral * w141_sin16(theta2));

    // 4. ride the translated stage on x.
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    let gy = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x38);
    let refh = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_A8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (gy - refh));

    // 5. face the motion direction.
    let kv = crate::game::layouts::AgTblDat8042c1a0::at(DAT_8042C1A0).item_0_u8((side) as usize) as i8 as i32 as f32;
    let ang = w141_angle16(
        -crate::game::layouts::DBaseActor::at(this as usize).speed().y() as f64,
        (crate::game::layouts::DBaseActor::at(this as usize).speed().x() * kv) as f64,
    );
    let _ = call3(S_LIB_CHASE_ANGLE, body.angle().addr, ang as i32 as u32, 0x200);

    // 6. lateral give-up test.
    let player = call1(
        DA_PY_MNG_GET_PLAYER,
        crate::game::layouts::DaEnCrow::at(this as usize).unk_5d0() as i8 as i32 as u32,
    ) as usize;
    let player_body = DBaseActor::at(player as usize);
    let px = player_body.pos().x();
    let window = crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_f0_f32();
    if side == 0 {
        if crate::game::layouts::DBaseActor::at(this as usize).pos().x() > px + window {
            crate::game::enemies::switch_state(this, crate::platform::rel(MSG_80B710F0) as usize);
        }
    } else if side == 1 && crate::game::layouts::DBaseActor::at(this as usize).pos().x() < px - window {
        crate::game::enemies::switch_state(this, crate::platform::rel(MSG_80B710F0) as usize);
    }
}

// --- 124f. `daEnCrow_c` dive ----------------------------------------------

/// Dives the `daEnCrow_c` toward the player with a landing probe.
///
/// The side byte selects the speed target (`{3.0, -3.0}`) and the yaw offset
/// (`{+67.5, -67.5}` degrees). The speed is stepped by `1/128` per frame, the
/// phase `+0x5BC` advances by `0x0A0000`, the yaw becomes the phase plus the
/// offset, and the pitch approaches `-90` degrees at 64 units/frame. Velocity is
/// `speed*cos` on x and `0.375*sin` on y; the actor then rides the stage height
/// on x. Once the phase passes `0xC000000` the body probes the player: a
/// height difference of at least `40.0` counts as a hit, which caches the
/// player's position at `+0x5D4` and raises the hit message; otherwise the miss
/// message fires.
///
/// # Original
/// - Ghidra: `FUN_80a4b420` at `0x80A4B420` (548 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b420_FUN_80a4b420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow; `+0x0AC/0x0B0/0x0B4` the position, `+0x100/0x102/0x104`
///   the facing angles, `+0x0E8`/`+0x0EC` the velocity, `+0x10C` the speed,
///   `+0x348` the side byte, `+0x544` the matrix node, `+0x5BC` the phase,
///   `+0x5D0` the `s8` player slot and `+0x5D4/0x5D8/0x5DC` the cached landing
///   position.
///
/// # Side effects
/// Writes `+0x10C` (through the clamp helper), `+0x5BC`, the angles, both
/// velocity words, x, the cached landing position and one of two messages
/// through vtable `+0xD4`.
///
/// # Safety
/// The node, the player slot and the two `main.dol` globals must be valid.
///
/// # Confidence
/// high - all 137 words are accounted for. One specification detail was
/// corrected from the stream: the landing gate is `+0x5BC > 0xBFFFFFF`
/// (`0xC000` turn units), not `0xC00`.
pub unsafe fn da_en_crow_execute_state_loop(this: usize) {
    let _ = w141_vcall0((this + DaEnCrow::OFFSET_UNK_544) as u32, 0x1C);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;

    // 1. speed toward the side target.
    let target = crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).item_30_f32((side) as usize);
    let step = crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_90_f32();
    let _ = w142_step_f32(target as f64, step as f64, (this + DBaseActor::OFFSET_FORWARD_SPEED) as u32);

    // 2. phase and yaw.
    let phase = crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc().wrapping_add(0x0A_0000);
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5bc(phase);
    let hi = (phase >> 12) as u16 as i16;
    let offset = read_i16(crate::platform::rel(TABLE_80B2C9B0) + 0x40 + 2 * side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((hi.wrapping_add(offset) as u16) as i16);

    if crate::game::layouts::DBaseActor::at(this as usize).angle().z() != -0x4000 {
        let mut angle = crate::platform::GuestLocal::new( crate::game::layouts::DBaseActor::at(this as usize).angle().z());
        let arrived = w141_step_angle((angle.as_mut_ptr() as *mut i16) as u32, -0x4000, 0x40, 0x200, 0x40);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((if arrived == 0 { 0xC000 } else { *angle as u16 }) as i16);
    }

    // 3. velocity and the translated stage.
    let theta = hi as u16 as f32 * crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_94_f32();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() * w141_cos16(theta));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_98_f32() * w141_sin16(theta));
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    let gy = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x38);
    let refh = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_A8);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (gy - refh));

    // 4. landing probe once the dive is past a quarter turn.
    if crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc() > 0x0BFF_FFFF {
        let player = call1(
            DA_PY_MNG_GET_PLAYER,
            crate::game::layouts::DaEnCrow::at(this as usize).unk_5d0() as i8 as i32 as u32,
        ) as usize;
        let mut hit = false;
        let mut probe = crate::platform::GuestLocal::new( [0f32; 3]);
        if player != 0 {
            call2(D_BASE_ACTOR_GET_CENTER_POS, probe.as_mut_ptr() as u32, player as u32);
            if probe[1] + crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_9c_f32() <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
                hit = true;
            }
        }
        if hit {
            let mut landing = crate::platform::GuestLocal::new( [0f32; 3]);
            call2(D_BASE_ACTOR_GET_CENTER_POS, landing.as_mut_ptr() as u32, player as u32);
            crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5d4(landing[0]);
            crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5d8(landing[1]);
            crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5dc(landing[2]);
            crate::game::enemies::switch_state(this, crate::platform::rel(MSG_80B710B0) as usize);
        } else {
            crate::game::enemies::switch_state(this, crate::platform::rel(MSG_80B71130) as usize);
        }
    }
}

// --- 124k. `daEnCrow_c` climb and level-off -------------------------------

/// Climbs the `daEnCrow_c` on a clamped phase and levels the roll.
///
/// The phase `+0x5BC` advances by `0x100000` per frame and clamps at a quarter
/// turn, so the climb curve never passes its first quarter. The cosine of the
/// phase drives the forward speed and `0.375 * sin` the vertical velocity; the
/// actor then rides the stage height on x. The yaw becomes the phase plus the
/// side offset (`{+67.5, -67.5}` degrees) and the roll is levelled toward `0`
/// at 16 units/frame.
///
/// # Original
/// - Ghidra: `FUN_80a4bbd0` at `0x80A4BBD0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4bbd0_FUN_80a4bbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow; `+0x100/0x102/0x104` the facing angles,
///   `+0x0AC/0x0B0/0x0B4` the position, `+0x0E8`/`+0x0EC` the velocity,
///   `+0x10C` the speed, `+0x348` the side byte, `+0x544` the node and
///   `+0x5BC` the phase.
///
/// # Side effects
/// Writes the phase, both velocity words, x, the yaw and the roll.
///
/// # Safety
/// The node and the two `main.dol` globals must be valid.
///
/// # Confidence
/// high - the clamp, the `0x100000` step, the `0.375` sine scale and the `16`
/// roll step are literal. One specification detail was corrected: the clamp is
/// `0x10000000`, not `0x1000`.
pub unsafe fn da_en_crow_execute_state_escape2(this: usize) {
    let _ = w141_vcall0((this + DaEnCrow::OFFSET_UNK_544) as u32, 0x1C);

    let mut phase = crate::game::layouts::DaEnCrow::at(this as usize).unk_5bc().wrapping_add(0x10_0000);
    if phase > 0x1000_0000 {
        phase = 0x1000_0000;
    }
    crate::game::layouts::DaEnCrow::at(this as usize).set_unk_5bc(phase);
    let hi = (phase >> 12) as u16;

    let theta = hi as f32 * crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_94_f32();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed() * w141_cos16(theta));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::AgTblTable80b2c9b0::at(crate::platform::rel(TABLE_80B2C9B0)).word_98_f32() * w141_sin16(theta));

    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    let gy = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x38);
    let refh = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_A8);
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let offset = read_i16(crate::platform::rel(TABLE_80B2C9B0) + 0x40 + 2 * side);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((hi as i16).wrapping_add(offset) as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (gy - refh));

    if crate::game::layouts::DBaseActor::at(this as usize).angle().z() != 0 {
        call4(FN_8015F2E0, (this + DBaseActor::OFFSET_ANGLE + 4) as u32, 0, 0x10, 0x400);
    }
}


// ===========================================================================
// 3. Actor constructors
//
// These are the functions profile code calls to build an actor instance:
// `FUN_801628c0(size)` allocates, the base constructor runs, then the class
// vtable and embedded sub-objects are installed. Sizes and vtable addresses are
// explicit in the export. The functions do not call the state tables above;
// registration happens elsewhere during class setup.
// ===========================================================================

/// Allocates and constructs one `daEnCrasher_c` actor (size `0x718`).
///
/// Observed object layout installed here:
///
/// | offset | contents |
/// |---|---|
/// | `+0x060` | class vtable `0x80B42E70` |
/// | `+0x524` | actor sub-object |
/// | `+0x540` | zero word |
/// | `+0x544` | embedded list/owner (constructor `0x80169CD0`) |
/// | `+0x584` | colour/animation holder, vtable `0x80B330E0` |
/// | `+0x5EC` | helper, vtable `0x80329958` |
/// | `+0x700..+0x710` | zero words, flags and counters |
///
/// # Original
/// - Ghidra: `FUN_80a4a730` at `0x80A4A730` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a730_FUN_80a4a730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates heap memory and runs several constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, vtable stores and field offsets are explicit; the
/// class identity comes from the adjacent `daEnCrasher_c` state table.
pub unsafe fn alloc_crasher_actor() -> usize {
    let base = call1(F_BASE_NW, 0x718) as usize;
    let crow = DaEnCrow::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(0x80B4_2E70));
        call1(D_HEAP_ALLOCATOR_CT, crow.unk_524_addr());
        crow.set_unk_540(0);
        call1(MDL_CT, (base + DaEnCrow::OFFSET_UNK_544) as u32);
        call1(FANM_CT, (base + DaEnCrow::OFFSET_UNK_584) as u32);
        crow.set_unk_584(crate::platform::rel(0x80B3_30E0));
        call1(EFFECT_CT, (base + DaEnCrow::OFFSET_UNK_5EC) as u32);
        crow.set_unk_5ec(0x8032_9958);
        crow.set_unk_700(0);
        crow.set_unk_704(0);
        crow.set_unk_708(0);
        crow.set_unk_709(0);
        crow.set_unk_70c(0);
        crow.set_unk_710(0);
    }
    base
}

/// Deleting destructor of the bucket's closing state skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4c7e0` at `0x80A4C7E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4c7e0_FUN_80a4c7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object to destroy; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a valid object.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn crowber_state_dtor_80a4c7e0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second deleting destructor of the same skeleton, 4 bytes longer.
///
/// The printed body is identical to [`crowber_state_dtor_80a4c7e0`]; the size difference is
/// alignment padding.
///
/// # Original
/// - Ghidra: `FUN_80a4c840` at `0x80A4C840` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4c840_FUN_80a4c840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the object to destroy; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a valid object.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_crow_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the first shared base-class state descriptor.
///
/// This is the same descriptor that [`get_state_80a4a430`] returns, which is why the
/// two skeletons cannot be told apart by their state records alone.
///
/// # Original
/// - Ghidra: `FUN_80a4c8a0` at `0x80A4C8A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4c8a0_FUN_80a4c8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a4c8a0() -> u32 {
    STATE_80357BF4
}

/// Returns the second shared base-class state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a4c8b0` at `0x80A4C8B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4c8b0_FUN_80a4c8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`.
///
/// # Safety
/// Safe; the address is a link-time constant.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a4c8b0() -> u32 {
    STATE_80357BB4
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Same algorithm as [`s_f_state_virtual_id_da_en_crasher_super_id`]: five unrolled steps, each invoking the
/// `+0xC` slot of the owner found at `object + 0x30`, then a recursive call on
/// the fifth owner.
///
/// # Original
/// - Ghidra: `FUN_80a4c9a0` at `0x80A4C9A0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4c9a0_FUN_80a4c9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the result of the
/// recursive walk.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the `+0xC` slot's
/// argument is inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_crow_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3 with no printed
        // argument.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A4_C9A0u32), || s_f_state_virtual_id_da_en_crow_super_id(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_crasher_is_same_name`]: `0x802E1C40` searches for
/// `0x3A` (`:`) in each string, and the two suffixes are then compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80a4ca80` at `0x80A4CA80` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ca80_FUN_80a4ca80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// Two vtable/string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the two `main.dol` callees are named only by
/// their role.
pub unsafe fn s_f_state_id_da_en_crow_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the closing skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a4cb40` at `0x80A4CB40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4cb40_FUN_80a4cb40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn s_f_state_id_da_en_crow_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, byte-identical to [`s_f_state_id_da_en_crow_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a4cb70` at `0x80A4CB70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4cb70_FUN_80a4cb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_crow_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_crow_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Binds `g3d/crow.brres` to the crow actor's three holders.
///
/// Same four-step binder as [`crasher_bind_model_and_anims_80a48390`]: reset the `+0x524` model holder,
/// allocate the `crow` resource, look up the model by its short name, bind it
/// into `+0x544`, then bind the body clip and the second animation into
/// `+0x584`. The clip names come from `0x80B42E20`/`0x80B42E28`, and the model
/// path is `g3d/crow.brres` at `0x80B42E10`.
///
/// # Original
/// - Ghidra: `FUN_80a4a8d0` at `0x80A4A8D0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4a8d0_FUN_80a4a8d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor; model holder at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the model resource, writes `+0x540`, `+0x544` and `+0x584`, and
/// finishes the holder setup.
///
/// # Safety
/// The actor must be fully constructed and the resource manager live.
///
/// # Confidence
/// high - the path, both clip names and every call are explicit.
pub unsafe fn crowber_bind_brres_model_and_body_clip_80a4a8d0(actor: usize) {
    let crow = DaEnCrow::at(actor);
    let mut frame = crate::platform::GuestLocal::new( [0u32; 16]);
    let base = frame.as_mut_ptr() as usize + 0x40;

    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        crow.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_CROW_80B42E20) as u32,
        crate::platform::rel(STR_G3D_CROW_80B42E10) as u32,
    );
    crow.set_unk_540(resource);

    let model = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnCrow::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_CROW_80B42E20) as u32,
    );
    platform::write_u32(base - 0x20, model);

    call6(
        MDL_CREATE,
        (actor + DaEnCrow::OFFSET_UNK_544) as u32,
        (base - 0x20) as u32,
        crow.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (actor + DaEnCrow::OFFSET_UNK_544) as u32);

    let body = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnCrow::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_CROW_BODY_80B42E28) as u32,
    );
    platform::write_u32(base - 0x28, body);
    platform::write_u32(base - 0x24, model);

    call5(
        ANM_CHR_CREATE,
        (actor + DaEnCrow::OFFSET_UNK_584) as u32,
        (base - 0x24) as u32,
        (base - 0x28) as u32,
        crow.unk_524_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, crow.unk_524_addr());
}

/// Samples the `+0x544` holder into the `+0x5E0` sub-object.
///
/// `0x80168180` fills a 52-byte scratch record from the actor's animation
/// holder, and `0x8016F130` merges that record into the `+0x5E0` object. No
/// other field is touched.
///
/// # Original
/// - Ghidra: `FUN_80a4ac00` at `0x80A4AC00` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4ac00_FUN_80a4ac00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor whose `+0x544` holder is sampled.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x5E0` sub-object and a stack-local record.
///
/// # Safety
/// Both holders and the animation object must be valid.
///
/// # Confidence
/// medium - both calls and the 52-byte scratch are literal; the record's
/// internal layout is not printed.
pub unsafe fn crowber_sample_model_node_origin_80a4ac00(actor: usize) {
    let crow = DaEnCrow::at(actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + DaEnCrow::OFFSET_UNK_544) as u32,
        0,
        record.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        record.as_mut_ptr() as u32,
        crow.unk_5e0_addr(),
    );
}

/// Enters the `attack2` clip and flips the crow's attack angles.
///
/// The binder applies `attack2` (`0x80B42E58`) with mode `1`, both blend
/// helpers run on the `+0x584` holder, and `+0x100` is cleared. The `+0xE8`
/// speed then selects the yaw/pitch pair: below zero it is
/// `0xD000`/`0xE800`, otherwise `0x3000`/`0x1800`.
///
/// # Original
/// - Ghidra: `FUN_80a4b010` at `0x80A4B010` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b010_FUN_80a4b010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the crow actor entering its second attack.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies a clip, runs two blend requests and writes `+0x100`, `+0x102` and
/// `+0x104`.
///
/// # Safety
/// The model holders and the clip resource must be valid.
///
/// # Confidence
/// high - the clip name, both constants and the four angle words are literal.
pub unsafe fn crowber_enter_attack2_clip_set_angles_80a4b010(actor: usize) {
    call4_f64(
        crate::platform::rel(W126_FN_80A4B0B0),
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        actor as u32,
        crate::platform::rel(STR_ATTACK2_80B42E58) as u32,
        1,
    );
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        (actor + DaEnCrow::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B2C9FC)) as f64,
        (actor + DaEnCrow::OFFSET_UNK_584) as u32,
    );

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() < read_f32(crate::platform::rel(DATA_80B2C9FC)) {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0xD000 as u16) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0xE800 as u16) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x3000) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0x1800) as i16);
    }
}

// --- 136b.1 `0x80A4B140` `daEnCrow_c` nearest-player scan --------------------

/// Returns the closest live player to the crow, or `0` when no player passes
/// the three gates.
///
/// For each of the four slots [`FN_8005F900`] resolves the player. A slot is
/// skipped when it is null, when its bit is clear in the plugged-controller
/// mask at `0x80429CA8`, or when the virtual predicate at `+0xE0` of the
/// player's `+0x60` controller answers non-zero. The squared distance uses the
/// player's `+0xAC/+0xB0` plus its `+0xD0/+0xD4` offset triple against the
/// crow's `+0xAC/+0xB0`, and a strictly smaller value replaces the best. The
/// initial best is `1.0e9`.
///
/// # Original
/// - Ghidra: `FUN_80a4b140` at `0x80A4B140` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b140_FUN_80a4b140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow actor; `+0xAC`/`+0xB0` are its x and y.
///
/// # Returns
/// The selected player object, or `0` when every slot is rejected.
///
/// # Side effects
/// Calls the player lookup once per slot and the `+0xE0` predicate once per
/// surviving candidate. No memory is written.
///
/// # Safety
/// The player table behind [`FN_8005F900`], each returned player and its
/// controller vtable must be live.
///
/// # Confidence
/// medium - the gate order, both distance terms and the strict `<` are literal
/// in the raw stream; the mask byte `0x80429CA8` and the `+0xE0` predicate are
/// `main.dol` state whose meaning is not established by this module.
pub unsafe fn crowber_find_nearest_live_player_80a4b140(this: usize) -> usize {
    let mut best = 0usize;
    let mut best_d2 = read_f32(crate::platform::rel(F32_80B2CA34));
    let mut i = 0u32;
    loop {
        let player = call1(DA_PY_MNG_GET_PLAYER, i) as usize;
        let player_body = DBaseActor::at(player as usize);
        if player != 0 {
            // observed: `lbz r4,-25432(r30)` is re-read every iteration.
            let mask = platform::read_u8(DAT_80429CA8);
            if mask & ((1u32 << i) as u8) != 0 {
                let predicate = vmethod(player, VPTR, 0xE0);
                if call1(predicate, player as u32) == 0 {
                    let dx = (player_body.pos().x() + player_body.center_offset().x())
                        - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
                    let dz = (player_body.pos().y() + player_body.center_offset().y())
                        - crate::game::layouts::DBaseActor::at(this as usize).pos().y();
                    let d2 = dx * dx + dz * dz;
                    // observed: `fcmpo cr0,f31,f0` + `bf 1` updates on `d2 < best`.
                    if d2 < best_d2 {
                        best = player;
                        best_d2 = d2;
                    }
                }
            }
        }
        i += 1;
        if i >= 4 {
            break;
        }
    }
    best
}

// --- 136c.6 `0x80A4B0B0` crow clip binder -----------------------------------

/// Binds one crow clip into `+0x584` and commits its `1.0` frame.
///
/// `0x8023A0B0` resolves `name` on the `+0x540` bank, `0x801651F0` binds it into
/// `+0x584` over the shared `+0x544` holder with `mode`, `0x80169F80` applies
/// `blend` to the `(+0x544, +0x584)` pair and `0x801680E0` sets the frame to
/// the `1.0f` at `0x80B2C9F8`. Its only caller is the crow animation binder.
///
/// # Original
/// - Ghidra: `FUN_80a4b0b0` at `0x80A4B0B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a4b0b0_FUN_80a4b0b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the crow actor; `+0x540` the animation bank, `+0x544` the shared
///   holder and `+0x584` the clip element.
/// - `name`: clip-name pointer.
/// - `mode`: loop/mode word forwarded to the binder.
/// - `blend`: blend time in `f1`.
///
/// # Side effects
/// Rebinds `+0x584` and writes its blend and frame.
///
/// # Safety
/// The animation bank and the two holders must be constructed.
///
/// # Confidence
/// high - the three calls, the `1.0` frame and the shared-holder layout are
/// literal; the untranslated sibling row is `0x80A4B140`.
pub unsafe fn crowber_bind_clip_to_holder584_80a4b0b0(this: usize, name: u32, mode: u32, blend: f32) {
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnCrow::OFFSET_UNK_540) as u32, name);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnCrow::OFFSET_UNK_584) as u32,
        (this + DaEnCrow::OFFSET_UNK_544) as u32,
        clip_ref.as_mut_ptr() as u32,
        mode,
    );
    call3_f64(
        MDL_SET_ANM,
        blend as f64,
        (this + DaEnCrow::OFFSET_UNK_544) as u32,
        (this + DaEnCrow::OFFSET_UNK_584) as u32,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(F32_80B2C9F8)) as f64,
        (this + DaEnCrow::OFFSET_UNK_584) as u32,
    );
}
