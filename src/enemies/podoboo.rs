//! daEnBubble_c: the bubble enemy (the scan and src/enemies/podoboo.rs both describe this class; no podoboo class was found in them).
//! A rising bubble with a fog halo (bubble_fog, bubble_fog2) and eight bubble_tail segments.
//! Two phases: ramp (phase 0, a countdown and water probe seed the rise) and arming (phase 1, a hit pops it).
//! After the rise, a fade (fade_ramp) steps the two fog alphas.
//! Impacts: an ice impact (da_en_bubble_hit_callback_ice) and forwarders to a child's impact handler (da_en_bubble_normal_vs_pl_hit_check, da_en_bubble_normal_vs_yoshi_hit_check).
//! Magma-wave band check (podoboo_spawn_magmawave_if_surface_crossed_80a2ec00) and water probe (podoboo_is_point_in_water_80a2eb40) sit beside the rise logic.
//! Start at da_en_bubble_execute_state_up_move (per-frame update) and podoboo_build_bubble_models_80a2dfe0 (model build).

#![allow(unused_imports)]

use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{PodobooModelRec};
use crate::game::layouts::{BubbleTail, DActor, DBaseActor, DaEnBubble};

/// `dEn_c::iceballInvalid( dCc_c*, dCc_c* )`.
const D_EN_ICEBALL_INVALID: usize = 0x8009_7EA0;
/// `dEn_c::initializeState_DieFall( void )`.
const D_EN_INITIALIZE_STATE_DIE_FALL: usize = 0x800A_16A0;
/// `dWaterManager_c::queryPosition( Point2d*, Point2d*, float*, short*, int )`.
const D_WATER_MANAGER_QUERY_POSITION: usize = 0x800E_B930;
/// `m3d::bmdl_c::getResMat( unsigned long ) const`.
const BMDL_GET_RES_MAT: usize = 0x8016_8480;
/// `m3d::bmdl_c::setTevColor( unsigned long, _GXTevRegID, _GXColor, bool )`.
const BMDL_SET_TEV_COLOR: usize = 0x8016_85E0;
/// `nw4r::g3d::ResMdl::GetResMatNumEntries( void ) const`.
const RES_MDL_GET_RES_MAT_NUM_ENTRIES: usize = 0x8023_B8C0;
/// `nw4r::g3d::ResMatTevColor::GXGetTevColor( _GXTevRegID, _GXColor* ) const`.
const RES_MAT_TEV_COLOR_GX_GET_TEV_COLOR: usize = 0x8023_D300;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_20: usize = W123_FLOAT_80B2BCF4;
const F_0: usize = W123_FLOAT_80B2BC58;
const F_8: usize = W123_FLOAT_80B2BC60;
const F_NEG_1: usize = W123_FLOAT_80B2BCF8;
const F_1: usize = W123_FLOAT_80B2BC50;
const STR_WM_EN_FIRESNK_ICEHIT_H: usize = W92_STR_WM_EN_FIRESNK_ICEHIT_H;
const STR_WM_EN_FIRESNK_ICEHITSMK_H: usize = W92_STR_WM_EN_FIRESNK_ICEHITSMK_H;
const STR_BUBBLE: usize = W123_STR_BUBBLE;
const STR_G3D_BUBBLE_BRRES: usize = W123_STR_G3D_BUBBLE;
const STR_BUBBLE_FOG: usize = W123_STR_BUBBLE_FOG;
const STR_BUBBLE_FOG2: usize = W123_STR_BUBBLE_FOG2;
const STR_BUBBLE_TAIL: usize = W123_STR_BUBBLE_TAIL;
const F_24: usize = W123_FLOAT_80B2BC68;
const F_4: usize = W133_DAT_80B2BC5C;
const F_1_2: usize = W133_DAT_80B2BC78;
const F_0_06: usize = W134_DAT_80B2BC88;
const F_6500: usize = 0x80B2_BC8C;
const STR_WM_EN_MAGMAWAVE: u32 = 0x80B3_C378;


/// Per-frame update of the bubble. In the ramp phase it counts down countdown, runs the motion
/// passes and, when the bubble is in water, sets its rise speed from a table and seeds phase from
/// phase_base plus a random phase_jitter; in the arming phase a hit clears fade_active, plays a
/// positional sound and re-arms the collision flags. It then runs the fade, model and tail updates.
///
/// # Original
/// - Ghidra: `FUN_80a2ef70` at `0x80A2EF70` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ef70_FUN_80a2ef70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed block, the `+0xB64..+0xB7A` ramp words, the actor flags and
/// may submit one positional sound.
///
/// # Safety
/// The probe, the sound manager and the actor must be live.
///
/// # Confidence
/// medium - all compares, stores and the sound id are literal; the four
/// `0x80A2EA60`/`EA60`/`E970`/`EC00` helpers are called by address because
/// their own exports are distorted, and the `+0xB58` random call is inferred to
/// be a bounded `0..=arg` draw.
pub unsafe fn da_en_bubble_execute_state_up_move(actor: usize) {
    let bubble = DaEnBubble::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if bubble.phase() == 0 {
        if bubble.countdown() != 0 {
            let timer = bubble.countdown().wrapping_sub(1);
            bubble.set_countdown(timer);
        }
        if bubble.countdown() == 0 {
            call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        }
        call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

        if call2_f64(rel(W123_FN_80A2EB40), ro_f32(F_20) as f64, actor as u32) != 0 {
            // `fctiwz` + `lwz`: a signed 32-bit conversion (NaN and >= 2^31 differ
            // from a direct `as u32`).
            let delta = (bubble.anchor_y() - body.pos().y()).abs() as i32 as u32;
            let index = ((((delta >> 4) & 0xFFF) + 1) * 4) & 0x7C;
            let speed = read_f32(rel(W123_TBL_80B2BC90) + index as usize);
            // observed: the table stores f32 values; sub-8.0 entries are
            // truncated to a halfword timer as well as the 8.0 speed seed.
            // observed 0x80A2F024 `fctiwz` + `sth`: a signed int32 truncation.
            let truncated = (speed as i32) as u32;
            if !(speed < ro_f32(F_0)) {
                body.speed().set_y(speed);
            } else {
                body.speed().set_y(ro_f32(F_8));
                bubble.set_countdown(truncated as u16);
            }

            let mut random = 0u32;
            if bubble.phase_jitter() != 0 {
                random = call1(D_GAME_COM_RND_INT, bubble.phase_jitter() + 1);
            }
            let total = bubble.phase_base().wrapping_add(random);
            bubble.set_phase(total as u16);
            if (total & 0xFFFF) < 2 {
                bubble.set_phase(2);
            }
            act.cc().set_unk_34(act.cc().unk_34() & !8);
            act.cc().set_unk_30(act.cc().unk_30() & !0x47);
            bubble.set_unk_b70(1);
        }
        if body.speed().y() < ro_f32(F_0) {
            bubble.set_fade_active(1);
        }
        call1(rel(W123_FN_80A2EA60), actor as u32);
        call1(rel(W123_FN_80A2E970), actor as u32);
    } else {
        // inferred: the export drops the receiver here; it is the same actor.
        call1(rel(W123_FN_80A2EA60), actor as u32);
        if bubble.phase() == 1 {
            bubble.set_fade_active(0);
            bubble.set_fade_ramp_copy(0);
            bubble.set_fade_ramp(0);
            bubble.set_fog_alpha(0xFF);
            bubble.set_fog2_alpha(0);
            let mut point = GuestLocal::new([0u32; 3]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
            call4(
                SND_OBJCT_CMN_EMY_START_SOUND,
                platform::read_u32(ENEMY_SOUND),
                0x1CF,
                point.as_mut_ptr() as u32,
                0,
            );
            bubble.set_unk_b70(0);
            act.cc().set_unk_30(act.cc().unk_30() | 0x47);
            act.cc().set_unk_34(act.cc().unk_34() | 8);
        }
    }
    podoboo_step_fade_alphas_80a2ee70(actor);
    platform::in_frame(rel(0x80A2_EDE0u32), || podoboo_play_bubble_anims_80a2ede0(actor));
    call1(rel(W123_FN_80A2EC00), actor as u32);
}

/// Runs the shared die-fall step, then sets the bubble's x speed to 1.0 if it was positive and to
/// -1.0 otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a2f170` at `0x80A2F170` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f170_FUN_80a2f170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the argument-less `0x800A16A0` step and writes `+0xE8`.
///
/// # Safety
/// `actor` must be live through `+0xE8`.
///
/// # Confidence
/// medium - the compare and both stores are literal; the leading call has no
/// visible argument or role in the export.
pub unsafe fn da_en_bubble_initialize_state_die_fall(actor: usize) {
    let body = DBaseActor::at(actor);
    call1(D_EN_INITIALIZE_STATE_DIE_FALL, actor as u32);
    if !(body.speed().x() > ro_f32(F_0)) {
        body.speed().set_x(ro_f32(F_NEG_1));
    } else {
        body.speed().set_x(ro_f32(F_1));
    }
}

/// Walks a chain of child links, asking each child whether it is busy, and returns the deepest node
/// whose child reports busy; after five links it recurses down the rest of the chain.
///
/// # Original
/// - Ghidra: `FUN_80a2f830` at `0x80A2F830` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f830_FUN_80a2f830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the head of a `+0x30` child chain.
///
/// # Returns
/// The node whose immediate child returned non-zero, or the result of the
/// recursion on the fifth child.
///
/// # Side effects
/// Five vtable slot `+0xC` dispatches per call level; the receiver is always the
/// child, never the returned node.
///
/// # Safety
/// Every `+0x30` link must be a live object with a valid vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are literal; the
/// unroll is kept straight-line so the returned object stays the parent.
pub unsafe fn podoboo_find_chain_node_80a2f830(this: usize) -> usize {
    let mut node = this;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    node = ChainNode::at(node).child() as usize;
    if w133_vt0_ret(ChainNode::at(node).child() as usize, 0xC) != 0 {
        return node;
    }
    platform::in_frame(rel(0x80A2_F830u32), || podoboo_find_chain_node_80a2f830(ChainNode::at(node).child() as usize))
}

/// Compares the part of a candidate name after its last colon with the same part of this object's
/// own name, and returns 1 when they are equal.
///
/// # Original
/// - Ghidra: `FUN_80a2f910` at `0x80A2F910` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f910_FUN_80a2f910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x20` returns its own qualified name.
/// - `name`: candidate BRRES name such as `g3d/sanbo.brres:sanbo_body`.
///
/// # Returns
/// `1` when the suffixes after the last `:` are equal, `0` otherwise.
///
/// # Side effects
/// None; four helper calls.
///
/// # Safety
/// `name` must be a NUL-terminated string and the vtable slot must be live.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` skips and the `strcmp` are literal.
/// The second `strrchr` result is not null-checked, exactly as in the stream.
pub unsafe fn s_f_state_id_da_en_bubble_is_same_name(this: usize, name: *const u8) -> u32 {
    let mut candidate = name as u32;
    let first = call2(STRRCHR, candidate, 0x3A);
    if first != 0 {
        candidate = first.wrapping_add(1);
    }

    let own = call1(vmethod(this, 0, 0x20), this as u32);
    let last = call2(STRRCHR, own, 0x3A);
    u32::from(call2(STRCMP, last.wrapping_add(1), candidate) == 0)
}

/// Releases a state object and frees its storage when the free count is positive; a null state is
/// returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a2f670` at `0x80A2F670` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f670_FUN_80a2f670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object, possibly null.
/// - `free_count`: signed; only a positive value frees.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live state object.
///
/// # Confidence
/// high - the single null guard, the sign test and both calls are literal.
pub unsafe fn s_f_state_id_da_en_bubble_destruct(this: usize, free_count: i32) -> usize {
    if this != 0 {
        let _ = call2(S_STATE_ID_DT, this as u32, 0);
        if free_count > 0 {
            let _ = call1(DL, this as u32);
        }
    }
    this
}

/// Performs the same release as the state-object release above; its duplicated null test never
/// changes the result.
///
/// # Original
/// - Ghidra: `FUN_80a2f6d0` at `0x80A2F6D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f6d0_FUN_80a2f6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object, possibly null.
/// - `free_count`: signed; only a positive value frees.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live state object.
///
/// # Confidence
/// high - the second `beq` at `0x80A2F6F4` re-tests the `CR0` of the first and
/// is never taken; the live path matches [`s_f_state_id_da_en_bubble_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_bubble_destruct(this: usize, free_count: i32) -> usize {
    if this != 0 {
        // observed: `0x80A2F6F4` is a second `beq` on the same compare as
        // `0x80A2F6F0`, so only the live path is modelled.
        let _ = call2(S_STATE_ID_DT, this as u32, 0);
        if free_count > 0 {
            let _ = call1(DL, this as u32);
        }
    }
    this
}

/// Returns a fixed shared descriptor constant.
///
/// # Original
/// - Ghidra: `FUN_80a2f730` at `0x80A2F730` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f730_FUN_80a2f730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - `lis`/`addi`/`blr` and the returned word are literal, and the Ghidra
/// export prints the same value.
pub unsafe fn return_data_80357c34_80a2f730() -> u32 {
    0x8035_7C34
}

/// Returns a second fixed shared descriptor constant.
///
/// # Original
/// - Ghidra: `FUN_80a2f740` at `0x80A2F740` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f740_FUN_80a2f740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - `lis`/`addi`/`blr` and the returned word are literal; the same word
/// is also returned by [`return_data_80357bf4_80a76150`].
pub unsafe fn return_data_80357bf4_80a2f740() -> u32 {
    0x8035_7BF4
}

// --- 137e.2 `0x80A2F9D0` `daEnBubble_c` destructor thunk, `+0x18` ----------

/// Destructor thunk for a sub-object that another class embeds; it forwards the receiver to the
/// shared destructor helper.
///
/// # Original
/// - Ghidra: `FUN_80a2f9d0` at `0x80A2F9D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f9d0_FUN_80a2f9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x18` sub-object owns the descriptor.
/// - `param_2`: receiver.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// medium - byte-identical to [`call_interface_slot_24_80a25f00`] apart from the `+0x18` adjust;
/// `interface_call` models the hidden `r12` operand.
pub unsafe fn s_f_state_id_da_en_bubble_execute_state(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x18` at 0x80A2F9E4.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 137e.3 `0x80A2FA00` `daEnBubble_c` destructor thunk, `+0x24` ----------

/// Second destructor thunk, the same as the first but for the sub-object at a different position in
/// the embedding class.
///
/// # Original
/// - Ghidra: `FUN_80a2fa00` at `0x80A2FA00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fa00_FUN_80a2fa00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x24` sub-object owns the descriptor.
/// - `param_2`: receiver.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// medium - the offset is literal and `interface_call` models the hidden `r12` operand.
pub unsafe fn s_f_state_id_da_en_bubble_finalize_state(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x24` at 0x80A2FA14.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Builds the embedded model record: constructs its model object, clears its record fields, sets up
/// its animation sub-object and sets its vtable.
///
/// # Original
/// - Ghidra: `FUN_80a2d940` at `0x80A2D940` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d940_FUN_80a2d940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: storage for the record; the export prints no argument for
///   `0x80169CD0`, `// inferred:` its receiver is this same object, as at every
///   other call site of that callee in this file.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs two vtables and clears three words.
///
/// # Safety
/// `this` must address at least `0x6C` writable bytes.
///
/// # Confidence
/// medium - every offset and vtable is literal; the record constructor's
/// receiver is inferred from the dropped argument.
pub unsafe fn podoboo_construct_model_record_80a2d940(this: usize) -> usize {
    call1(MDL_CT, this as u32);
    PodobooModelRec::at(this).set_vtable(ANM_BASE_VTABLE as u32);
    PodobooModelRec::at(this).set_unk_44(0);
    PodobooModelRec::at(this).set_unk_48(0);
    call1(M_ALLOCATOR_CT, (this + 0x4C) as u32);
    PodobooModelRec::at(this).set_unk_68(0);
    PodobooModelRec::at(this).set_vtable(W92_VT_80329578);
    this
}

/// Deleting destructor for the embedded model record: releases its model and holder, and frees the
/// record when asked to.
///
/// # Original
/// - Ghidra: `FUN_80a2d9b0` at `0x80A2D9B0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d9b0_FUN_80a2d9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: record constructed by [`podoboo_construct_model_record_80a2d940`]; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// `this` must be null or a live record of this class.
///
/// # Confidence
/// high - the guard, both releases and the free are literal.
pub unsafe fn podoboo_destroy_model_record_80a2d9b0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(ANM_TEX_SRT_DT, (this + 0x40) as u32, 0xFFFF_FFFF);
        call2(MDL_DT, this as u32, 0xFFFF_FFFF);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Forwards an impact id to the child of a holder block through the child's class handler, passing
/// no context value.
///
/// # Original
/// - Ghidra: `FUN_80a2dc00` at `0x80A2DC00` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dc00_FUN_80a2dc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `id`: impact id passed through unchanged.
/// - `context`: the second exported parameter; `// observed:` the body never
///   reads it.
/// - `holder`: block whose `+4` word is the child.
///
/// # Safety
/// The child, when non-null, must be a live actor with a valid vtable.
///
/// # Confidence
/// medium - the guard and the slot are literal; the slot's role is inferred.
pub unsafe fn da_en_bubble_normal_vs_pl_hit_check(id: u32, _context: u32, holder: usize) {
    let child = platform::read_u32(holder + 4) as usize;
    if child == 0 {
        return;
    }
    call3(
        vmethod(child, 0x60, 0x3F4),
        child as u32,
        id,
        0,
    );
}

/// Same impact forwarder as da_en_bubble_normal_vs_pl_hit_check; the two are identical.
///
/// # Original
/// - Ghidra: `FUN_80a2dc30` at `0x80A2DC30` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dc30_FUN_80a2dc30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `id`: impact id passed through unchanged.
/// - `context`: the second exported parameter; `// observed:` the body never
///   reads it.
/// - `holder`: block whose `+4` word is the child.
///
/// # Safety
/// The child, when non-null, must be a live actor with a valid vtable.
///
/// # Confidence
/// medium - same literal sequence as [`da_en_bubble_normal_vs_pl_hit_check`].
pub unsafe fn da_en_bubble_normal_vs_yoshi_hit_check(id: u32, _context: u32, holder: usize) {
    let child = platform::read_u32(holder + 4) as usize;
    if child == 0 {
        return;
    }
    call3(
        vmethod(child, 0x60, 0x3F4),
        child as u32,
        id,
        0,
    );
}

/// Handles an ice impact: plays a positional sound, raises the two ice-hit effects at
/// body_world_pos, awards a score for the contact with the child's name, then deletes the bubble
/// and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a2dcc0` at `0x80A2DCC0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dcc0_FUN_80a2dcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the position `+0xAC` and the effect block `+0xB44`.
/// - `context`: the second exported parameter; `// observed:` the body never
///   reads it.
/// - `holder`: block whose `+4` word is the contact child.
///
/// # Returns
/// `1` (the export declares `undefined4`).
///
/// # Side effects
/// Plays a positional sound, raises two named effects and one id-based effect,
/// and calls `0x80064D10(this, 1)`.
///
/// # Safety
/// The sound/effect managers and the contact child must be valid.
///
/// # Confidence
/// medium - every call, string and store is literal; `0x80097EA0`'s dropped
/// argument and the slot `+0x6C`'s zero-argument shape are inferred.
pub unsafe fn da_en_bubble_hit_callback_ice(this: usize, _context: u32, holder: usize) -> u32 {
    let bubble = DaEnBubble::at(this);
    let body = DBaseActor::at(this);
    // observed 0x80A2DCDC: r3 = this, r4 = context and r5 = holder are still
    // live at the `bl 0x80097EA0`, and that callee reads `0x4(r5)`.
    call3(D_EN_ICEBALL_INVALID, this as u32, _context, holder as u32);

    let mut point = GuestLocal::new([0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1D1,
        point.as_ptr() as u32,
        0,
    );

    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_FIRESNK_ICEHIT_H) as u32,
        0,
        bubble.body_world_pos().addr,
        0,
        0,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_FIRESNK_ICEHITSMK_H) as u32,
        0,
        bubble.body_world_pos().addr,
        0,
        0,
    );

    // inferred: the +0x6C slot answers with a `char*`.
    // observed: r3 = child (`lwz r3,0x4(r30)`) at the `bctrl`.
    let child = platform::read_u32(holder + 4) as usize;
    let name = call1(vmethod(child, 0x60, 0x6C), child as u32) as usize;

    w90_call6_f64x2(
        D_SCORE_MNG_SCORE_SET,
        read_f32(DAT_8042CC88) as f64,
        read_f32(DAT_8042CC8C) as f64,
        platform::read_u32(DAT_8042A050),
        this as u32,
        1,
        platform::read_u8(name) as i8 as i32 as u32,
    );

    call2(D_ACTOR_DELETE_ACTOR, this as u32, 1);
    1
}

/// Builds the bubble's model layer: creates the resource, the body model with its animation and
/// clip, the two fog models with theirs, and the eight tail segments, each with a model and an
/// animation holder, then finishes the model heap.
///
/// # Original
/// - Ghidra: `FUN_80a2dfe0` at `0x80A2DFE0` (940 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dfe0_FUN_80a2dfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD68` entry call and the `0x802DCDB4` exit
///   call; they are the `_savegpr_24`/`_restgpr_24` pair.
///
/// # Arguments
/// * `actor` - the live `bubble` actor (`r3`, `mr r31,r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates one model record and thirteen holders, loads
/// `g3d/bubble.brres`, and writes `+0x548`, `+0x54C`, `+0x58C`, `+0x5CC`,
/// `+0x610`, `+0x63C`, `+0x668` and the eight `+0x704`/`+0x744` pairs.
///
/// # Safety
/// The resource manager behind `0x8042A038` must be initialised and the actor
/// must have room up to `+0xB44`.
///
/// # Confidence
/// high - every node name, holder offset, size and blend weight is literal.
pub unsafe fn podoboo_build_bubble_models_80a2dfe0(actor: usize) {
    let bubble = DaEnBubble::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        bubble.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(RES_MANAGER) + 4) as u32,
        rel(STR_BUBBLE) as u32,
        rel(STR_G3D_BUBBLE_BRRES) as u32,
    );
    platform::write_u32(bubble.res_file_addr() as usize, model);

    // Main body: one holder at +0x54C, its attribute holder at +0x610.
    let body_animation = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, bubble.res_file_addr(), rel(STR_BUBBLE) as u32));
    call6(
        MDL_CREATE,
        bubble.body_mdl_addr(),
        ((body_animation.as_ptr() as *const u32)) as u32,
        bubble.heap_alloc_addr(),
        0x224,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, bubble.body_mdl_addr());
    call2(MDL_SET_CALLBACK, bubble.body_mdl_addr(), bubble.model_callback_addr());

    let body_node = call2(RES_FILE_GET_RES_ANM_TEX_SRT, bubble.res_file_addr(), rel(STR_BUBBLE) as u32);
    bubble.set_anm_tex_srt_res(body_node);
    let mut pair = GuestLocal::new([*body_animation, body_node]);
    call6(
        ANM_TEX_SRT_CREATE,
        bubble.body_anm_tex_addr(),
        ((pair.as_ptr().add(0) as *const u32)) as u32,
        ((pair.as_ptr().add(1) as *const u32)) as u32,
        bubble.heap_alloc_addr(),
        0,
        1,
    );
    let mut node_store = GuestLocal::new([bubble.anm_tex_srt_res()]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        bubble.body_anm_tex_addr(),
        bubble.body_mdl_addr(),
        node_store.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        bubble.body_mdl_addr(),
        bubble.body_anm_tex_addr(),
    );

    // bubble_fog: holder +0x58C, attribute holder +0x63C.
    let fog_animation = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, bubble.res_file_addr(), rel(STR_BUBBLE_FOG) as u32));
    call6(
        MDL_CREATE,
        bubble.fog_mdl_addr(),
        ((fog_animation.as_ptr() as *const u32)) as u32,
        bubble.heap_alloc_addr(),
        0x124,
        1,
        0,
    );
    let fog_clip = call2(RES_FILE_GET_RES_ANM_CHR, bubble.res_file_addr(), rel(STR_BUBBLE_FOG) as u32);
    let mut fog_pair = GuestLocal::new([*fog_animation, fog_clip]);
    call5(
        ANM_CHR_CREATE,
        bubble.fog_anm_chr_addr(),
        ((fog_pair.as_mut_ptr().add(0) as *mut u32)) as u32,
        ((fog_pair.as_mut_ptr().add(1) as *mut u32)) as u32,
        bubble.heap_alloc_addr(),
        0,
    );
    let mut fog_clip_store = GuestLocal::new([fog_clip]);
    call4(
        ANM_CHR_SET_ANM,
        bubble.fog_anm_chr_addr(),
        bubble.fog_mdl_addr(),
        fog_clip_store.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        bubble.fog_mdl_addr(),
        bubble.fog_anm_chr_addr(),
    );

    let fog_node = call2(RES_FILE_GET_RES_ANM_TEX_SRT, bubble.res_file_addr(), rel(STR_BUBBLE_FOG) as u32);
    bubble.set_anm_tex_srt_res(fog_node);
    let mut fog_pair2 = GuestLocal::new([*fog_animation, fog_node]);
    call6(
        ANM_TEX_SRT_CREATE,
        bubble.fog_anm_tex_addr(),
        ((fog_pair2.as_ptr().add(0) as *const u32)) as u32,
        ((fog_pair2.as_ptr().add(1) as *const u32)) as u32,
        bubble.heap_alloc_addr(),
        0,
        1,
    );
    let mut node_store2 = GuestLocal::new([bubble.anm_tex_srt_res()]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        bubble.fog_anm_tex_addr(),
        bubble.fog_mdl_addr(),
        node_store2.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        bubble.fog_mdl_addr(),
        bubble.fog_anm_tex_addr(),
    );

    // bubble_fog2: holder +0x5CC, attribute holder +0x668.
    let fog2_animation = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, bubble.res_file_addr(), rel(STR_BUBBLE_FOG2) as u32));
    call6(
        MDL_CREATE,
        bubble.fog2_mdl_addr(),
        ((fog2_animation.as_ptr() as *const u32)) as u32,
        bubble.heap_alloc_addr(),
        0x124,
        1,
        0,
    );
    let fog2_clip = call2(RES_FILE_GET_RES_ANM_CHR, bubble.res_file_addr(), rel(STR_BUBBLE_FOG2) as u32);
    let mut fog2_pair = GuestLocal::new([*fog2_animation, fog2_clip]);
    call5(
        ANM_CHR_CREATE,
        bubble.fog2_anm_chr_addr(),
        ((fog2_pair.as_mut_ptr().add(0) as *mut u32)) as u32,
        ((fog2_pair.as_mut_ptr().add(1) as *mut u32)) as u32,
        bubble.heap_alloc_addr(),
        0,
    );
    let mut fog2_clip_store = GuestLocal::new([fog2_clip]);
    call4(
        ANM_CHR_SET_ANM,
        bubble.fog2_anm_chr_addr(),
        bubble.fog2_mdl_addr(),
        fog2_clip_store.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        bubble.fog2_mdl_addr(),
        bubble.fog2_anm_chr_addr(),
    );

    let fog2_node = call2(RES_FILE_GET_RES_ANM_TEX_SRT, bubble.res_file_addr(), rel(STR_BUBBLE_FOG2) as u32);
    bubble.set_anm_tex_srt_res(fog2_node);
    let mut fog2_pair2 = GuestLocal::new([*fog2_animation, fog2_node]);
    call6(
        ANM_TEX_SRT_CREATE,
        bubble.fog2_anm_tex_addr(),
        ((fog2_pair2.as_ptr().add(0) as *const u32)) as u32,
        ((fog2_pair2.as_ptr().add(1) as *const u32)) as u32,
        bubble.heap_alloc_addr(),
        0,
        1,
    );
    let mut node_store3 = GuestLocal::new([bubble.anm_tex_srt_res()]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        bubble.fog2_anm_tex_addr(),
        bubble.fog2_mdl_addr(),
        node_store3.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        bubble.fog2_mdl_addr(),
        bubble.fog2_anm_tex_addr(),
    );

    // Eight tail segments, each a holder plus its attribute holder.
    for i in 0..8usize {
        let matrix = bubble.tail_slots_addr() as usize + i * 0x88;
        let attribute = actor + 0x744 + i * 0x88;
        let tail_animation = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, bubble.res_file_addr(), rel(STR_BUBBLE_TAIL) as u32));
        call6(
            MDL_CREATE,
            matrix as u32,
            ((tail_animation.as_ptr() as *const u32)) as u32,
            bubble.heap_alloc_addr(),
            0x224,
            1,
            0,
        );
        let tail_node =
            call2(RES_FILE_GET_RES_ANM_TEX_SRT, bubble.res_file_addr(), rel(STR_BUBBLE_TAIL) as u32);
        let mut tail_pair = GuestLocal::new([*tail_animation, tail_node]);
        call6(
            ANM_TEX_SRT_CREATE,
            attribute as u32,
            ((tail_pair.as_ptr().add(0) as *const u32)) as u32,
            ((tail_pair.as_ptr().add(1) as *const u32)) as u32,
            bubble.heap_alloc_addr(),
            0,
            1,
        );
        let mut tail_store = GuestLocal::new([tail_node]);
        call5(
            ANM_TEX_SRT_SET_ANM,
            attribute as u32,
            matrix as u32,
            tail_store.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_1) as f64,
            matrix as u32,
            attribute as u32,
        );
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, bubble.heap_alloc_addr());
}

/// Refreshes the body model's transform from the bubble's position and angles and records
/// body_world_pos; the two fog models are then rebuilt from that position lowered by 24 units, with
/// the fade bytes applied to their colours.
///
/// # Original
/// - Ghidra: `FUN_80a2e450` at `0x80A2E450` (704 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e450_FUN_80a2e450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB44`, `+0xB48`, `+0xB4C`, commits the three matrices and patches
/// the node colour/alpha of `+0x58C` and `+0x5CC`.
///
/// # Safety
/// The model at `+0x548` and its three holders must be live.
///
/// # Confidence
/// high - every matrix call, angle store and offset is literal; the node-matrix
/// words are read at the same indices the export uses.
pub unsafe fn podoboo_update_bubble_matrices_80a2e450(actor: usize) {
    let bubble = DaEnBubble::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([body.pos().x(), body.pos().y(), body.pos().z()]);
    rebuild_bubble_matrix(actor, &mut position, 0x54C);

    let mut node_matrix = GuestLocal::new([0u32; 12]);
    call1(BMDL_GET_RES_MDL, bubble.body_mdl_addr());
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        bubble.body_mdl_addr(),
        0,
        node_matrix.as_mut_ptr() as u32,
    );
    let x = node_matrix[3];
    let y = node_matrix[7];
    let z = node_matrix[11];
    bubble.body_world_pos().set_x(f32::from_bits(x));
    bubble.body_world_pos().set_y(f32::from_bits(y));
    bubble.body_world_pos().set_z(f32::from_bits(z));

    let drop = ro_f32(F_24);
    let mut second = GuestLocal::new([float_from_bits(x), float_from_bits(y), float_from_bits(z) - drop]);
    rebuild_bubble_matrix(actor, &mut second, 0x58C);
    let patch_a = ((bubble.fog_alpha() as u16) & 0xFF) as u32;
    platform::in_frame(rel(0x80A2_E710u32), || podoboo_patch_tev_color_low_byte_80a2e710(actor, bubble.fog_mdl_addr() as usize, 2, patch_a));

    let mut third = GuestLocal::new([float_from_bits(x), float_from_bits(y), float_from_bits(z) - drop]);
    rebuild_bubble_matrix(actor, &mut third, 0x5CC);
    let patch_b = (bubble.fog2_alpha() & 0xFF) as u32;
    platform::in_frame(rel(0x80A2_E710u32), || podoboo_patch_tev_color_low_byte_80a2e710(actor, bubble.fog2_mdl_addr() as usize, 2, patch_b));
}

/// Replaces the low byte of each material colour in a model holder with the given patch value, for
/// the given attribute. The actor argument is not used.
///
/// # Original
/// - Ghidra: `FUN_80a2e710` at `0x80A2E710` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e710_FUN_80a2e710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose node list is patched; only used as the pass-through
///   first argument of the two helpers.
/// * `holder` - model/matrix holder (`+0x58C` or `+0x5CC`).
/// * `mode` - attribute id handed to both the colour reader and writer.
/// * `patch` - replacement for the high colour byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one packed colour word per node.
///
/// # Safety
/// `holder` must be initialised and the node payload chain must be valid.
///
/// # Confidence
/// medium - the loop, the payload resolution and both helpers are literal; the
/// role of the unused `this` argument is not established by the export.
pub unsafe fn podoboo_patch_tev_color_low_byte_80a2e710(this: usize, holder: usize, mode: u32, patch: u32) {
    // observed: the export forwards `this` to neither helper; it is kept so the
    // signature matches the two call sites in [`podoboo_update_bubble_matrices_80a2e450`].
    let _ = this;
    let mut handle = GuestLocal::new([call1(BMDL_GET_RES_MDL, holder as u32)]);
    let mut index = 0u32;
    while index < call1(RES_MDL_GET_RES_MAT_NUM_ENTRIES, handle.as_mut_ptr() as u32) {
        let node = call2(BMDL_GET_RES_MAT, holder as u32, index) as usize;
        let payload = if platform::read_u32(node + 0x3C) == 0 {
            0
        } else {
            node + platform::read_u32(node + 0x3C) as usize
        } + 0x20;

        let mut node_ref = GuestLocal::new([payload as u32]);
        let mut colour = GuestLocal::new([0u32]);
        call3(
            RES_MAT_TEV_COLOR_GX_GET_TEV_COLOR,
            node_ref.as_mut_ptr() as u32,
            mode,
            colour.as_mut_ptr() as u32,
        );
        // `stb r30,0xf(r1)`: the patch replaces the word's last (low) byte.
        let value = (colour[0] & 0xFFFF_FF00) | (patch & 0xFF);
        let mut out = GuestLocal::new([value]);
        call5(
            BMDL_SET_TEV_COLOR,
            holder as u32,
            index,
            mode,
            out.as_mut_ptr() as u32,
            0,
        );
        index += 1;
    }
}

/// Refreshes each live tail segment: builds its transform from its stored position and the angles
/// the position helper produces, then commits the transform and its scale.
///
/// # Original
/// - Ghidra: `FUN_80a2e7e0` at `0x80A2E7E0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e7e0_FUN_80a2e7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `actor` - the live `bubble` actor (`r3`, `mr r30,r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Commits the matrix and angle block of every live slot (`+0x788 == 1`).
///
/// # Safety
/// Every live slot and its holders must be initialised.
///
/// # Confidence
/// high - the loop bound, the live test and all six matrix calls are literal;
/// the three angles are explicitly zeroed in the export.
pub unsafe fn podoboo_update_live_tail_matrices_80a2e7e0(actor: usize) {
    let bubble = DaEnBubble::at(actor);
    for i in 0..8usize {
        let slot = actor + i * 0x88;
        let matrix = bubble.tail_slots_addr() as usize + i * 0x88;
        let angles_holder = actor + 0x77C + i * 0x88;
        if BubbleTail::at(slot).live() == 1 {
            let mut position = GuestLocal::new([
                BubbleTail::at(slot).pos_x(),
                BubbleTail::at(slot).pos_y(),
                BubbleTail::at(slot).pos_z(),
            ]);
            let mut angles = GuestLocal::new([0u16; 3]);
            call3(
                D_ACTOR_CHANGE_POS_ANGLE,
                position.as_mut_ptr() as u32,
                angles.as_mut_ptr() as u32,
                1,
            );
            let mut matrix_out = GuestLocal::new([0u32; 12]);
            call4_f64x3(
                PSMTX_TRANS,
                position[0] as f64,
                position[1] as f64,
                position[2] as f64,
                matrix_out.as_mut_ptr() as u32,
            );
            let mut yaw = GuestLocal::new([angles[1]]);
            call2(M_MTX_YROT_M, matrix_out.as_mut_ptr() as u32, yaw.as_mut_ptr() as u32);
            let mut roll = GuestLocal::new([angles[0]]);
            call2(M_MTX_XROT_M, matrix_out.as_mut_ptr() as u32, roll.as_mut_ptr() as u32);
            let mut pitch = GuestLocal::new([angles[2]]);
            call2(M_MTX_ZROT_M, matrix_out.as_mut_ptr() as u32, pitch.as_mut_ptr() as u32);
            call2(SCN_LEAF_SET_LOCAL_MTX, matrix as u32, matrix_out.as_mut_ptr() as u32);
            call2(SCN_LEAF_SET_SCALE, matrix as u32, angles_holder as u32);
            call2(SCN_LEAF_CALC, matrix as u32, 0);
        }
    }
}

/// Releases the transform holder of each live tail segment by calling its class release slot.
///
/// # Original
/// - Ghidra: `FUN_80a2e8f0` at `0x80A2E8F0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e8f0_FUN_80a2e8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual slot `+0x14` of each live `+0x704` holder.
///
/// # Safety
/// Every live holder and its vtable must be valid.
///
/// # Confidence
/// high - the loop, the live test and the slot are literal.
pub unsafe fn podoboo_call_virtual_14_on_live_tail_models_80a2e8f0(actor: usize) {
    for i in 0..8usize {
        let slot = actor + i * 0x88;
        if BubbleTail::at(slot).live() == 1 {
            let holder = slot + 0x704;
            call1(vmethod(holder, 0, 0x14), holder as u32);
        }
    }
}

/// Releases the five model and animation holders of the bubble, calling each one's release routine.
///
/// # Original
/// - Ghidra: `FUN_80a2ede0` at `0x80A2EDE0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ede0_FUN_80a2ede0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Invokes `+0x14` on `+0x610`, `+0x63C`, `+0x668` and `+0x1C` on `+0x58C`,
/// `+0x5CC`.
///
/// # Safety
/// All five holders and their vtables must be valid.
///
/// # Confidence
/// high - the five slots and their offsets are literal.
pub unsafe fn podoboo_play_bubble_anims_80a2ede0(actor: usize) {
    let bubble = DaEnBubble::at(actor);
    call1(vmethod(bubble.body_anm_tex_addr() as usize, 0, 0x14), bubble.body_anm_tex_addr());
    call1(vmethod(bubble.fog_mdl_addr() as usize, 0, 0x1C), bubble.fog_mdl_addr());
    call1(vmethod(bubble.fog2_mdl_addr() as usize, 0, 0x1C), bubble.fog2_mdl_addr());
    call1(vmethod(bubble.fog_anm_tex_addr() as usize, 0, 0x14), bubble.fog_anm_tex_addr());
    call1(vmethod(bubble.fog2_anm_tex_addr() as usize, 0, 0x14), bubble.fog2_anm_tex_addr());
}

/// Advances the fade while fade_active is set: fade_ramp rises each frame and clamps at its top;
/// fog_alpha steps down to zero while fog2_alpha is held at zero, then fog2_alpha steps up to full
/// while fog_alpha is held at zero.
///
/// # Original
/// - Ghidra: `FUN_80a2ee70` at `0x80A2EE70` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ee70_FUN_80a2ee70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB64`, `+0xB68`, `+0xB6A`, `+0xB78` and `+0xB7A`.
///
/// # Safety
/// `actor` must be live through `+0xB7A`.
///
/// # Confidence
/// high - every bound and store is literal; the signed / unsigned compares are
/// preserved exactly.
pub unsafe fn podoboo_step_fade_alphas_80a2ee70(actor: usize) {
    let bubble = DaEnBubble::at(actor);
    if bubble.fade_active() == 0 {
        return;
    }

    let ramp = bubble.fade_ramp().wrapping_add(0x1000);
    bubble.set_fade_ramp(ramp);
    if ramp > 0x7FFF {
        bubble.set_fade_ramp(0x8000);
        bubble.set_fade_active(0);
        bubble.set_fog_alpha(0);
        bubble.set_fog2_alpha(0xFF);
    }
    bubble.set_fade_ramp_copy(bubble.fade_ramp());

    if bubble.fade_ramp() < 0x4001 {
        bubble.set_fog2_alpha(0);
        let next = bubble.fog_alpha() - 0x40;
        bubble.set_fog_alpha(next as i16);
        if next >= 0 {
            return;
        }
        bubble.set_fog_alpha(0);
        return;
    }

    bubble.set_fog_alpha(0);
    let up = bubble.fog2_alpha().wrapping_add(0x40);
    bubble.set_fog2_alpha(up);
    if up < 0xFF {
        return;
    }
    bubble.set_fog2_alpha(0xFF);
}

/// Counts spawn_cooldown down and, when it reaches zero, reseeds it and activates the first free
/// tail segment at the bubble's position with a random x offset and the segment's start scale.
///
/// # Original
/// - Ghidra: `FUN_80a2e970` at `0x80A2E970` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e970_FUN_80a2e970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawner; `+0xB50` is a three-frame cooldown, the eight slots
///   start at `+0x770` with a `0x88` stride and their flag sits at `+0x788`.
///
/// # Side effects
/// Counts the cooldown down, or takes the first free slot: sets its flag, writes
/// `x - 4.0 + rand(8)` and the raw `y`/`z` words of the spawner, then the
/// uniform `1.2` scale.
///
/// # Safety
/// The eight slots must be inside the actor allocation.
///
/// # Confidence
/// high - the cooldown, the eight-iteration loop, the stride, the raw `y`/`z`
/// word copies and the `2^52` unsigned conversion are literal; `0x800B2EE0` is
/// treated as a `0..n-1` PRNG because only its range is provable.
pub unsafe fn podoboo_try_spawn_tail_segment_80a2e970(this: usize) {
    let bubble = DaEnBubble::at(this);
    let body = DBaseActor::at(this);
    let cooldown = bubble.spawn_cooldown();
    if cooldown != 0 {
        bubble.set_spawn_cooldown(cooldown - 1);
        return;
    }
    bubble.set_spawn_cooldown(3);

    let inset = ro_f32(F_4);
    let scale = ro_f32(F_1_2);
    for slot in 0..8usize {
        let base = this + slot * 0x88;
        if BubbleTail::at(base).live() != 0 {
            continue;
        }
        BubbleTail::at(base).set_live(1);

        // observed: `0x800B2EE0(8)` feeds the `2^52` unsigned conversion.
        let jitter = call1(D_GAME_COM_RND_INT, 8);
        BubbleTail::at(base).set_pos_x((body.pos().x() - inset) + jitter as f32);
        BubbleTail::at(base).set_pos_y(body.pos().y());
        BubbleTail::at(base).set_pos_z(body.pos().z());
        BubbleTail::at(base).set_scale_x(scale);
        BubbleTail::at(base).set_scale_y(scale);
        BubbleTail::at(base).set_scale_z(scale);
        return;
    }
}

/// Ticks each live tail segment: it calls the segment's animation update, lowers its countdown by a
/// fixed step, mirrors the countdown into scale_y and scale_z while it stays above zero, and
/// otherwise switches the segment off.
///
/// # Original
/// - Ghidra: `FUN_80a2ea60` at `0x80A2EA60` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ea60_FUN_80a2ea60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; slot `i` starts at `+0x744 + 0x88 * i` and its state
///   word at `+0x788 + 0x88 * i`.
///
/// # Side effects
/// Per live slot: dispatches vtable slot `+0x14`, subtracts `0.06` from the
/// `+0x77C` countdown, mirrors it into `+0x780`/`+0x784` while positive and
/// clears the `u16` state otherwise.
///
/// # Safety
/// Each live slot's vtable word must be valid; the receiver of the dispatch is
/// the slot itself.
///
/// # Confidence
/// high - the literal `8` bound, the `0x88` stride, the `0x14` slot, the `0.06`
/// step and the `0.0` test are literal; the two `psq_st` words are `f30`/`f31`
/// saves. The mirrored stores re-read `+0x77C` in the stream, which is the same
/// word that was just written.
pub unsafe fn podoboo_tick_live_tail_segments_80a2ea60(this: usize) {
    let floor = ro_f32(F_0);
    let step = ro_f32(F_0_06);

    let mut i: usize = 0;
    while i != 8 {
        let slot = this + 0x744 + 0x88 * i;
        let base = this + 0x88 * i;
        if BubbleTail::at(base).live() == 1 {
            w131_vt(slot, 0x14);
            let t = BubbleTail::at(base).scale_x() - step;
            BubbleTail::at(base).set_scale_x(t);
            // observed: `fcmpo` + `cror 2,0,2` + `bne` is `!(t <= floor)`, true for NaN.
            if !(t <= floor) {
                BubbleTail::at(base).set_scale_y(t);
                BubbleTail::at(base).set_scale_z(t);
            } else {
                BubbleTail::at(base).set_live(0);
            }
        }
        i += 1;
    }
}

// --- 133b.10 `0x80A2EC00` `Wm_en_magmawave` contact band ---------------------

/// Checks whether the chosen height lies in the band between the bubble's two band heights; if so
/// it spawns the magma-wave effect there and plays a stage sound, with a player sound added in the
/// other case.
///
/// # Original
/// - Ghidra: `FUN_80a2ec00` at `0x80A2EC00` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ec00_FUN_80a2ec00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the band owner; `+0xAC` x, `+0xB0`/`+0xBC` the two band heights,
///   `+0x38F` the record kind byte.
///
/// # Side effects
/// Spawns effect `0x80B3C378` (`"Wm_en_magmawave"`), issues one of two stage
/// sound ids and, on the low arm, one player sound at `0x1D0`.
///
/// # Safety
/// `0x8042A100`, `0x80429DD0` and `0x80429D5C` are `main.dol` globals; the
/// record table and the player-SE manager must be initialised.
///
/// # Confidence
/// medium - the min/max selection, both band arms and the two sound ids are
/// literal in the export; the two manager field roles (`+0x9002C`,
/// `+0x8FEC4`) live in `main.dol` and are `// inferred:`.
pub unsafe fn podoboo_spawn_magmawave_if_surface_crossed_80a2ec00(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let upper = body.pos().y();
    let lower = body.prev_pos().y();
    let band_low = if lower < upper { lower } else { upper };

    let mut position = GuestLocal::new([body.pos().x().to_bits(), band_low.to_bits()]);
    let mut scratch_a = GuestLocal::new([0u32; 2]);
    let mut scratch_b = GuestLocal::new([0u32; 2]);
    let mut candidate = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let kind = call6(
        D_WATER_MANAGER_QUERY_POSITION,
        platform::read_u32(0x8042_A100),
        position.as_mut_ptr() as u32,
        scratch_a.as_mut_ptr() as u32,
        ((candidate.as_mut_ptr() as *mut f32)) as u32,
        scratch_b.as_mut_ptr() as u32,
        act.layer() as u32,
    ) as u8;

    let mut flags = if kind == 1 { 1u32 } else { 0 };

    // inferred: `0x80429DD0 + 0x9002C` is a mode byte and `+0x8FEC4` a height.
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let mut mode_height = 0.0f32;
    if platform::read_u8(stage + 0x9002C) == 3 {
        mode_height = read_f32(stage + 0x8FEC4);
        flags |= 2;
    }

    if flags == 2 {
        *candidate = mode_height;
    } else if flags == 3 && *candidate <= mode_height {
        *candidate = mode_height;
    }
    if flags == 0 {
        return;
    }

    let inside = (lower <= *candidate && *candidate < upper)
        || (upper <= *candidate && *candidate < lower);
    if !inside {
        return;
    }

    let mut effect = GuestLocal::new([
        body.pos().x().to_bits(),
        candidate.to_bits(),
        ro_f32(F_6500).to_bits(),
    ]);
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_MAGMAWAVE),
        0,
        effect.as_mut_ptr() as u32,
        0,
        0,
    );

    if lower <= *candidate && *candidate < upper {
        // observed: the `bc <= cand < b0` arm is the higher sound id.
        let _ = w151_effect_xy(body.pos().x(), body.pos().y(), stage as u32, 17);
    } else {
        // observed 0x80A2ED88: `lfs f2,0xb0(r30)` - the sound sits at the
        // actor's own height in both arms, not at the candidate.
        let _ = w151_effect_xy(body.pos().x(), body.pos().y(), stage as u32, 16);
        let mut point = GuestLocal::new([0u32; 2]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(0x8042_9D5C),
            0x1D0,
            point.as_ptr() as u32,
            0,
        );
    }
}

// --- 136b.9 `0x80A2EB40` `daEnBubble_c` water probe --------------------------

/// Returns 1 when the point dy above the bubble's position is in water: the collision scan is tried
/// first, and otherwise the stage's water surface must be above that point.
///
/// # Original
/// - Ghidra: `FUN_80a2eb40` at `0x80A2EB40` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2eb40_FUN_80a2eb40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBubble_c` actor; `+0xAC`/`+0xB0` the probe origin and
///   `+0x38F` the ground kind byte.
/// - `dy`: the y offset added to `+0xB0` (its only caller passes `20.0`).
///
/// # Returns
/// `1` when the probe hits water, `0` otherwise.
///
/// # Side effects
/// One collision scan; no writes.
///
/// # Safety
/// `0x8042A100` and `0x80429DD0` are `main.dol` globals; the record manager and
/// the stage object must be initialised.
///
/// # Confidence
/// medium - the two stores, both gates and the strict `<` are literal; the
/// manager record layout and the two stage fields are `// inferred:` from the
/// neighbouring [`podoboo_spawn_magmawave_if_surface_crossed_80a2ec00`].
pub unsafe fn podoboo_is_point_in_water_80a2eb40(this: usize, dy: f32) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let y = body.pos().y() + dy;
    let mut position = GuestLocal::new([body.pos().x().to_bits(), y.to_bits()]);

    let mut scratch_a = GuestLocal::new([0u32; 2]);
    let mut scratch_b = GuestLocal::new([0u32; 2]);
    let mut candidate = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let kind = call6(
        D_WATER_MANAGER_QUERY_POSITION,
        platform::read_u32(0x8042_A100),
        position.as_mut_ptr() as u32,
        scratch_a.as_mut_ptr() as u32,
        ((candidate.as_mut_ptr() as *mut f32)) as u32,
        scratch_b.as_mut_ptr() as u32,
        act.layer() as u32,
    ) as u8;

    if kind == 1 {
        return 1;
    }

    // inferred: `+0x9002C` is the stage water mode and `+0x8FEC4` the surface.
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    if platform::read_u8(stage + 0x9002C) != 3 {
        return 0;
    }
    // `fcmpo surface, y; ble -> 0`: 1 while the surface is above the probe.
    if read_f32(stage + 0x8FEC4) > body.pos().y() + dy {
        1
    } else {
        0
    }
}
