//! daEnKanibo_c: the Huckit Crab enemy (unit huckit_crab; "kanibo" is its model name). Its file holds 23 functions.
//! States: Wait, RockUp, Jump, BackMove, DieFumi and DieFall, registered by register_kanibo_states.
//! Two body models share the actor: kanibo (holder at the body slot) and kanibo_rock (rock slot), driven by one anim holder.
//! Wait (da_en_kanibo_execute_state_wait) runs the contact band and countdown; RockUp (da_en_kanibo_execute_state_rock_up) watches the anim frame; Jump (da_en_kanibo_execute_state_jump) and BackMove (da_en_kanibo_initialize_state_back_move) handle the hop.
//! Jump step (da_en_kanibo_execute_state_back_move) clamps X and returns to Wait on ground contact. Start at da_en_kanibo_execute_state_wait for the state loop and huckit_crab_rebuild_body_matrix_and_commit_80a9c0d0 for the matrix build.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B2F164, Tbl80B52020, Tbl80B52068};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DEn, DaEnKanibo};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_80: usize = 0x80B2_F0DC;
const STATE_ROCK_UP: u32 = 0x80B7_4508;
const F_17: usize = 0x80B2_F17C;
const F_43: usize = 0x80B2_F180;
const STATE_JUMP: u32 = 0x80B7_4548;
const F_16: usize = 0x80B2_F178;
const STATE_BACK_MOVE: u32 = 0x80B7_4588;
const F_24: usize = 0x80B2_F190;
const F_1_3: usize = 0x80B2_F0C8;
const F_0_03125: usize = 0x80B2_F0CC;
const F_0: usize = 0x80B2_F12C;
const F_NEG_0_2: usize = 0x80B2_F0D4;
const F_NEG_4: usize = 0x80B2_F138;
const STATE_WAIT: u32 = 0x80B7_44C8;
const F_1: usize = 0x80B2_F134;
const STR_DA_EN_KANIBO_C_STATE_ID_WAIT: u32 = 0x80B5_23F0;
const STR_DA_EN_KANIBO_C_STATE_ID_ROCK_UP: u32 = 0x80B5_240C;
const STR_DA_EN_KANIBO_C_STATE_ID_JUMP: u32 = 0x80B5_242C;
const STR_DA_EN_KANIBO_C_STATE_ID_BACK_MOVE: u32 = 0x80B5_2448;
const STR_DA_EN_KANIBO_C_STATE_ID_DIE_FUMI: u32 = 0x80B5_2468;
const STR_DA_EN_KANIBO_C_STATE_ID_DIE_FALL: u32 = 0x80B5_2488;
const F_8: usize = 0x80B2_F130;
const F_4: usize = 0x80B2_F148;
const F_12: usize = 0x80B2_F14C;
const STR_KANIBO: u32 = 0x80B5_1FC8;
const STR_G3D_KANIBO_BRRES: u32 = 0x80B5_1FB4;
const STR_KANIBO_ROCK: u32 = 0x80B5_1FD0;
const STR_WAIT_L: u32 = 0x80B5_1FDC;
const STR_WAIT_R: u32 = 0x80B5_1FE4;
const F_2: usize = 0x80B2_F154;
const F_100: usize = 0x80B2_F150;
const F_216: usize = 0x80B2_F158;
const F_34: usize = 0x80B2_F15C;
const F_96: usize = 0x80B2_F160;


/// Runs the Wait step: updates the body and base, rebinds clip 0 when clip_index is 2 and the
/// animation has stopped, then checks the contact band. Contact counts down contact_timer; when it
/// reaches zero the timer reloads to 80 and the crab switches to RockUp.
///
/// # Original
/// - Ghidra: `FUN_80a9c860` at `0x80A9C860` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c860_FUN_80a9c860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Calls the holder virtual `+0x1C`, updates `+0x654`, writes `+0xE8`, and may
/// issue a state switch and a clip change.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the contact branch, the timer and both state calls are explicit.
pub unsafe fn da_en_kanibo_execute_state_wait(actor: usize) {
    let kanibo = DaEnKanibo::at(actor);
    call1(
        vmethod(kanibo.body_mdl_addr() as usize, 0, 0x1C),
        kanibo.body_mdl_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(D_EN_EN_BG_CHECK, actor as u32);

    if kanibo.clip_index() == 2
        && call1(FANM_IS_STOP, kanibo.anm_addr()) != 0
    {
        call3_f64(rel(0x80A9_C690), 1.0, actor as u32, 0);
    }

    if platform::in_frame(rel(0x80A9_C520u32), || huckit_crab_is_near_player_in_dx_dy_range_by_facing_80a9c520(actor, 0)) == 0 {
        kanibo.set_contact_timer(0);
    } else {
        let timer = kanibo.contact_timer();
        if timer != 0 {
            kanibo.set_contact_timer(timer - 1);
        }
        if kanibo.contact_timer() == 0 {
            kanibo.set_contact_timer(ro_f32(F_80) as u32);
            call2(
                vmethod(actor, 0x60, 0xD4),
                actor as u32,
                rel(STATE_ROCK_UP),
            );
            call3_f64(rel(0x80A9_C690), 1.0, actor as u32, 1);
        }
    }
}

/// Runs the RockUp step: updates the body and base, sets anim_phase to 1 once the animation frame
/// reaches 17.0, and at 43.0 in phase 1 sets effect_pending and switches to Jump.
///
/// # Original
/// - Ghidra: `FUN_80a9c9a0` at `0x80A9C9A0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c9a0_FUN_80a9c9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes `+0x638`/`+0x634` and may switch state.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - both thresholds and both flag stores are explicit.
pub unsafe fn da_en_kanibo_execute_state_rock_up(actor: usize) {
    let kanibo = DaEnKanibo::at(actor);
    call1(
        vmethod(kanibo.body_mdl_addr() as usize, 0, 0x1C),
        kanibo.body_mdl_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(D_EN_EN_BG_CHECK, actor as u32);

    if kanibo.anim_phase() == 0
        && call1_ret_f32(BANM_GET_FRAME, kanibo.anm_addr()) as f64
            >= ro_f32(F_17) as f64
    {
        kanibo.set_anim_phase(1);
    }

    if kanibo.anim_phase() == 1
        && call1_ret_f32(BANM_GET_FRAME, kanibo.anm_addr()) as f64
            >= ro_f32(F_43) as f64
    {
        kanibo.set_effect_pending(1);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_JUMP),
        );
    }
}

/// Runs the Jump entry: updates the body, and on the first pass sets jump_started, clears
/// anim_phase, plays the jump sound at the actor position and selects the side speed pair. It
/// switches to BackMove once the crab has risen 16.0 above ref_y.
///
/// # Original
/// - Ghidra: `FUN_80a9cae0` at `0x80A9CAE0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cae0_FUN_80a9cae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Plays a sound, writes `+0x648`/`+0x638`/`+0x600`/`+0x608`, and may switch
/// state.
///
/// # Safety
/// The sound manager and the class vtable must be valid.
///
/// # Confidence
/// high - the one-shot guard, the sound id and the height test are explicit.
pub unsafe fn da_en_kanibo_execute_state_jump(actor: usize) {
    let kanibo = DaEnKanibo::at(actor);
    let body = DBaseActor::at(actor);
    call1(
        vmethod(kanibo.body_mdl_addr() as usize, 0, 0x1C),
        kanibo.body_mdl_addr(),
    );

    if kanibo.jump_started() == 0 {
        kanibo.set_jump_started(1);
        kanibo.set_anim_phase(0);
        let sound_manager = platform::read_u32(0x8042_9D5C);
        let mut position = GuestLocal::new([0u32; 4]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            sound_manager,
            0x217,
            position.as_ptr() as u32,
            0,
        );
        huckit_crab_set_600_608_by_mode_and_facing_80a9c080(actor, 1);
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(D_EN_EN_BG_CHECK, actor as u32);

    if ro_f32(F_16) + kanibo.ref_y() <= body.pos().y() {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_BACK_MOVE),
        );
    }
}

/// Runs the BackMove entry: probes the ground one step ahead at ref_y plus 24.0. A blocked probe
/// gives a 1.3 sideways speed away from the crab, a clear probe stops it, and both cases set
/// gravity and the vertical speed target.
///
/// # Original
/// - Ghidra: `FUN_80a9cbd0` at `0x80A9CBD0` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cbd0_FUN_80a9cbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes five motion fields; calls the probe helpers.
///
/// # Safety
/// The two probe helpers must be callable with the promoted coordinates.
///
/// # Confidence
/// high - both probe outcomes and all five stores are explicit.
pub unsafe fn da_en_kanibo_initialize_state_back_move(actor: usize) {
    let kanibo = DaEnKanibo::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let probe_x = if act.facing() == 0 {
        body.pos().x() - ro_f32(F_16)
    } else {
        body.pos().x() + ro_f32(F_16)
    };
    let clear = platform::in_frame(rel(0x80A9_C7C0u32), || huckit_crab_is_bg_unit_type_or_kind_nonzero_80a9c7c0(
        probe_x as f64,
        (ro_f32(F_24) + kanibo.ref_y()) as f64,
        actor,
    ));

    if clear == 0 {
        if act.facing() == 0 {
            body.speed().set_x(-ro_f32(F_1_3));
        } else {
            body.speed().set_x(ro_f32(F_1_3));
        }
        body.set_accel(ro_f32(F_0_03125));
    } else {
        body.speed().set_x(ro_f32(F_0));
        body.set_accel(ro_f32(F_0));
    }

    kanibo.set_unk_64c(0);
    body.set_gravity(ro_f32(F_NEG_0_2));
    body.speed_target().set_y(ro_f32(F_NEG_4));
    en.set_in_water(false);
}

/// Runs the Jump step: updates the body and base, clamps the X position against clamp_x on the
/// facing side, and switches to Wait when the ground test reports contact. It also rebinds clip 0
/// when the crab has fallen more than 1.0 below ref_y and clip_index is non-zero, then runs the
/// shared death check.
///
/// # Original
/// - Ghidra: `FUN_80a9cce0` at `0x80A9CCE0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cce0_FUN_80a9cce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes `+0xAC`/`+0xE8` and may issue two state/clip calls.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// medium - the contact call prints `0x80A9C690(param_1, 0)` without its
/// floating-point argument; `1.0` is inferred from the two sibling call sites.
pub unsafe fn da_en_kanibo_execute_state_back_move(actor: usize) {
    let kanibo = DaEnKanibo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(
        vmethod(kanibo.body_mdl_addr() as usize, 0, 0x1C),
        kanibo.body_mdl_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    if act.facing() == 0 {
        if body.pos().x() <= kanibo.clamp_x() {
            body.pos().set_x(kanibo.clamp_x());
        }
    } else if kanibo.clamp_x() <= body.pos().x() {
        body.pos().set_x(kanibo.clamp_x());
    }

    if call1(D_EN_EN_BG_CHECK, actor as u32) & 1 != 0 {
        body.speed().set_x(ro_f32(F_0));
        call3_f64(rel(0x80A9_C690), 1.0, actor as u32, 2);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_WAIT),
        );
    }

    if body.pos().y() < kanibo.ref_y() - ro_f32(F_1)
        && kanibo.clip_index() != 0
    {
        // observed: the export prints this call with two arguments; the
        // sibling calls pass the `1.0` blend in `f1`, so it is restored here.
        call3_f64(rel(0x80A9_C690), 1.0, actor as u32, 0);
    }

    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        1.0,
        actor as u32,
        body.pos().addr,
    );
}


/// Registers the six Huckit Crab states (Wait, RockUp, Jump, BackMove, DieFumi, DieFall) with their
/// state nodes, parameter blocks and callbacks.
///
/// # Original
/// - Ghidra: `FUN_80a9d0f0` at `0x80A9D0F0` (1,244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d0f0_FUN_80a9d0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates six `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - six distinct `daEnKanibo_c::StateID_*` strings.
pub unsafe fn register_kanibo_states() {
    register_state(
        rel(0x80B7_44B8),
        rel(STATE_WAIT as usize),
        rel(STR_DA_EN_KANIBO_C_STATE_ID_WAIT as usize),
        rel(0x80B5_24DC),
        rel(0x80B5_2318),
        rel(0x80A9_D5D0),
        None,
    );
    register_state(
        rel(0x80B7_44F8),
        rel(STATE_ROCK_UP as usize),
        rel(STR_DA_EN_KANIBO_C_STATE_ID_ROCK_UP as usize),
        rel(0x80B5_24DC),
        rel(0x80B5_233C),
        rel(0x80A9_D5D0),
        None,
    );
    register_state(
        rel(0x80B7_4538),
        rel(STATE_JUMP as usize),
        rel(STR_DA_EN_KANIBO_C_STATE_ID_JUMP as usize),
        rel(0x80B5_24DC),
        rel(0x80B5_2360),
        rel(0x80A9_D5D0),
        None,
    );
    register_state(
        rel(0x80B7_4578),
        rel(STATE_BACK_MOVE as usize),
        rel(STR_DA_EN_KANIBO_C_STATE_ID_BACK_MOVE as usize),
        rel(0x80B5_24DC),
        rel(0x80B5_2384),
        rel(0x80A9_D5D0),
        None,
    );
    register_state(
        rel(0x80B7_45B8),
        rel(0x80B7_45C4),
        rel(STR_DA_EN_KANIBO_C_STATE_ID_DIE_FUMI as usize),
        rel(0x80B5_24A8),
        rel(0x80B5_23A8),
        rel(0x80A9_D630),
        Some(call0_ret_u32(rel(0x80A9_D6A0))),
    );
    register_state(
        rel(0x80B7_45F8),
        rel(0x80B7_4604),
        rel(STR_DA_EN_KANIBO_C_STATE_ID_DIE_FALL as usize),
        rel(0x80B5_24A8),
        rel(0x80B5_23CC),
        rel(0x80A9_D630),
        Some(call0_ret_u32(rel(0x80A9_D690))),
    );
}

/// State callback: arms the given state node and plays it when the count is positive, then returns
/// the same node.
///
/// # Original
/// - Ghidra: `FUN_80a9d5d0` at `0x80A9D5D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d5d0_FUN_80a9d5d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - state object passed by the registration callback.
/// * `count` - registration count; only `> 0` plays the node.
///
/// # Returns
/// The same `actor`, as the callback convention expects.
///
/// # Side effects
/// Calls the two node helpers.
///
/// # Safety
/// `actor` must be acceptable to both helpers.
///
/// # Confidence
/// high - both calls and the count guard are explicit.
pub unsafe fn s_f_state_id_da_en_kanibo_destruct(actor: usize, count: i32) -> usize {
    if actor != 0 {
        call2(S_STATE_ID_DT, actor as u32, 0);
        if count > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// Death-state version of the state callback, with the same behaviour.
///
/// # Original
/// - Ghidra: `FUN_80a9d630` at `0x80A9D630` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d630_FUN_80a9d630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - state object passed by the registration callback.
/// * `count` - registration count; only `> 0` plays the node.
///
/// # Returns
/// The same `actor`.
///
/// # Side effects
/// Calls `0x8015F800` and, when `count > 0`, `0x802B9280`.
///
/// # Safety
/// `actor` must be acceptable to both helpers.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as [`s_f_state_id_da_en_kanibo_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_kanibo_destruct(actor: usize, count: i32) -> usize {
    if actor != 0 {
        call2(S_STATE_ID_DT, actor as u32, 0);
        if count > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// Returns the fixed state descriptor passed as the extra argument of the DieFall registration.
///
/// # Original
/// - Ghidra: `FUN_80a9d690` at `0x80A9D690` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d690_FUN_80a9d690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address must be a valid descriptor before it is registered.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357bf4_80a9d690() -> usize {
    0x8035_7BF4
}

/// Returns the fixed state descriptor passed as the extra argument of the DieFumi registration.
///
/// # Original
/// - Ghidra: `FUN_80a9d6a0` at `0x80A9D6A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d6a0_FUN_80a9d6a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address must be a valid descriptor before it is registered.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn return_data_80357bb4_80a9d6a0() -> usize {
    0x8035_7BB4
}

/// Walks up to five owner links from a node and returns the node below the first owner whose test
/// passes. If none passes, the walk continues from the fifth owner.
///
/// # Original
/// - Ghidra: `FUN_80a9d790` at `0x80A9D790` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d790_FUN_80a9d790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: chain node whose owner pointer sits at `+0x30`.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and the recursive tail are explicit.
pub unsafe fn huckit_crab_find_chain_node_before_vslot_0c_hit_80a9d790(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let owner = ChainNode::at(current).child() as usize;
        if invoke_slot(owner, 0xC) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
    }
    platform::in_frame(rel(0x80A9_D790u32), || huckit_crab_find_chain_node_before_vslot_0c_hit_80a9d790(current))
}

/// Compares the part of an object's name after the last colon with a given name and returns true on
/// an exact match.
///
/// # Original
/// - Ghidra: `FUN_80a9d870` at `0x80A9D870` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d870_FUN_80a9d870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose vtable `+0x20` returns a `char*` name.
/// - `name`: comparison string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None; only string reads and virtual dispatch.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable valid.
///
/// # Confidence
/// medium - the helper roles are inferred from the `':'` argument and the
/// compare result.
pub unsafe fn s_f_state_id_da_en_kanibo_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let own_name = invoke_slot(object, 0x20) as usize;
    let own_colon = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Forwards a call through the slot record's adjustor, passing the second argument as the receiver.
///
/// # Original
/// - Ghidra: `FUN_80a9d930` at `0x80A9D930` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d930_FUN_80a9d930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: slot record base.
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
pub unsafe fn s_f_state_id_da_en_kanibo_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a call through the state object's adjustor, passing the second argument as the
/// receiver.
///
/// # Original
/// - Ghidra: `FUN_80a9d960` at `0x80A9D960` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d960_FUN_80a9d960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_kanibo_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Runs the shared base frame update for this actor and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a9be80` at `0x80A9BE80` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9be80_FUN_80a9be80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor that `0x80097D30` arms; passed in `r3`.
/// * `other` - the partner actor whose player slot and facing are copied;
///   passed in `r4` by the slot caller and forwarded unchanged.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs `0x80097D30`.
///
/// # Safety
/// Both actors must be live; `0x80097D30` dereferences `other + 0x60` and
/// `other + 0x348`, so `other` cannot be omitted.
///
/// # Confidence
/// high - the wrapper is four instructions with no argument setup, and it is
/// slot 33 (word `0x80B5210C`) of the `0x80B52088` vtable, whose base entry is
/// `0x80097D30`. The base body reads `r4` as the partner actor, and the three
/// sibling slot-33 overrides (`0x80A9E044`, `0x80A48034`, `0x80AE6ED4`) are the
/// same pass-through shape, so the `(this, other)` ABI is fixed by the whole
/// override family.
pub unsafe fn forward_to_arm_player_slot_80a9be80(this: usize, other: usize) -> u32 {
    call2(FN_80097D30, this as u32, other as u32);
    1
}

// ---------------------------------------------------------------------------
// 32.1 `daEnKanibo_c` helpers and state steps
// ---------------------------------------------------------------------------

/// Writes the jump speed pair: a neutral pair when mode is zero, otherwise a pair chosen by facing
/// side.
///
/// # Original
/// - Ghidra: `FUN_80a9c080` at `0x80A9C080` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c080_FUN_80a9c080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `mode` - `0` selects the neutral pair, anything else the side pair.
///
/// # Side effects
/// Writes the two `f32` words at `+0x600` and `+0x608`.
///
/// # Safety
/// `actor` must be writable through `+0x60B`.
///
/// # Confidence
/// high - both arms and the three constant reads are explicit.
pub unsafe fn huckit_crab_set_600_608_by_mode_and_facing_80a9c080(actor: usize, mode: i32) {
    let kanibo = DaEnKanibo::at(actor);
    let act = DActor::at(actor);
    if mode == 0 {
        kanibo.set_unk_600(ro_f32(F_0));
        kanibo.set_unk_608(ro_f32(F_8));
        return;
    }
    if act.facing() == 0 {
        kanibo.set_unk_600(ro_f32(F_4));
    } else {
        kanibo.set_unk_600(ro_f32(F_NEG_4));
    }
    kanibo.set_unk_608(ro_f32(F_12));
}

/// Rebuilds the body matrix from position and rotation, applies the tilt once positive and once
/// negative, and commits it to the body model. It stores the node positions for nodes 4 and 2, and
/// repeats the build on the rock model when anim_phase is 1.
///
/// # Original
/// - Ghidra: `FUN_80a9c0d0` at `0x80A9C0D0` (588 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c0d0_FUN_80a9c0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor with both holders initialised.
///
/// # Side effects
/// Rebuilds the shared matrix at `+0x7C`, writes `+0x610..+0x624`, and updates
/// the holders at `+0x548`/`+0x588`.
///
/// # Safety
/// The holders, the matrix block and the model handles must be valid.
///
/// # Confidence
/// high - every position/rotation read and both matrix paths are explicit.
pub unsafe fn huckit_crab_rebuild_body_matrix_and_commit_80a9c0d0(actor: usize) {
    // Passing f32 through GuestArg preserves the raw lfs NaN payloads.
    let translate = crate::platform::guest_fn!(PSMTX_TRANS, fn(u32, f32, f32, f32));
    let kanibo = DaEnKanibo::at(actor);
    let body = DBaseActor::at(actor);
    let position = GuestLocal::at_frame(0x28, [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let rotation = GuestLocal::at_frame(0x20, [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    translate(body.matrix_addr(), position[0], position[1], position[2]);

    let middle = GuestLocal::at_frame(0x1C, [rotation[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle.as_mut_ptr() as u32,
    );

    let tilt = kanibo.tilt();
    let scratch = GuestLocal::at_frame_unwritten(0x68, [0u32; 12]);
    translate(scratch.as_mut_ptr() as u32, 0.0, tilt, 0.0);
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let first = GuestLocal::at_frame(0x18, [rotation[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first.as_mut_ptr() as u32,
    );

    let scratch = GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    translate(scratch.as_mut_ptr() as u32, 0.0, -kanibo.tilt(), 0.0);
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let third = GuestLocal::at_frame(0x14, [rotation[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, kanibo.body_mdl_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, kanibo.body_mdl_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, kanibo.body_mdl_addr(), 0);
    call1(BMDL_GET_RES_MDL, kanibo.body_mdl_addr());

    let snapshot = GuestLocal::at_frame_unwritten(0x98, [0u32; 12]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        kanibo.body_mdl_addr(),
        4,
        snapshot.as_mut_ptr() as u32,
    );
    kanibo.node4_pos().set_x(f32::from_bits(snapshot[3]));
    kanibo.node4_pos().set_y(f32::from_bits(snapshot[7]));
    kanibo.node4_pos().set_z(f32::from_bits(snapshot[11]));

    call3(
        BMDL_GET_NODE_WORLD_MTX,
        kanibo.body_mdl_addr(),
        2,
        snapshot.as_mut_ptr() as u32,
    );
    kanibo.node2_pos().set_x(f32::from_bits(snapshot[3]));
    kanibo.node2_pos().set_y(f32::from_bits(snapshot[7]));
    kanibo.node2_pos().set_z(f32::from_bits(snapshot[11]));

    if kanibo.anim_phase() == 1 {
        let snapshot_position = GuestLocal::at_frame(0x28, [
            kanibo.node4_pos().x(),
            kanibo.node4_pos().y(),
            kanibo.node4_pos().z(),
        ]);
        let snapshot_rotation = GuestLocal::at_frame(0x20, [
            (body.angle().x() as u16),
            (body.angle().y() as u16),
            (body.angle().z() as u16),
        ]);
        call3(
            D_ACTOR_CHANGE_POS_ANGLE,
            snapshot_position.as_mut_ptr() as u32,
            snapshot_rotation.as_mut_ptr() as u32,
            1,
        );
        translate(body.matrix_addr(), snapshot_position[0], snapshot_position[1], snapshot_position[2]);

        let second_middle = GuestLocal::at_frame(0x10, [snapshot_rotation[1]]);
        call2(
            M_MTX_YROT_M,
            body.matrix_addr(),
            second_middle.as_mut_ptr() as u32,
        );
        let second_first = GuestLocal::at_frame(0xC, [snapshot_rotation[0]]);
        call2(
            M_MTX_XROT_M,
            body.matrix_addr(),
            second_first.as_mut_ptr() as u32,
        );
        let second_third = GuestLocal::at_frame(8, [snapshot_rotation[2]]);
        call2(
            M_MTX_ZROT_M,
            body.matrix_addr(),
            second_third.as_mut_ptr() as u32,
        );

        call2(SCN_LEAF_SET_LOCAL_MTX, kanibo.rock_mdl_addr(), body.matrix_addr());
        call2(SCN_LEAF_SET_SCALE, kanibo.rock_mdl_addr(), body.scale().addr);
        call2(SCN_LEAF_CALC, kanibo.rock_mdl_addr(), 0);
    }
}

/// Creates the heap, loads the kanibo resource, binds the body and rock models, chooses the wait_L
/// or wait_R clip by facing, and binds the animation at a blend rate of 1.0.
///
/// # Original
/// - Ghidra: `FUN_80a9c320` at `0x80A9C320` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c320_FUN_80a9c320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor whose holders are initialised.
///
/// # Side effects
/// Allocates the model, writes `+0x544`, binds both holders and the clip
/// holder, and calls the blend helper `0x80169F80`.
///
/// # Safety
/// The holder objects and the model/animation resources must be valid.
///
/// # Confidence
/// high - both resource names, both clip names and every argument are explicit.
pub unsafe fn huckit_crab_create_models_and_wait_anim_80a9c320(actor: usize) {
    let kanibo = DaEnKanibo::at(actor);
    let act = DActor::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kanibo.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        rel(STR_KANIBO), // "kanibo"
        rel(STR_G3D_KANIBO_BRRES), // "g3d/kanibo.brres"
    );
    platform::write_u32(kanibo.res_file_addr() as usize, model);

    let body_name = call2(RES_FILE_GET_RES_MDL, kanibo.res_file_addr(), rel(STR_KANIBO));
    let mut body_slot = GuestLocal::new([body_name]);
    call6(
        MDL_CREATE,
        kanibo.body_mdl_addr(),
        body_slot.as_mut_ptr() as u32,
        kanibo.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kanibo.body_mdl_addr());

    let rock_name = call2(RES_FILE_GET_RES_MDL, kanibo.res_file_addr(), rel(STR_KANIBO_ROCK));
    let mut rock_slot = GuestLocal::new([rock_name]);
    call6(
        MDL_CREATE,
        kanibo.rock_mdl_addr(),
        rock_slot.as_mut_ptr() as u32,
        kanibo.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, kanibo.rock_mdl_addr());

    let animation = if act.facing() == 0 {
        call2(RES_FILE_GET_RES_ANM_CHR, kanibo.res_file_addr(), rel(STR_WAIT_L))
    } else {
        call2(RES_FILE_GET_RES_ANM_CHR, kanibo.res_file_addr(), rel(STR_WAIT_R))
    };

    let mut body_id = GuestLocal::new([body_name]);
    let mut animation_id = GuestLocal::new([animation]);
    call5(
        ANM_CHR_CREATE,
        kanibo.anm_addr(),
        body_id.as_mut_ptr() as u32,
        animation_id.as_mut_ptr() as u32,
        kanibo.heap_alloc_addr(),
        0,
    );

    let mut clip_id = GuestLocal::new([animation]);
    call4(
        ANM_CHR_SET_ANM,
        kanibo.anm_addr(),
        kanibo.body_mdl_addr(),
        clip_id.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        1.0,
        kanibo.body_mdl_addr(),
        kanibo.anm_addr(),
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kanibo.heap_alloc_addr());
}

/// Spawns the ground-hit effect at the stored effect point, copies the sound-set byte from the
/// actor and uses the facing side with the variant argument as the effect selector.
///
/// # Original
/// - Ghidra: `FUN_80a9c490` at `0x80A9C490` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c490_FUN_80a9c490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `_unused` - the export passes `+0x610` here but never reads it.
/// * `variant` - high nibble of the effect selector.
///
/// # Side effects
/// Writes `0x80429D28` and calls `0x80064610`.
///
/// # Safety
/// The effect helper must accept the position pointer.
///
/// # Confidence
/// high - the point, the global store and the selector arithmetic are explicit.
pub unsafe fn huckit_crab_construct_actor_11f_below_node4_80a9c490(actor: usize, _unused: u32, variant: u32) {
    let kanibo = DaEnKanibo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let x = kanibo.node4_pos().x().to_bits();
    let y = kanibo.node4_pos().y() - ro_f32(F_2);
    let z = body.pos().z() - ro_f32(F_100);
    // `addi r5,r1,8`: `0x80064610` keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [x, y.to_bits(), z.to_bits()]);

    platform::write_u8(0x8042_9D28, act.layer());
    call5(
        D_ACTOR_CONSTRUCT,
        0x11F,
        (act.facing() as u32) | (variant << 4),
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Tests whether another actor is in the contact band in front of the crab. The horizontal range
/// depends on facing and is shorter when extended, and the vertical gap must be under 96.0.
///
/// # Original
/// - Ghidra: `FUN_80a9c520` at `0x80A9C520` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c520_FUN_80a9c520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `extended` - non-zero shortens the horizontal range from `216.0` to
///   `182.0`.
///
/// # Returns
/// `1` when the other actor is inside the band, otherwise `0`.
///
/// # Side effects
/// The query helper receives a 76-byte scratch block.
///
/// # Safety
/// The queried object must return a readable actor-shaped pointer.
///
/// # Confidence
/// high - all four comparisons and both side arms are explicit.
pub unsafe fn huckit_crab_is_near_player_in_dx_dy_range_by_facing_80a9c520(actor: usize, extended: u32) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut scratch = GuestLocal::new([0u32; 19]);
    let other = call2(
        D_ACTOR_SEARCH_NEAR_PLAYER,
        actor as u32,
        scratch.as_mut_ptr() as u32,
    ) as usize;
    if other != 0 {
        let dx = DBaseActor::at(other).pos().x() - body.pos().x();
        let mut range = ro_f32(F_216);
        if extended != 0 {
            range = ro_f32(F_216) - ro_f32(F_34);
        }
        if !((DBaseActor::at(other).pos().y() - body.pos().y()).abs() >= ro_f32(F_96))
        {
            if act.facing() == 0 {
                if dx < 0.0 {
                    return 1;
                }
                if 0.0 < dx && dx.abs() < range {
                    return 1;
                }
            } else {
                if 0.0 <= dx {
                    return 1;
                }
                if dx < 0.0 && dx.abs() < range {
                    return 1;
                }
            }
        }
    }
    0
}

/// Flushes the pending ground effect: when effect_pending is set it emits the effect at the stored
/// point and clears the flag.
///
/// # Original
/// - Ghidra: `FUN_80a9c770` at `0x80A9C770` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c770_FUN_80a9c770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `variant` - forwarded to [`huckit_crab_construct_actor_11f_below_node4_80a9c490`].
///
/// # Side effects
/// May emit one effect and clears `+0x634`.
///
/// # Safety
/// Same requirements as [`huckit_crab_construct_actor_11f_below_node4_80a9c490`].
///
/// # Confidence
/// high - the flag test and the clear are explicit.
pub unsafe fn huckit_crab_construct_pending_actor_11f_80a9c770(actor: usize, variant: u32) {
    let kanibo = DaEnKanibo::at(actor);
    if kanibo.effect_pending() != 0 {
        platform::in_frame(rel(0x80A9_C490u32), || huckit_crab_construct_actor_11f_below_node4_80a9c490(actor, kanibo.node4_pos().addr, variant));
        kanibo.set_effect_pending(0);
    }
}

/// Probes the ground surface at a point and returns 1 when the probe is clear and 0 when it reports
/// a hit.
///
/// # Original
/// - Ghidra: `FUN_80a9c7c0` at `0x80A9C7C0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c7c0_FUN_80a9c7c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `x` - world X of the probe.
/// * `z` - world Z of the probe.
/// * `_actor` - receiver passed in `r3`; the body does not read it.
///
/// # Returns
/// `1` for a clear probe, `0` when the probe reports a hit.
///
/// # Safety
/// The two probe helpers must accept promoted-`f32` arguments.
///
/// # Confidence
/// medium - the probe result is reduced to its low byte, and the export loses
/// the third argument; the bit reduction is preserved verbatim.
pub unsafe fn huckit_crab_is_bg_unit_type_or_kind_nonzero_80a9c7c0(x: f64, z: f64, _actor: usize) -> u32 {
    // `fmr f30,f1` / `fmr f31,f2` / `li r3,0`: the first probe also takes x, z.
    if call3_f64_f64(D_BC_GET_UNIT_TYPE, x, z, 0) == 0 {
        let probe = call3_f64_f64(D_BC_GET_UNIT_KIND, x, z, 0);
        (0u32.wrapping_sub(probe & 0xFF)) >> 31
    } else {
        1
    }
}

// --- 130c.2 `0x80A9C690` side-selected `wait`/`throw`/`dead` clip binder ----

/// Binds one of four side-specific clips (wait, throw, throw, dead) to the animation holder at the
/// given rate and records the clip index.
///
/// # Original
/// - Ghidra: `FUN_80a9c690` at `0x80A9C690` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c690_FUN_80a9c690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: `f1`, the animation rate passed through to `0x80169F80`.
/// - `this`: the actor; `+0x348` side, `+0x544` model, `+0x548` holder,
///   `+0x5C8` animation holder.
/// - `index`: 0..3 clip slot.
///
/// # Side effects
/// Binds one clip and writes `+0x63C`.
///
/// # Safety
/// `this` and the model holder must be live; `index` must be below 4.
///
/// # Confidence
/// high - both four-entry tables and the four kinds were read from the cited
/// addresses; the raw `fmr f31,f1` prologue confirms `f1` is the rate.
pub unsafe fn huckit_crab_bind_side_clip_by_index_80a9c690(rate: f32, this: usize, index: usize) {
    let mut clip = GuestLocal::new([0u32; 1]);
    if DActor::at(this).facing() == 0 {
        clip[0] = call2(
            RES_FILE_GET_RES_ANM_CHR,
            (this + 0x544) as u32,
            Tbl80B52020::at(rel(0x80B5_2020)).arr_0(index),
        );
    } else {
        clip[0] = call2(
            RES_FILE_GET_RES_ANM_CHR,
            (this + 0x544) as u32,
            Tbl80B52068::at(rel(0x80B5_2068)).arr_0(index),
        );
    }
    call4(
        ANM_CHR_SET_ANM,
        (this + 0x5C8) as u32,
        (this + 0x548) as u32,
        clip.as_ptr() as usize as u32,
        Tbl80B2F164::at(rel(0x80B2_F164)).arr_0(index),
    );
    w148_call_f_u32x2(
        0x8016_9F80,
        rate,
        (this + 0x548) as u32,
        (this + 0x5C8) as u32,
    );
    w142_set_anim_rate((this + 0x5C8) as u32, ro_f32(F_1));
    platform::write_u32(this + 0x63C, index as u32);
}
