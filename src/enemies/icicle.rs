//! Icicle enemy, class daEnIcicle_c (constructor base dEn_c; own fields start at 0x524).
//! Model obj_turara_rakka; the variant at +0x610 picks one of three clip sets and one of two extent tables.
//! States: ParentWait, ParentChildDel, ParentCreateWait, ParentDelete, AnmWait, DownWait, Vibration, DownMove.
//! register_icicle_states installs all eight state records; ParentDelete has no execute function in this file.
//! AnmWait ramps the scale up to 1.0 and then moves to DownWait; icicle_break_spawn_effects_sound_retire_80a7e780 is the break-and-retire path.
//! Start at da_en_icicle_c_class_init for construction, then the state functions.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B4D170, Tbl80B4D190, Tbl80B4D198};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnIcicle};
use crate::game::layouts::{DBase, DEn, IcicleContact};

/// `dEffActorMng_c::createBigBlockFragEff( mVec3_c&, unsigned long, signed char )`.
const D_EFF_ACTOR_MNG_CREATE_BIG_BLOCK_FRAG_EFF: usize = 0x8009_2830;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_1: usize = W133_DAT_80B2E248;
const F_0_004167: usize = W133_DAT_80B2E284;
const STATE_DOWN_WAIT: u32 = W133_TOKEN_80B732F8;
const F_NEG_8: usize = W133_DAT_80B2E254;
const F_8: usize = W133_DAT_80B2E258;
const F_NEG_1: usize = W133_DAT_80B2E25C;
const STATE_DOWN_MOVE: u32 = W135_TOKEN_80B73378;
const STATE_VIBRATION: u32 = W138_TOKEN_80B73338;
const STATE_PARENT_WAIT: u32 = 0x80B7_31B8;
const STR_DA_EN_ICICLE_C_STATE_ID_PARENT_WAIT: u32 = 0x80B4_D5E0;
const STATE_PARENT_CHILD_DEL: u32 = 0x80B7_31F8;
const STR_DA_EN_ICICLE_C_STATE_ID_PARENT_CHILD_DEL: u32 = 0x80B4_D604;
const STATE_PARENT_CREATE_WAIT: u32 = 0x80B7_3238;
const STR_DA_EN_ICICLE_C_STATE_ID_PARENT_CREATE_WA: u32 = 0x80B4_D62C;
const STATE_PARENT_DEL: u32 = 0x80B7_3278;
const STR_DA_EN_ICICLE_C_STATE_ID_PARENT_DEL: u32 = 0x80B4_D658;
const STATE_ANM_WAIT: u32 = 0x80B7_32B8;
const STR_DA_EN_ICICLE_C_STATE_ID_ANM_WAIT: u32 = 0x80B4_D678;
const STATE_DOWN_WAIT_2: u32 = 0x80B7_32F8;
const STR_DA_EN_ICICLE_C_STATE_ID_DOWN_WAIT: u32 = 0x80B4_D698;
const STATE_VIBRATION_2: u32 = 0x80B7_3338;
const STR_DA_EN_ICICLE_C_STATE_ID_VIBRATION: u32 = 0x80B4_D6B8;
const STATE_DOWN_MOVE_2: u32 = 0x80B7_3378;
const STR_DA_EN_ICICLE_C_STATE_ID_DOWN_MOVE: u32 = 0x80B4_D6D8;
const F_0: usize = DAT_80B2E24C;
const F_12: usize = DAT_80B2E274;
const F_24: usize = DAT_80B2E270;
const F_20: usize = DAT_80B2E27C;
const F_40: usize = DAT_80B2E278;
const F_0_4: usize = DAT_80B2E280;
const F_64: usize = W134_DAT_80B2E1E0;


/// Runs the ParentWait state. If effect_handle is clear it respawns the effect with the current
/// effect_mode; otherwise, once the timer has run out and a player is within range, it switches the
/// actor to ParentChildDel.
///
/// # Original
/// - Ghidra: `FUN_80a7e8e0` at `0x80A7E8E0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e8e0_FUN_80a7e8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the effect slot at `+0x5EC`.
///
/// # Side effects
/// May spawn an effect or switch state.
///
/// # Safety
/// The effect slot and vtable must be valid.
///
/// # Confidence
/// high - the two branches, the timer and the named descriptor are explicit.
pub unsafe fn da_en_icicle_execute_state_parent_wait(actor: usize) {
    let icicle = DaEnIcicle::at(actor);
    let en = DEn::at(actor);
    if icicle.effect_handle() == 0 {
        platform::in_frame(rel(0x80A7_E720u32), || icicle_construct_actor_153_store_first_word_80a7e720(actor, icicle.effect_mode() as i32));
    } else if en.timer_0() == 0
        && call1(rel(FN_80A7E640), actor as u32) != 0
    {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(DESC_80B731F8) as u32,
        );
    }
}

/// Entering ParentChildDel, it looks up effect_handle and, if that effect still exists, sets its
/// own flag word to 1 to mark it finished.
///
/// # Original
/// - Ghidra: `FUN_80a7e960` at `0x80A7E960` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e960_FUN_80a7e960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the effect handle at `+0x5EC`.
///
/// # Side effects
/// Writes one word in the resolved effect object.
///
/// # Safety
/// The effect handle must be live when non-zero.
///
/// # Confidence
/// high - the lookup guard and store are explicit.
pub unsafe fn da_en_icicle_initialize_state_parent_child_del(actor: usize) {
    let icicle = DaEnIcicle::at(actor);
    let effect = call1(F_MANAGER_SEARCH_BASE_BY_ID, icicle.effect_handle()) as usize;
    if effect != 0 {
        platform::write_u32(effect + 0x61C, 1);
    }
}

/// Runs the ParentChildDel state. If effect_handle is set but no longer resolves, it clears the
/// handle and switches the actor to ParentCreateWait.
///
/// # Original
/// - Ghidra: `FUN_80a7e9b0` at `0x80A7E9B0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e9b0_FUN_80a7e9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the effect handle at `+0x5EC`.
///
/// # Side effects
/// May clear `+0x5EC` and switch state.
///
/// # Safety
/// The effect handle and vtable must be valid.
///
/// # Confidence
/// high - the guard, slot clear and named descriptor are explicit.
pub unsafe fn da_en_icicle_execute_state_parent_child_del(actor: usize) {
    let icicle = DaEnIcicle::at(actor);
    let effect = icicle.effect_handle();
    if effect != 0 && call1(F_MANAGER_SEARCH_BASE_BY_ID, effect) == 0 {
        icicle.set_effect_handle(0);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(DESC_80B73238) as u32,
        );
    }
}

/// Runs the ParentCreateWait state. When the timer is zero it sets effect_mode to 1, respawns the
/// effect, sets the timer to 240 and switches the actor to ParentWait.
///
/// # Original
/// - Ghidra: `FUN_80a7ea40` at `0x80A7EA40` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ea40_FUN_80a7ea40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with timer `+0x500`.
///
/// # Side effects
/// Writes the timer and cursor, spawns an effect and switches state.
///
/// # Safety
/// The actor and vtable must be valid.
///
/// # Confidence
/// high - the guard and every store are explicit.
pub unsafe fn da_en_icicle_execute_state_parent_create_wait(actor: usize) {
    let icicle = DaEnIcicle::at(actor);
    let en = DEn::at(actor);
    if en.timer_0() == 0 {
        icicle.set_effect_mode(1);
        platform::in_frame(rel(0x80A7_E720u32), || icicle_construct_actor_153_store_first_word_80a7e720(actor, 1));
        en.set_timer_0(0xF0);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(DESC_80B731B8) as u32,
        );
    }
}

/// Runs the AnmWait state. It raises the uniform scale by a fixed step each frame and clamps it at
/// 1.0, switching to DownWait when it reaches the cap. It then sets the three collision extents
/// from the table chosen by variant, scales them by the ramp, writes the fixed extents, and
/// registers the collision area.
///
/// # Original
/// - Ghidra: `FUN_80a7eb60` at `0x80A7EB60` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7eb60_FUN_80a7eb60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the scaled actor; `+0xDC` is the ramp, `+0x610` selects the large
///   or small extent table, `+0x148` the collision area.
///
/// # Side effects
/// Advances the ramp by `1/240` (clamping at `1.0` and dispatching the `+0xD4`
/// class slot with `0x80B732F8`), writes it to `+0xDC/+0xE0/+0xE4`, calls the
/// contact test, writes the three table-scaled extents plus `+0x188/+0x18C`,
/// the literal `-1.0`/`1.0` pair and then registers the collision area.
///
/// # Safety
/// The actor's class vtable and collision area must be live.
///
/// # Confidence
/// high - the ramp arithmetic, the clamp idiom, the two tables, the store order
/// and all three calls are literal; only the meaning of the extent quad is
/// inferred.
pub unsafe fn da_en_icicle_execute_state_anm_wait(this: usize) {
    let icicle = DaEnIcicle::at(this);
    let ceiling = ro_f32(F_1);
    let mut ramp = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + ro_f32(F_0_004167);

    // observed: `fcmpo` + `cror 2,1,2` + `bne` is the NaN-safe `>= 1.0` test.
    if ramp >= ceiling {
        w130_state_call(this, rel(STATE_DOWN_WAIT));
        ramp = ceiling;
    }
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(ramp);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(ramp);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(ramp);

    call1(rel(W133_FN_80A7E630), this as u32);

    let table = if (icicle.variant() as u32) == 0 {
        rel(W133_TABLE_80B2E200)
    } else {
        rel(W133_TABLE_80B2E224)
    };
    let low = read_f32(table + 4);
    let mid = read_f32(table + 8);
    let high = read_f32(table + 12);

    // observed: the three extents are stored out of the order they are read.
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(mid * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(high * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(low * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_40(ro_f32(F_NEG_8) * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_44(ro_f32(F_8) * ramp);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_48(ro_f32(F_NEG_1));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_4c(ceiling);

    call1(D_CC_ENTRY, (this + 0x148) as u32);
}

/// Runs the Vibration state. It calls a virtual method on the model object, then switches to
/// DownMove when the animation reports stopped. It holds sound 0x2D9 at the actor's position and
/// then calls the tail helper forward_to_800944c0_80a7e630.
///
/// # Original
/// - Ghidra: `FUN_80a7ed20` at `0x80A7ED20` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ed20_FUN_80a7ed20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x548` is a sub-object holding its vtable at offset 0,
///   `+0x588` the animation state and `+0x60` the class vtable.
///
/// # Side effects
/// Calls sub-object slot `+0x1C`, may dispatch class slot `+0xD4`, spawns effect
/// `0x2D9` with the actor's own `+0` word as owner and calls the
/// `0x80A7E630` thunk.
///
/// # Safety
/// The sub-object, the class vtable and the effect system must be live.
///
/// # Confidence
/// high - the two dispatches, the `0x2D9` id, the owner word and the `+0xAC`
/// position copy are literal.
pub unsafe fn da_en_icicle_execute_state_vibration(this: usize) {
    let icicle = DaEnIcicle::at(this);
    let sub_object = icicle.model() as usize;
    let _ = call1(
        platform::read_u32(sub_object + 0x1C) as usize,
        (this + 0x548) as u32,
    );

    if call1(FANM_IS_STOP, icicle.anim_addr()) != 0 {
        let _ = w134_class_slot2(this, 0xD4, rel(STATE_DOWN_MOVE));
    }

    // observed: `+0` is the actor's own id/handle, not an address of `this`.
    let owner = platform::read_u32(this);
    let mut pos = GuestLocal::new([0u32; 3]);
    let _ = call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        pos.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    let _ = call5(
        SND_OBJCT_CMN_MAP_HOLD_SOUND,
        platform::read_u32(W135_PTR_80429D60),
        0x2D9,
        owner,
        pos.as_ptr() as u32,
        0,
    );
    // observed: 0x80A7E630 is an 8-byte thunk, `addi r3,r3,0x5FC` plus a tail
    // branch to 0x800944C0.
    let _ = call1(rel(W135_FN_80A7E630), this as u32);
}

/// Runs the DownMove state. It calls a virtual method on the model object, then calculate_speed_y
/// and the position move helper, then icicle_break_spawn_effects_sound_retire_80a7e780 when the foot-contact check passes. Finally it
/// calls DoStuffAndMarkDead with 1.0 and the tail helper forward_to_800944c0_80a7e630.
///
/// # Original
/// - Ghidra: `FUN_80a7ee20` at `0x80A7EE20` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ee20_FUN_80a7ee20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x548` is a sub-object holding its vtable at offset 0,
///   `+0x1EC` the shared body object, `+0xAC` the position latch.
///
/// # Side effects
/// Calls sub-object slot `+0x1C`, then `0x8006CDE0`, `0x800955F0`, the
/// conditional `icicle_break_spawn_effects_sound_retire_80a7e780`, `0x80097170(1.0, this, this+0xAC)` and the
/// `0x80A7E630` thunk, in that order.
///
/// # Safety
/// The sub-object and the class vtable must be live.
///
/// # Confidence
/// high - the dispatch loads the sub-object vtable before computing the
/// receiver, and the six-call order is straight-line.
pub unsafe fn da_en_icicle_execute_state_down_move(this: usize) {
    let icicle = DaEnIcicle::at(this);
    let sub_object = icicle.model() as usize;
    let _ = call1(
        platform::read_u32(sub_object + 0x1C) as usize,
        (this + 0x548) as u32,
    );

    let _ = call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    let _ = call1(D_EN_POS_MOVE, this as u32);
    if call1(D_BC_CHECK_FOOT_ENM, (this + 0x1EC) as u32) != 0 {
        platform::in_frame(rel(0x80A7_E780u32), || icicle_break_spawn_effects_sound_retire_80a7e780(this));
    }
    let _ = call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        ro_f32(F_1) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
    let _ = call1(rel(W136_FN_80A7E630), this as u32);
}

/// Runs the DownWait state. When vibration_flag is set it switches the actor to Vibration, then
/// calls the tail helper forward_to_800944c0_80a7e630.
///
/// # Original
/// - Ghidra: `FUN_80a7eca0` at `0x80A7ECA0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7eca0_FUN_80a7eca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Icicle actor; `+0x61C` is the guard word and `+0x60` the
///   class vtable.
///
/// # Side effects
/// When `+0x61C != 0` the class slot `+0xD4` is called with `r4 = 0x80B73338`
/// (the `Vibration` descriptor). Then the 8-byte thunk `0x80A7E630`
/// (`addi r3,r3,0x5FC`, tail branch to `0x800944C0`) runs with `r3 = this`.
///
/// # Safety
/// The actor and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - the `lwz`/`cmpwi`/`beq`, the `+0xD4` slot load, the `mtctr`/`bctrl`
/// and the `mr r3,r31` + `bl` are literal; the `+0xD4` shape is exactly
/// [`w134_class_slot2`].
pub unsafe fn da_en_icicle_execute_state_down_wait(this: usize) {
    let icicle = DaEnIcicle::at(this);
    if icicle.vibration_flag() != 0 {
        w134_class_slot2(this, 0xD4, rel(STATE_VIBRATION));
    }
    // observed: the thunk at 0x80A7E630 is `addi r3,r3,0x5FC` + `b 0x800944C0`;
    // r3 is r31 (the incoming `this`), not the virtual call's result.
    call1(rel(W135_FN_80A7E630), this as u32);
}


/// Registers the eight daEnIcicle_c states (ParentWait, ParentChildDel, ParentCreateWait,
/// ParentDelete, AnmWait, DownWait, Vibration, DownMove) with their own state records, descriptors,
/// names, the shared vtable, parameter blocks and the shared callback.
///
/// # Original
/// - Ghidra: `FUN_80a7ef40` at `0x80A7EF40` (1,576 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7ef40_FUN_80a7ef40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates eight `fState` records and link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - eight distinct `daEnIcicle_c::StateID_*` strings.
pub unsafe fn register_icicle_states() {
    register_state(
        rel(0x80B7_31A8),
        rel(STATE_PARENT_WAIT as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_PARENT_WAIT as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D4C0),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_31E8),
        rel(STATE_PARENT_CHILD_DEL as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_PARENT_CHILD_DEL as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D4E4),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_3228),
        rel(STATE_PARENT_CREATE_WAIT as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_PARENT_CREATE_WA as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D508),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_3268),
        rel(STATE_PARENT_DEL as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_PARENT_DEL as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D52C),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_32A8),
        rel(STATE_ANM_WAIT as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_ANM_WAIT as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D550),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_32E8),
        rel(STATE_DOWN_WAIT_2 as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_DOWN_WAIT as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D574),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_3328),
        rel(STATE_VIBRATION_2 as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_VIBRATION as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D598),
        rel(0x80A7_F570),
        None,
    );
    register_state(
        rel(0x80B7_3368),
        rel(STATE_DOWN_MOVE_2 as usize),
        rel(STR_DA_EN_ICICLE_C_STATE_ID_DOWN_MOVE as usize),
        rel(0x80B4_D6F8),
        rel(0x80B4_D5BC),
        rel(0x80A7_F570),
        None,
    );
}

// ---------------------------------------------------------------------------
// 12b. `daEnIcicle_c` helpers and the `kuribo_iga` model binder.
// ---------------------------------------------------------------------------

/// Shared state callback: for a non-null state it calls the first engine hook, and calls the second
/// hook only when mode is positive. It returns the state unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a7f570` at `0x80A7F570` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f570_FUN_80a7f570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object (may be null).
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine callbacks; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the guard, the two calls and the `> 0` test are explicit.
pub unsafe fn s_f_state_virtual_id_da_en_icicle_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Spawns effect 0x153 for the actor. The packed mode argument combines mode, the actor's flags and
/// a fixed bit, and the actor's position and flag byte are passed too; on success the effect's
/// first word is stored as effect_handle.
///
/// # Original
/// - Ghidra: `FUN_80a7e720` at `0x80A7E720` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e720_FUN_80a7e720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the flags at `+4`, position `+0xAC` and handle slot
///   at `+0x5EC`.
/// * `mode` - high byte of the packed effect argument.
///
/// # Side effects
/// Spawns one effect and may write `+0x5EC`.
///
/// # Safety
/// The effect manager and the actor must be valid.
///
/// # Confidence
/// high - the packed argument and guarded store are explicit.
pub unsafe fn icicle_construct_actor_153_store_first_word_80a7e720(actor: usize, mode: i32) {
    let icicle = DaEnIcicle::at(actor);
    let flags = platform::read_u32(actor + 4);
    let packed = ((mode as u32) << 24) | 0x1000_0000 | flags;
    let effect = call6(
        D_ACTOR_CONSTRUCT_80064680,
        0x153,
        actor as u32,
        packed,
        DBaseActor::at(actor).pos().addr,
        0,
        DActor::at(actor).layer() as u32,
    ) as usize;
    if effect != 0 {
        icicle.set_effect_handle(platform::read_u32(effect));
    }
}

/// Allocates and constructs one daEnIcicle_c actor. It runs the dEn_c base constructor, installs
/// the class vtable, then builds the heap, model, anim, texture-SRT holders and the allocator, and
/// returns the new actor, or 0 if allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a7dcf0` at `0x80A7DCF0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7dcf0_FUN_80a7dcf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - the size, vtables, offsets and sub-object setup are explicit; the
/// class label comes from the `daEnIcicle_c` state table at `0x80A7EF40`.
pub unsafe fn da_en_icicle_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x628) as usize;
    let icicle = DaEnIcicle::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(DAT_80B4D228) as u32);
        call1(D_HEAP_ALLOCATOR_CT, icicle.heap_addr());
        icicle.set_res_file(0);
        call1(MDL_CT, (actor + 0x548) as u32);
        call1(FANM_CT, icicle.anim_addr());
        platform::write_u32(icicle.anim_addr() as usize, rel(DAT_80B330E0) as u32);
        platform::write_u32(icicle.srt_addr() as usize, ANM_BASE_VTABLE as u32);
        icicle.set_unk_5c4(0);
        icicle.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, icicle.allocator_addr());
        platform::write_u32(icicle.srt_addr() as usize, DAT_80329578 as u32);
        icicle.set_unk_5e8(0);
    }
    actor
}

/// Contact callback. If the contact record names another actor, it queries that actor through its
/// virtual interface and, when the query returns zero, calls its second virtual method with this
/// actor as the argument.
///
/// # Original
/// - Ghidra: `FUN_80a7e190` at `0x80A7E190` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e190_FUN_80a7e190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the Icicle receiving the contact.
/// * `contact` - contact record; `+4` is the other actor.
///
/// # Side effects
/// May run two virtual methods on the other actor.
///
/// # Safety
/// `contact + 4` must point at a live actor when non-zero.
///
/// # Confidence
/// high - the null guard, both vtable slots and the argument order are
/// explicit.
pub unsafe fn icicle_call_vslot_3f4_on_contact_if_vslot_3f0_zero_80a7e190(actor: usize, contact: usize) {
    let other = IcicleContact::at(contact).other_actor() as usize;
    if other != 0 {
        let vtable = DBase::at(other).unk_60() as usize;
        if call1(platform::read_u32(vtable + 0x3F0) as usize, other as u32) == 0 {
            // the listing re-reads the vtable word (0x80A7E1D0).
            call3(
                vmethod(other, 0x60, 0x3F4),
                other as u32,
                actor as u32,
                0,
            );
        }
    }
}

/// Loads the obj_turara_rakka model, then binds its body, animation and damage clips, choosing each
/// clip set by variant. It sets up the playback for each holder and finishes the heap setup.
///
/// # Original
/// - Ghidra: `FUN_80a7e3b0` at `0x80A7E3B0` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e3b0_FUN_80a7e3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor with the variant at `+0x610`.
///
/// # Side effects
/// Allocates/loads one model and rebinds three animation sets.
///
/// # Safety
/// The model/animation holders and the global at `0x8042A038` must be valid,
/// and the variant must index the three clip tables.
///
/// # Confidence
/// high - the model name, path, variant indexing and every bind call are
/// explicit.
pub unsafe fn icicle_build_model_and_clips_80a7e3b0(actor: usize) {
    let icicle = DaEnIcicle::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        icicle.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_OBJ_TURARA_RAKKA_80B4D1BC) as u32,
        rel(STR_G3D_TURARA_RAKKA_80B4D1A0) as u32,
    ) as usize;
    icicle.set_res_file(model as u32);

    let variant = icicle.variant() as usize;
    let body_clip = call2(
        RES_FILE_GET_RES_MDL,
        (actor + 0x544) as u32,
        Tbl80B4D170::at(rel(PTR_TURARA_RAKKA_BODY_80B4D170)).arr_0(variant),
    ) as usize;
    let mut body_slot = GuestLocal::new([body_clip as u32]);
    call6(
        MDL_CREATE,
        (actor + 0x548) as u32,
        body_slot.as_mut_ptr() as u32,
        icicle.heap_addr(),
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + 0x548) as u32);

    let anim_clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x544) as u32,
        Tbl80B4D190::at(rel(PTR_TURARA_RAKKA_ANIM_80B4D190)).arr_0(variant),
    ) as usize;
    let mut first_slot = GuestLocal::new([body_clip as u32]);
    let mut second_slot = GuestLocal::new([anim_clip as u32]);
    call5(
        ANM_CHR_CREATE,
        icicle.anim_addr(),
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        icicle.heap_addr(),
        0,
    );
    let mut anim_slot = GuestLocal::new([anim_clip as u32]);
    call4(
        ANM_CHR_SET_ANM,
        icicle.anim_addr(),
        (actor + 0x548) as u32,
        anim_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        (actor + 0x548) as u32,
        icicle.anim_addr(),
    );

    let damage_clip = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        (actor + 0x544) as u32,
        Tbl80B4D198::at(rel(PTR_TURARA_RAKKA_DAMAGE_80B4D198)).arr_0(variant),
    ) as usize;
    let mut first_slot = GuestLocal::new([body_clip as u32]);
    let mut second_slot = GuestLocal::new([damage_clip as u32]);
    call6(
        ANM_TEX_SRT_CREATE,
        icicle.srt_addr(),
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        icicle.heap_addr(),
        0,
        1,
    );
    let mut damage_slot = GuestLocal::new([damage_clip as u32]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        icicle.srt_addr(),
        (actor + 0x548) as u32,
        damage_slot.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        (actor + 0x548) as u32,
        icicle.srt_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_FRAME,
        ro_f32(F_0) as f64,
        icicle.srt_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, icicle.heap_addr());
}

/// Breaks the actor: it spawns the Wm_ob_cmnboxgrain effect (scale 0.4) and the Wm_ob_cmnicekira
/// effect at the upper point, spawns a block fragment effect at the lower point, plays sound 0x2DA
/// at the upper point, clears the vertical speed and retires the actor. Variant selects the two
/// offsets of the points.
///
/// # Original
/// - Ghidra: `FUN_80a7e780` at `0x80A7E780` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e780_FUN_80a7e780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Icicle actor; variant word at `+0x610` selects the offsets.
///
/// # Side effects
/// Spawns three effects, one sound, writes `+0xEC`, and retires the actor.
///
/// # Safety
/// The effect/sound managers and the actor must be valid.
///
/// # Confidence
/// high - both position structures, the variant branch and every call are
/// explicit; the constants are read from the REL image.
pub unsafe fn icicle_break_spawn_effects_sound_retire_80a7e780(actor: usize) {
    let icicle = DaEnIcicle::at(actor);
    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    let z = DBaseActor::at(actor).pos().z();
    let (upper_offset, centre_offset) = if (icicle.variant() as u32) == 0 {
        (
            ro_f32(F_12),
            ro_f32(F_24),
        )
    } else {
        (
            ro_f32(F_20),
            ro_f32(F_40),
        )
    };
    let mut upper_point = GuestLocal::new([x, y - upper_offset, z]);
    let mut lower_point = GuestLocal::new([x, y - centre_offset, z]);
    let mut scale = GuestLocal::new([
        ro_f32(F_0_4),
        ro_f32(F_0_4),
        ro_f32(F_0_4),
    ]);

    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_OB_CMNBOXGRAIN_80B4D200) as u32,
        0,
        upper_point.as_mut_ptr() as u32,
        0,
        scale.as_mut_ptr() as u32,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_OB_CMNICEKIRA_80B4D214) as u32,
        0,
        upper_point.as_mut_ptr() as u32,
        0,
        0,
    );
    call4(
        D_EFF_ACTOR_MNG_CREATE_BIG_BLOCK_FRAG_EFF,
        platform::read_u32(DAT_80429EE8),
        lower_point.as_mut_ptr() as u32,
        3,
        0xFFFF_FFFF,
    );

    let mut sound_point = GuestLocal::new([0u32; 4]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        sound_point.as_mut_ptr() as u32,
        upper_point.as_ptr() as u32,
    );
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(MAP_SOUND),
        0x2DA,
        sound_point.as_ptr() as u32,
        0,
    );

    DBaseActor::at(actor).speed().set_y(f32::from_bits(ro_u32(F_0)));
    call1(F_BASE_DELETE_REQUEST, actor as u32);
}

/// Returns 1 if an enabled player slot holds a player whose x position is within 64 units of the
/// actor's x position, otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80a7e640` at `0x80A7E640` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e640_FUN_80a7e640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; only `+0xAC` (`x`) is read.
///
/// # Returns
/// `1` for the first present player within the band, otherwise `0`.
///
/// # Side effects
/// None beyond the four `0x8005F900` lookups.
///
/// # Safety
/// The player table must be initialised.
///
/// # Confidence
/// high - the mask byte, the `1,2,4,8` ladder, the single `x` comparison and
/// the `64.0` bound are literal; the `+0xB0`/`+0xB4` copies are dead stack
/// words and are not reproduced.
pub unsafe fn icicle_is_player_within_x_64_80a7e640(this: usize) -> u32 {
    let mask = platform::read_u8(W134_MASK_80429CA8) as u32;
    let limit = ro_f32(F_64);
    let mut bit: u32 = 1;
    let mut i: u32 = 0;
    loop {
        // observed: the mask byte is only bit-tested, so its shipped value is
        // not needed for a byte-exact port.
        if (mask & bit) != 0 {
            let player = call1(DA_PY_MNG_GET_PLAYER, i) as usize;
            if player != 0 {
                let dx = DBaseActor::at(player).pos().x() - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
                // observed: `fcmpo` + `cror` + `bne` is "greater than", so an
                // unordered difference continues the scan.
                if dx.abs() <= limit {
                    return 1;
                }
            }
        }
        i += 1;
        bit = (bit << 1) & 0xFE;
        if i > 3 {
            return 0;
        }
    }
}

/// Forwards the actor's trailing sub-object to the shared helper 0x800944C0.
///
/// # Original
/// - Ghidra: `FUN_80a7e630` at `0x80A7E630` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7e630_FUN_80a7e630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5FC` is forwarded as the callee's `r3`.
///
/// # Side effects
/// Calls `0x800944C0(this + 0x5FC)`.
///
/// # Safety
/// The actor and its `+0x5FC` sub-object must be live.
///
/// # Confidence
/// medium - word-identical to [`forward_to_800944c0_80a12110`] except for the `0x5FC` offset and
/// the same import addend; the callee's role is not established.
pub unsafe fn forward_to_800944c0_80a7e630(this: usize) {
    let icicle = DaEnIcicle::at(this);
    let _ = call1(W140_FN_800944C0, icicle.unk_5fc_addr());
}

// --- 131b.15 `0x80A7F690` 48-byte state-destructor forwarder ----------------

/// Forwards a state's execute hook through the shared interface call stub.
///
/// # Original
/// - Ghidra: `FUN_80a7f690` at `0x80A7F690` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f690_FUN_80a7f690.c`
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
pub unsafe fn s_f_state_id_da_en_icicle_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 131b.16 `0x80A7F6C0` 48-byte state-destructor forwarder ----------------

/// Forwards a state's finalize hook through the shared interface call stub.
///
/// # Original
/// - Ghidra: `FUN_80a7f6c0` at `0x80A7F6C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7f6c0_FUN_80a7f6c0.c`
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
pub unsafe fn s_f_state_id_da_en_icicle_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// State `DownMove`, entry: clears the speeds, loads the gravity `+0xF8` and
/// `+0x114`, and starts animation 1.
///
/// # Original
/// - Address: `0x80A7EDD0` (`d_enemiesNP`), 60 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_icicle_initialize_state_down_move(this: usize) {
    let zero = crate::platform::read_f32(crate::platform::rel(0x80B2_E24C));
    let gravity = crate::platform::read_f32(crate::platform::rel(0x80B2_E288));
    let limit = crate::platform::read_f32(crate::platform::rel(0x80B2_E28C));
    crate::platform::write_f32(this + 0x608, zero);
    crate::platform::write_f32(this + 0xE8, zero);
    crate::platform::write_f32(this + 0xEC, zero);
    crate::platform::write_f32(this + 0xF0, zero);
    crate::platform::write_f32(this + 0xF4, zero);
    crate::platform::write_f32(this + 0xF8, gravity);
    crate::platform::write_f32(this + 0xFC, zero);
    crate::platform::write_f32(this + 0x114, limit);
    set_icicle_animation_80a7e570(this, 1);
}

/// Starts animation `mode`: looks the name up in the resource at `+0x544` (the
/// table depends on whether `+0x610` is zero), binds it to the model at `+0x588`
/// and stores `mode` in `+0x620`.
///
/// # Original
/// - Address: `0x80A7E570` (`d_enemiesNP`), 192 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// medium - calls, tables and offsets are literal; the animation roles are inferred. Not proven by a run.
pub unsafe fn set_icicle_animation_80a7e570(this: usize, mode: u32) {
    let index = mode as usize * 4;
    let names: usize = if crate::platform::read_u32(this + 0x610) == 0 {
        crate::platform::rel(0x80B4_D1E0)
    } else {
        crate::platform::rel(0x80B4_D1F8)
    };
    let name = crate::platform::read_u32(names + index);
    let mut resource = crate::platform::GuestLocal::new(crate::platform::call2(0x8023_A0B0, (this + 0x544) as u32, name));
    let setting = crate::platform::read_u32(crate::platform::rel(0x80B2_E268usize) + index);
    crate::platform::call4(0x8016_51F0, (this + 0x588) as u32, (this + 0x548) as u32, resource.as_mut_ptr() as u32, setting);
    let rate = crate::platform::read_f32(crate::platform::rel(0x80B2_E248));
    crate::game::bases::call_f32_u32x2(0x8016_9F80, rate, (this + 0x548) as u32, (this + 0x588) as u32);
    let rate = crate::platform::read_f32(crate::platform::rel(0x80B2_E248));
    crate::game::bases::call_f32_u32x2(0x8016_80E0, rate, (this + 0x588) as u32, 0);
    crate::platform::write_u32(this + 0x620, mode);
}
