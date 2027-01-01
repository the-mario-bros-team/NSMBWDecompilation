//! Module for daEnMouse_c, the mouse enemy: a dEn_c-derived actor of 0x5D8 bytes that loads g3d/mouse.brres and its mouse node.
//! It holds a model at 0x548, a clip animator at 0x588 and a heap at 0x528, and is built by da_en_mouse_c_class_init.
//! States are StateID_Walk, StateID_Turn, StateID_PanicRun, StateID_PanicTurn and StateID_Slave, switched through the state vtable.
//! Walk, Turn and PanicTurn are chosen from the facing side and the sensor word at 0x274 and the chain record.
//! Slave follows a partner mouse found through the two chain slots and copies its facing.
//! Start reading at da_en_mouse_c_class_init, then mouse_create_model_and_clip_80acace0 (model load), then the da_en_mouse_execute_state_* functions.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl8042C1B0, Tbl80B30628};
use crate::game::layouts::{ChainNode};
use crate::game::layouts::{DBaseActor};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaEnMouse};
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DEn, MouseContact};

/// `dActor_c::HasamareBgCheck( void )`.
const D_ACTOR_HASAMARE_BG_CHECK: usize = 0x8006_5110;
/// `dEn_c::Normal_VsPlHitCheck( dCc_c*, dCc_c* )`.
const D_EN_NORMAL_VS_PL_HIT_CHECK: usize = 0x8009_5C20;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = EN114_DAT_80B30648;
const F_1: usize = EN114_DAT_80B30644;
const F_0_5: usize = EN114_DAT_80B30720;
const F_2: usize = EN114_DAT_80B30698;
const F_0_2: usize = EN114_DAT_80B306B0;
const F_264: usize = W130_DAT_80B30728;
const STATE_PANIC_TURN: u32 = W130_TOKEN_80B76178;
const STATE_PANIC_RUN: u32 = W130_TOKEN_80B76138;
const STATE_TURN: u32 = W130_TOKEN_80B760B8;
const STATE_WALK: u32 = W131_TOKEN_80B76078;
const STR_MOUSE: usize = EN114_STR_80B5A318;
const STR_G3D_MOUSE_BRRES: usize = EN114_STR_80B5A308;
const STATE_WALK_2: usize = EN114_STR_80B76078;
const STATE_TURN_2: usize = EN114_STR_80B760B8;
const STATE_PANIC_RUN_2: usize = EN114_STR_80B76138;
const STATE_PANIC_TURN_2: usize = EN114_STR_80B76178;
const F_5500: usize = EN114_DAT_80B306E8;
const STATE_SLAVE: usize = EN114_STR_80B760F8;
const F_1_2: usize = EN114_DAT_80B306A0;
const STATE_SLAVE_2: u32 = W141_MSG_80B760F8;


/// Starts the walk clip at the normal rate and sets the horizontal speed from the facing side.
///
/// # Original
/// - Ghidra: `FUN_80acc4b0` at `0x80ACC4B0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc4b0_FUN_80acc4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse-family actor.
///
/// # Side effects
/// Binds clip `0` through [`mouse_play_clip_at_rate_blend_80acadd0`] and writes `+0xE8`.
///
/// # Safety
/// `this` must be live with the three holders bound.
///
/// # Confidence
/// high - the clip index, both blend constants and the per-side table are
/// literal.
pub unsafe fn da_en_mouse_initialize_state_walk(this: usize) {
    platform::in_frame(rel(0x80AC_ADD0u32), || mouse_play_clip_at_rate_blend_80acadd0(
        ro_f32(F_0) as f64,
        ro_f32(F_1) as f64,
        this,
        0,
        0,
    ));
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(rel(F_0_5) + side * 4)));
}

/// Starts the run clip and sets the horizontal speed to plus or minus a fixed run speed by facing.
///
/// # Original
/// - Ghidra: `FUN_80accb80` at `0x80ACCB80` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accb80_FUN_80accb80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse-family actor.
///
/// # Side effects
/// Binds clip `1` through [`mouse_play_clip_at_rate_blend_80acadd0`] and writes `+0xE8` with the sign of
/// the side byte.
///
/// # Safety
/// `this` must be live with the three holders bound.
///
/// # Confidence
/// high - the clip index and the sign flip are literal.
pub unsafe fn da_en_mouse_initialize_state_panic_run(this: usize) {
    platform::in_frame(rel(0x80AC_ADD0u32), || mouse_play_clip_at_rate_blend_80acadd0(
        ro_f32(F_0) as f64,
        ro_f32(F_1) as f64,
        this,
        1,
        0,
    ));
    let speed = ro_f32(F_2);
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
    }
}

/// Starts the run clip, stops horizontal speed and flips the facing.
///
/// # Original
/// - Ghidra: `FUN_80accdb0` at `0x80ACCDB0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accdb0_FUN_80accdb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse-family actor.
///
/// # Side effects
/// Binds clip `1`, writes `+0xE8` and toggles `+0x348`.
///
/// # Safety
/// `this` must be live with the three holders bound.
///
/// # Confidence
/// high - every store is literal.
pub unsafe fn da_en_mouse_initialize_state_panic_turn(this: usize) {
    platform::in_frame(rel(0x80AC_ADD0u32), || mouse_play_clip_at_rate_blend_80acadd0(
        ro_f32(F_0) as f64,
        ro_f32(F_1) as f64,
        this,
        1,
        0,
    ));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(ro_f32(F_0_2));
    crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
}

/// Per-frame walk step: plays the direction sound, advances the animation holder, turns toward the
/// swing target, clamps and restores the x position around the base steps, and switches to panic or
/// turn states based on the chain and sensor checks.
///
/// # Original
/// - Ghidra: `FUN_80acc520` at `0x80ACC520` (492 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acc520_FUN_80acc520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Huhu actor; `+0xAC` is the position x, `+0x102` the swing
///   angle, `+0x348` the direction byte, `+0x5D0` the swing table, `+0x5D4` an
///   animation counter and `+0x548` the model holder.
///
/// # Side effects
/// Requests sound `0x1E7` at the actor position, writes the swing entry,
/// clamps the x floor to 264 while the frame runs and restores the original
/// value afterwards, and raises one of the three state tokens based on the
/// sibling predicates.
///
/// # Safety
/// The sound manager at `0x80429D5C`, the `+0x548` vtable and the `+0x1EC`
/// object must be live.
///
/// # Confidence
/// high - the clamp/restore pair, the counter arm and all three token branches
/// are literal.
pub unsafe fn da_en_mouse_execute_state_walk(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mouse = DaEnMouse::at(this);
    let id = FBase::at(this).id();
    let mut record = GuestLocal::new([0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, record.as_mut_ptr() as u32, DBaseActor::at(this).pos().addr);
    call6(
        W130_FN_80198870,
        platform::read_u32(W130_PTR_80429D5C),
        0x1E7,
        id,
        record.as_ptr() as u32,
        1,
        0,
    );

    let vtable = mouse.mdl() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x548) as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    // 0x80ACC5B4: the swing entry selected by the direction byte.
    let x = pos.x();
    let index = DActor::at(this).facing() as usize;
    DBaseActor::at(this).angle().set_y((DaEnMouse::at(this).arr_5d0(index)) as i16);
    let mut clamped = false;
    if x <= ro_f32(F_264) {
        pos.set_x(ro_f32(F_264));
        clamped = true;
    }

    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let flag = call1(D_BC_IS_FOOT, DActor::at(this).bc().addr);
    call2(rel(W130_FN_80ACAE70), this as u32, flag);
    if flag != 0 {
        let counter = mouse.anim_counter();
        DBaseActor::at(this).speed().set_y(ro_f32(F_0_2));
        if counter != 0xFFFF {
            mouse.set_anim_counter(counter + 1);
        }
    }
    call2(
        D_BC_CHECK_HEAD,
        DActor::at(this).bc().addr,
        DActor::at(this).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);
    if clamped {
        pos.set_x(x);
    }

    call1(rel(W130_FN_80ACB200), this as u32);
    call1(rel(W130_FN_80ACB330), this as u32);
    let mut side = GuestLocal::new([0u32; 1]);
    if call2(rel(W130_FN_80ACB280), this as u32, side.as_mut_ptr() as u32) != 0 {
        if DActor::at(this).facing() as u32 == side[0] {
            w130_state_call(this, rel(STATE_PANIC_TURN));
        } else {
            w130_state_call(this, rel(STATE_PANIC_RUN));
        }
    } else if call2(
        rel(W130_FN_80ACB430),
        this as u32,
        DActor::at(this).facing() as u32,
    ) != 0
    {
        w130_state_call(this, rel(STATE_TURN));
    }
}

/// Per-frame turn step: runs the base steps with the x position clamped, flips the facing when the
/// chain reports a side change, and otherwise turns toward the swing target and returns to walk
/// when the turn completes.
///
/// # Original
/// - Ghidra: `FUN_80acc740` at `0x80ACC740` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc740_FUN_80acc740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x548` is a sub-object, `+0x1EC` the body object,
///   `+0xAC` the height, `+0x348` the side byte, `+0x5D0` the two-entry `s16`
///   target table and `+0x274` a node handle.
///
/// # Side effects
/// Runs the base steps with `+0xAC` raised to `264.0`, advances the state, then
/// restores the height and dispatches the "flip side" or "turn" token.
///
/// # Safety
/// The actor, its `+0x548` sub-object and the body object must be live.
///
/// # Confidence
/// medium - every call and store is literal; the role of `+0x5D0` and the
/// `+0x1EC` body object is inferred from the call shapes.
pub unsafe fn da_en_mouse_execute_state_turn(this: usize) {
    let pos = DBaseActor::at(this).pos();
    w131_vt(this + 0x548, 0x1C);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    // 0x80ACC78C: lift the actor for the nested calls, then restore it.
    let saved = pos.x();
    let mut clamped = false;
    if saved <= ro_f32(F_264) {
        pos.set_x(ro_f32(F_264));
        clamped = true;
    }

    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let body = call1(D_BC_IS_FOOT, DActor::at(this).bc().addr) as usize;
    call2(rel(W131_FN_80ACAE70), this as u32, body as u32);
    if body != 0 {
        DBaseActor::at(this).speed().set_y(ro_f32(F_0_2));
    }
    call2(
        D_BC_CHECK_HEAD,
        DActor::at(this).bc().addr,
        DActor::at(this).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);
    if clamped {
        pos.set_x(saved);
    }

    call1(rel(W131_FN_80ACB200), this as u32);
    call1(rel(W131_FN_80ACB330), this as u32);

    let mut side_out = GuestLocal::new([0u32; 1]);
    if call2(
        rel(W131_FN_80ACB280),
        this as u32,
        side_out.as_mut_ptr() as u32,
    ) != 0
    {
        // 0x80ACC828: `xoris r0,r3,1` flips the low bit of the side byte.
        let side = DActor::at(this).facing();
        if side as u32 != side_out[0] {
            DActor::at(this).set_facing(side ^ 1);
        }
        w130_state_call(this, rel(STATE_PANIC_TURN));
    } else {
        // 0x80ACC860: `lha` from the two-entry table indexed by the side byte.
        let index = DActor::at(this).facing() as usize;
        let target = read_i16(this + 0x5D0 + index * 2);
        if call3(
            S_LIB_CHASE_ANGLE,
            (this + 0x102) as u32,
            target as i32 as u32,
            0x400,
        ) != 0
        {
            w130_state_call(this, rel(STATE_WALK));
        }
    }
}

// --- 127b.10 `0x80ACCE20` learner walk step ---------------------------------

/// Per-frame panic turn step: runs the base steps with the x position clamped, switches to panic
/// turn when the chain record matches the facing, and switches to panic run when the angle step
/// reports done.
///
/// # Original
/// - Ghidra: `FUN_80acce20` at `0x80ACCE20` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acce20_FUN_80acce20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x5D0` the per-facing
///   turn limit, `+0xEC` the vertical speed.
///
/// # Side effects
/// May write `+0xAC`, `+0xEC`, and switch the state through vtable `+0xD4`.
///
/// # Safety
/// The `+0x548` holder, the `+0x1EC` ground slot and the vtable must be live.
///
/// # Confidence
/// high - the `fcmpo` clamp pair, the ground branch and both token switches are
/// literal; the callee roles come from the ledger.
pub unsafe fn da_en_mouse_execute_state_panic_turn(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let holder = this + 0x548;
    call1(vmethod(holder, 0, 0x1C), holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let x = pos.x();
    let clamped = x <= ro_f32(F_264);
    if clamped {
        pos.set_x(ro_f32(F_264));
    }

    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let ground = call1(D_BC_IS_FOOT, (this + 0x1EC) as u32);
    call2(rel(0x80AC_AE70), this as u32, ground);
    if ground != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0_2));
    }
    call2(
        D_BC_CHECK_HEAD,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);
    if clamped {
        pos.set_x(x);
    }

    call1(rel(0x80AC_B330), this as u32);
    let mut record = GuestLocal::new([0u32; 3]);
    if call2(rel(0x80AC_B280), this as u32, record.as_mut_ptr() as u32) != 0
        && crate::game::layouts::DActor::at(this as usize).facing() as u32 == record[0]
    {
        let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_PANIC_TURN));
    }

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let limit = read_i16(this + (facing << 1) + 0x5D0) as u32;
    if call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, limit, 0x400) != 0 {
        let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_PANIC_RUN));
    }
}

// --- 127b.13 `0x80ACCC00` learner breathe step ------------------------------

/// Per-frame panic run step: plays the running sound, advances the animation holder, turns toward
/// the swing target, runs the base steps with the x position clamped, and switches to panic turn
/// when the chain or sensor test says so.
///
/// # Original
/// - Ghidra: `FUN_80accc00` at `0x80ACCC00` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accc00_FUN_80accc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x5D0` the per-facing
///   turn limit, `+0x5F0` the variant word.
///
/// # Side effects
/// Emits one SE, advances the `+0x548` holder, writes `+0x102`, `+0xAC`,
/// `+0xEC`, and may switch the state through vtable `+0xD4`.
///
/// # Safety
/// The `+0x548` holder, `+0x1EC` slot and the vtable must be live.
///
/// # Confidence
/// high - the SE argument order, the clamp pair, the ground block and both
/// latch arms are literal in the stream.
pub unsafe fn da_en_mouse_execute_state_panic_run(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mut position = GuestLocal::new([0u8; 16]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call6(
        W145_FN_80198870,
        platform::read_u32(ENEMY_SOUND),
        0x1E8,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        1,
        0,
    );

    let holder = this + 0x548;
    call1(vmethod(holder, 0, 0x1C), holder as u32);

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((read_i16(this + (facing << 1) + 0x5D0) as u16) as i16);

    let x = pos.x();
    let clamped = x <= ro_f32(F_264);
    if clamped {
        pos.set_x(ro_f32(F_264));
    }

    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let ground = call1(D_BC_IS_FOOT, (this + 0x1EC) as u32);
    call2(rel(0x80AC_AE70), this as u32, ground);
    if ground != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0_2));
    }
    call2(
        D_BC_CHECK_HEAD,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);
    if clamped {
        pos.set_x(x);
    }

    call1(rel(0x80AC_B330), this as u32);
    let mut record = GuestLocal::new([0u32; 2]);
    if call2(rel(0x80AC_B280), this as u32, record.as_mut_ptr() as u32) == 0 {
        if call2(rel(W145_FN_80ACB430), this as u32, facing as u32) != 0 {
            let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_PANIC_TURN));
        }
    } else if facing as u32 == record[0] {
        let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_PANIC_TURN));
    }
}

// --- 127b.15 `0x80AC C8F0` learner co-op follower step ----------------------

/// Follower step: when the mouse has a chain record it takes the facing from it and switches to
/// panic turn; otherwise it follows a partner mouse, plays the matching sound, switches the clip
/// when the partner's clip differs, copies the partner's facing, runs the base steps, sets the side
/// flag from the sensor word and turns toward the swing target.
///
/// # Original
/// - Ghidra: `FUN_80acc8f0` at `0x80ACC8F0` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc8f0_FUN_80acc8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower actor; `+0x5C0` the partner id, `+0x348` the facing,
///   `+0x5D7` the clip byte, `+0x274` the flag word.
///
/// # Side effects
/// May emit one SE, switch the clip through `0x80ACADD0`, flip `+0x348`, and
/// write `+0xAC`, `+0xEC`, `+0x5D6` and `+0x102`.
///
/// # Safety
/// `this`, the partner actor and both `+0x394` sub-objects must be live.
///
/// # Confidence
/// medium - every offset, SE id and table address is literal, but the
/// `0x80B76078` token and the partner `+0x5D7` clip semantics are external.
pub unsafe fn da_en_mouse_execute_state_slave(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let mouse = DaEnMouse::at(this);
    let mut record = GuestLocal::new([0u32; 2]);
    if platform::in_frame(rel(0x80AC_B280u32), || mouse_try_become_head_of_stale_chain_slot_80acb280(this, record.as_mut_ptr() as usize)) != 0 {
        if crate::game::layouts::DActor::at(this as usize).facing() as u32 != record[0] {
            crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
        }
        let _ = w144_actor_vcall1(this as u32, 0xD4, rel(STATE_PANIC_TURN));
        return;
    }

    let other = platform::in_frame(rel(0x80AC_B000u32), || mouse_try_resolve_chain_member_80acb000(mouse.chain_head() as usize)) as usize;
    if other == 0 {
        return;
    }

    let sub = w141_vcall0(DActorMultiState::at(other).state_mgr_addr(), 0x28) as usize;
    if w141_vcall1(sub as u32, 0x14, rel(STATE_WALK)) != 0 {
        let mut position = GuestLocal::new([0u8; 16]);
        // observed 0x80ACC9B0 / 0x80ACC9B4: both words are read before the call.
        let owner = platform::read_u32(this);
        let sound = platform::read_u32(ENEMY_SOUND);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call6(
            W145_FN_80198870,
            sound,
            0x1E7,
            owner,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    } else {
        let sub = w141_vcall0(DActorMultiState::at(other).state_mgr_addr(), 0x28) as usize;
        if w141_vcall1(sub as u32, 0x14, rel(STATE_PANIC_RUN)) != 0 {
            let mut position = GuestLocal::new([0u8; 16]);
            // observed 0x80ACCA20 / 0x80ACCA24: both words are read before the call.
            let owner = platform::read_u32(this);
            let sound = platform::read_u32(ENEMY_SOUND);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                position.as_mut_ptr() as u32,
                (this + 0xAC) as u32,
            );
            call6(
                W145_FN_80198870,
                sound,
                0x1E8,
                owner,
                position.as_mut_ptr() as u32,
                0,
                0,
            );
        }
    }

    if mouse.clip_index() != DaEnMouse::at(other).clip_index() {
        call5_f64x2(
            rel(0x80AC_ADD0),
            ro_f32(F_0) as f64,
            ro_f32(F_1) as f64,
            this as u32,
            DaEnMouse::at(other).clip_index() as u32,
            0,
        );
    }

    let holder = this + 0x548;
    call1(vmethod(holder, 0, 0x1C), holder as u32);
    crate::game::layouts::DActor::at(this as usize).set_facing(DActor::at(other).facing());

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let x = pos.x();
    let clamped = x <= ro_f32(F_264);
    if clamped {
        pos.set_x(ro_f32(F_264));
    }

    call1(D_EN_EN_BG_CHECK_FOOT, this as u32);
    let ground = call1(D_BC_IS_FOOT, (this + 0x1EC) as u32);
    call2(rel(0x80AC_AE70), this as u32, ground);
    if ground != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ro_f32(F_0_2));
    }
    call2(
        D_BC_CHECK_HEAD,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(D_EN_EN_BG_CHECK_WALL, this as u32);

    let facing = crate::game::layouts::DActor::at(this as usize).facing();
    let mask = 0x15u32 << facing;
    mouse.set_side_flag(if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & mask == 0 {
            0
        } else {
            1
        });

    if clamped {
        pos.set_x(x);
    }

    let limit = DaEnMouse::at(this).arr_5d0_i16x2(facing as usize) as u32;
    call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, limit, 0x400);
}


/// Resets a state descriptor and, for a positive mode, releases it.
///
/// # Original
/// - Ghidra: `FUN_80acd5e0` at `0x80ACD5E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd5e0_FUN_80acd5e0.c`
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
pub unsafe fn s_f_state_virtual_id_da_en_mouse_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Same behaviour as the state descriptor reset: resets the descriptor and releases it for a
/// positive mode.
///
/// # Original
/// - Ghidra: `FUN_80acd640` at `0x80ACD640` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd640_FUN_80acd640.c`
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
/// Same as [`s_f_state_virtual_id_da_en_mouse_destruct`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_virtual_id_da_en_mouse_destruct`].
pub unsafe fn da_en_mouse_create_80acd640(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed state-descriptor address used by the mouse family.
///
/// # Original
/// - Ghidra: `FUN_80acd6a0` at `0x80ACD6A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd6a0_FUN_80acd6a0.c`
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
/// high - the single constant return is literal.
pub unsafe fn return_data_80357bf4_80acd6a0() -> u32 {
    0x8035_7BF4
}

/// Returns the second fixed state-descriptor address used by the mouse family.
///
/// # Original
/// - Ghidra: `FUN_80acd6b0` at `0x80ACD6B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd6b0_FUN_80acd6b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80357bb4_80acd6b0() -> u32 {
    0x8035_7BB4
}

/// Walks a chain of linked objects and returns the last object before the first link that reports
/// ready.
///
/// # Original
/// - Ghidra: `FUN_80acd7a0` at `0x80ACD7A0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd7a0_FUN_80acd7a0.c`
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
pub unsafe fn mouse_find_node_before_child_with_true_vfunc_0c_80acd7a0(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = ChainNode::at(current).child() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
    }
}

/// Compares the part of the type name after the last colon of the object's own name with the part
/// of the given name after its last colon.
///
/// # Original
/// - Ghidra: `FUN_80acd880` at `0x80ACD880` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd880_FUN_80acd880.c`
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
pub unsafe fn s_f_state_id_da_en_mouse_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Forwards a call to the shared destructor helper with the state object's secondary base subobject
/// as this.
///
/// # Original
/// - Ghidra: `FUN_80acd940` at `0x80ACD940` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd940_FUN_80acd940.c`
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
pub unsafe fn s_f_state_id_da_en_mouse_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a call to the shared destructor helper with the state object's other secondary base
/// subobject as this.
///
/// # Original
/// - Ghidra: `FUN_80acd970` at `0x80ACD970` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd970_FUN_80acd970.c`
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
pub unsafe fn s_f_state_id_da_en_mouse_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates a mouse actor, constructs its base and holders, and installs the mouse vtable and
/// animation vtable; returns the new actor or zero.
///
/// # Original
/// - Ghidra: `FUN_80acab20` at `0x80ACAB20` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acab20_FUN_80acab20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x5D8` bytes and writes `+0x60`, `+0x544` and `+0x588`.
///
/// # Safety
/// The allocator and the three holder constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable and every call are literal.
pub unsafe fn da_en_mouse_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x5D8) as usize;
    let mouse = DaEnMouse::at(object);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(EN114_VT_80B5A320));
        call1(D_HEAP_ALLOCATOR_CT, mouse.heap_addr());
        mouse.set_res_file(0);
        call1(MDL_CT, (object + 0x548) as u32);
        call1(FANM_CT, mouse.clip_anm_addr());
        platform::write_u32(mouse.clip_anm_addr() as usize, rel(W102_VT_80B330E0));
    }
    object
}

/// Loads the mouse model archive, resolves the mouse node, creates the model and its animation
/// holder, and binds the default clip.
///
/// # Original
/// - Ghidra: `FUN_80acace0` at `0x80ACACE0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acace0_FUN_80acace0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse actor.
///
/// # Side effects
/// Loads the archive, writes `+0x544`, `+0x548`, `+0x588` and clears `+0x5D7`.
///
/// # Safety
/// `this` must be the freshly constructed object.
///
/// # Confidence
/// high - both names, the loader, the node lookup and the clip pair are
/// literal.
pub unsafe fn mouse_create_model_and_clip_80acace0(this: usize) {
    let mouse = DaEnMouse::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        mouse.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(RES_MANAGER) + 4) as u32,
        rel(STR_MOUSE) as u32,
        rel(STR_G3D_MOUSE_BRRES) as u32,
    );
    mouse.set_res_file(model);

    let node = call2(RES_FILE_GET_RES_MDL, (this + 0x544) as u32, rel(STR_MOUSE) as u32);
    let mut node_word = GuestLocal::new([node]);
    call6(
        MDL_CREATE,
        (this + 0x548) as u32,
        node_word.as_mut_ptr() as u32,
        mouse.heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, (this + 0x548) as u32);
    mouse.set_clip_index(0);

    let clip = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + 0x544) as u32,
        platform::read_u32(rel(EN114_PTR_80B30628)),
    );
    // observed: clip at r1+8, node at r1+0xC; r4 = &node, r5 = &clip,
    // r6 = this+0x528, r7 = 0.
    let pair = crate::platform::GuestLocal::at_frame(8, [clip, node]);
    let at = pair.as_ptr() as u32;
    call5(
        ANM_CHR_CREATE,
        mouse.clip_anm_addr(),
        at + 4,
        at,
        mouse.heap_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, mouse.heap_addr());
}

/// Binds one clip of the mouse animation to the model, starts it at the given rate and sets its
/// blend; also records the clip index.
///
/// # Original
/// - Ghidra: `FUN_80acadd0` at `0x80ACADD0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acadd0_FUN_80acadd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: playback rate for `0x80169F80`.
/// - `blend`: weight for `0x801680E0`.
/// - `this`: the mouse actor.
/// - `clip_index`: index into the `0x80B30628` name table; cached at `+0x5D7`.
/// - `flags`: fourth argument of `0x801651F0`.
///
/// # Side effects
/// Writes `+0x5D7`, binds and starts one clip, sets the blend.
///
/// # Safety
/// `this` must have `+0x544`, `+0x548` and `+0x588` bound.
///
/// # Confidence
/// high - the table index, the cache byte and both rate calls are literal.
pub unsafe fn mouse_play_clip_at_rate_blend_80acadd0(rate: f64, blend: f64, this: usize, clip_index: usize, flags: u32) {
    crate::game::layouts::DaEnMouse::at(this as usize).set_clip_index(clip_index as u8);
    let name = Tbl80B30628::at(rel(EN114_PTR_80B30628)).arr_0(clip_index);
    let mut clip_word = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x544) as u32, name)]);
    call4(
        ANM_CHR_SET_ANM,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        clip_word.as_mut_ptr() as u32,
        flags,
    );
    call3_f64(
        MDL_SET_ANM,
        rate,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(BANM_SET_RATE, blend, (this + 0x588) as u32);
}

/// Eases the ground tilt toward half the controller tilt (or zero when disabled) with a fixed step.
///
/// # Original
/// - Ghidra: `FUN_80acae70` at `0x80ACAE70` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acae70_FUN_80acae70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x1EC` is the controller, `+0x348` the side byte.
/// - `enabled`: when zero the target angle is zero.
///
/// # Side effects
/// Writes `+0x100` through `0x8015F4F0` with a `0x100` step.
///
/// # Safety
/// `this` must be live with the controller at `+0x1EC` attached.
///
/// # Confidence
/// high - the halving, the sign and the angle call are literal.
pub unsafe fn mouse_ease_ground_tilt_80acae70(this: usize, enabled: i32) {
    let target = if enabled == 0 {
        0
    } else {
        let tilt = call2(
            D_BC_GET_SAKA_ANGLE,
            (this + 0x1EC) as u32,
            crate::game::layouts::DActor::at(this as usize).facing() as u32,
        ) as i16 as i32;
        ((-tilt) >> 1) as i16 as i32
    };
    call3(S_LIB_CHASE_ANGLE, (this + 0x100) as u32, target as u32, 0x100);
}

/// Returns non-zero when the mouse answers to any of the four mouse state names.
///
/// # Original
/// - Ghidra: `FUN_80acaed0` at `0x80ACAED0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acaed0_FUN_80acaed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// `1` when any of the four names matches, `0` otherwise.
///
/// # Side effects
/// Four virtual name queries on the `+0x394` child.
///
/// # Safety
/// The `+0x394` manager must be constructed.
///
/// # Confidence
/// high - all four names and the short-circuit order are literal.
pub unsafe fn mouse_is_in_walk_turn_or_panic_state_80acaed0(this: usize) -> u32 {
    if en114_has_name(this, rel(STATE_WALK_2))
        || en114_has_name(this, rel(STATE_TURN_2))
        || en114_has_name(this, rel(STATE_PANIC_RUN_2))
        || en114_has_name(this, rel(STATE_PANIC_TURN_2))
    {
        1
    } else {
        0
    }
}

/// Returns non-zero when the mouse's side mask is set or any chained link has its side flag set.
///
/// # Original
/// - Ghidra: `FUN_80acb430` at `0x80ACB430` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb430_FUN_80acb430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
/// - `slot`: chain slot, `0` or `1`.
///
/// # Returns
/// `1` when the actor's mask is set or a link has `+0x5D6` non-zero.
///
/// # Side effects
/// Walks the `+0x5C4` chain through the untranslated predicate `0x80ACB000`.
///
/// # Safety
/// `this` must be live and every link well formed.
///
/// # Confidence
/// high - the mask, the walk and the byte test are literal.
pub unsafe fn mouse_is_side_flagged_in_chain_80acb430(this: usize, slot: usize) -> u32 {
    if (DActor::at(this).bc().unk_88() & ((0x15u64 << ((slot as u32 & 0xFF) & 63)) as u32)) != 0 {
        return 1;
    }
    let mut node = platform::read_u32(this + 0x5C4 + slot * 4);
    loop {
        let link = call1(rel(EN114_FN_80ACB000), node);
        if link == 0 {
            return 0;
        }
        if DaEnMouse::at(link as usize).side_flag() != 0 {
            return 1;
        }
        node = DaEnMouse::at(link as usize).arr_5c4(slot);
    }
}

/// Releases every link in both chains.
///
/// # Original
/// - Ghidra: `FUN_80acb540` at `0x80ACB540` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb540_FUN_80acb540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the two links at `+0x5C4` and `+0x5C8`.
///
/// # Side effects
/// Calls `0x80064D10(link, 0)` for every link found.
///
/// # Safety
/// Both chains must be well formed; the links are freed here.
///
/// # Confidence
/// high - the two-slot walk and the delete call are literal.
pub unsafe fn mouse_delete_all_chain_links_80acb540(this: usize) {
    let mut base = this;
    let mut slot = 0usize;
    while slot < 2 {
        let mut node = platform::read_u32(base + 0x5C4);
        loop {
            let link = call1(rel(EN114_FN_80ACB000), node);
            if link == 0 {
                break;
            }
            node = platform::read_u32(link as usize + 0x5C4 + slot * 4);
            call2(D_ACTOR_DELETE_ACTOR, link, 0);
        }
        slot += 1;
        base += 4;
    }
}

/// Emits a hit-damage effect at a point beside the mouse, plays sound 0x17B there, and fills the
/// death-motion fields for its side.
///
/// # Original
/// - Ghidra: `FUN_80acb690` at `0x80ACB690` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb690_FUN_80acb690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Moves the actor, emits sound `0x17B` and writes the ten contact words.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - every source word and destination offset is literal.
pub unsafe fn mouse_hit_effect_sound_fill_death_80acb690(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let en = DEn::at(this);
    let point = GuestLocal::new([
        pos.x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        pos.y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        ro_f32(F_5500),
    ]);
    call2(D_EN_HITDAMAGE_EFFECT, this as u32, point.as_ptr() as u32);

    let mut position = GuestLocal::new([0f32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x17B,
        position.as_mut_ptr() as u32,
        0,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(Tbl8042C1B0::at(EN114_DAT_8042C1B0).arr_0(side)));
    en.set_death_speed_y(f32::from_bits(platform::read_u32(EN114_DAT_8042C2D4)));
    en.set_death_fall_limit(f32::from_bits(platform::read_u32(EN114_DAT_8042C2D8)));
    en.set_death_accel(f32::from_bits(platform::read_u32(EN114_DAT_8042C2D0)));
    en.set_death_state(platform::read_u32(rel(EN114_DAT_80B306D8)));
    en.set_death_unk_428(platform::read_u32(rel(EN114_DAT_80B306DC)));
    en.set_death_unk_42c(platform::read_u32(rel(EN114_DAT_80B306E0)));
    en.set_death_variant(side as u8);
    en.set_death_killer_slot((platform::read_u32(rel(EN114_DAT_80B306E4)) >> 16) as u8);
}

/// Main step of a chain member: unless it is already a follower it checks whether it is still
/// alive, then sets its swing targets and scale, runs its child hook, and either clears the splice
/// head or emits the death-contact setup.
///
/// # Original
/// - Ghidra: `FUN_80acb990` at `0x80ACB990` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb990_FUN_80acb990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x5D0`, `+0x5D2` and `+0x5CC`; may install the
/// contact template.
///
/// # Safety
/// `this` must be live and the `+0x394` manager constructed.
///
/// # Confidence
/// medium - every store is literal; `0x80ACB000`/`0x80ACB5D0` stay untranslated,
/// so their argument handling is only as good as the export's print.
pub unsafe fn da_en_mouse_execute(this: usize) -> u32 {
    let mouse = DaEnMouse::at(this);
    if !en114_has_name(this, rel(STATE_SLAVE)) {
        let alive = if platform::in_frame(rel(0x80AC_AED0u32), || mouse_is_in_walk_turn_or_panic_state_80acaed0(this)) == 0 {
            call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 0)
        } else {
            call1(rel(EN114_FN_80ACB5D0), this as u32)
        };
        if alive != 0 {
            return 1;
        }
    }

    mouse.set_swing_target_0(0x4000 as i16);
    let speed = platform::read_u32(rel(EN114_DAT_80B3069C));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(ro_f32(F_1_2));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(speed));
    mouse.set_swing_target_1(0xC000u16 as i16);

    let owner = this + 0x394;
    call1(vmethod(owner, 0, 0x10), owner as u32);

    if call1(D_ACTOR_HASAMARE_BG_CHECK, this as u32) == 0 {
        mouse.set_splice_head(0);
    } else {
        platform::in_frame(rel(0x80AC_B690u32), || mouse_hit_effect_sound_fill_death_80acb690(this));
    }
    1
}

/// Dispatches a contact record: forwards it to the base responder, or to the hit responder with the
/// mouse's velocity for contact kinds one and three.
///
/// # Original
/// - Ghidra: `FUN_80acc150` at `0x80ACC150` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc150_FUN_80acc150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
/// - `arg`: forwarded second argument of both responders.
/// - `record`: contact record; its second word is the hit id.
///
/// # Returns
/// Nothing; the result of the responder is dropped, as in the export.
///
/// # Side effects
/// Calls `0x80095C20` or `0x800A0EA0` with the `0x80357BB4` callback.
///
/// # Safety
/// `record` must be a readable contact record.
///
/// # Confidence
/// medium - the dispatch and both calls are literal; the meaning of the
/// contact classes is inferred from the `0x800964A0` return values.
pub unsafe fn da_en_mouse_normal_vs_pl_hit_check(this: usize, arg: u32, record: usize) {
    let speed = DBaseActor::at(this).speed();
    let hit = MouseContact::at(record).hit_id();
    let kind = crate::platform::call4(D_EN_ENFUMI_CHECK, this as u32, arg, record as u32, 0);
    if kind == 0 {
        call3(D_EN_NORMAL_VS_PL_HIT_CHECK, this as u32, arg, record as u32);
    } else if kind == 1 || kind == 3 {
        let velocity = GuestLocal::new([
            speed.x().to_bits(),
            speed.y().to_bits(),
        ]);
        call5(
            D_EN_SET_DEATH_INFO_FUMI,
            this as u32,
            hit,
            velocity.as_ptr() as u32,
            EN114_DAT_80357BB4 as u32,
            1,
        );
    }
}

/// Releases the mouse's animation, model and heap holders and the base object, and returns the
/// actor; frees the block when the count is positive.
///
/// # Original
/// - Ghidra: `FUN_80accf90` at `0x80ACCF90` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accf90_FUN_80accf90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; may be null.
/// - `count`: a positive value returns the actor to the free pool.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Stops the animator at `+0x588`, the holders at `+0x548`/`+0x528`, frees the
/// block through `0x80095130` and conditionally releases it to the pool.
///
/// # Safety
/// `this` must be a live actor when non-null; the objects are destroyed here.
///
/// # Confidence
/// high - the null guard, the order of the four calls and the count test are
/// literal.
pub unsafe fn da_en_mouse_destruct(this: usize, count: i32) -> usize {
    let mouse = DaEnMouse::at(this);
    if this != 0 {
        if mouse.clip_anm_addr() as usize != 0 {
            call2(FANM_DT, mouse.clip_anm_addr(), 0);
        }
        call2(MDL_DT, (this + 0x548) as u32, 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, mouse.heap_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if count > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// Walks one chain slot and returns the last node before the first node that fails the kind check.
///
/// # Original
/// - Ghidra: `FUN_80acb0c0` at `0x80ACB0C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb0c0_FUN_80acb0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the head node of the chain.
/// - `side`: the side index; the link used is `+0x5C4 + 4 * side` of the node
///   returned by the probe.
///
/// # Returns
/// The last node whose probe was non-zero, or `0` when the head already fails.
///
/// # Side effects
/// Calls the kind probe `0x80ACB000` once per node.
///
/// # Safety
/// Every node on the chain must be a live object of the chained class.
///
/// # Confidence
/// high - the `* 4` scale, the `+0x5C4` link and the two-register carry are
/// literal; the callee's kind test is not reproduced here.
pub unsafe fn mouse_walk_chain_slot_last_match_80acb0c0(this: usize, side: u32) -> u32 {
    let offset = (side as usize) * 4;
    let mut node = this;
    let mut result: u32 = 0;

    loop {
        let child = call1(rel(W134_FN_80ACB000), node as u32) as usize;
        if child == 0 {
            return result;
        }
        result = node as u32;
        node = platform::read_u32(child + 0x5C4 + offset) as usize;
    }
}

/// Moves the splice chain to the opposite side when the splice head is set and a node is found.
///
/// # Original
/// - Ghidra: `FUN_80acb200` at `0x80ACB200` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb200_FUN_80acb200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; `+0x5CC` is the chain head, `+0x348` the side byte.
///
/// # Returns
/// `1` when the chain was re-linked, `0` when there was nothing to do.
///
/// # Side effects
/// Calls [`mouse_walk_chain_slot_last_match_80acb0c0`] on the head with the current side, then `0x80ACB130`
/// with `side ^ 1`.
///
/// # Safety
/// The head and every node it reaches must be live.
///
/// # Confidence
/// high - the null test, the side byte, the walk and the flipped side argument
/// are literal; the callee that does the splice is untranslated.
pub unsafe fn mouse_try_flip_splice_side_80acb200(this: usize) -> u32 {
    let mouse = DaEnMouse::at(this);
    let head = mouse.splice_head();
    if head == 0 {
        return 0;
    }
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let found = call2(rel(W134_FN_80ACB0C0), head, side as u32);
    if found == 0 {
        return 0;
    }
    let _ = call3(rel(W134_FN_80ACB130), this as u32, found, (side ^ 1) as u32);
    1
}

/// Claims the first free chain slot for this mouse and stores its owner word in the chain head.
///
/// # Original
/// - Ghidra: `FUN_80acb280` at `0x80ACB280` (172 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acb280_FUN_80acb280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; `+0x5C0` and `+0x5C4 + 4 * i` are the two entry words.
/// - `out`: receives the index of the claimed slot.
///
/// # Returns
/// `1` when a slot was claimed, `0` when both slots are live.
///
/// # Side effects
/// Writes `*out = i`, copies `*(this)` into `+0x5C0 + 4 * i`, clears the slot
/// and calls `0x80ACB130(this, 0, i ^ 1)`.
///
/// # Safety
/// The two probe words must be either zero or live objects.
///
/// # Confidence
/// high - the two-iteration bound, the four stores and the `i ^ 1` argument are
/// literal.
pub unsafe fn mouse_try_become_head_of_stale_chain_slot_80acb280(this: usize, out: usize) -> u32 {
    let mouse = DaEnMouse::at(this);
    let mut i: u32 = 0;
    while i < 2 {
        let base = this + 4 * i as usize;
        let candidate = platform::read_u32(base + 0x5C4);
        if candidate != 0 && call1(rel(W134_FN_80ACB000), candidate) == 0 {
            platform::write_u32(out, i);
            mouse.set_chain_head(platform::read_u32(this));
            platform::write_u32(base + 0x5C4, 0);
            let _ = call3(rel(W134_FN_80ACB130), this as u32, 0, i ^ 1);
            return 1;
        }
        i += 1;
    }
    0
}

// --- 123b. `0x80AC0000` planner-bucket rows ---------------------------------

/// Resolves an id to a mouse-family actor that passes the name checks, and returns it or zero.
///
/// # Original
/// - Ghidra: `FUN_80acb000` at `0x80ACB000` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb000_FUN_80acb000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `id`: the `80162D00` key (`0` is rejected without a lookup).
///
/// # Returns
/// The actor pointer when every gate passes, else `0`.
///
/// # Side effects
/// Two virtual calls and one `0x80ACAED0` call; no direct writes.
///
/// # Safety
/// The resolved actor's `+0x394` sub-object and both vtables must be valid.
///
/// # Confidence
/// medium - the `0x88` tag, both vtable slots and the `neg`/`or`/`rlwinm`
/// boolean are literal; `0x80ACAED0` has no export, so its exact predicate is
/// not established.
pub unsafe fn mouse_try_resolve_chain_member_80acb000(id: usize) -> u32 {
    if id == 0 {
        return 0;
    }
    let obj = w141_lookup_by_id(id as u32);
    if obj == 0 {
        return 0;
    }
    // observed: `lhz r0,8(r3)` compared with `0x88`.
    if platform::read_u16(obj + 8) != 0x88 {
        return 0;
    }
    if call1(rel(W141_FN_80ACAED0), obj as u32) != 0 {
        return obj as u32;
    }
    let handle = w141_vcall0((obj + 0x394) as u32, 0x28);
    let hit = w141_vcall1(handle, 0x14, rel(STATE_SLAVE_2));
    if hit != 0 {
        obj as u32
    } else {
        0
    }
}

/// Relinks one chain slot to the given object, updating the head and the neighbouring links and
/// notifying each node with the mouse state.
///
/// # Original
/// - Ghidra: `FUN_80acb130` at `0x80ACB130` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb130_FUN_80acb130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x5C0` is the head word and `+0x5C4` the first
///   slot.
/// - `object`: the node to append.
/// - `slot`: `0` or `1`; the other slot is `slot ^ 1`.
///
/// # Side effects
/// Rewrites `+0x5C0`/`+0x5C4` of every visited node and calls their `+0x60`/
/// `+0xD4` vtable slot. The insert-only pass runs at most once.
///
/// # Safety
/// Every node reached from the chain must be a live actor with a valid `+0x60`
/// vtable; `object` must be live when the append happens.
///
/// # Confidence
/// medium - the two `rlwinm` slot strides, the `xori` other-slot index, the
/// one-shot insert guard and the vtable chain are literal; the payload's meaning
/// is inferred from the `0x80B760F8` BSS slot.
pub unsafe fn mouse_relink_chain_slot_80acb130(this: usize, object: u32, slot: u32) {
    let mouse = DaEnMouse::at(this);
    let head = mouse.chain_head();
    let mut node = DaEnMouse::at(this).arr_5c4(slot as usize);
    let other = (slot ^ 1) as usize;
    let mut other_prev = head;
    let mut prev = this;
    let mut inserted = 0u32;
    loop {
        let hit = platform::in_frame(rel(0x80AC_B000u32), || mouse_try_resolve_chain_member_80acb000(node as usize));
        if hit != 0 {
            let hit = hit as usize;
            DaEnMouse::at(hit).set_chain_head(head);
            DaEnMouse::at(hit).set_arr_5c4(other, other_prev);
            switch_state(hit, rel(STATE_SLAVE_2) as usize);
            other_prev = node;
            node = DaEnMouse::at(hit).arr_5c4(slot as usize);
            prev = hit;
        } else {
            if inserted != 0 {
                break;
            }
            inserted = 1;
            platform::write_u32(prev + 0x5C4 + slot as usize * 4, object);
            node = object;
        }
    }
}

/// Sets each chained mouse's speed from the distance to a running anchor that steps out from the
/// owner's x, clamped to a small range.
///
/// # Original
/// - Ghidra: `FUN_80acb330` at `0x80ACB330` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb330_FUN_80acb330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0xAC` is the anchor and `+0x5C4` the first slot.
///
/// # Side effects
/// Writes `+0xE8` of every node reached through [`mouse_try_resolve_chain_member_80acb000`].
///
/// # Safety
/// The two chains must only contain live actors.
///
/// # Confidence
/// medium - the two table steps (`0x80B306B8`/`0x80B306BC`) and the
/// `-3.0`/`+3.0` bounds (`0x80B306A8`/`0x80B306C0`) are literal and the two
/// clamp arms are plain `fmr` copies of those constants; `mouse_try_resolve_chain_member_80acb000` is the
/// only inferred step.
pub unsafe fn mouse_set_chain_speeds_toward_anchor_80acb330(this: usize) {
    let steps = [24.0f32, -24.0f32];
    for slot in 0..2usize {
        let mut node = platform::read_u32(this + 0x5C4 + slot * 4);
        let step = steps[slot];
        let mut anchor = DBaseActor::at(this).pos().x();
        loop {
            let hit = platform::in_frame(rel(0x80AC_B000u32), || mouse_try_resolve_chain_member_80acb000(node as usize));
            if hit == 0 {
                break;
            }
            let hit = hit as usize;
            anchor += step;
            let x = DBaseActor::at(hit).pos().x();
            let mut speed = anchor - x;
            // observed: `fcmpo` then `fmr f1,f30` (`f30` = `0x80B306A8` = -3.0)
            // and `fmr f1,f31` (`f31` = `0x80B306C0` = +3.0).
            if speed < -3.0 {
                speed = -3.0;
            } else if speed > 3.0 {
                speed = 3.0;
            }
            DBaseActor::at(hit).speed().set_x(speed);
            node = platform::read_u32(hit + 0x5C4 + slot * 4);
            anchor = x + speed;
        }
    }
}

/// Spawns the requested number of chain members on the owner's side and links each into the chain.
///
/// # Original
/// - Ghidra: `FUN_80acb4b0` at `0x80ACB4B0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb4b0_FUN_80acb4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x348` is the side byte, `+0x5C0` the head word
///   and `+0xAC` the spawn position.
/// - `count`: the number of objects to create.
///
/// # Side effects
/// Creates up to `count` objects and rewrites the chain; each successful spawn
/// also relinks and notifies via [`mouse_relink_chain_slot_80acb130`].
///
/// # Safety
/// The factory must accept the caller's words and every created object must be a
/// live `class 0x88` actor.
///
/// # Confidence
/// medium - the `0x88` kind, the `& 1`/`^ 1` side split, the position argument
/// and the head advance are literal; the `+0x5C0` role is inferred from
/// [`mouse_relink_chain_slot_80acb130`].
pub unsafe fn mouse_spawn_chain_members_80acb4b0(this: usize, count: u32) {
    let mouse = DaEnMouse::at(this);
    let mut head = mouse.chain_head();
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let spawn_side = (side & 1) as u32;
    let other = (side ^ 1) as u32;
    let mut i = 0u32;
    while i < count {
        let obj = call5(
            D_ACTOR_CONSTRUCT,
            0x88,
            spawn_side,
            (this + 0xAC) as u32,
            0,
            0,
        );
        if obj != 0 {
            crate::platform::call3(
                crate::platform::rel(0x80AC_B130usize),
                obj as u32,
                head as u32,
                other as u32,
            );
            head = DaEnMouse::at(obj as usize).chain_head();
        }
        i += 1;
    }
}

/// Checks every chained mouse, releases both chains when all pass, and retires the owner.
///
/// # Original
/// - Ghidra: `FUN_80acb5d0` at `0x80ACB5D0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb5d0_FUN_80acb5d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x5C4` is the first of the two slot words.
///
/// # Returns
/// `1` when the gate accepted every node and the release ran, `0` when any node
/// was rejected.
///
/// # Side effects
/// Calls `0x80064F50` once per node, then `0x80ACB540` (the per-node retire walk)
/// and `0x80064D10(this, 0)`.
///
/// # Safety
/// Every node reached through [`mouse_try_resolve_chain_member_80acb000`] must be live; the two callees must
/// be mapped.
///
/// # Confidence
/// medium - the gate argument (`2`), the two-slot loop, the pre-read of the next
/// node and the final release pair are literal; `0x80064F50` has no export, so
/// its accept/reject rule is not established.
pub unsafe fn mouse_try_delete_chain_if_all_screen_out_80acb5d0(this: usize) -> u32 {
    if call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 2) == 0 {
        return 0;
    }
    for slot in 0..2usize {
        let mut node = platform::read_u32(this + 0x5C4 + slot * 4);
        loop {
            let hit = platform::in_frame(rel(0x80AC_B000u32), || mouse_try_resolve_chain_member_80acb000(node as usize));
            if hit == 0 {
                break;
            }
            if call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, hit, 2) == 0 {
                return 0;
            }
            node = platform::read_u32(hit as usize + 0x5C4 + slot * 4);
        }
    }
    let _ = call1(rel(W141_FN_80ACB540), this as u32);
    let _ = call2(D_ACTOR_DELETE_ACTOR, this as u32, 0);
    1
}
