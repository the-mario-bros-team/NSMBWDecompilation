//! daEnWaterPakkun_c: the water Pakkun (Wm_en_pakkun), a piranha plant that rises out of the water toward a target above it, bobs in place and sweats.
//! States (from the scan's state tables): FooRise, FooRise_End, FooFall, FooFall_End, Hurry, DieFall.
//! Start at da_en_water_pakkun_execute_state_foo_rise (FooRise frame) and da_en_water_pakkun_execute_state_foo_fall (FooFall frame). The constructor is da_en_water_pakkun_c_class_init; the model and animation bind is piranha_plant_water_create_body_model_80b22e00.
//! The bob is piranha_plant_water_bob_height_and_yaw_80b23480; the clip rebind shared by the states is piranha_plant_water_set_body_clip_by_index_80b23890; the target name test is piranha_plant_water_check_target_state_ids_80b23720.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnWaterPakkun};
use crate::game::layouts::{DActorMultiState, DEn, FBase};

/// `dEn_c::fumistepSE( dActor_c* )`.
const D_EN_FUMISTEP_SE: usize = 0x8009_6CA0;
/// `m3d::fanm_c::checkFrame( float ) const`.
const FANM_CHECK_FRAME: usize = 0x8016_90E0;
/// `mEf::effect_c::copyExEffectParam( void )`.
const EFFECT_COPY_EX_EFFECT_PARAM: usize = 0x8016_CFD0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_40: usize = W110_NEAR_BAND;
const F_48: usize = W110_HEIGHT_OFFSET;
const F_4: usize = W110_STATE_HOLD;
const STATE_FOO_RISE_END: usize = W110_PAKKUN_STATE_B;
const STATE_FOO_FALL: usize = W110_PAKKUN_STATE_C;
const STATE_FOO_FALL_END: usize = W110_PAKKUN_STATE_D;
const STATE_FOO_RISE: usize = W110_PAKKUN_STATE_A;
const F_0: usize = W110_ZERO;
const STR_WM_EN_PAKKUNSWEAT: usize = W110_PAKKUN_SWEAT;
const F_0_5: usize = W110_SIDE_TABLE;
const STR_PAKKUN_WATER: usize = W110_PAKKUN_MODEL;
const STR_G3D_PAKKUN_WATER_BRRES: usize = W110_PAKKUN_BRRES;
const STR_FOO: usize = W110_PAKKUN_CLIP;
const F_1: usize = W110_ONE;
const F_0_2: usize = W110_HEIGHT_LOW;
const F_0_8: usize = W110_HEIGHT_SCALE;
const F_96: usize = W110_HEIGHT_SPAN;
const STR_WM_EN_PAKKUN_FOO: usize = W110_PAKKUN_FOO;
const F_0_003906: usize = W144_F32_80B3290C;
const F_3: usize = W144_F32_80B328F4;
const F_16380: usize = W144_F32_80B32910;
const F_4096: usize = W144_F32_80B32914;
const F_1_2: usize = 0x80B3_28EC;


/// Frame handler of the rise state. While contact_latched is clear and a target exists, it checks
/// that the target is at least 88 units above the actor and that the body animation check passes;
/// if both hold it rebinds clip 1 and sets contact_latched. It then runs the common tail (body
/// update, bob, foo effect placement) and counts rise_timer down, switching to the rise-end state
/// when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80b23960` at `0x80B23960` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23960_FUN_80b23960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5C4`; invokes the `+0x544` and `+0x394` frame slots;
/// may call [`piranha_plant_water_set_target_flag_554_80b23610`] and switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard, the height test and the countdown are literal; the
/// state record at `0x80B79678` and the two untranslated helpers are named by
/// address only.
pub unsafe fn da_en_water_pakkun_execute_state_foo_rise(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;

    if pakkun.contact_latched() == 0 && target != 0 {
        if ro_f32(F_40) + (ro_f32(F_48) + body.pos().y())
            <= DBaseActor::at(target).pos().y()
        {
            if call2_f64(FANM_CHECK_FRAME, 0.0, pakkun.body_anm().addr) != 0 {
                call3_f64(
                    rel(W110_FN_80B23890),
                    ro_f32(F_4) as f64,
                    actor as u32,
                    1,
                );
                pakkun.set_contact_latched(1);
            }
        }
    }

    invoke_slot(pakkun.body_mdl().addr as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(rel(0x80B2_3650u32), || piranha_plant_water_place_foo_effect_80b23650(actor, target));

    let left = pakkun.rise_timer() - 1;
    pakkun.set_rise_timer(left);
    if left < 1 {
        platform::in_frame(rel(0x80B2_3610u32), || piranha_plant_water_set_target_flag_554_80b23610(actor));
        w110_switch_state(actor, rel(STATE_FOO_RISE_END));
        invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
    }
}

/// Frame handler of the rise-end state. It counts hold_timer down and rebinds clip 2 when it
/// reaches zero, runs the common tail, and switches to the fall state unless the target's name
/// matches a fixed name.
///
/// # Original
/// - Ghidra: `FUN_80b23ab0` at `0x80B23AB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23ab0_FUN_80b23ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Decrements `+0x5E0`, advances the animation and may switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the name test are literal; the state record and the
/// two untranslated helpers are named by address only.
pub unsafe fn da_en_water_pakkun_execute_state_foo_rise_end(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;

    if pakkun.hold_timer() > 0 {
        let left = pakkun.hold_timer() - 1;
        pakkun.set_hold_timer(left);
        if left == 0 {
            call3_f64(
                rel(W110_FN_80B23890),
                ro_f32(F_4) as f64,
                actor as u32,
                2,
            );
        }
    }

    invoke_slot(pakkun.body_mdl().addr as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(rel(0x80B2_3650u32), || piranha_plant_water_place_foo_effect_80b23650(actor, target));

    if !w110_name_is(w110_name_object(target), rel(0x8082_AA30)) {
        w110_switch_state(actor, rel(STATE_FOO_FALL));
    }
}

/// Frame handler of the fall state. It mirrors the rise: while contact_latched is clear and a
/// target exists, it checks that the target is at or below 88 units above the actor and rebinds
/// clip 1 when the body animation check passes. It runs the common tail and counts fall_timer down;
/// at zero it sets the target's flag, switches to the fall-end state and updates the body model.
///
/// # Original
/// - Ghidra: `FUN_80b23be0` at `0x80B23BE0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23be0_FUN_80b23be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5C8`; may call [`piranha_plant_water_set_target_flag_550_80b235d0`] and switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the reversed height test are literal; the state
/// record and the two untranslated helpers are named by address only.
pub unsafe fn da_en_water_pakkun_execute_state_foo_fall(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;

    if pakkun.contact_latched() == 0 && target != 0 {
        if DBaseActor::at(target).pos().y()
            <= ro_f32(F_40) + (ro_f32(F_48) + body.pos().y())
        {
            if call2_f64(FANM_CHECK_FRAME, 0.0, pakkun.body_anm().addr) != 0 {
                call3_f64(
                    rel(W110_FN_80B23890),
                    ro_f32(F_4) as f64,
                    actor as u32,
                    0,
                );
                pakkun.set_contact_latched(1);
            }
        }
    }

    invoke_slot(pakkun.body_mdl().addr as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(rel(0x80B2_3650u32), || piranha_plant_water_place_foo_effect_80b23650(actor, target));

    let left = pakkun.fall_timer() - 1;
    pakkun.set_fall_timer(left);
    if left < 1 {
        platform::in_frame(rel(0x80B2_35D0u32), || piranha_plant_water_set_target_flag_550_80b235d0(actor));
        w110_switch_state(actor, rel(STATE_FOO_FALL_END));
        invoke_slot(multi.state_mgr_addr() as usize, 0x1C);
    }
}

/// Frame handler of the fall-end state. It counts hold_timer down and rebinds clip 2 when it
/// reaches zero, runs the common tail, and switches back to the rise state unless the target's name
/// matches a fixed name.
///
/// # Original
/// - Ghidra: `FUN_80b23d30` at `0x80B23D30` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23d30_FUN_80b23d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Decrements `+0x5E0`, advances the animation and may switch state.
///
/// # Safety
/// The actor, its target handle and both holders must be live.
///
/// # Confidence
/// medium - the guard and the name test are literal; the state record and the
/// two untranslated helpers are named by address only.
pub unsafe fn da_en_water_pakkun_execute_state_foo_fall_end(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;

    if pakkun.hold_timer() > 0 {
        let left = pakkun.hold_timer() - 1;
        pakkun.set_hold_timer(left);
        if left == 0 {
            call3_f64(
                rel(W110_FN_80B23890),
                ro_f32(F_4) as f64,
                actor as u32,
                2,
            );
        }
    }

    invoke_slot(pakkun.body_mdl().addr as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(W110_FN_80B23480), actor as u32);
    platform::in_frame(rel(0x80B2_3650u32), || piranha_plant_water_place_foo_effect_80b23650(actor, target));

    if !w110_name_is(w110_name_object(target), rel(0x8082_A9B0)) {
        w110_switch_state(actor, rel(STATE_FOO_RISE));
    }
}

/// Entry for the hurry state. It rebinds clip index 3 with zero blend.
///
/// # Original
/// - Ghidra: `FUN_80b23e30` at `0x80B23E30` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23e30_FUN_80b23e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Calls the state selector with state `3` and writes `+0x5D8`.
///
/// # Safety
/// The actor and its animation holder must be live.
///
/// # Confidence
/// high - the two operations are literal; only the selector body is
/// untranslated.
pub unsafe fn da_en_water_pakkun_initialize_state_hurry(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    call3_f64(
        rel(W110_FN_80B23890),
        ro_f32(F_0) as f64,
        actor as u32,
        3,
    );
    pakkun.set_unk_5d8(0);
}

/// Frame handler of the hurry state. It runs the body update, the bob and the foo effect placement,
/// then raises the sweat effect at foo_pos.
///
/// # Original
/// - Ghidra: `FUN_80b23e80` at `0x80B23E80` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23e80_FUN_80b23e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Advances the animation and re-arms one effect.
///
/// # Safety
/// The actor, both holders and the `+0x728` sub-object must be live.
///
/// # Confidence
/// medium - the call sequence and the effect name are literal; the sway helper
/// at `0x80B23480` is untranslated.
pub unsafe fn da_en_water_pakkun_execute_state_hurry(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    invoke_slot(pakkun.body_mdl().addr as usize, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(W110_FN_80B23480), actor as u32);

    let sub = pakkun.sweat_fx_addr() as usize;
    let vtable = platform::read_u32(sub) as usize;
    let raise = platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    call6(
        raise,
        sub as u32,
        rel(STR_WM_EN_PAKKUNSWEAT) as u32,
        0,
        pakkun.foo_pos().addr,
        0,
        0,
    );
}

/// Entry for the die-fall state. It sets the side-dependent starting speeds and the motion values
/// from side, rebinds clip 2 when clip_index is not 2, and raises the score effect when the attack
/// record is owned and its count is small. It then sets up the body physics, starts a long timer,
/// and plays the sound at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80b23f00` at `0x80B23F00` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23f00_FUN_80b23f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes `+0x274`, `+0x348`, `+0x459`, `+0xE8..+0x11C`, `+0x500`, `+0x5E8`;
/// calls the `+0x98` class virtual, the physics setup and one effect.
///
/// # Safety
/// The actor, its class vtable and the effect/sound managers must be live.
///
/// # Confidence
/// medium - every store is literal; the two `0x8042CCxx` operands are `f32`
/// values promoted to `f64`, following the identical wave-15 call site of
/// `0x800E20A0`.
pub unsafe fn da_en_water_pakkun_initialize_state_die_fall(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if (pakkun.clip_index() as u32) != 2 {
        call3_f64(
            rel(W110_FN_80B23890),
            ro_f32(F_0) as f64,
            actor as u32,
            2,
        );
    }

    call1(vmethod(actor + DActor::OFFSET_VPTR, 0, 0x98), actor as u32);

    let side = en.death_variant();
    act.bc().set_unk_88(0);
    en.set_unk_459(side);
    act.set_facing(side);
    body.set_accel(0.0);
    body.set_gravity(f32::from_bits(platform::read_u32(rel(F_0_5) + 8)));
    body.speed().set_x(f32::from_bits(platform::read_u32(rel(F_0_5) + side as usize * 4)));
    body.speed().set_y(0.0);
    body.speed().set_z(0.0);
    body.speed_target().set_x(0.0);
    body.speed_target().set_y(f32::from_bits(platform::read_u32(rel(F_0_5) + 12)));
    body.speed_target().set_z(0.0);

    if en.death_unk_428() != 0xFFFF_FFFF
        && en.death_killer_slot() < 4
    {
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set; the
        // callee reads both.
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            en.death_unk_428(),
            en.death_killer_slot() as i8 as i32 as u32,
        );
    }

    pakkun.set_unk_5e8(1);
    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        0,
        0,
        rel(W110_PHYSICS_ARGS) as u32,
    );
    en.set_timer_0(0x2D0);

    // observed: `lwz r31,-0x62A4(r4)` (`0x80429D5C`, the effect manager) and
    // `bl 0x80197F00`, not the sound manager and 0x80198C30.
    let manager = platform::read_u32(ENEMY_SOUND);
    let mut point = GuestLocal::new([0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(SND_OBJCT_CMN_EMY_START_SOUND, manager, 0x1B1, point.as_ptr() as u32, 0);
}


/// Deleting destructor for a state descriptor. It releases the descriptor's contents and frees it
/// when the mode asks for it, then returns the descriptor.
///
/// # Original
/// - Ghidra: `FUN_80b247b0` at `0x80B247B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b247b0_FUN_80b247b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_id_da_en_water_pakkun_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second deleting destructor for a state descriptor, with the same behaviour as the first.
///
/// # Original
/// - Ghidra: `FUN_80b24810` at `0x80B24810` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24810_FUN_80b24810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the body is the same literal guard/call pair as [`s_f_state_id_da_en_water_pakkun_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_water_pakkun_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the fixed state descriptor used for this class.
///
/// # Original
/// - Ghidra: `FUN_80b24870` at `0x80B24870` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24870_FUN_80b24870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn return_data_80357bf4_80b24870() -> u32 {
    0x8035_7BF4
}

/// Walks an object's owner chain: it checks up to five owners and returns the object that the first
/// owner test stops at. If no test stops the walk, it continues from the fifth owner.
///
/// # Original
/// - Ghidra: `FUN_80b24960` at `0x80B24960` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24960_FUN_80b24960.c`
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
/// Every owner and its vtable must stay valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the `+0xC` slot's
/// argument is `// inferred:` from the live `r3`.
pub unsafe fn piranha_plant_water_find_chain_node_80b24960(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = ChainNode::at(current).child() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3 with no printed
        // argument.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
        step += 1;
    }
    platform::in_frame(rel(0x80B2_4960u32), || piranha_plant_water_find_chain_node_80b24960(current))
}

/// Compares an object's name with a candidate name, using only the part after the last colon on
/// each side. Returns true when the two parts are equal.
///
/// # Original
/// - Ghidra: `FUN_80b24a40` at `0x80B24A40` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24a40_FUN_80b24a40.c`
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
pub unsafe fn s_f_state_id_da_en_water_pakkun_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let own = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// Forwards the second word through an interface call on the first object's embedded descriptor.
///
/// # Original
/// - Ghidra: `FUN_80b24b00` at `0x80B24B00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b00_FUN_80b24b00.c`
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
pub unsafe fn s_f_state_id_da_en_water_pakkun_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards the second word through an interface call on the first object's other embedded
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_80b24b30` at `0x80B24B30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b30_FUN_80b24b30.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_water_pakkun_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_water_pakkun_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Copies the world position of the body model's joint 2 into foo_pos.
///
/// # Original
/// - Ghidra: `FUN_80b23200` at `0x80B23200` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23200_FUN_80b23200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Writes the three-float point at `actor + 0x5F4`.
///
/// # Safety
/// The `+0x544` holder must be constructed and the two callees callable.
///
/// # Confidence
/// medium - both calls, the joint index and the buffer size are literal; the
/// two callees' roles are `// inferred:` from the consumer of `+0x5F4`.
pub unsafe fn piranha_plant_water_copy_joint2_pos_80b23200(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let mut buffer = GuestLocal::new([0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        pakkun.body_mdl().addr,
        2,
        buffer.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        buffer.as_ptr() as u32,
        pakkun.foo_pos().addr,
    );
}

/// Passes the record's second word to the footstep sound helper and to the actor's class handler,
/// then returns 1.
///
/// # Original
/// - Ghidra: `FUN_80b232b0` at `0x80B232B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b232b0_FUN_80b232b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
/// - `_context`: unused by the body; present in the original signature.
/// - `record`: record whose second word is forwarded.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// One direct call and one virtual call with the same word.
///
/// # Safety
/// `actor`, `record + 4` and the class vtable must be valid.
///
/// # Confidence
/// high - both calls and the constant return are literal.
pub unsafe fn da_en_water_pakkun_hit_callback_yoshi_hip_attk(actor: usize, _context: u32, record: usize) -> u32 {
    let value = platform::read_u32(record + 4);
    call2(D_EN_FUMISTEP_SE, actor as u32, value);
    call2(vmethod(actor + DActor::OFFSET_VPTR, 0, 0x258), actor as u32, value);
    1
}

/// Looks up the target through target_id and sets the first flag on it when the target exists.
///
/// # Original
/// - Ghidra: `FUN_80b235d0` at `0x80B235D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b235d0_FUN_80b235d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
///
/// # Side effects
/// May write `1` at `+0x550` of the resolved object.
///
/// # Safety
/// The `+0x5F0` handle must be null or valid for `0x80162D00`.
///
/// # Confidence
/// high - the handle lookup, the guard and the store are literal.
pub unsafe fn piranha_plant_water_set_target_flag_550_80b235d0(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;
    if target != 0 {
        platform::write_u32(target + 0x550, 1);
    }
}

/// Looks up the target through target_id and sets the second flag on it when the target exists.
///
/// # Original
/// - Ghidra: `FUN_80b23610` at `0x80B23610` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23610_FUN_80b23610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `Wm_en_pakkun` actor.
///
/// # Side effects
/// May write `1` at `+0x554` of the resolved object.
///
/// # Safety
/// The `+0x5F0` handle must be null or valid for `0x80162D00`.
///
/// # Confidence
/// high - the handle lookup, the guard and the store are literal.
pub unsafe fn piranha_plant_water_set_target_flag_554_80b23610(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;
    if target != 0 {
        platform::write_u32(target + 0x554, 1);
    }
}

/// Allocates and constructs a new pakkun actor: it sets up the heap allocator, the body model and
/// animation, the two effect objects and their counters and handles. Returns the new actor, or zero
/// when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80b22ba0` at `0x80B22BA0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22ba0_FUN_80b22ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the unused `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The image ends `mr r3,r29` /
///   `bl _restgpr_27`, so the allocation is the return value.
///
/// # Returns
/// The newly allocated actor, or `0` when `0x801628C0` failed.
///
/// # Side effects
/// Allocates `0x858` bytes and writes the whole actor header described in the
/// section comment.
///
/// # Safety
/// Must run in the world-map actor context; `0x801628C0` must be the live
/// allocator and every `0x8016xxxx`/`0x802D7AA0` helper must accept a fresh
/// zeroed block.
///
/// # Confidence
/// high - the allocation size, vtable stores and every field offset are
/// literal; the body ends with the `mr r3,r29` return of the allocation.
pub unsafe fn da_en_water_pakkun_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x858) as usize;
    let pakkun = DaEnWaterPakkun::at(actor);

    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W110_PAKKUN_VTABLE));
        call1(D_HEAP_ALLOCATOR_CT, pakkun.heap_alloc_addr());
        platform::write_u32(pakkun.res_file_addr() as usize, 0);
        call1(MDL_CT, pakkun.body_mdl().addr);
        call1(FANM_CT, pakkun.body_anm().addr);
        platform::write_u32(actor + 0x584, rel(W110_ANIM_VTABLE));
        pakkun.set_height_phase(0);
        pakkun.set_pitch_phase(0);
        pakkun.set_unk_5e8(0);
        pakkun.set_target_id(0);
        call1(EFFECT_CT, pakkun.foo_fx_addr());
        pakkun.set_unk_714(0);
        pakkun.set_unk_718(0);
        pakkun.set_unk_71c(0);
        pakkun.set_unk_71d(0);
        pakkun.set_unk_720(0);
        pakkun.set_unk_724(0);
        platform::write_u32(pakkun.foo_fx_addr() as usize, W110_EFFECT_VTABLE);
        call1(EFFECT_CT, pakkun.sweat_fx_addr());
        pakkun.set_unk_83c(0);
        pakkun.set_unk_840(0);
        pakkun.set_unk_844(0);
        pakkun.set_unk_845(0);
        pakkun.set_unk_848(0);
        pakkun.set_unk_84c(0);
        platform::write_u32(pakkun.sweat_fx_addr() as usize, W110_EFFECT_VTABLE);
    }

    actor
}

/// Creates the frame heap, loads the pakkun_water archive and body model, creates the body
/// animation, and binds the foo clip to it. It then adjusts the frame heap.
///
/// # Original
/// - Ghidra: `FUN_80b22e00` at `0x80B22E00` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22e00_FUN_80b22e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Side effects
/// Loads an archive and writes `+0x540`, `+0x544`, `+0x584` and the model
/// record's node slot.
///
/// # Safety
/// The actor must be live and the actor archive system initialised.
///
/// # Confidence
/// high - the archive, model, node list, clip binder and every field offset are
/// literal.
pub unsafe fn piranha_plant_water_create_body_model_80b22e00(actor: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        pakkun.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let archive = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        rel(STR_PAKKUN_WATER) as u32,
        rel(STR_G3D_PAKKUN_WATER_BRRES) as u32,
    );
    platform::write_u32(pakkun.res_file_addr() as usize, archive);

    let mut node = GuestLocal::new([0u32; 8]);
    node[0] = call2(RES_FILE_GET_RES_MDL, pakkun.res_file_addr(), rel(STR_PAKKUN_WATER) as u32);

    call6(
        MDL_CREATE,
        pakkun.body_mdl().addr,
        node.as_mut_ptr() as u32,
        pakkun.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, pakkun.body_mdl().addr);

    let motion = GuestLocal::new(call2(RES_FILE_GET_RES_ANM_CHR, pakkun.res_file_addr(), rel(STR_FOO) as u32));
    // observed: the export keeps the `0x80239E30` result in `local_24` and the
    // `0x8023A0B0` result in `local_28`, then passes the two addresses in that
    // order.
    let node_value = GuestLocal::new(node[0]);
    call5(
        ANM_CHR_CREATE,
        pakkun.body_anm().addr,
        ((node_value.as_ptr() as *const u32)) as u32,
        ((motion.as_ptr() as *const u32)) as u32,
        pakkun.heap_alloc_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pakkun.heap_alloc_addr());
}

/// Spawns effect 333 at the actor's x and z, with its height raised by 48 units, links the new
/// effect back to the actor, and returns the effect's first word or zero when creation fails.
///
/// # Original
/// - Ghidra: `FUN_80b23540` at `0x80B23540` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23540_FUN_80b23540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
///
/// # Returns
/// The effect's first word (`*puVar1`), or 0 when creation failed.
///
/// # Side effects
/// Creates one effect actor and writes its `+0x570`.
///
/// # Safety
/// The actor must be live and the effect manager ready.
///
/// # Confidence
/// high - the position copy, `48.0` lift and the two stores are literal.
pub unsafe fn piranha_plant_water_spawn_child_actor_14d_above_80b23540(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    position[1] = (ro_f32(F_48) + body.pos().y()).to_bits();

    let effect = call6(D_ACTOR_CONSTRUCT_80064680, 0x14D, actor as u32, 0, position.as_ptr() as u32, 0, 0);
    if effect == 0 {
        return 0;
    }

    let effect = effect as usize;
    platform::write_u32(effect + 0x570, fbase.id());
    platform::read_u32(effect)
}

/// Places the foo effect on the actor. When a target is given, the effect's height is blended from
/// the target's height relative to the actor; the effect is then given its name and foo_pos,
/// placed, and refreshed.
///
/// # Original
/// - Ghidra: `FUN_80b23650` at `0x80B23650` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23650_FUN_80b23650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor.
/// - `target` - the followed target, or 0 for the default height.
///
/// # Side effects
/// Calls the `+0xA0` and `+0x7C` virtuals of the effect sub-object and the
/// `0x8016CFD0` refresh.
///
/// # Safety
/// `actor` must be live; `target` must be null or a live actor.
///
/// # Confidence
/// high - the blend, the name argument and the three virtual slots are
/// literal.
pub unsafe fn piranha_plant_water_place_foo_effect_80b23650(actor: usize, target: usize) {
    let pakkun = DaEnWaterPakkun::at(actor);
    let body = DBaseActor::at(actor);
    let mut height = GuestLocal::new([ro_f32(F_1); 3]);

    if target != 0 {
        height[1] = ro_f32(F_0_2)
            + (ro_f32(F_0_8)
                * (read_f32(target + 0xB0)
                    - (ro_f32(F_48) + body.pos().y())))
                / ro_f32(F_96);
    }

    let sub = pakkun.foo_fx_addr() as usize;
    let vtable = platform::read_u32(sub) as usize;
    let raise = platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    call6(
        raise,
        sub as u32,
        rel(STR_WM_EN_PAKKUN_FOO) as u32,
        0,
        pakkun.foo_pos().addr,
        0,
        0,
    );

    let vtable = platform::read_u32(sub) as usize;
    let place = platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_BUILD_RECIPROCAL_PAIR_AND_PUBLISH) as usize;
    call3(place, sub as u32, height.as_ptr() as u32, 0);

    call1(EFFECT_COPY_EX_EFFECT_PARAM, sub as u32);
}

/// Tests the target's name against a chain of fixed names. It returns 0 only when the target passes
/// the whole chain, which allows contact, and 1 otherwise, including when no target resolves.
///
/// # Original
/// - Ghidra: `FUN_80b23720` at `0x80B23720` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23720_FUN_80b23720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `Wm_en_pakkun` actor; `+0x5F0` holds the target handle.
///
/// # Returns
/// 0 when the target matches the final name object, 1 otherwise (and 1 when
/// the handle does not resolve).
///
/// # Side effects
/// Resolves the handle through `0x80162D00` and calls the name virtuals of the
/// target's `+0x394` object.
///
/// # Safety
/// The handle must be resolvable and the target's `+0x394` object valid.
///
/// # Confidence
/// medium - the branch structure is literal, but the four compared objects are
/// unnamed `main.dol` BSS values, so their roles are unknown.
pub unsafe fn piranha_plant_water_check_target_state_ids_80b23720(actor: usize) -> u32 {
    let pakkun = DaEnWaterPakkun::at(actor);
    let target = call1(F_MANAGER_SEARCH_BASE_BY_ID, pakkun.target_id()) as usize;
    if target == 0 {
        return 1;
    }

    // observed: the first call in the export loses its argument; the three
    // sibling calls pass the `+0x394` holder, so the same receiver is used.
    let mut first = true;
    let mut second = true;

    if w110_name_is(w110_name_object(target), 0x8035_7BF4) {
        if w110_name_is(w110_name_object(target), rel(0x8082_AAF0)) {
            first = false;
        }
    }
    if !first {
        if w110_name_is(w110_name_object(target), rel(0x8082_AAB0)) {
            second = false;
        }
    }
    if second {
        return 1;
    }

    if w110_name_is(w110_name_object(target), 0x8035_8004) {
        0
    } else {
        1
    }
}

// --- 126b.10 `0x80B23480` `daEnWaterPakkun_c` bob ----------------------------

/// Bobs the pakkun: it advances height_phase and pitch_phase, sets the actor's y from rest_height
/// and a sine of height_phase, and sets the pitch from a sine of pitch_phase.
///
/// # Original
/// - Ghidra: `FUN_80b23480` at `0x80B23480` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23480_FUN_80b23480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnWaterPakkun_c` actor; `+0x5BC`/`+0x5BE` the `s16`
///   phases, `+0x5C0` the rest height, `+0x102` the `s16` pitch.
///
/// # Side effects
/// Writes `+0x5BC`, `+0x0B0`, `+0x5BE` and `+0x102`; calls `0x80237BD0` twice.
///
/// # Safety
/// None beyond the `this` pointer.
///
/// # Confidence
/// high - the two steps, the `3.0` sink, the `16384.0`/`4096.0` pitch pair and
/// the `fctiwz` truncation are literal; both `qr3` loads are u16 widenings.
pub unsafe fn piranha_plant_water_bob_height_and_yaw_80b23480(this: usize) {
    let pakkun = DaEnWaterPakkun::at(this);
    let body = DBaseActor::at(this);
    let height_phase = pakkun.height_phase().wrapping_add(0x300);
    pakkun.set_height_phase(height_phase as i16);
    let height = w141_sin16((height_phase as u16) as f32 * ro_f32(F_0_003906));
    let base = pakkun.rest_height() - ro_f32(F_3);

    let pitch_phase = pakkun.pitch_phase().wrapping_add(0x200);
    pakkun.set_pitch_phase(pitch_phase as i16);
    body.pos().set_y(base + height);

    let pitch = ro_f32(F_16380)
        + ro_f32(F_4096)
            * w141_sin16((pitch_phase as u16) as f32 * ro_f32(F_0_003906));
    body.angle().set_y((pitch as i32) as i16);
}

// --- 132b.15 `0x80B23890` per-index clip rebind -----------------------------

/// Latches the clip index and rebinds the body animation to the clip named by that index in the
/// clip table, with the given blend, and sets the animation rate to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80b23890` at `0x80B23890` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b23890_FUN_80b23890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540` model, `+0x544` owner, `+0x584` holder,
///   `+0x5E4` the latched index.
/// - `index`: entry of the `0x80B328B0` pair table.
/// - `scale`: blend passed to `0x80169F80` (the export loses it as a register
///   pair because `fmr f31,f1` keeps it in single precision).
///
/// # Side effects
/// Writes `+0x5E4` and rebinds the holder's clip.
///
/// # Safety
/// All three holders must be live and the table entry must be a valid name.
///
/// # Confidence
/// medium - every call and the `1.0` rate are literal; the third record word is
/// read from `0x80B328B4 + index*8` as the export shows, while the raw
/// `lwz r0,4(r5)` reads entry 0's word. All four entries hold `0`, so the two
/// readings are behaviourally identical.
pub unsafe fn piranha_plant_water_set_body_clip_by_index_80b23890(this: usize, index: i32, scale: f32) {
    let pakkun = DaEnWaterPakkun::at(this);
    pakkun.set_clip_index(index);

    let name = platform::read_u32(rel(0x80B3_28B0usize).wrapping_add((index as isize * 8) as usize));
    let extra = platform::read_u32(rel(0x80B3_28B4usize).wrapping_add((index as isize * 8) as usize));
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, pakkun.res_file_addr(), name);

    let mut record = GuestLocal::new([clip, name, extra]);
    call4(
        ANM_CHR_SET_ANM,
        pakkun.body_anm().addr,
        pakkun.body_mdl().addr,
        record.as_mut_ptr() as u32,
        extra,
    );
    call3_f64(
        MDL_SET_ANM,
        scale as f64,
        pakkun.body_mdl().addr,
        pakkun.body_anm().addr,
    );
    call2_f64(BANM_SET_RATE, ro_f32(F_1_2) as f64, pakkun.body_anm().addr);
}
