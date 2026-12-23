//! Paragoomba: the winged Goomba, class daEnPataKuribo_c (from its daEnPataKuribo_c::StateID strings; the Rust file calls the actor the winged-Kuribo actor).
//! Two states are registered by register_pata_kuribo_states: Pata_W (walk, state word 0x80B76DE8) and Pata_T (turn, state word 0x80B76E28).
//! Walking runs a flap cycle: flap_phase runs 0 to 3, and phase 0 selects the fast lift and arms the base timer. facing_timer gates the facing check that switches to the turn state.
//! Two models: model (the body) walks with the walk clip, and wing_model is bound to the wing_kuri clip and placed from the jnt_wing joint of the body.
//! While wing_armed is clear, paragoomba_enter_turn_state_for_wing_mode_80adeed0 and paragoomba_set_side_from_other_and_leave_turn_80adf030 switch between the unarmed state words 0x8035352C and 0x803534EC; the contact callback da_en_pata_kuribo_hit_callback_ice disarms the wing.
//! Per-frame code: da_en_pata_kuribo_execute_state_pata_walk (walk) and da_en_pata_kuribo_execute_state_pata_turn (turn). Entry points: da_en_pata_kuribo_initialize_state_pata_walk (enter walk) and paragoomba_setup_wing_box_and_walk_80adec50 (hit, enters walk).
//! Start at da_en_pata_kuribo_execute_state_pata_walk for the flap logic and at da_en_pata_kuribo_c_class_init for construction.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl8042BB20, Tbl8042C1A4};
use crate::game::enemies::*;
use crate::game::layouts::{DEn};
use crate::game::layouts::{MdlNode};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnPataKuribo};
use crate::game::layouts::{DActorMultiState, WingSub};

/// `m3d::fanm_c::checkFrame( float ) const`.
const FANM_CHECK_FRAME: usize = 0x8016_90E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STR_WALK: usize = W111_WING_WALK_CLIP;
const F_2: usize = W111_WING_WALK_WEIGHT;
const F_1: usize = W111_WING_ONE;
const STR_WING_KURI: usize = W111_WING_NODE;
const F_0: usize = W111_WING_ZERO;
const F_NEG_0_125: usize = W111_WING_PITCH;
const F_0_5: usize = W111_WING_SPEED;
const STATE_PATA_TURN: usize = W111_STATE_80B76E28;
const F_1_2: usize = 0x80B3_0BA0;
const F_3: usize = W111_WING_FLAP_FAST;
const F_1_25: usize = W111_WING_FLAP_SLOW;
const F_12: usize = W111_WING_FLAP_LEN;
const STATE_PATA_WALK: usize = W111_STATE_80B76DE8;
const F_8: usize = W111_WING_HALF;
const F_16: usize = W111_WING_SPAN;
const STR_JNT_WING: usize = W111_WING_JOINT;
const STATE_PATA_WALK_2: u32 = 0x80B7_6DE8;
const STR_DA_EN_PATA_KURIBO_C_STATE_ID_PATA_WALK: u32 = 0x80B5_FA10;
const STATE_PATA_TURN_2: u32 = 0x80B7_6E28;
const STR_DA_EN_PATA_KURIBO_C_STATE_ID_PATA_TURN: u32 = 0x80B5_FA34;


/// Enters the walk state: binds the walk clip to the body model and the wing_kuri clip to the wing
/// model, sets their blend weights, and sets the wing clip to a random frame. It then resets the
/// base timer, sets the gravity and the horizontal speed for the actor's side, zeroes the vertical
/// and depth speed, sets the target vertical speed, and starts the facing timer at 64 frames.
///
/// # Original
/// - Ghidra: `FUN_80adf4b0` at `0x80ADF4B0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf4b0_FUN_80adf4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Binds three clips and writes the walk speed, pitch and timer words.
///
/// # Safety
/// Both models must be loaded and every holder bound.
///
/// # Confidence
/// medium - every call and store is literal; the `0x800B2EE0` result is only
/// known through the `0x43300000`/`2^52` conversion pair, which is an
/// unsigned-int to `f64` cast.
pub unsafe fn da_en_pata_kuribo_initialize_state_pata_walk(this: usize) {
    let kuri = DaEnPataKuribo::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let walk_clip = GuestLocal::new(call2(
        RES_FILE_GET_RES_ANM_CHR,
        kuri.res_file_addr(),
        rel(STR_WALK) as u32,
    ));
    call4(
        ANM_CHR_SET_ANM,
        kuri.anm_addr(),
        kuri.model_addr(),
        ((walk_clip.as_ptr() as *const u32)) as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        f64::from(ro_f32(F_2)),
        kuri.model_addr(),
        kuri.anm_addr(),
    );
    call2_f64(BANM_SET_RATE, f64::from(ro_f32(F_1)), kuri.anm_addr());

    let wing_clip = GuestLocal::new(call2(
        RES_FILE_GET_RES_ANM_CHR,
        kuri.wing_res_file_addr(),
        rel(STR_WING_KURI) as u32,
    ));
    call4(
        ANM_CHR_SET_ANM,
        kuri.wing_anm_addr(),
        kuri.wing_model_addr(),
        ((wing_clip.as_ptr() as *const u32)) as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        f64::from(ro_f32(F_1)),
        kuri.wing_model_addr(),
        kuri.wing_anm_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        f64::from(ro_f32(F_0)),
        kuri.model_addr(),
        kuri.clip_addr(),
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        f64::from(ro_f32(F_1)),
        kuri.clip_addr(),
        0,
    );
    call3(ANM_TEX_PAT_SET_PLAY_MODE, kuri.clip_addr(), 0, 0);

    let frames = call1(D_GAME_COM_RND_INT, 0xB4);
    call3_f64(ANM_TEX_PAT_SET_FRAME, f64::from(frames), kuri.clip_addr(), 0);

    en.set_timer_0(0);
    body.set_gravity(ro_f32(F_NEG_0_125));
    let side = act.facing() as usize;
    body.speed().set_x(f32::from_bits(platform::read_u32(rel(F_0_5) + side * 4)));
    body.speed().set_y(ro_f32(F_0));
    body.speed().set_z(ro_f32(F_0));
    body.speed_target().set_y(f32::from_bits(platform::read_u32(W111_WING_GRAVITY)));
    kuri.set_unk_8dc(0);
    kuri.set_facing_timer(0x40);
}

/// Runs one walk frame: steps both models and the wing clip, moves the actor, checks its
/// surroundings, and counts down the facing timer. While the facing timer is zero it switches to
/// the turn state if the facing no longer matches the partner's side; otherwise it advances the
/// flap phase, sets the vertical speed to the fast or slow lift, and arms the base timer for a hold
/// after each full cycle. While the base timer runs, the lift is held at zero and the wing blend is
/// set back once the wing clip reaches its twelfth frame.
///
/// # Original
/// - Ghidra: `FUN_80adf620` at `0x80ADF620` (468 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf620_FUN_80adf620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Ticks all holders, writes `+0x8D8`, `+0x8DA`, `+0xEC`, `+0x500`, the `+0x8A0`
/// blend and the position, and may change state.
///
/// # Safety
/// The holders, the clip and the physics body must be live.
///
/// # Confidence
/// high - every mask bit, constant and branch is literal.
pub unsafe fn da_en_pata_kuribo_execute_state_pata_walk(this: usize) {
    let kuri = DaEnPataKuribo::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(kuri.model_addr() as usize, 0, 0x1C),
        kuri.model_addr(),
    );
    call1(
        vmethod(kuri.wing_model_addr() as usize, 0, 0x1C),
        kuri.wing_model_addr(),
    );
    call1(
        vmethod(kuri.clip_addr() as usize, 0, 0x14),
        kuri.clip_addr(),
    );

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    if kuri.facing_timer() != 0 {
        kuri.set_facing_timer(kuri.facing_timer() - 1);
    }

    let flags = call1(D_EN_EN_BG_CHECK, this as u32);
    if (flags & 1) != 0 && !en.unk_45c() {
        if kuri.facing_timer() == 0 {
            let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr);
            if act.facing() as u32 != side {
                w111_switch_state(this, rel(STATE_PATA_TURN));
                return;
            }
        }

        if en.timer_0() == 0 {
            call1(W111_FN_80031FA0, this as u32);
            call2_f64(
                BANM_SET_RATE,
                f64::from(ro_f32(F_1_2)),
                kuri.wing_anm_addr(),
            );
            let phase = (kuri.flap_phase() + 1) & 3;
            kuri.set_flap_phase(phase);
            if phase == 0 {
                body.speed().set_y(ro_f32(F_3));
            } else {
                body.speed().set_y(ro_f32(F_1_25));
            }
            if kuri.flap_phase() == 0 {
                en.set_timer_0(0x50);
            }
        } else {
            body.speed().set_y(ro_f32(F_0));
            if call2_f64(
                FANM_CHECK_FRAME,
                f64::from(ro_f32(F_12)),
                kuri.wing_anm_addr(),
            ) != 0
            {
                call2_f64(
                    BANM_SET_RATE,
                    f64::from(ro_f32(F_0)),
                    kuri.wing_anm_addr(),
                );
            }
        }
    }

    if (flags & 2) != 0 {
        let speed = body.speed().y();
        body.speed().set_y(-speed);
    }
    if (flags & 4) != 0 {
        w111_switch_state(this, rel(STATE_PATA_TURN));
    }

    call3_f64(DO_STUFF_AND_MARK_DEAD, f64::from(ro_f32(F_1_2)), this as u32, body.pos().addr);
}

/// Runs one turn frame: steps the body and its clip, checks the surroundings, and turns the yaw
/// toward the side's target by a fixed step. It switches back to the walk state once the turn
/// completes.
///
/// # Original
/// - Ghidra: `FUN_80adf850` at `0x80ADF850` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf850_FUN_80adf850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Steps `+0x102` and may change state.
///
/// # Safety
/// The clip holder and the `main.dol` tables must be readable.
///
/// # Confidence
/// high - the angle step, both tables and the state word are literal; the first
/// `0x8006CDE0` call is printed without arguments and receives the actor.
pub unsafe fn da_en_pata_kuribo_execute_state_pata_turn(this: usize) {
    let kuri = DaEnPataKuribo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call1(
        vmethod(kuri.clip_addr() as usize, 0, 0x14),
        kuri.clip_addr(),
    );
    call1(D_EN_EN_BG_CHECK, this as u32);
    call3_f64(DO_STUFF_AND_MARK_DEAD, f64::from(ro_f32(F_1_2)), this as u32, body.pos().addr);

    let side = act.facing() as usize;
    let target = Tbl8042C1A4::at(W111_WING_YAW).arr_0(side) as i16 as i32 as u32;
    let step = ((platform::read_u16(W111_WING_TURN_STEP) as i16 as i32) << 2) as i16;
    if call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, target, step as i32 as u32) != 0 {
        w111_switch_state(this, rel(STATE_PATA_WALK));
    }
}


/// Creates a new winged Paragoomba: allocates the actor, builds its heap, the body and wing models
/// with their animation holders, and the clip holder and effect sub-objects, and arms the wing. It
/// returns the new actor, or no actor when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80adeaf0` at `0x80ADEAF0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adeaf0_FUN_80adeaf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r29` before the
///   epilogue is the return of the freshly allocated actor.
///
/// # Returns
/// The constructed `0x8E8`-byte actor (`r3` at the epilogue), or `0` when the
/// allocation fails.
///
/// # Side effects
/// Allocates `0x8E8` bytes and initialises two holder layers plus one
/// sub-object.
///
/// # Safety
/// The allocator, the base constructor and all six sub-object constructors must
/// be callable.
///
/// # Confidence
/// high - the size, all four vtables, the sub-object vtable and every store are
/// literal.
pub unsafe fn da_en_pata_kuribo_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x8E8) as usize;
    let kuri = DaEnPataKuribo::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, W111_VT_INTERIM_80304938);
        call1(D_HEAP_ALLOCATOR_CT, kuri.heap_addr());
        platform::write_u32(kuri.res_file_addr() as usize, 0);
        call1(MDL_CT, kuri.model_addr());
        call1(FANM_CT, kuri.anm_addr());
        platform::write_u32(kuri.anm_addr() as usize, rel(W111_ANIM_BANK_80B330E0));
        kuri.set_unk_5bc(0);
        platform::write_u32(kuri.clip_addr() as usize, W111_VT_CLIP_803295D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(M_ALLOCATOR_CT, (actor + 0x5CC) as u32);
        platform::write_u32(kuri.clip_addr() as usize, W111_VT_CLIP_80329548);
        platform::write_u32(actor + 0x5E8, 0);
        call1(EFFECT_CT, kuri.helper_addr());
        platform::write_u32(kuri.helper_addr() as usize, W111_VT_HELPER_80329958);

        let sub = kuri.sub().addr as usize;
        platform::write_u32(actor + 0x70C, 0);
        platform::write_u32(actor + 0x710, 0);
        platform::write_u8(actor + 0x714, 0);
        platform::write_u8(actor + 0x715, 0);
        platform::write_u32(actor + 0x718, 0);
        platform::write_u32(actor + 0x71C, 0);
        call1(EFFECT_CT, sub as u32);
        kuri.set_unk_834(0);
        kuri.set_unk_838(0);
        kuri.set_unk_83c(0);
        kuri.set_unk_83d(0);
        kuri.set_unk_840(0);
        kuri.set_unk_844(0);
        WingSub::at(sub).set_vtable(W111_VT_SUB_8032989C);
        call1(vmethod(sub, 0, 0x98), sub as u32);

        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(W111_VT_80B5F6C0));
        platform::write_u32(kuri.wing_res_file_addr() as usize, 0);
        call1(MDL_CT, kuri.wing_model_addr());
        call1(FANM_CT, kuri.wing_anm_addr());
        platform::write_u32(kuri.wing_anm_addr() as usize, rel(W111_ANIM_BANK_80B330E0));
        kuri.set_facing_timer(0);
        kuri.set_flap_phase(0);
        kuri.set_wing_armed(1);
    }
    actor
}

/// Enters the hit state: sets the scale to one, arms the contact record with the three static
/// blocks, sets the extents, the height from the variant table and the span values, and switches to
/// the walk state.
///
/// # Original
/// - Ghidra: `FUN_80adec50` at `0x80ADEC50` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adec50_FUN_80adec50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Arms the contact record, writes the extent/height words and changes state.
///
/// # Safety
/// The static blocks and the `main.dol` height table must be readable.
///
/// # Confidence
/// high - every constant, the table index and the state word are literal.
pub unsafe fn paragoomba_setup_wing_box_and_walk_80adec50(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    body.scale().set_x(ro_f32(F_1));
    body.scale().set_y(ro_f32(F_1));
    body.scale().set_z(ro_f32(F_1));

    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        rel(W111_WING_BOX) as u32,
        rel(W111_WING_BOX_FLAG) as u32,
        rel(W111_WING_BOX_RESPONSE) as u32,
    );

    body.center_offset().set_x(ro_f32(F_0));
    body.center_offset().set_y(ro_f32(F_8));
    body.center_offset().set_z(ro_f32(F_0));
    let variant = platform::read_u8(this + 0x391) as usize;
    body.pos().set_z(f32::from_bits(Tbl8042BB20::at(W111_WING_HEIGHT).arr_0_u32x4(variant)));
    act.visible_offset().set_x(ro_f32(F_0));
    act.visible_offset().set_y(ro_f32(F_8));
    act.visible_size().set_x(ro_f32(F_16));
    act.visible_size().set_y(ro_f32(F_16));
    act.set_unk_36d(2);

    w111_switch_state(this, rel(STATE_PATA_WALK));
}

/// Places the wing model while the wing is armed: reads the body's jnt_wing matrix, commits it to
/// the wing model, and sets the wing model's scale to one before applying it. It does nothing while
/// the wing is not armed.
///
/// # Original
/// - Ghidra: `FUN_80adede0` at `0x80ADEDE0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adede0_FUN_80adede0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Writes the `+0x860` holder matrix, scale and commit flag.
///
/// # Safety
/// The wing model at `+0x85C` must be bound.
///
/// # Confidence
/// high - the latch and all four holder calls are literal; the leading
/// `0x800315F0` call is shown without arguments and is passed none here.
pub unsafe fn paragoomba_update_body_and_armed_wing_model_80adede0(this: usize) {
    let kuri = DaEnPataKuribo::at(this);
    call1(W111_FN_800315F0, this as u32);
    if kuri.wing_armed() == 0 {
        return;
    }

    let mut matrix = GuestLocal::new([0u8; 52]);
    platform::in_frame(rel(0x80AD_EE60u32), || paragoomba_copy_jnt_wing_world_mtx_80adee60(this, matrix.as_mut_ptr() as usize));
    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        kuri.wing_model_addr(),
        matrix.as_mut_ptr() as u32,
    );
    let scale = GuestLocal::new([
        ro_f32(F_1).to_bits(),
        ro_f32(F_1).to_bits(),
        ro_f32(F_1).to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        kuri.wing_model_addr(),
        scale.as_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, kuri.wing_model_addr(), 0);
}

/// Reads the world matrix of the body model's jnt_wing joint into the caller's buffer. The joint is
/// found by name in the body model, and index zero is used when it is missing.
///
/// # Original
/// - Ghidra: `FUN_80adee60` at `0x80ADEE60` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adee60_FUN_80adee60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
/// - `out`: the 12-word matrix buffer.
///
/// # Side effects
/// Writes `out`.
///
/// # Safety
/// `out` must hold at least 48 bytes.
///
/// # Confidence
/// medium - the call shape is literal; the node's `+0x0C` word is assumed to be
/// the node index, as in [`para_bomb_copy_root_parachute_mtx_80adc500`].
pub unsafe fn paragoomba_copy_jnt_wing_world_mtx_80adee60(this: usize, out: usize) {
    let kuri = DaEnPataKuribo::at(this);
    let model = GuestLocal::new(call1(BMDL_GET_RES_MDL, kuri.model_addr()));
    let node = call2(
        RES_MDL_GET_RES_NODE,
        ((model.as_ptr() as *const u32)) as u32,
        rel(STR_JNT_WING) as u32,
    ) as usize;
    let index = if node == 0 {
        0
    } else {
        MdlNode::at(node).index()
    };
    call3(BMDL_GET_NODE_WORLD_MTX, kuri.model_addr(), index, out as u32);
}

/// Re-checks the wing state each frame. While the wing is not armed it switches to the unarmed
/// state unless that state is already current; while armed it advances the x position by its stored
/// delta and switches to the turn state unless that state is already current.
///
/// # Original
/// - Ghidra: `FUN_80adeed0` at `0x80ADEED0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adeed0_FUN_80adeed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// May write `+0xAC` and changes state.
///
/// # Safety
/// The class vtable and the `+0x394` sub-object must be live.
///
/// # Confidence
/// medium - both probes, the comparison polarity and the delta are literal; the
/// probe's meaning is not established.
pub unsafe fn paragoomba_enter_turn_state_for_wing_mode_80adeed0(this: usize) {
    let kuri = DaEnPataKuribo::at(this);
    let body = DBaseActor::at(this);
    if kuri.wing_armed() == 0 {
        if !w111_has_state(this, W111_STATE_8035352C) {
            w111_switch_state(this, W111_STATE_8035352C);
        }
        return;
    }

    body.pos().set_x(body.pos().x() + read_f32(this + 0x1A4));
    if !w111_has_state(this, rel(STATE_PATA_TURN)) {
        w111_switch_state(this, rel(STATE_PATA_TURN));
    }
}

/// Releases the wing rig: when the wing is armed it disarms it, calls the class's per-actor hook,
/// and switches to the unarmed state. When the wing is not armed it passes the call on to the base
/// step unchanged.
///
/// # Original
/// - Ghidra: `FUN_80adefc0` at `0x80ADEFC0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adefc0_FUN_80adefc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// May clear `+0x8E0` and changes state.
///
/// # Safety
/// The class vtable must be live.
///
/// # Confidence
/// high - both branches and the state word are literal; the `+0x2D4` slot is
/// printed without arguments and receives the actor in `r3`.
pub unsafe fn paragoomba_disarm_wing_or_forward_80adefc0(this: usize, r4: u32) {
    let kuri = DaEnPataKuribo::at(this);
    if kuri.wing_armed() == 0 {
        // r3 and the caller's r4 reach 0x80031950 unchanged.
        platform::call2(W111_FN_80031950, this as u32, r4);
        return;
    }

    kuri.set_wing_armed(0);
    call1(vmethod(this + DActor::OFFSET_VPTR, 0, 0x2D4), this as u32);
    w111_switch_state(this, W111_STATE_803534EC);
}

/// Chooses the facing from the partner: compares the two actors' forward x positions, stores the
/// chosen side as the facing, and sets the x speed and the yaw from the side tables. It then
/// changes state when the current state matches the one for the wing mode: the unarmed state moves
/// to the other unarmed state, and the turn state moves to walk while the wing is armed.
///
/// # Original
/// - Ghidra: `FUN_80adf030` at `0x80ADF030` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf030_FUN_80adf030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
/// - `other`: the partner whose forward x is compared.
///
/// # Side effects
/// Writes `+0x348`, `+0xE8`, `+0x102` and may change state.
///
/// # Safety
/// Both actors and the `+0x394` sub-object must be live.
///
/// # Confidence
/// medium - the two tables, the three stores and both probes are literal; the
/// side helper's exact meaning is inferred from its documented role.
pub unsafe fn paragoomba_set_side_from_other_and_leave_turn_80adf030(this: usize, other: usize) {
    let kuri = DaEnPataKuribo::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let own_x = body.pos().x() + body.center_offset().x();
    let other_x = DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x();
    let side = call2_f64_f64(D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN, f64::from(other_x), f64::from(own_x)) & 0xFF;
    let side = side as usize;

    act.set_facing(side as u8);
    body.speed().set_x(f32::from_bits(platform::read_u32(rel(F_0_5) + side * 4)));
    body.angle().set_y((Tbl8042C1A4::at(W111_WING_YAW).arr_0(side)) as i16);

    if kuri.wing_armed() == 0 {
        if w111_has_state(this, W111_STATE_8035352C) {
            w111_switch_state(this, W111_STATE_803534EC);
        }
    } else if w111_has_state(this, rel(STATE_PATA_TURN)) {
        w111_switch_state(this, rel(STATE_PATA_WALK));
    }
}

/// Contact callback that retires the wing on a slow impact: while the base guard is clear, it sets
/// the slow-impact flag when the record owner's x speed is negative, disarms the wing, and releases
/// the player record through the sub-object's hook. It returns one.
///
/// # Original
/// - Ghidra: `FUN_80adf160` at `0x80ADF160` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf160_FUN_80adf160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
/// - `_contact`: unused by the body; the export keeps the slot.
/// - `record`: the contact record; its owner is at `+0x04`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Writes `+0x480`, clears `+0x8E0` and releases one player record.
///
/// # Safety
/// The record and its owner must be live.
///
/// # Confidence
/// medium - the guard, the sign test, the store and the release are literal;
/// the `+0x30` slot's argument order follows the export.
pub unsafe fn da_en_pata_kuribo_hit_callback_ice(this: usize, _contact: u32, record: usize) -> u32 {
    let kuri = DaEnPataKuribo::at(this);
    let multi = DActorMultiState::at(this);
    if DEn::at(this).unk_490() == 0 {
        let owner = platform::read_u32(record + 4) as usize;
        let slow = !(DBaseActor::at(owner).speed().x() >= ro_f32(F_0));
        DEn::at(this).set_unk_480(if slow { 1 } else { 0 });
        kuri.set_wing_armed(0);

        call2(
            vmethod(multi.state_mgr_addr() as usize, 0, 0x30),
            multi.state_mgr_addr(),
            W111_PLAYER_80358004 as u32,
        );
    }
    1
}


/// Registers the two states, walk (Pata_W) and turn (Pata_T), each with its state record, name,
/// parameter block, and the shared destructor callback.
///
/// # Original
/// - Ghidra: `FUN_80adfa90` at `0x80ADFA90` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfa90_FUN_80adfa90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - two distinct `daEnPataKuribo_c::StateID_*` strings.
pub unsafe fn register_pata_kuribo_states() {
    register_state(
        rel(0x80B7_6DD8),
        rel(STATE_PATA_WALK_2 as usize),
        rel(STR_DA_EN_PATA_KURIBO_C_STATE_ID_PATA_WALK as usize), // StateID_Pata_W
        rel(0x80B5_FA58),
        rel(0x80B5_F9C8),
        rel(0x80AD_FC50),
        None,
    );
    register_state(
        rel(0x80B7_6E18),
        rel(STATE_PATA_TURN_2 as usize),
        rel(STR_DA_EN_PATA_KURIBO_C_STATE_ID_PATA_TURN as usize), // StateID_Pata_T
        rel(0x80B5_FA58),
        rel(0x80B5_F9EC),
        rel(0x80AD_FC50),
        None,
    );
}

/// Destroys a state record: tears down its name, and when the mode is positive frees the storage.
/// It returns the object unchanged, or null when given null.
///
/// # Original
/// - Ghidra: `FUN_80adfc50` at `0x80ADFC50` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfc50_FUN_80adfc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the object being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - the body is byte-identical to [`destruct_and_free_when_flagged_80adbf70`].
pub unsafe fn s_f_state_virtual_id_da_en_pata_kuribo_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Forwards a deleting destructor call through the interface embedded in its first argument,
/// passing the second argument as the payload. Nothing local is done.
///
/// # Original
/// - Ghidra: `FUN_80adfd70` at `0x80ADFD70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfd70_FUN_80adfd70.c`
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
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn s_f_state_id_da_en_pata_kuribo_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards a deleting destructor call the same way as the neighbouring thunk, through a different
/// embedded interface.
///
/// # Original
/// - Ghidra: `FUN_80adfda0` at `0x80ADFDA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfda0_FUN_80adfda0.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_pata_kuribo_execute_state`].
pub unsafe fn s_f_state_id_da_en_pata_kuribo_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
