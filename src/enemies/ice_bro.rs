//! daEnIceBros_c: the Ice Bro enemy (unit ice_bro). Its file holds 7 functions; the class is built on dEn_c (constructor 0x80094E80).
//! It throws with the throw animation, bound in da_en_ice_bros_initialize_state_jump_attack.
//! Its action state (0x360) has three phases: 1 rises until the vertical speed is 1.0 or less, 2 waits for the clip to reach its end and then calls a class virtual, 3 waits for ground contact.
//! Its exit state is the shared descriptor of the block, entered from phase 3.
//! The actor carries a heap, a model, an animation holder, an allocator, a spawn matrix and an effect.
//! Start at da_en_ice_bros_execute_state_jump_attack for the per-frame logic and da_en_ice_bros_c_class_init for construction.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActor};
use crate::game::enemies::*;
use crate::game::layouts::{DaEnIceBros, SpawnedFx};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_4: usize = DAT_80B2E1C0;
const F_1: usize = DAT_80B2E1C4;
const F_0: usize = DAT_80B2E198;
const F_5: usize = DAT_80B2E1C8;
const F_12: usize = W121_DAT_80B2E1CC;


/// Binds the throw clip to the model's animation holder with a 4.0 blend and sets its rate to 1.0.
/// It then sets the actor's speed to (0.0, 5.0, 0.0) and enters phase 1.
///
/// # Original
/// - Ghidra: `FUN_80a7d6b0` at `0x80A7D6B0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d6b0_FUN_80a7d6b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x540` and holder at `+0x584`.
///
/// # Side effects
/// Rebinds the animation and writes four floats and one phase word.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - every lookup, constant and store is explicit.
pub unsafe fn da_en_ice_bros_initialize_state_jump_attack(actor: usize) {
    let speed = DBaseActor::at(actor).speed();
    let bro = DaEnIceBros::at(actor);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        bro.unk_540_addr(),
        rel(STR_THROW_80B4CD5C) as u32,
    );
    let mut clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        bro.anim_addr(),
        bro.model_addr(),
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_4) as f64,
        bro.model_addr(),
        bro.anim_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        bro.anim_addr(),
    );
    speed.set_x(ro_f32(F_0));
    speed.set_y(ro_f32(F_5));
    speed.set_z(ro_f32(F_0));
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Runs the model's per-frame hook and then the current phase of the throw. Phase 1 runs the base
/// updates, resets the animation rate to 0.0 once the clip reaches 12.0, and moves to phase 2 when
/// the vertical speed is 1.0 or less. Phase 2 keeps the vertical speed from going below 0.0 and
/// moves to phase 3 when the clip reaches the end of the class's throw length. Phase 3 waits for
/// ground contact, then zeroes the vertical speed and switches the actor to the exit state.
///
/// # Original
/// - Ghidra: `FUN_80a7d760` at `0x80A7D760` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d760_FUN_80a7d760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the holders at `+0x544`/`+0x584`, the phase at
///   `+0x360` and the vertical speed at `+0xEC`.
///
/// # Side effects
/// Two base updates per phase, one rate write, one state switch and up to two
/// class virtuals.
///
/// # Safety
/// The holder vtable, the class vtable and the `+0x60` vtable must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the export drops the `double`
/// argument of the second `0x801680E0` call, which is forwarded from the
/// `0.0` constant used by the adjacent call and marked `// inferred:`, and the
/// `+0x2CC`/`+0x2F0` slot roles are inferred from their position.
pub unsafe fn da_en_ice_bros_execute_state_jump_attack(actor: usize) {
    let speed = DBaseActor::at(actor).speed();
    let bro = DaEnIceBros::at(actor);
    call1(
        vmethod(bro.model_addr() as usize, 0, 0x1C),
        bro.model_addr(),
    );

    let phase = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if phase == 1 {
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        call1(D_EN_POS_MOVE, actor as u32);

        let frame = call1_ret_f32(BANM_GET_FRAME, bro.anim_addr());
        if ro_f32(F_12) <= frame {
            call2_f64(
                BANM_SET_RATE,
                ro_f32(F_0) as f64,
                bro.anim_addr(),
            );
        }

        if speed.y() <= ro_f32(F_1) {
            // observed 0x80A7D808: the call does not reload `f1`, so it still
            // holds the `1.0` loaded at 0x80A7D7F4 (`lfs f1,0x44(r31)` =
            // 0x80B2E1C4); only the reset below uses 0x80B2E198.
            call2_f64(
                BANM_SET_RATE,
                ro_f32(F_1) as f64,
                bro.anim_addr(),
            );
            speed.set_y(ro_f32(F_0));
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2 as u32);
        }
    } else if phase == 2 {
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        if speed.y() < ro_f32(F_0) {
            speed.set_y(ro_f32(F_0));
        }
        call1(D_EN_POS_MOVE, actor as u32);

        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let length = call1_ret_f32(
            platform::read_u32(class_vtable + 0x2CC) as usize,
            actor as u32,
        );
        let frame = call1_ret_f32(BANM_GET_FRAME, bro.anim_addr());
        if frame == length {
            call1(
                platform::read_u32(class_vtable + 0x2F0) as usize,
                actor as u32,
            );
            crate::game::layouts::DActor::at(actor as usize).set_action_state(3 as u32);
        }
    } else if phase == 3 {
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        call1(D_EN_POS_MOVE, actor as u32);
        if call1(D_BC_CHECK_FOOT_ENM, (actor + 0x1EC) as u32) != 0 {
            speed.set_y(ro_f32(F_0));
            switch_state(actor, W121_DESC_80352CB4);
        }
    }
}


/// Allocates and constructs one Ice Bro actor: its base, heap, model, animation, allocator, spawn
/// matrix, effect and class vtable. Returns the new actor, or 0 if the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a7d330` at `0x80A7D330` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d330_FUN_80a7d330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor plus five holder
/// initialisers.
///
/// # Safety
/// The allocator and all constructors must be callable.
///
/// # Confidence
/// high for the construction flow - every store and argument is explicit;
/// medium for the class label.
pub unsafe fn da_en_ice_bros_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x850) as usize;
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + 0x60, 0x8030_2414);
        call1(D_HEAP_ALLOCATOR_CT, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(MDL_CT, (actor + 0x544) as u32);
        call1(FANM_CT, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, rel(0x80B3_30E0));
        platform::write_u32(actor + 0x5BC, 0);
        platform::write_u32(actor + 0x5C0, 0x8032_95D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(M_ALLOCATOR_CT, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, 0x8032_9548);
        platform::write_u32(actor + 0x5E8, 0);
        platform::write_u16(actor + 0x704, 0);
        platform::write_u16(actor + 0x706, 0);
        platform::write_u32(actor + 0x718, 0);
        platform::write_u32(actor + 0x71C, 0x8030_2738);
        platform::write_u32(actor + 0x720, actor as u32);
        call1(EFFECT_CT, (actor + 0x724) as u32);
        platform::write_u32(actor + 0x724, 0x8032_9958);
        platform::write_u32(actor + 0x838, 0);
        platform::write_u32(actor + 0x83C, 0);
        platform::write_u8(actor + 0x840, 0);
        platform::write_u8(actor + 0x841, 0);
        platform::write_u32(actor + 0x844, 0);
        platform::write_u32(actor + 0x848, 0);
        platform::write_u32(actor + 0x60, rel(0x80B4_CD64));
        platform::write_u32(actor + 0x84C, 3);
    }
    actor
}

/// Spawns effect actor type 0x76 at the position of the actor's spawn matrix, with the actor's side
/// and flag as its argument. When the spawn succeeds, it copies the actor's first word into the new
/// effect.
///
/// # Original
/// - Ghidra: `FUN_80a7d5a0` at `0x80A7D5A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7d5a0_FUN_80a7d5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `record` - actor record with the matrix at `+0x5EC`, the flag at
///   `+0x38F` and the side at `+0x348`.
///
/// # Side effects
/// Spawns one effect and may write the effect's `+0x3DC`.
///
/// # Safety
/// The matrix and the effect manager must be valid.
///
/// # Confidence
/// high - the matrix extraction, packed argument and guarded store are
/// explicit.
pub unsafe fn fn_80a7d5a0(record: usize) {
    let bro = DaEnIceBros::at(record);
    // observed: a global keeps this local's address; it is the original's `r1 + 8`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        bro.spawn_mtx_addr(),
        position.as_mut_ptr() as u32,
    );
    let effect_arg = ((platform::read_u8(record + 0x38F) as u32) & 3)
        | ((platform::read_u8(record + 0x348) as u32) << 4);
    let effect = call5(
        D_ACTOR_CONSTRUCT,
        0x76,
        effect_arg,
        position.as_ptr() as u32,
        0,
        0,
    ) as usize;
    if effect != 0 {
        SpawnedFx::at(effect).set_spawner_first_word(platform::read_u32(record));
    }
}

/// Destroys a state object, and frees it as well when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80a7db70` at `0x80A7DB70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7db70_FUN_80a7db70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state record passed through to the engine.
/// * `mode` - positive values run the second engine callback.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record.
///
/// # Confidence
/// high - identical flow to [`s_f_state_virtual_id_da_en_hnswich_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_ice_bros_destruct(state: usize, mode: u32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if (mode as i32) > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Forwards the state's execute call through the state's vtable.
///
/// # Original
/// - Ghidra: `FUN_80a7dc90` at `0x80A7DC90` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a7dc90_FUN_80a7dc90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_finalize_state`].
///
/// # Confidence
/// high - identical flow to [`s_f_state_id_da_en_ibaramushi_execute_state`].
pub unsafe fn s_f_state_id_da_en_ice_bros_execute_state(state: u32, object: u32) {
    // observed: hidden r12 this-adjust pointer, as in s_f_state_id_da_en_guru_execute_state; modelled by interface_call.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Forwards the state's finalize call through the state's vtable.
///
/// # Original
/// - Ghidra: `FUN_80a7dcc0` at `0x80A7DCC0` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a7dcc0_FUN_80a7dcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_himan_bros_finalize_state`].
///
/// # Confidence
/// high - identical flow to [`s_f_state_id_da_en_ibaramushi_execute_state`].
pub unsafe fn s_f_state_id_da_en_ice_bros_finalize_state(state: u32, object: u32) {
    // observed: hidden r12 this-adjust pointer, as in s_f_state_id_da_en_guru_execute_state; modelled by interface_call.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}
