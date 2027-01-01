//! `daEnMet_c`: 22 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DBaseActor, DEn, DaEnMet};

/// daEnMet_c Turn state record (states.txt).
const STATE_TURN: usize = 0x80B7_5C30;
/// daEnMet_c Upmet_Turn state record (states.txt).
const STATE_UPMET_TURN: usize = 0x80B7_5C70;
/// daEnMet_c vtable installed by the constructor da_en_met_c_class_init.
const MET_VTABLE: usize = 0x80B5_92A8;
/// Word holding the model node name used when binding g3d/met.brres (buzzy_beetle_bind_met_model_and_clip_80ac4b50 doc).
const MODEL_NAME: usize = 0x80B5_926C;
/// Archive path g3d/met.brres opened by the model binder buzzy_beetle_bind_met_model_and_clip_80ac4b50.
const BRRES_PATH: usize = 0x80B5_9270;
/// Clip name looked up in met.brres and bound to the clip holder (buzzy_beetle_bind_met_model_and_clip_80ac4b50).
const CLIP_NAME: usize = 0x80B5_928C;
/// u16 angle.y written for each facing side (index = side).
const ANGLE_Y_BY_SIDE: usize = 0x80B3_03DC;
/// f32 speed.x written for each facing side (index = side).
const SPEED_X_BY_SIDE: usize = 0x80B3_03E0;
/// f32 x offset added to pos.x for the ground probe, per facing side.
const PROBE_X_OFFSET_BY_SIDE: usize = 0x80B3_0418;
/// Module data at `0x8035_3B24`.
const DATA_80353B24: usize = 0x8035_3B24;
/// Module data at `0x8035_3AE4`.
const DATA_80353AE4: usize = 0x8035_3AE4;
/// Module data at `0x8035_3AA4`.
const DATA_80353AA4: usize = 0x8035_3AA4;
/// Module data at `0x80B3_042C`.
const FLOAT_80B3042C: usize = 0x80B3_042C;
/// Module data at `0x80B3_03F8`.
const FLOAT_80B303F8: usize = 0x80B3_03F8;
/// Module data at `0x8042_C1A4`.
const TBL_8042C1A4: usize = 0x8042_C1A4;
/// Module data at `0x80B3_03F4`.
const FLOAT_80B303F4: usize = 0x80B3_03F4;
/// Module data at `0x80B3_03FC`.
const FLOAT_80B303FC: usize = 0x80B3_03FC;
/// Module data at `0x80B3_0434`.
const FLOAT_80B30434: usize = 0x80B3_0434;
/// Module data at `0x80B3_0438`.
const DATA_80B30438: usize = 0x80B3_0438;
/// Module data at `0x80B3_043C`.
const FLOAT_80B3043C: usize = 0x80B3_043C;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B3_040C`.
const DATA_80B3040C: usize = 0x80B3_040C;
/// Module data at `0x8035_3A64`.
const DATA_80353A64: usize = 0x8035_3A64;
/// Module data at `0x80B3_0420`.
const FLOAT_80B30420: usize = 0x80B3_0420;
/// Module data at `0x80B7_5DA0`.
const DATA_80B75DA0: usize = 0x80B7_5DA0;
/// Module data at `0x80B7_5DA4`.
const DATA_80B75DA4: usize = 0x80B7_5DA4;
/// Module data at `0x80B3_0424`.
const FLOAT_80B30424: usize = 0x80B3_0424;
/// Module data at `0x80B3_0428`.
const FLOAT_80B30428: usize = 0x80B3_0428;
/// Module data at `0x80A0_B5A0`.
const LB_80A0B5A0: usize = 0x80A0_B5A0;


/// Entry step: rebinds the clip pair only when the owner object satisfies all
/// four region tests, then seeds the side speed, the angle and the `+0x77C`
/// record index.
///
/// # Original
/// - Ghidra: `FUN_80ac5650` at `0x80AC5650` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5650_FUN_80ac5650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being re-entered.
///
/// # Side effects
/// May rebind `+0x83C` from `+0x7FC` (two blends), and always writes `+0xE8`,
/// `+0x102` and `+0x77C`.
///
/// # Safety
/// The owner object at `+0x394` and the `+0x7F8`/`+0x7FC`/`+0x83C` holders must
/// be valid.
///
/// # Confidence
/// medium - the four region words, the two blend constants and every store are
/// literal; the region predicates' meaning is inferred from the shared
/// `0x8035xxxx` block.
pub unsafe fn da_en_met_initialize_state_walk(this: usize) {
    let met = DaEnMet::at(this);
    let mut matches = true;
    for region in [
        crate::platform::rel(STATE_TURN),
        DATA_80353B24,
        DATA_80353AE4,
        DATA_80353AA4,
    ] {
        let owner_vtable = platform::read_u32(this + STATE_MGR) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + STATE_MGR) as u32) as usize;
        let object_vtable = platform::read_u32(object) as usize;
        let contains = platform::read_u32(object_vtable + 0x18) as usize;
        if call2(contains, object as u32, region as u32) == 0 {
            matches = false;
            break;
        }
    }

    if matches {
        let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnMet::OFFSET_MODEL_PTR) as u32, crate::platform::rel(CLIP_NAME) as u32);
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        call4(
            ANM_CHR_SET_ANM,
            met.clip_holder_addr(),
            met.anim_holder_addr(),
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            read_f32(crate::platform::rel(FLOAT_80B3042C)) as f64,
            met.anim_holder_addr(),
            met.clip_holder_addr(),
        );
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(FLOAT_80B303F8)) as f64,
            met.clip_holder_addr(),
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblSpeedXBySide::at(crate::platform::rel(SPEED_X_BY_SIDE)).item_0((side) as usize)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblTbl8042c1a4::at(TBL_8042C1A4).item_0_u16((side) as usize)) as i16);
    met.set_record_index(1);
}

/// Per-frame step of the `met` actor: tracks the contact bit, keeps the
/// `+0x44C` counter advancing while airborne, and re-enters `0x80B75C30` on
/// input or when [`buzzy_beetle_water_check_ahead_is_3_80ac5220`] reports ground.
///
/// # Original
/// - Ghidra: `FUN_80ac57e0` at `0x80AC57E0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac57e0_FUN_80ac57e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder slot `+0x1C`, runs the frame helpers, writes
/// `+0xEC`/`+0x44C` and may switch state.
///
/// # Safety
/// `this`, the `+0x7FC` holder, the `+0x1EC` controller and the probe layer
/// must be valid.
///
/// # Confidence
/// medium - every call, offset and comparison is literal; the roles of `+0x45D`
/// and `+0x44C` are inferred from their guards.
pub unsafe fn da_en_met_execute_state_walk(this: usize) {
    let act = DActor::at(this);
    let en = DEn::at(this);
    let met = DaEnMet::at(this);
    release_via_slot(met.anim_holder_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let previous = call1(D_BC_IS_FOOT, act.bc().addr);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        crate::game::layouts::DActor::at(this as usize)
            .bc()
            .unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    let contact = call1(D_BC_IS_FOOT, act.bc().addr);
    if contact == 0 {
        if previous != 0 && !en.in_water() {
            if crate::game::layouts::DBaseActor::at(this as usize)
                .speed()
                .y()
                <= read_f32(crate::platform::rel(FLOAT_80B303F4))
            {
                let raised = crate::game::layouts::DEn::at(this as usize).unk_44c().x()
                    + crate::game::layouts::DActor::at(this as usize)
                        .unk_310()
                        .x();
                crate::game::layouts::DEn::at(this as usize)
                    .unk_44c()
                    .set_x(raised);
            }
        }
    } else if call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize)
            .speed()
            .set_y(read_f32(crate::platform::rel(FLOAT_80B303F4)));
    } else {
        let probe = call4_f64x2(
            D_BC_CHECK_WATER,
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x() as f64,
            (read_f32(crate::platform::rel(FLOAT_80B303FC))
                + crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()) as f64,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            0,
        );
        if !en.in_water() || probe == 0 {
            crate::game::layouts::DBaseActor::at(this as usize)
                .speed()
                .set_y(read_f32(crate::platform::rel(FLOAT_80B30434)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize)
                .speed()
                .set_y(read_f32(crate::platform::rel(FLOAT_80B303F8)));
        }
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if (crate::game::layouts::DActor::at(this as usize)
        .bc()
        .unk_88()
        & 0x15u32.checked_shl(side & 63).unwrap_or(0))
        != 0
        || crate::platform::call1(crate::platform::rel(0x80AC_5220usize), this as u32) != 0
    {
        switch_state(this, crate::platform::rel(STATE_TURN));
    }
}

/// Entry step: rebinds the clip pair unconditionally, then seeds the side speed,
/// the angle, `+0x118`, `+0x114` and the `+0x77C` record index.
///
/// # Original
/// - Ghidra: `FUN_80ac5960` at `0x80AC5960` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5960_FUN_80ac5960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Rebinds `+0x83C`, zeroes `+0x874`, and writes `+0xE8`, `+0x102`, `+0x118`,
/// `+0x114` and `+0x77C`.
///
/// # Safety
/// The `+0x7F8`/`+0x7FC`/`+0x83C` holders must be bound.
///
/// # Confidence
/// high - the two blends, the three tables and every store are literal.
pub unsafe fn da_en_met_initialize_state_upmet_walk(this: usize) {
    let met = DaEnMet::at(this);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnMet::OFFSET_MODEL_PTR) as u32, crate::platform::rel(CLIP_NAME) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        met.clip_holder_addr(),
        met.anim_holder_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B3042C)) as f64,
        met.anim_holder_addr(),
        met.clip_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B303F8)) as f64,
        met.clip_holder_addr(),
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTblSpeedXBySide::at(crate::platform::rel(SPEED_X_BY_SIDE)).item_0((side) as usize)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblAngleYBySide::at(crate::platform::rel(ANGLE_Y_BY_SIDE)).item_0_u16((side) as usize)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B303F4))));
    met.set_unk_874(0);
    met.set_record_index(2);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B30438))));
}

/// Approach step: keeps `+0x874` in step with the player mask and either starts
/// the knock-away ([`buzzy_beetle_enter_state_80353a64_from_other_80ac4c40`]) or returns to `0x80B75C70`.
///
/// # Original
/// - Ghidra: `FUN_80ac5a30` at `0x80AC5A30` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5a30_FUN_80ac5a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder, runs the frame helpers, writes `+0x874`,
/// `+0xEC`, the position block `+0xAC..+0xB4`, and may call [`buzzy_beetle_enter_state_80353a64_from_other_80ac4c40`] or
/// switch to `0x80B75C70`.
///
/// # Safety
/// `this`, the holder and the `+0x1EC` controller must be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; the `+0x874` latch role and
/// the five-float probe block are inferred.
pub unsafe fn da_en_met_execute_state_upmet_walk(this: usize) {
    let act = DActor::at(this);
    let met = DaEnMet::at(this);
    release_via_slot(met.anim_holder_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_FALL_SPEED, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call2(D_BC_CHECK_HEAD, act.bc().addr, 0);
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    let mut probe = crate::platform::GuestLocal::new( [0f32; 5]);
    let other = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, probe.as_mut_ptr() as u32) as usize;

    let mask = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
    if (mask & 0x3C00_0000) == 0 {
        if met.unk_874() == 0 {
            if other != 0 {
                platform::in_frame(crate::platform::rel(0x80AC_4C40u32), || buzzy_beetle_enter_state_80353a64_from_other_80ac4c40(this, other));
            }
        } else {
            met.set_unk_874(0);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y().to_bits()));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().z().to_bits()));
            switch_state(this, crate::platform::rel(STATE_UPMET_TURN));
        }
    } else {
        met.set_unk_874(1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B303F4))));
        let side = crate::game::layouts::DActor::at(this as usize).facing() as u32;
        if (mask & (0x15u32 << side)) == 0 {
            if other != 0 && probe[0].abs() < read_f32(crate::platform::rel(FLOAT_80B3043C)) {
                platform::in_frame(crate::platform::rel(0x80AC_4C40u32), || buzzy_beetle_enter_state_80353a64_from_other_80ac4c40(this, other));
            }
        } else {
            switch_state(this, crate::platform::rel(STATE_UPMET_TURN));
        }
    }
}

/// Chase step: picks the vertical speed from the press/ground/probe tests and
/// leaves for the object returned by the owner when the class `+0x2E4` slot
/// reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80ac5bc0` at `0x80AC5BC0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5bc0_FUN_80ac5bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder, runs the frame helpers, writes `+0xEC`, and may
/// switch state.
///
/// # Safety
/// `this`, the holder and the owner object at `+0x394` must be live.
///
/// # Confidence
/// medium - every call, constant and branch is literal; the `+0x2E4` slot's
/// meaning is inferred from its guard.
pub unsafe fn da_en_met_execute_state_turn(this: usize) {
    let act = DActor::at(this);
    let en = DEn::at(this);
    let met = DaEnMet::at(this);
    release_via_slot(met.anim_holder_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        if call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(FLOAT_80B303F4)));
        } else if !en.in_water() {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(FLOAT_80B30434)));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(FLOAT_80B303F8)));
        }
    }

    if call1(vmethod(this, VPTR, 0x2E4), this as u32) != 0 {
        let owner_vtable = platform::read_u32(this + STATE_MGR) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + STATE_MGR) as u32);
        switch_state(this, object as usize);
    }
}

/// Idle step: clears the vertical speed on a player-mask hit and leaves for the
/// owner object when the class `+0x2E4` slot reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80ac5d00` at `0x80AC5D00` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5d00_FUN_80ac5d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `met` actor.
///
/// # Side effects
/// Releases the `+0x7FC` holder, runs the frame helpers, may write `+0xEC` and
/// may switch state.
///
/// # Safety
/// `this`, the holder and the owner object must be live.
///
/// # Confidence
/// high - the call order, the mask test and both stores are literal.
pub unsafe fn da_en_met_execute_state_upmet_turn(this: usize) {
    let act = DActor::at(this);
    let met = DaEnMet::at(this);
    release_via_slot(met.anim_holder_addr() as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(FLOAT_80B303F4)));
    }

    if call1(vmethod(this, VPTR, 0x2E4), this as u32) != 0 {
        let owner_vtable = platform::read_u32(this + STATE_MGR) as usize;
        let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
        let object = call1(get_object, (this + STATE_MGR) as u32);
        switch_state(this, object as usize);
    }
}


/// Allocates and constructs one `0x880`-byte actor of the `daEnTogeTekkyu_c`
/// object hierarchy.
///
/// The export calls the non-standard base constructor `0x80037EF0` - the same
/// one [`alloc_toge_tekkyu_actor`] uses - and installs vtable `0x80B592A8`.
/// It then initialises a model holder at `+0x7DC`, a model-pointer slot at
/// `+0x7F8`, an animation holder at `+0x7FC` and a `0x80B330E0` holder at
/// `+0x83C`. The binder at `0x80AC4B50` fills those holders from
/// `g3d/met.brres`, so this actor is a smaller sibling of the `0x9E0`-byte
/// `daEnTogeTekkyu_c` with the identical `+0x7DC..+0x83C` model layout.
///
/// # Original
/// - Ghidra: `FUN_80ac47d0` at `0x80AC47D0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac47d0_FUN_80ac47d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 when the allocator failed.
///
/// # Side effects
/// Allocates `0x880` bytes and runs the base constructor plus three holder
/// initialisers.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size, offset and store is literal; the base constructor's
/// receiver is inferred (Ghidra shows no visible argument), and the class
/// label comes from the shared layout, not from this export.
pub unsafe fn da_en_met_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x880) as usize;
    let base_met = DaEnMet::at(base as usize);
    if base != 0 {
        // inferred: the exporter prints `func_0x80037ef0()` with no arguments;
        // the receiver is the freshly allocated object in r3, as in
        // `alloc_toge_tekkyu_actor`.
        call1(FN_80037EF0, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(MET_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, base_met.model_holder_addr());
        base_met.set_model_ptr(0);
        call1(MDL_CT, base_met.anim_holder_addr());
        call1(FANM_CT, base_met.clip_holder_addr());
        platform::write_u32(base_met.clip_holder_addr() as usize, crate::platform::rel(0x80B3_30E0));
    }
    base
}

/// First normaliser of the `0x80AC6BA0` state-descriptor skeleton.
///
/// Same body as [`s_f_state_id_da_en_mecha_koopa_destruct`]: reset through `0x8015F800`, then release
/// through `0x802B9280` when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80ac6ba0` at `0x80AC6BA0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6ba0_FUN_80ac6ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn buzzy_beetle_release_state_descriptor_80ac6ba0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`buzzy_beetle_release_state_descriptor_80ac6ba0`].
///
/// # Original
/// - Ghidra: `FUN_80ac6c00` at `0x80AC6C00` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c00_FUN_80ac6c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same as [`buzzy_beetle_release_state_descriptor_80ac6ba0`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`buzzy_beetle_release_state_descriptor_80ac6ba0`].
pub unsafe fn s_f_state_virtual_id_da_en_met_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed state-descriptor pointer `0x80353AE4`.
///
/// The four producers of this skeleton return the shared `0x80353A6x`/
/// `0x80353B2x` base states; `0x80353AA4` and `0x80353B24` are also compared by
/// the `Wm_en_quicksand` block ([`da_en_noko_draw_80ad0070`], [`da_en_noko_initialize_state_walk`]).
///
/// # Original
/// - Ghidra: `FUN_80ac6c60` at `0x80AC6C60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c60_FUN_80ac6c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353AE4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80353ae4_80ac6c60() -> u32 {
    0x8035_3AE4
}

/// Returns the fixed state-descriptor pointer `0x80353B24`.
///
/// # Original
/// - Ghidra: `FUN_80ac6c70` at `0x80AC6C70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c70_FUN_80ac6c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353B24`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80353b24_80ac6c70() -> u32 {
    0x8035_3B24
}

/// Returns the fixed state-descriptor pointer `0x80353AA4`.
///
/// # Original
/// - Ghidra: `FUN_80ac6c80` at `0x80AC6C80` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c80_FUN_80ac6c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353AA4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80353aa4_80ac6c80() -> u32 {
    0x8035_3AA4
}

/// Returns the fixed state-descriptor pointer `0x80353A64`.
///
/// # Original
/// - Ghidra: `FUN_80ac6c90` at `0x80AC6C90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6c90_FUN_80ac6c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353A64`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80353a64_80ac6c90() -> u32 {
    0x8035_3A64
}

/// Walks the `+0x30` child chain while each child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// Byte-identical to [`mechakoopa_find_node_before_matching_link_80ac45d0`].
///
/// # Original
/// - Ghidra: `FUN_80ac6d80` at `0x80AC6D80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6d80_FUN_80ac6d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_met_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// Byte-identical to [`s_f_state_id_da_en_mecha_koopa_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80ac6e60` at `0x80AC6E60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6e60_FUN_80ac6e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated.
///
/// # Confidence
/// medium - the two library calls are the module's established `strrchr`/
/// `strcmp`; the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_met_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(STRRCHR, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder; the first of this skeleton's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80ac6f20` at `0x80AC6F20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6f20_FUN_80ac6f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_met_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`s_f_state_id_da_en_met_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80ac6f50` at `0x80AC6F50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac6f50_FUN_80ac6f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_met_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Binds `g3d/met.brres` to the actor: model holder `+0x7F8`, animation holder
/// `+0x7FC` and the clip-driven second holder `+0x83C`.
///
/// The model name is the word at `0x80B5926C` and the archive path the export
/// prints as `s_g3d_met_brres_80b59270`. The clip name at `0x80B5928C` is
/// looked up in that model and bound together with the model node.
///
/// # Original
/// - Ghidra: `FUN_80ac4b50` at `0x80AC4B50` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4b50_FUN_80ac4b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the three holders.
///
/// # Side effects
/// Allocates one model, writes `+0x7F8`, `+0x7FC` and `+0x83C`, and opens and
/// closes the `+0x7DC` resource holder.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the archive path, the node name, every holder offset and all six call
/// shapes are literal.
pub unsafe fn buzzy_beetle_bind_met_model_and_clip_80ac4b50(this: usize) {
    let met = DaEnMet::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        met.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038) + 4,
        crate::platform::rel(MODEL_NAME) as u32,
        crate::platform::rel(BRRES_PATH) as u32,
    );
    met.set_model_ptr(model);

    let node = call2(RES_FILE_GET_RES_MDL, (this + DaEnMet::OFFSET_MODEL_PTR) as u32, crate::platform::rel(MODEL_NAME) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        MDL_CREATE,
        met.anim_holder_addr(),
        node_word.as_mut_ptr() as u32,
        met.model_holder_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, met.anim_holder_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnMet::OFFSET_MODEL_PTR) as u32, crate::platform::rel(CLIP_NAME) as u32);
    // observed: the export passes `&local_24` (the node word) as the body array
    // and `&local_28` (clip, node) as the clip array.
    let mut body = crate::platform::GuestLocal::new( [node, node]);
    let mut clip_pair = crate::platform::GuestLocal::new( [clip, node]);
    call5(
        ANM_CHR_CREATE,
        met.clip_holder_addr(),
        body.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr() as u32,
        met.model_holder_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, met.model_holder_addr());
}

/// Knocks the actor away from `other`: drops it slightly, faces it, clears the
/// speed block, copies the player byte and enters the `0x80353A64` state.
///
/// # Original
/// - Ghidra: `FUN_80ac4c40` at `0x80AC4C40` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4c40_FUN_80ac4c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being knocked away.
/// * `other` - attacker whose X position picks the side and whose vtable slot
///   `+0x6C` yields the player byte.
///
/// # Side effects
/// Writes `+0x7C4`, `+0x77C`, `+0xB0`, `+0x348`, the `+0xE8..+0xFC` block,
/// `+0x38D`, `+0x178`, `+0x175`, `+0x284`, four `+0x6x0` flag words; emits
/// sound `0x1BC`; switches to `0x80353A64`.
///
/// # Safety
/// Both actors must be live and `other` must expose the `+0x6C` accessor.
///
/// # Confidence
/// medium - every store and constant is literal; the roles of `+0x7C4` and the
/// four `0xFFF3FFFF` masks are inferred from their use in the sibling steps.
pub unsafe fn buzzy_beetle_enter_state_80353a64_from_other_80ac4c40(this: usize, other: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let met = DaEnMet::at(this);
    let other_body = DBaseActor::at(other);
    met.set_unk_7c4(1);
    met.set_record_index(0);
    let dropped = body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B303F8));
    body.pos().set_y(dropped);

    let behind = body.pos().x() > other_body.pos().x();
    act.set_facing(behind as u8);

    let zero = platform::read_u32(crate::platform::rel(FLOAT_80B303F4));
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));
    body.speed_target().set_x(f32::from_bits(zero));
    body.speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B3040C))));
    body.speed_target().set_z(f32::from_bits(zero));

    let accessor = vmethod(other, VPTR, 0x6C);
    let source = call1(accessor, other as u32) as usize;
    let slot = platform::read_u8(source);

    act.set_owner_player((slot) as i8);
    act.cc().set_unk_30(act.cc().unk_30() | 0xA0);
    act.cc().set_unk_2d(9);
    act.bc().set_unk_98(slot);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DAT_80429D5C),
        0x1BC,
        position.as_mut_ptr() as u32,
        0,
    );

    switch_state(this, DATA_80353A64);

    met.set_unk_614(met.unk_614() & 0xFFF3_FFFF);
    met.set_unk_620(met.unk_620() & 0xFFF3_FFFF);
    met.set_unk_630(met.unk_630() & 0xFFF3_FFFF);
    met.set_unk_640(met.unk_640() & 0xFFF3_FFFF);

    let player = act.owner_player() as u8;
    act.bc().set_unk_98(player);
    act.set_owner_player(0xFFu8 as i8);
}

/// Contact predicate: asks `other` for its attack slot, then turns the actor
/// toward it when the pair is not already facing each other.
///
/// `other`'s vtable slot `+0x3F4` decides whether the contact applies at all
/// (returning 0 means "no"). The region test at `0x80353A64` must then fail
/// (the export treats a zero result as "inside"), and the `0x80064A30` side
/// code must disagree with `+0x348`; the `+0x7C4` flag inverts that comparison.
///
/// # Original
/// - Ghidra: `FUN_80ac4ee0` at `0x80AC4EE0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac4ee0_FUN_80ac4ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that may turn.
/// * `other` - attacker whose vtable decides whether the contact applies.
///
/// # Returns
/// `1` when the contact applied, `0` when `other` rejected it.
///
/// # Side effects
/// May write `+0x348`, `+0x102`, `+0xE8` and `+0xF4`.
///
/// # Safety
/// Both actors and `other`'s class vtable must be live; the two side tables
/// must be readable.
///
/// # Confidence
/// medium - the argument slits and every table read are literal; the inverted
/// region test is taken from the `-uVar | uVar` idiom and the `+0x7C4` role is
/// inferred from [`buzzy_beetle_enter_state_80353a64_from_other_80ac4c40`].
pub unsafe fn buzzy_beetle_contact_flip_direction_by_other_side_80ac4ee0(this: usize, other: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let met = DaEnMet::at(this);
    let other_body = DBaseActor::at(other);
    let contact = vmethod(other, VPTR, 0x3F4);
    if call3(contact, other as u32, this as u32, 0) == 0 {
        return 0;
    }

    let owner_vtable = platform::read_u32(this + STATE_MGR) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x28) as usize;
    let object = call1(get_object, (this + STATE_MGR) as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let inside = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        object as u32,
        DATA_80353A64 as u32,
    );

    if inside == 0 {
        let side = call2_f64_f64(
            D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
            (other_body.pos().x() + other_body.center_offset().x()) as f64,
            (body.pos().x() + body.center_offset().x()) as f64,
        ) as u8;

        let facing = act.facing();
        let armed = met.unk_7c4() != 0;
        if (!armed && facing != side) || (armed && facing == side) {
            let next = facing ^ 1;
            act.set_facing(next);
            let table = if armed {
                crate::platform::rel(ANGLE_Y_BY_SIDE)
            } else {
                TBL_8042C1A4
            };
            body.angle().set_y((platform::read_u16(table + next as usize * 2)) as i16);
            let speed = -body.speed().x();
            body.speed().set_x(speed);
            let drift = -body.speed_target().x();
            body.speed_target().set_x(drift);
        }
    }
    1
}

/// Ground predicate: probes the ground one step to the side of the actor and
/// reports whether the probe returned status `3`.
///
/// The export's `countLeadingZeros((probe & 0xFF) - 3) >> 5` is the compiler's
/// branch-free `(probe & 0xFF) == 3`.
///
/// # Original
/// - Ghidra: `FUN_80ac5220` at `0x80AC5220` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac5220_FUN_80ac5220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose side offset, height and layer are probed.
///
/// # Returns
/// `1` when the probe status is `3`, `0` otherwise.
///
/// # Side effects
/// None beyond the probe itself.
///
/// # Safety
/// The actor's layer byte `+0x38F` must be a valid probe layer.
///
/// # Confidence
/// medium - the probe call and the side table are literal; the status value
/// `3` is the module-wide "ground hit" code used by [`gura_rock_check_water_and_latch_80a6cab0`].
pub unsafe fn buzzy_beetle_water_check_ahead_is_3_80ac5220(this: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let side = act.facing() as usize;
    let probe = call4_f64x2(
        D_BC_CHECK_WATER,
        (body.pos().x() + crate::game::layouts::AgTblProbeXOffsetBySide::at(crate::platform::rel(PROBE_X_OFFSET_BY_SIDE)).item_0_f32((side) as usize)) as f64,
        (body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B30420))) as f64,
        act.layer() as u32,
        0,
    );
    let shifted = (probe & 0xFF).wrapping_sub(3);
    shifted.leading_zeros() >> 5
}

/// Spawns the fifteen-word effect block below the actor and returns the commit
/// result.
///
/// The block is seeded once per process into the three `12`-byte records at
/// `0x80B75DA4` (guarded by the `0x80B75DA0` byte) and copied from record
/// `+0x77C` on every call. Words `+0x00..+0x0C` carry the spawn point, `+0x10`
/// the selected record, and the last eight words the shared
/// `0x80B303F4` word.
///
/// # Original
/// - Ghidra: `FUN_80ac53e0` at `0x80AC53E0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac53e0_FUN_80ac53e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor that owns the record and the `0x80B75DA4` table.
///
/// # Returns
/// The word `0x800B8700` returns for the commit (`uVar2` in the export).
///
/// # Side effects
/// Seeds nine words at `0x80B75DA4..0x80B75DC4` on first use, then calls
/// `0x800B8700` and `0x802DCA98`.
///
/// # Safety
/// `this` must be live and its record index `+0x77C` in `0..2`.
///
/// # Confidence
/// medium - the table seed, the record copy and both calls are literal; the
/// field roles inside the block are inferred from their position.
pub unsafe fn buzzy_beetle_create_ice_from_record_80ac53e0(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let met = DaEnMet::at(this);
    if platform::read_u8(crate::platform::rel(DATA_80B75DA0)) == 0 {
        platform::write_u32(
            crate::platform::rel(DATA_80B75DA4),
            platform::read_u32(crate::platform::rel(FLOAT_80B303F8)),
        );
        platform::write_u32(
            crate::platform::rel(DATA_80B75DA4) + 4,
            platform::read_u32(crate::platform::rel(FLOAT_80B30424)),
        );
        platform::write_u32(
            crate::platform::rel(DATA_80B75DA4) + 8,
            platform::read_u32(crate::platform::rel(FLOAT_80B303F8)),
        );
        let shared = platform::read_u32(crate::platform::rel(FLOAT_80B30428));
        crate::game::layouts::AgTblData80b75da4::at(crate::platform::rel(DATA_80B75DA4)).set_word_c(shared);
        crate::game::layouts::AgTblData80b75da4::at(crate::platform::rel(DATA_80B75DA4)).set_word_10(shared);
        crate::game::layouts::AgTblData80b75da4::at(crate::platform::rel(DATA_80B75DA4)).set_word_14(shared);
        crate::game::layouts::AgTblData80b75da4::at(crate::platform::rel(DATA_80B75DA4)).set_word_18(shared);
        crate::game::layouts::AgTblData80b75da4::at(crate::platform::rel(DATA_80B75DA4)).set_word_1c(shared);
        crate::game::layouts::AgTblData80b75da4::at(crate::platform::rel(DATA_80B75DA4)).set_word_20(shared);
        platform::write_u8(crate::platform::rel(DATA_80B75DA0), 1);
    }

    let index = met.record_index() as usize;
    let record = crate::platform::rel(DATA_80B75DA4) + index * 0xC;

    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[1] = body.pos().x().to_bits();
    block[2] = (body.pos().y() - read_f32(crate::platform::rel(FLOAT_80B3042C))).to_bits();
    block[3] = body.pos().z().to_bits();
    block[4] = platform::read_u32(record);
    block[5] = platform::read_u32(record + 4);
    block[6] = platform::read_u32(record + 8);
    let shared = platform::read_u32(crate::platform::rel(FLOAT_80B303F4));
    let mut fill = 7usize;
    while fill < 15 {
        block[fill] = shared;
        fill += 1;
    }

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        met.unk_484_addr(),
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        block.as_mut_ptr() as u32,
        crate::platform::rel(LB_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}
