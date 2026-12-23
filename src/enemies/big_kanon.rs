//! `daEnBigKanon_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{BigKanonOther, DActor, DBaseActor, DaEnKanon, KanonContact, KanonContactEvent};

/// daEnKanon_c::StateID_Walk (states.txt).
const STATE_KANON_WALK: usize = 0x80B7_4648;
/// daEnKanon_c::StateID_Turn (states.txt).
const STATE_KANON_TURN: usize = 0x80B7_4688;
/// daEnKanon_c::StateID_Damage (states.txt).
const STATE_KANON_DAMAGE: usize = 0x80B7_4708;
/// daEnKanon_c::StateID_GetUp (states.txt).
const STATE_KANON_GETUP: usize = 0x80B7_4788;
/// The float 0.0 used as the x and z of the sway translation (kanon_rebuild_body_matrix_with_sway_80a9ec50).
const ZERO: usize = 0x80B2_F2F4;
/// Scale applied to the +0x318 and +0x31C visible sizes for the hit box (kanon_delete_if_out_of_zone_80a9fde0).
const HIT_BOX_SCALE: usize = 0x80B2_F350;
/// Float added to the contact point's y before the effect call (kanon_contact_score_effect_and_sound_80a9f460).
const CONTACT_Y_OFFSET: usize = 0x80B2_F2FC;
/// Third word of the contact point passed to the effect call (kanon_contact_score_effect_and_sound_80a9f460).
const CONTACT_Z: usize = 0x80B2_F300;
/// Data record passed to the flash effect call (kanon_contact_score_effect_and_sound_80a9f460).
const FLASH_RECORD: usize = 0x80B5_2818;
/// Halfword side angles indexed by the facing byte (kanon_contact_update_facing_and_turn_state_80a9f080).
const SIDE_ANGLE_TABLE: usize = 0x80B2_F234;
/// Word side speeds indexed by the facing byte times four (kanon_contact_update_facing_and_turn_state_80a9f080).
const SIDE_SPEED_TABLE: usize = 0x80B2_F240;
/// Float passed to the holder bind call when the body is bound (kanon_bind_karon_model_and_part_holders_80a9faf0).
const HOLDER_ARG: usize = 0x80B2_F2E0;
/// Archive path g3d/karon.brres (kanon_bind_karon_model_and_part_holders_80a9faf0).
const BRRES_PATH: usize = 0x80B5_28A0;
/// Model name karon (kanon_bind_karon_model_and_part_holders_80a9faf0).
const MODEL_NAME: usize = 0x80B5_28B0;
/// Clip name bound to +0x70C (kanon_bind_karon_model_and_part_holders_80a9faf0).
const CLIP_NAME: usize = 0x80B5_28B8;
/// Class vtable written at +0x60 by the constructor (da_en_big_kanon_c_class_init).
const VT_BIG_KANON: usize = 0x80B5_2918;
/// Descriptor pointer written to +0x524 by the constructor (da_en_big_kanon_c_class_init).
const KARON_DESCRIPTOR: usize = 0x80B5_2B98;
/// Vtable of the +0x70C holder.
const VT_HOLDER: usize = 0x80B3_30E0;
/// Module data at `0x8042_9D5C`.
const PTR_80429D5C: usize = 0x8042_9D5C;
/// Module data at `0x80A2_FC50`.
const DATA_80A2FC50: usize = 0x80A2_FC50;
/// Module data at `0x80A0_0200`.
const THUNK_80A00200: u32 = 0x80A0_0200;
/// Module data at `0x8042_9FB0`.
const PTR_80429FB0: usize = 0x8042_9FB0;
/// Module data at `0x80B5_2888`.
const PTR_80B52888: usize = 0x80B5_2888;


/// Rebuilds the `daEnKanon_c` `+0x54C` matrix, applies the `+0x834` sway and
/// caches nodes 3, 6 and 8.
///
/// The body rotates the position by the three angles, builds the matrix at
/// `+0x7C`, translates it by `(0, +0x834, 0)` and by `(0, -0x834, 0)` through
/// `0x801C0540`, commits the result to the `+0x54C` holder with the `+0xDC`
/// scale, and copies the translations of nodes 3, 6 and 8 to `+0x75C`,
/// `+0x744` and `+0x750` (three words each).
///
/// # Original
/// - Ghidra: `FUN_80a9ec50` at `0x80A9EC50` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ec50_FUN_80a9ec50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor; sway `+0x834`, holder `+0x54C`.
///
/// # Side effects
/// Rewrites `+0x7C`, the `+0x54C` holder and nine cached words.
///
/// # Safety
/// The holder and its nodes 3, 6 and 8 must be valid.
///
/// # Confidence
/// high - the rotations, the two translations, the three node indices and the
/// nine stores are literal.
pub unsafe fn kanon_rebuild_body_matrix_with_sway_80a9ec50(actor: usize) {
    let body = DBaseActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    let mut value = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        value.as_mut_ptr() as u32,
    );

    let zero = read_f32(crate::platform::rel(ZERO)) as f64;
    let sway = kanon.sway() as f64;
    let mut translation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        zero,
        sway,
        zero,
        translation.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        translation.as_mut_ptr() as u32,
        body.matrix_addr(),
    );

    let mut value = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        value.as_mut_ptr() as u32,
    );
    let mut value = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        value.as_mut_ptr() as u32,
    );

    let mut translation = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        zero,
        -sway,
        zero,
        translation.as_mut_ptr() as u32,
    );
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        translation.as_mut_ptr() as u32,
        body.matrix_addr(),
    );

    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        kanon.holder_addr(),
        body.matrix_addr(),
    );
    call2(
        SCN_LEAF_SET_SCALE,
        kanon.holder_addr(),
        body.scale().addr,
    );
    call2(SCN_LEAF_CALC, kanon.holder_addr(), 0);

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        kanon.holder_addr(),
        3,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(kanon.unk_75c_addr() as usize, matrix[3]);
    kanon.set_unk_760(matrix[7]);
    kanon.set_unk_764(matrix[11]);

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        kanon.holder_addr(),
        6,
        matrix.as_mut_ptr() as u32,
    );
    kanon.set_smoke_pos_x(f32::from_bits(matrix[3]));
    kanon.set_smoke_pos_y(f32::from_bits(matrix[7]));
    kanon.set_smoke_pos_z(f32::from_bits(matrix[11]));

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        kanon.holder_addr(),
        8,
        matrix.as_mut_ptr() as u32,
    );
    kanon.set_land_pos_x(f32::from_bits(matrix[3]));
    kanon.set_land_pos_y(f32::from_bits(matrix[7]));
    kanon.set_land_pos_z(f32::from_bits(matrix[11]));
}

/// Rebuilds the six `karon_parts` node matrices of the `daEnKanon_c` actor.
///
/// Six iterations (node positions at `+0x768`, angles at `+0x7F8`, both
/// `0xC`/`6` bytes apart) rotate the position, build the `+0x7C` matrix, write
/// pitch/yaw/roll and commit the matrix plus the `+0xDC` scale to the holder at
/// `+0x58C + n * 0x40`.
///
/// # Original
/// - Ghidra: `FUN_80a9ee00` at `0x80A9EE00` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ee00_FUN_80a9ee00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the actor is the incoming `r3`
///   (`mr r26,r3`).
///
/// # Arguments
/// - `actor`: the `daEnKanon_c` actor, passed in `r3`.
///
/// # Side effects
/// Rewrites `+0x7C` and the six part holders.
///
/// # Safety
/// All six node records and holders must be valid.
///
/// # Confidence
/// medium - the loop count, the strides, the six calls and the angle order are
/// literal.
pub unsafe fn kanon_rebuild_six_part_matrices_80a9ee00(actor: usize) {
    let body = DBaseActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    let mut index = 0;
    let mut position_offset = 0usize;
    let mut angle_offset = 0usize;
    let mut holder = kanon.part_holders_addr() as usize;

    while index < 6 {
        let mut position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DaEnKanon::at(actor).unk_768_at_by1_f32(position_offset as usize),
            crate::game::layouts::DaEnKanon::at(actor).unk_76c_at_by1_f32(position_offset as usize),
            crate::game::layouts::DaEnKanon::at(actor).unk_770_at_by1_f32(position_offset as usize),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [
            crate::game::layouts::DaEnKanon::at(actor).unk_7f8_at_by1_u16(angle_offset as usize),
            crate::game::layouts::DaEnKanon::at(actor).unk_7fa_at_by1_u16(angle_offset as usize),
            crate::game::layouts::DaEnKanon::at(actor).unk_7fc_at_by1_u16(angle_offset as usize),
        ]);
        call3(
            D_ACTOR_CHANGE_POS_ANGLE,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1,
        );
        call4_f64x3(
            PSMTX_TRANS,
            position[0] as f64,
            position[1] as f64,
            position[2] as f64,
            body.matrix_addr(),
        );

        let mut value = crate::platform::GuestLocal::new( [angles[1]]);
        call2(
            M_MTX_YROT_M,
            body.matrix_addr(),
            value.as_mut_ptr() as u32,
        );
        let mut value = crate::platform::GuestLocal::new( [angles[0]]);
        call2(
            M_MTX_XROT_M,
            body.matrix_addr(),
            value.as_mut_ptr() as u32,
        );
        let mut value = crate::platform::GuestLocal::new( [angles[2]]);
        call2(
            M_MTX_ZROT_M,
            body.matrix_addr(),
            value.as_mut_ptr() as u32,
        );

        call2(SCN_LEAF_SET_LOCAL_MTX, holder as u32, body.matrix_addr());
        call2(SCN_LEAF_SET_SCALE, holder as u32, body.scale().addr);
        call2(SCN_LEAF_CALC, holder as u32, 0);

        index += 1;
        position_offset += 0xC;
        angle_offset += 6;
        holder += 0x40;
    }
}

/// `daEnKanon_c` state gate: enters `Damage` unless the stage reports mode `2`.
///
/// `0x800964A0` returns `0` (report success, `1`), `2` (report `0`, no change)
/// or anything else, in which case the `+0x394` controller state is cached at
/// `+0x844`, `+0x876` and `+0x868` are cleared and the actor enters
/// `0x80B74708` (`Damage`).
///
/// # Original
/// - Ghidra: `FUN_80a9efe0` at `0x80A9EFE0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9efe0_FUN_80a9efe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Returns
/// `1` for stage mode `0`, `0` for mode `2` and for the damage entry.
///
/// # Side effects
/// May write `+0x844`, `+0x876`, `+0x868` and switch state.
///
/// # Safety
/// The `+0x394` controller and the class vtable must be valid.
///
/// # Confidence
/// medium - the three modes, the stores and the state switch are literal; the
/// meaning of the `0x800964A0` result is inferred from the return values.
pub unsafe fn kanon_enfumi_check_and_enter_damage_80a9efe0(actor: usize, cc: u32, other: u32) -> u32 {
    let kanon = DaEnKanon::at(actor);
    // `dEn_c::Enfumi_check(this, cc, other, 0)`.
    let mode = call4(D_EN_ENFUMI_CHECK, actor as u32, cc, other, 0);
    if mode == 0 {
        return 1;
    }
    if mode == 2 {
        return 0;
    }

    let state = controller_state(actor + STATE_MGR);
    kanon.set_cached_state(state as u32);
    kanon.set_unk_876(0);
    switch_state(actor, crate::platform::rel(STATE_KANON_DAMAGE));
    kanon.set_contact_latch(0);
    0
}

/// `daEnKanon_c` contact callback: reports the touch, updates the facing and
/// leaves `Turn` for `Walk`.
///
/// The `+0x848` word must be clear. The other actor's `+0x60` vtable slot
/// `+0x3F4` is asked whether it touched this actor; when it answers non-zero
/// the facing byte `+0x348` is recomputed from the two `+0xAC + 0xD0` heights
/// (unless the actor is already in `GetUp`), a `Turn` state switches to
/// `Walk`, and the side angle/speed pair is refreshed from `0x80B2F234` /
/// `0x80B2F240` (again unless in `GetUp`).
///
/// # Original
/// - Ghidra: `FUN_80a9f080` at `0x80A9F080` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f080_FUN_80a9f080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
/// - `event`: collision event whose `+0x4` word is the other actor.
///
/// # Side effects
/// Writes `+0x348`, `+0x102`, `+0xE8` and may switch to `Walk`.
///
/// # Safety
/// Both actors and their vtables must be live.
///
/// # Confidence
/// medium - the guards, the three name tests and every store are literal; the
/// byte return of `0x80064A30` and the `+0x3F4` slot role are inferred.
pub unsafe fn kanon_contact_update_facing_and_turn_state_80a9f080(actor: usize, event: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let event_view = KanonContactEvent::at(event);
    let kanon = DaEnKanon::at(actor);
    if kanon.target_locked() != 0 {
        return;
    }

    let other = event_view.other() as usize;
    let other_body = DBaseActor::at(other as usize);
    if call3(
        vmethod(other, VPTR, 0x3F4),
        other as u32,
        actor as u32,
        0,
    ) == 0
    {
        return;
    }

    if state_has_name(controller_state(actor + STATE_MGR), crate::platform::rel(STATE_KANON_GETUP)) == 0 {
        let side = call2_f64_f64(
            D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
            (other_body.pos().x() + other_body.center_offset().x()) as f64,
            (body.pos().x() + body.center_offset().x()) as f64,
        ) as u8;
        act.set_facing(side);
    }

    if state_has_name(controller_state(actor + STATE_MGR), crate::platform::rel(STATE_KANON_TURN)) != 0 {
        switch_state(actor, crate::platform::rel(STATE_KANON_WALK));
    }

    if state_has_name(controller_state(actor + STATE_MGR), crate::platform::rel(STATE_KANON_GETUP)) == 0 {
        let side = act.facing() as usize;
        body.angle().set_y((crate::game::layouts::AgTblSideAngleTable::at(crate::platform::rel(SIDE_ANGLE_TABLE)).item_0_u16((side) as usize)) as i16);
        body.speed().set_x(f32::from_bits(crate::game::layouts::AgTblSideSpeedTable::at(crate::platform::rel(SIDE_SPEED_TABLE)).item_0((side) as usize)));
    }
}

/// `daEnKanon_c` second contact handler: flash record, `Wm_mr_softhit` and a
/// state-dependent sound.
///
/// The body mirrors the `pukupuku` handler: the two wide constants and the
/// contacting actor's class byte feed `0x800E20A0`, the `+0x90`/`0x94` contact
/// words raise `Wm_mr_softhit`, the controller state is cached at `+0x844`, the
/// `+0x868` latch is set when `+0x872` is clear, and sound `0x1D5` (when
/// `+0x872 == 1`) or `0x1D2` is requested at the actor position plus
/// `+0xD0..+0xD8`.
///
/// # Original
/// - Ghidra: `FUN_80a9f460` at `0x80A9F460` (456 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f460_FUN_80a9f460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`). The
///   `_savegpr_27` prologue (`0x802DCD74`) was never modelled; the four
///   arguments are the incoming `r3`..`r6` (`mr r27,r3`, `mr r28,r4`,
///   `mr r29,r5`, `mr r30,r6`).
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor (incoming `r3`).
/// - `contact`: contact record whose `+0x90`/`0x94` words hold the point (`r4`).
/// - `record`: collision event whose `+0x4` word is the contacting actor (`r5`).
/// - `variant`: `0` selects `0x8009F5F0`, any other value `0x8009F690` (`r6`).
///
/// # Side effects
/// Builds the flash record, spawns one effect, writes `+0x844`/`+0x868` and
/// plays one sound.
///
/// # Safety
/// The contact record, the attacker's vtable and the sound manager must be
/// valid.
///
/// # Confidence
/// medium - every call, index and store is literal; the arguments are the
/// incoming `r3`..`r6` and the float width of the two wide constants is
/// inferred.
pub unsafe fn kanon_contact_score_effect_and_sound_80a9f460(actor: usize, contact: usize, record: usize, variant: u32) {
    let body = DBaseActor::at(actor);
    let contact_view = KanonContact::at(contact);
    let kanon = DaEnKanon::at(actor);
    let target = KanonContactEvent::at(record).other() as usize;
    let class = if target != 0 {
        let name = call1(vmethod(target, VPTR, 0x6C), target as u32) as usize;
        platform::read_u8(name) as i8 as i32
    } else {
        -1
    };

    let variant_id = if variant == 0 {
        call1(D_EN_COMBO_CALC_PL_FUMI_CNT, target as u32)
    } else {
        call1(D_EN_COMBO_CALC_PL_COMBO_CNT, target as u32)
    };
    call6_f64x2(
        D_SCORE_MNG_SCORE_SET,
        read_f32(DAT_8042CC88) as f64,
        read_f32(DAT_8042CC8C) as f64,
        platform::read_u32(DAT_8042A050),
        actor as u32,
        variant_id,
        class as u32,
    );

    let mut point = crate::platform::GuestLocal::new( [
        contact_view.point_x(),
        (contact_view.point_y() + read_f32(crate::platform::rel(CONTACT_Y_OFFSET))).to_bits(),
        platform::read_u32(crate::platform::rel(CONTACT_Z)),
    ]);
    call5(
        D_EF_CREATE_EFFECT_CHANGE,
        // observed 0x80A9F524: `lis r3,0x80b5` + `addi r3,r3,10264` = 0x80B52818.
        crate::platform::rel(FLASH_RECORD as u32) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );

    let state = controller_state(actor + STATE_MGR);
    kanon.set_cached_state(state as u32);
    if kanon.variant() == 0 {
        kanon.set_contact_latch(1);
    }

    let manager = platform::read_u32(DAT_80429D5C);
    let mut sound_position = crate::platform::GuestLocal::new( [
        (body.pos().x() + body.center_offset().x()).to_bits(),
        (body.pos().y() + body.center_offset().y()).to_bits(),
        (body.pos().z() + body.center_offset().z()).to_bits(),
    ]);
    if kanon.variant() == 1 {
        // observed: `bl 0x8006A4B0` projects the position into an 8-byte
        // record first; the effect gets the record.
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, record.as_mut_ptr() as u32, sound_position.as_ptr() as u32);
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            manager,
            0x1D5,
            record.as_mut_ptr() as u32,
            0,
        );
    } else {
        // observed: `bl 0x8006A4B0` projects the position into an 8-byte
        // record first; the effect gets the record.
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, record.as_mut_ptr() as u32, sound_position.as_ptr() as u32);
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            manager,
            0x1D2,
            record.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Plays SE `0x1D2` at the actor once its `+0x872` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_80a9f770` at `0x80A9F770` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f770_FUN_80a9f770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x872` is a `u16` gate and `+0xAC` the sound position.
///
/// # Side effects
/// Calls `0x80A9F750(this)` when the gate is zero, copies `+0xAC` into a `Vec3`
/// and calls `0x80197F00(0x80429D5C, 0x1D2, &pos, 0)`.
///
/// # Safety
/// The actor and the sound context must be live.
///
/// # Confidence
/// medium - every instruction is literal, but the 28-byte callee
/// `0x80A9F750` also reads `r4`, which this stream never sets; only its `r3`
/// argument is reproduced here.
pub unsafe fn kanon_play_sound_1d2_80a9f770(this: usize, param: u32) {
    let body = DBaseActor::at(this);
    let kanon = DaEnKanon::at(this);
    if kanon.variant() != 0 {
        return;
    }

    // observed: 0x80A9F750 reads `r4`, which is still the incoming one.
    let _ = call2(crate::platform::rel(W135_FN_80A9F750), this as u32, param);

    let mut pos = crate::platform::GuestLocal::new( [0u32; 3]);
    let _ = call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        pos.as_mut_ptr() as u32,
        body.pos().addr,
    );
    let _ = call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(PTR_80429D5C),
        0x1D2,
        pos.as_ptr() as u32,
        0,
    );
}

/// Allocates and constructs the `0x880`-byte actor whose class vtable is
/// `0x80B52918`.
///
/// # Original
/// - Ghidra: `FUN_80a9e5b0` at `0x80A9E5B0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e5b0_FUN_80a9e5b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocation size `0x880` is the only immediate.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Fills the base actor, installs the class vtable at `+0x60` and the record
/// descriptor at `+0x524`, builds the `+0x52C`/`+0x54C` holders, registers the
/// six `0x40`-byte and two six-entry `0xC`-byte record arrays and installs the
/// `+0x70C` descriptor.
///
/// # Safety
/// The engine allocator and the three registration helpers must be live.
///
/// # Confidence
/// medium - all five calls, both `0x802DC9A0` registrations and every store are
/// literal; `0x80094E80`'s receiver is the fresh allocation left in `r3`, which
/// the export drops, and the callee roles are inferred from the record layouts.
pub unsafe fn da_en_big_kanon_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x880) as usize;
    let kanon = DaEnKanon::at(actor as usize);
    if actor == 0 {
        return 0;
    }

    // observed: no instruction reloads `r3` after the allocator, so the base
    // constructor receives the fresh object.
    let _ = call1(D_EN_CT, actor as u32);

    platform::write_u32(actor + VPTR, crate::platform::rel(VT_BIG_KANON) as u32);
    kanon.set_unk_524(crate::platform::rel(KARON_DESCRIPTOR) as u32);
    kanon.set_self_ref(actor as u32);
    let _ = call1(D_HEAP_ALLOCATOR_CT, kanon.model_holder_addr());
    kanon.set_brres(0);
    let _ = call1(MDL_CT, kanon.holder_addr());
    let _ = call5(
        CONSTRUCT_ARRAY,
        kanon.part_holders_addr(),
        MDL_CT as u32,
        MDL_DT as u32,
        0x40,
        6,
    );

    let _ = call1(FANM_CT, kanon.anim_driver_addr());
    platform::write_u32(kanon.anim_driver_addr() as usize, crate::platform::rel(VT_HOLDER) as u32);
    let _ = call5(
        CONSTRUCT_ARRAY,
        (actor + DaEnKanon::OFFSET_UNK_768) as u32,
        crate::platform::rel(DATA_80A2FC50) as u32,
        crate::platform::rel(THUNK_80A00200),
        0xC,
        6,
    );
    let _ = call5(
        CONSTRUCT_ARRAY,
        (actor + DaEnKanon::OFFSET_UNK_7B0) as u32,
        crate::platform::rel(DATA_80A2FC50) as u32,
        crate::platform::rel(THUNK_80A00200),
        0xC,
        6,
    );

    actor
}

/// Cancels the shared sound unless the other object reports a low state byte.
///
/// The `+0x1080` byte is loaded with `lbz`, sign-extended with `extsb`, and
/// compared signed against `7`; values below `7` return without a call.
///
/// # Original
/// - Ghidra: `FUN_80a9f750` at `0x80A9F750` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9f750_FUN_80a9f750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_self`: the incoming `r3`; the body never reads it before the global
///   load overwrites it.
/// - `other`: the incoming `r4`, the object whose `+0x1080` state byte gates
///   the call. All three callers (`0x80A9F770`, `0x80A9F7E0`, `0x80A9F850`)
///   pass their own second argument through untouched.
///
/// # Side effects
/// Tail-branches to `0x800CE8C0(*(u32*)0x80429FB0)` when the byte is `>= 7`.
///
/// # Safety
/// `other` must be a live object; the manager word is BSS.
///
/// # Confidence
/// medium - the load, the signed compare and the tail target are exact; the
/// only inferred datum is the caller-side name of `r4` (the conditional part
/// recorded by `docs/SPEC_WAVE139_ENEMIES.md` and wave 135).
pub unsafe fn kanon_clap_se_if_other_state_ge7_80a9f750(_self: usize, other: usize) {
    let other_obj = BigKanonOther::at(other);
    let state = (other_obj.unk_1080() as i8) as i32;
    // observed: `extsb` then `cmpi` against 7, `bltlr`.
    if state < 7 {
        return;
    }
    let sound = platform::read_u32(PTR_80429FB0);
    let _ = call1(D_MULTI_MNG_SET_CLAP_SE, sound);
}

/// Binds `g3d/karon.brres`, the `karon` model and its `karon_partsA` family.
///
/// The `+0x52C` holder is reset, the archive loaded, the model bound to the
/// `+0x54C` body holder with id `0x20`, attached to `+0x524`, and the `karon`
/// clip is bound to `+0x70C`. A six-entry loop then binds the six
/// `karon_partsA..` names to the `+0x58C + n * 0x40` holders.
///
/// # Original
/// - Ghidra: `FUN_80a9faf0` at `0x80A9FAF0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9faf0_FUN_80a9faf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Side effects
/// Loads the model and initialises seven holders.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, the six-entry table and every call are literal.
pub unsafe fn kanon_bind_karon_model_and_part_holders_80a9faf0(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kanon.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(MODEL_NAME) as u32,
        crate::platform::rel(BRRES_PATH) as u32,
    );
    kanon.set_brres(resource);

    let model = call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnKanon::OFFSET_BRRES) as u32,
        crate::platform::rel(MODEL_NAME) as u32,
    );
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    call6(
        MDL_CREATE,
        kanon.holder_addr(),
        model_word.as_mut_ptr() as u32,
        kanon.model_holder_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kanon.holder_addr());
    call2(
        MDL_SET_CALLBACK,
        kanon.holder_addr(),
        (actor + DaEnKanon::OFFSET_UNK_524) as u32,
    );

    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnKanon::OFFSET_BRRES) as u32,
        crate::platform::rel(CLIP_NAME) as u32,
    );
    // unknown: adjacent stack slots; the callee may read more than one word
    // from each pointer.
    let mut body_word = crate::platform::GuestLocal::new( [model]);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_CHR_CREATE,
        kanon.anim_driver_addr(),
        body_word.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        kanon.model_holder_addr(),
        0,
    );
    call4(
        ANM_CHR_SET_ANM,
        kanon.anim_driver_addr(),
        kanon.holder_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(HOLDER_ARG)) as f64,
        kanon.holder_addr(),
        kanon.anim_driver_addr(),
    );

    let mut index = 0usize;
    let mut holder = kanon.part_holders_addr() as usize;
    while index < 6 {
        let part = call2(
            RES_FILE_GET_RES_MDL,
            (actor + DaEnKanon::OFFSET_BRRES) as u32,
            crate::game::layouts::AgTblPtr80b52888::at(crate::platform::rel(PTR_80B52888)).item_0((index) as usize),
        );
        let mut word = crate::platform::GuestLocal::new( [part]);
        call6(
            MDL_CREATE,
            holder as u32,
            word.as_mut_ptr() as u32,
            kanon.model_holder_addr(),
            0x20,
            1,
            0,
        );
        call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, holder as u32);
        holder += 0x40;
        index += 1;
    }
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kanon.model_holder_addr());
}

/// `daEnKanon_c` hit-box test at the actor position.
///
/// The four-word box is built from `+0x320`, `+0x324`, `+0x318 * 0x80B2F350`
/// and `+0x31C * 0x80B2F350`, then `0x80064DA0` is asked about the actor
/// position and the side byte `+0x349`. A hit retires the actor through
/// `0x80064D10(actor, +0x390)`.
///
/// # Original
/// - Ghidra: `FUN_80a9fde0` at `0x80A9FDE0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9fde0_FUN_80a9fde0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Returns
/// `true` when the box hit.
///
/// # Side effects
/// May retire the actor.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the box words, the scale and the two calls are literal; the role
/// of the `0x80064DA0`/`0x80064D10` pair is inferred from the retire call.
pub unsafe fn kanon_delete_if_out_of_zone_80a9fde0(actor: usize) -> bool {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut box_ = crate::platform::GuestLocal::new( [
        act.visible_offset().x().to_bits(),
        act.visible_offset().y().to_bits(),
        (read_f32(crate::platform::rel(HIT_BOX_SCALE)) * act.visible_size().x()).to_bits(),
        (read_f32(crate::platform::rel(HIT_BOX_SCALE)) * act.visible_size().y()).to_bits(),
    ]);
    let hit = call4(
        D_STAGE_ACTOR_OUT_OF_ZONE,
        actor as u32,
        body.pos().addr,
        box_.as_mut_ptr() as u32,
        act.unk_349() as u32,
    );
    if hit != 0 {
        call2(
            D_ACTOR_DELETE_ACTOR,
            actor as u32,
            platform::read_u8(actor + DActor::OFFSET_UNK_390) as u32,
        );
    }
    hit != 0
}

/// Starts the `daEnKanon_c` contact reaction when the actor is in Walk/Turn.
///
/// The body queries `0x800665A0` with `0x80429D40`; when that returns non-zero
/// and `+0x85E` is clear, it asks the `+0x394` owner for its state object. If
/// neither `Walk` (`0x80B74648`) nor `Turn` (`0x80B74688`) is active, the
/// body returns without changing anything. Otherwise it sets `+0x85E = 1`,
/// `+0x860 = 0`, and `+0x864 = 0x800`.
///
/// # Original
/// - Ghidra: `FUN_80aa0370` at `0x80AA0370` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0370_FUN_80aa0370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Queries the owner vtable and may write the three reaction fields.
///
/// # Safety
/// The owner at `+0x394` and both vtables must be valid.
///
/// # Confidence
/// high - both state probes and the three stores are explicit.
pub unsafe fn kanon_start_reaction_if_walk_or_turn_80aa0370(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    let active = call1(FN_800665A0, platform::read_u32(0x8042_9D40));
    if active == 0 || kanon.reaction_active() != 0 {
        return;
    }

    let owner = call1(
        platform::read_u32(platform::read_u32(actor + STATE_MGR) as usize + 0x28) as usize,
        (actor + STATE_MGR) as u32,
    ) as usize;
    let walk = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(STATE_KANON_WALK as u32),
    );

    if walk == 0 {
        let owner_again = call1(
            platform::read_u32(platform::read_u32(actor + STATE_MGR) as usize + 0x28) as usize,
            (actor + STATE_MGR) as u32,
        ) as usize;
        let turn = call2(
            platform::read_u32(platform::read_u32(owner_again) as usize + 0x14) as usize,
            owner_again as u32,
            crate::platform::rel(STATE_KANON_TURN as u32),
        );
        if turn == 0 {
            return;
        }
    }

    kanon.set_reaction_active(1);
    kanon.set_reaction_accum(0);
    kanon.set_reaction_step(0x800);
}

/// Advances the `daEnKanon_c` reaction timer.
///
/// With `+0x85E` set, the body subtracts `0x20` from `+0x864` (floor `0x80`),
/// adds the step to `+0x860`, adds it to the signed angle at `+0x85C`, and
/// clears all three fields once `+0x860` reaches `0x10000`.
///
/// # Original
/// - Ghidra: `FUN_80aa0450` at `0x80AA0450` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0450_FUN_80aa0450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x85C`/`+0x85E`/`+0x860`/`+0x864`.
///
/// # Safety
/// `actor` must be writable through `+0x866`.
///
/// # Confidence
/// high - the floor, the accumulator and the wrap point are explicit.
pub unsafe fn kanon_step_decaying_reaction_angle_80aa0450(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    if kanon.reaction_active() == 0 {
        return;
    }

    let mut step = kanon.reaction_step().wrapping_sub(0x20);
    if step < 0x81 {
        step = 0x80;
    }
    kanon.set_reaction_step(step);

    let accumulated = kanon.reaction_accum().wrapping_add(step);
    kanon.set_reaction_accum(accumulated);
    let angle = kanon.reaction_angle().wrapping_add(step as u16);
    kanon.set_reaction_angle(angle);

    if accumulated < 0x10000 {
        return;
    }
    kanon.set_reaction_accum(0);
    kanon.set_reaction_angle(0);
    kanon.set_reaction_active(0);
}
