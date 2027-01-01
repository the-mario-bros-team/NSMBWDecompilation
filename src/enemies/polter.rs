//! daEnPolter_c: the Polter (poltergeist) enemy. The scan and src/enemies/polter.rs both describe this class.
//! A ghost that is placed over a block, steers toward a nearby player, bobs up and down, and retires when hit.
//! States: Wait, WaitTime, UpMove, UpSwing, StandAngleReset, BlockUpWait, UpWait, SearchMove.
//! Start at da_en_polter_execute_state_up_swing (UpSwing hover and steer) and da_en_polter_initialize_state_up_move (UpMove start).
//! The model build is polter_create_models_and_anims_80ae3c60; the factory is da_en_polter_c_class_init; the hurt reaction is polter_step_hurt_retire_80ae41c0.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B30DC8, Tbl80B603E0, Tbl80B603E8, Tbl80B60418, Tbl80B60420};
use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnPolter};
use crate::game::layouts::{DBaseActor, DEn, PolterContact, PolterPlayer, PolterPlayerSlot, PolterReference, PolterTarget};

/// `dEffActorMng_c::createBlockFragEff( mVec3_c&, unsigned long, signed char )`.
const D_EFF_ACTOR_MNG_CREATE_BLOCK_FRAG_EFF: usize = 0x8009_25F0;
/// `dEffActorMng_c::createBigBlockFragEff( mVec3_c&, unsigned long, signed char )`.
const D_EFF_ACTOR_MNG_CREATE_BIG_BLOCK_FRAG_EFF: usize = 0x8009_2830;
/// `m3d::anmMatClr_c::__dt( void )`.
const ANM_MAT_CLR_DT: usize = 0x8016_5E70;
/// `m3d::anmMatClr_c::getFrame( long ) const`.
const ANM_MAT_CLR_GET_FRAME: usize = 0x8016_62E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = 0x80B3_0E84;
const F_3: usize = 0x80B3_0E7C;
const F_0_5: usize = 0x80B3_0E90;
const F_8: usize = 0x80B3_0E74;
const F_16: usize = 0x80B3_0E94;
const STATE_UP_SWING: u32 = 0x80B7_70D0;
const F_30: usize = 0x80B3_0EA0;
const STATE_SEARCH_MOVE: u32 = 0x80B7_7190;
const F_3_5: usize = 0x80B3_0EA4;
const STATE_UP_MOVE: u32 = 0x80B7_7050;
const STATE_WAIT_TIME: u32 = 0x80B7_7010;
const STATE_BLOCK_UP_WAIT: u32 = W142_MSG_80B77110;
const STATE_UP_WAIT: u32 = W142_MSG_80B77150;
const F_32: usize = 0x80B3_0E78;
const STR_POLTERGEIST: u32 = 0x80B6_0440;
const STR_G3D_POLTERGEIST_BRRES: u32 = 0x80B6_0428;
const STR_POL_LIGHT: u32 = 0x80B6_044C;
const F_1: usize = 0x80B3_0E70;
const STR_POL_LIGHT_ST: u32 = 0x80B6_0458;
const F_128: usize = 0x80B3_0E8C;
const F_48: usize = 0x80B3_0DE4;
const F_48_2: usize = 0x80B3_0DE8;


/// Starts the UpMove state. It records the actor's offset from the reference point (fall_offset_x
/// and height), gives it zero horizontal speed and a set vertical speed, sets past_edge when
/// fall_offset_x is at most half the reference scale, and starts the body and light animations at
/// their first frame.
///
/// # Original
/// - Ghidra: `FUN_80ae4680` at `0x80AE4680` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4680_FUN_80ae4680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor starting a fall.
///
/// # Side effects
/// Writes the saved position at `+0x684..+0x68C`, speed fields, `+0x6BE`,
/// advances animation `+0x148`, writes the model block `+0x62C`.
///
/// # Safety
/// The actor and the object at `0x80429E00` must be valid.
///
/// # Confidence
/// high - every offset and constant is explicit; the identity of the
/// `0x80429E00` object is outside this lane.
pub unsafe fn da_en_polter_initialize_state_up_move(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let reference = platform::read_u32(0x8042_9E00) as usize;
    let x = body.pos().x();
    let gravity = ro_f32(F_0);

    pol.set_fall_offset_x(body.pos().x());
    pol.set_height(body.pos().y());
    pol.set_unk_68c(body.pos().z().to_bits());

    body.speed().set_x(gravity);
    body.speed().set_y(ro_f32(F_3));
    body.speed().set_z(gravity);

    let offset_x = x - PolterReference::at(reference).base_x();
    pol.set_fall_offset_x(offset_x);
    pol.set_height(PolterReference::at(reference).base_y() - body.pos().y());

    let scale = PolterReference::at(reference).scale();
    pol.set_past_edge(0);
    if offset_x <= ro_f32(F_0_5) * scale {
        pol.set_past_edge(1);
    }

    call1(D_CC_ENTRY, act.cc().addr);

    let holder = actor + 0x548;
    call2(
        vmethod(holder, 0, 0x18),
        holder as u32,
        pol.block_anm_addr(),
    );
    call3(ANM_MAT_CLR_SET_PLAY_MODE, pol.block_anm_addr(), 0, 0);
    call3_f64(
        ANM_MAT_CLR_SET_FRAME,
        ro_f32(F_0) as f64,
        pol.block_anm_addr(),
        0,
    );
}

/// Update step of the UpMove state. It lowers height by the vertical speed, turns the model by a
/// fixed step chosen by variant and past_edge, and switches to UpSwing once height reaches its
/// limit. Either way it then sets the position from the reference point and advances the tail
/// animation.
///
/// # Original
/// - Ghidra: `FUN_80ae4790` at `0x80AE4790` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4790_FUN_80ae4790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - falling Pata-family actor.
///
/// # Side effects
/// Writes the height `+0x688`, three angles, and `+0xB0`; may change state
/// through the class vtable `+0xD4`; advances two animation holders.
///
/// # Safety
/// The actor vtables and the object at `0x80429E00` must be valid.
///
/// # Confidence
/// high - the branch table, constants and the two animation calls are explicit.
pub unsafe fn da_en_polter_execute_state_up_move(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let body = DBaseActor::at(actor);

    let holder = pol.block_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    pol.set_height(pol.height() - body.speed().y());

    let limit;
    if pol.variant() == 0 {
        let yaw = (body.angle().y() as u16) as i16;
        body.angle().set_y((yaw.wrapping_add(0x400) as u16) as i16);
        limit = ro_f32(F_8);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_add(0x80) as u16) as i16);
    } else if pol.past_edge() == 0 {
        let yaw = (body.angle().x() as u16) as i16;
        body.angle().set_x((yaw.wrapping_sub(0x200) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_sub(0x100) as u16) as i16);
        limit = ro_f32(F_16);
    } else {
        let yaw = (body.angle().x() as u16) as i16;
        body.angle().set_x((yaw.wrapping_add(0x200) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_add(0x100) as u16) as i16);
        limit = ro_f32(F_16);
    }

    if pol.height() <= limit {
        pol.set_height(limit);
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_UP_SWING),
        );
    }

    // observed 0x80AE4888: the word is loaded here, after the calls above.
    let reference = platform::read_u32(0x8042_9E00) as usize;
    body.pos().set_y(PolterReference::at(reference).base_y() - pol.height());

    let tail = pol.light_st_anm_addr() as usize;
    call1(vmethod(tail, 0, 0x14), tail as u32);
}

/// Eases the actor's yaw and pitch back toward zero by a fixed step each frame and counts how many
/// have settled. When both have settled it switches to UpSwing. It also advances the body
/// animation.
///
/// # Original
/// - Ghidra: `FUN_80ae48e0` at `0x80AE48E0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae48e0_FUN_80ae48e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - falling Pata-family actor.
///
/// # Side effects
/// Writes `+0x100` and `+0x104`; may switch state.
///
/// # Safety
/// The actor vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - both angle updates and the counter test are explicit.
pub unsafe fn da_en_polter_execute_state_stand_angle_reset(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let body = DBaseActor::at(actor);
    let holder = pol.block_anm_addr() as usize;
    call1(vmethod(holder, 0, 0x14), holder as u32);

    let mut yaw = GuestLocal::new([(body.angle().x() as u16)]);
    let mut settled = (call3(
        S_LIB_CHASE_ANGLE,
        yaw.as_mut_ptr() as u32,
        0,
        0x800,
    ) != 0) as u8;
    body.angle().set_x(yaw[0] as i16);

    let mut pitch = GuestLocal::new([(body.angle().z() as u16)]);
    if call3(S_LIB_CHASE_ANGLE, pitch.as_mut_ptr() as u32, 0, 0x800) != 0 {
        settled += 1;
    }
    body.angle().set_z(pitch[0] as i16);

    if settled == 2 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_UP_SWING),
        );
    }
}

/// Block-up wait state. It advances the block animation while its clip has not reached the end
/// value, turns the model, sets the position from the reference point, and switches to SearchMove
/// when the timer runs out. It also advances the tail animation.
///
/// # Original
/// - Ghidra: `FUN_80ae4d20` at `0x80AE4D20` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4d20_FUN_80ae4d20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor in a bounce state.
///
/// # Side effects
/// Advances `+0x62C`/`+0x658`, writes `+0x102`, `+0x104` and `+0xB0`, and may
/// switch state through `+0xD4`.
///
/// # Safety
/// The animation holders and class vtable must be valid.
///
/// # Confidence
/// high - the clip comparison and all angle increments are explicit.
pub unsafe fn da_en_polter_execute_state_block_up_wait(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let current = call2_ret_f32(ANM_MAT_CLR_GET_FRAME, pol.block_anm_addr(), 0);
    if ro_f32(F_30) != current {
        let holder = pol.block_anm_addr() as usize;
        call1(vmethod(holder, 0, 0x14), holder as u32);
    }

    let yaw = (body.angle().y() as u16) as i16;
    body.angle().set_y((yaw.wrapping_add(0x1800) as u16) as i16);
    let pitch = (body.angle().z() as u16) as i16;
    body.angle().set_z((pitch.wrapping_add(0x1000) as u16) as i16);
    let reference = platform::read_u32(0x8042_9E00) as usize;
    body.pos().set_y(PolterReference::at(reference).base_y() - pol.height());

    if en.timer_0() == 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_SEARCH_MOVE),
        );
    }

    let tail = pol.light_st_anm_addr() as usize;
    call1(vmethod(tail, 0, 0x14), tail as u32);
}

/// Up-wait state. Like the block-up wait it advances the block animation while its clip has not
/// reached the end value and sets the position from the reference point. It steers yaw and pitch in
/// the direction given by past_edge and switches to SearchMove when the timer runs out.
///
/// # Original
/// - Ghidra: `FUN_80ae4e20` at `0x80AE4E20` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4e20_FUN_80ae4e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor in a bounce state.
///
/// # Side effects
/// Advances `+0x62C`/`+0x658`, writes `+0xB0` and two angles, and may switch
/// state.
///
/// # Safety
/// The animation holders and class vtable must be valid.
///
/// # Confidence
/// high - all increments and the state target are explicit.
pub unsafe fn da_en_polter_execute_state_up_wait(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let current = call2_ret_f32(ANM_MAT_CLR_GET_FRAME, pol.block_anm_addr(), 0);
    if ro_f32(F_30) != current {
        let holder = pol.block_anm_addr() as usize;
        call1(vmethod(holder, 0, 0x14), holder as u32);
    }

    // observed 0x80AE4E6C: the word is loaded here, after the calls above.
    let reference = platform::read_u32(0x8042_9E00) as usize;
    body.pos().set_y(PolterReference::at(reference).base_y() - pol.height());

    if pol.past_edge() == 0 {
        let yaw = (body.angle().x() as u16) as i16;
        body.angle().set_x((yaw.wrapping_add(0x40) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_add(0x1800) as u16) as i16);
    } else {
        let yaw = (body.angle().x() as u16) as i16;
        body.angle().set_x((yaw.wrapping_sub(0x40) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_sub(0x1800) as u16) as i16);
    }

    if en.timer_0() == 0 {
        call2(
            vmethod(actor, 0x60, 0xD4),
            actor as u32,
            rel(STATE_SEARCH_MOVE),
        );
    }

    let tail = pol.light_st_anm_addr() as usize;
    call1(vmethod(tail, 0, 0x14), tail as u32);
}

/// Initialises the SearchMove state. When the nearby-actor search finds a contact, it stores the
/// contact's x and y as contact_x and contact_y and the actor's own z as hit_z, builds a horizontal
/// direction from the actor toward the contact, scales it into the speed, clears hurt_mode and sets
/// the hit timer to ten. With no contact it does nothing.
///
/// # Original
/// - Ghidra: `FUN_80ae4f10` at `0x80AE4F10` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4f10_FUN_80ae4f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor receiving the hit.
///
/// # Side effects
/// Writes the last contact position, speed fields, `+0x6AC`, `+0x502` and the
/// model transform at `+0x1EC`.
///
/// # Safety
/// `actor` and the contact object returned by `0x80064740` must be valid.
///
/// # Confidence
/// medium - the vector and stores are explicit; Ghidra leaves two scratch
/// locals unused and the `0x80064740` contract is inferred from the call shape.
pub unsafe fn da_en_polter_initialize_state_search_move(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut scratch = GuestLocal::new([0u8; 8]);
    let contact = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch.as_mut_ptr() as u32) as usize;
    if contact == 0 {
        return;
    }

    let contact_x = PolterContact::at(contact).pos_x();
    let contact_z = PolterContact::at(contact).pos_y();

    let mut relative = GuestLocal::new([0f32; 3]);
    relative[0] = contact_x - body.pos().x();
    relative[1] = contact_z - body.pos().y();
    // observed: `0x80AE4F88 stfs f0,0x18(r1)` - the vector's third word is the
    // constant, and `0x80170A00` reads all three (`0x80170A54 lfs 0x8(r31)`).
    relative[2] = ro_f32(F_0);

    pol.set_contact_x(contact_x);
    pol.set_contact_y(contact_z);
    pol.set_hit_z(body.pos().z());

    call1(0x8017_0A00, relative.as_mut_ptr() as u32);

    let scale = ro_f32(F_3_5);
    body.speed().set_x(relative[0] * scale);
    body.speed().set_y(relative[1] * scale);
    // observed: the third component is always the constant, not a vector
    // component; Ghidra also scales a second scratch local that is never read.
    body.speed().set_z(ro_f32(F_0));

    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        rel(0x80B3_0E10),
        0,
        rel(0x80B3_0E1C),
    );
    pol.set_hurt_mode(0);
    en.set_timer_1(10);
}

/// Main update of the SearchMove state. It advances the body animation, turns the model, runs the
/// shared actor update, starts the hurt reaction once the hit timer has run out, and advances the
/// tail animation.
///
/// # Original
/// - Ghidra: `FUN_80ae5020` at `0x80AE5020` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5020_FUN_80ae5020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - Pata-family actor in its main update state.
///
/// # Side effects
/// Advances both clips, writes two angles, calls the shared actor update, and
/// may start the hurt reaction.
///
/// # Safety
/// The animation holders, model block and class vtable must be valid.
///
/// # Confidence
/// high - every branch and callee is explicit.
pub unsafe fn da_en_polter_execute_state_search_move(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let current = call2_ret_f32(ANM_MAT_CLR_GET_FRAME, pol.block_anm_addr(), 0);
    if ro_f32(F_30) != current {
        let holder = pol.block_anm_addr() as usize;
        call1(vmethod(holder, 0, 0x14), holder as u32);
    }

    if pol.variant() == 0 {
        let yaw = (body.angle().y() as u16) as i16;
        body.angle().set_y((yaw.wrapping_add(0x1800) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_add(0x1000) as u16) as i16);
    } else if pol.past_edge() == 0 {
        let yaw = (body.angle().x() as u16) as i16;
        body.angle().set_x((yaw.wrapping_add(0x40) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_add(0x1800) as u16) as i16);
    } else {
        let yaw = (body.angle().x() as u16) as i16;
        body.angle().set_x((yaw.wrapping_sub(0x40) as u16) as i16);
        let pitch = (body.angle().z() as u16) as i16;
        body.angle().set_z((pitch.wrapping_sub(0x1800) as u16) as i16);
    }

    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    if en.timer_1() == 0 {
        platform::in_frame(rel(0x80AE_41C0u32), || polter_step_hurt_retire_80ae41c0(actor));
    }

    let tail = pol.light_st_anm_addr() as usize;
    call1(vmethod(tail, 0, 0x14), tail as u32);
}

/// Idle step. When the fixed player box test hits, it moves to UpMove. Otherwise, if the contact
/// test finds a player on the same layer, it moves to UpMove when pick_alt is zero and to WaitTime
/// when it is not.
///
/// # Original
/// - Ghidra: `FUN_80ae4530` at `0x80AE4530` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4530_FUN_80ae4530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance.
///
/// # Side effects
/// May change the actor state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable and the player table must be valid.
///
/// # Confidence
/// medium - both calls and the two targets are literal; the exported
/// `FUN_80ae4080()` call has no printed argument, so the actor is passed in
/// `r3` as the call shape requires.
pub unsafe fn da_en_polter_execute_state_wait(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let switch_state = || platform::read_u32(platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
    if platform::in_frame(rel(0x80AE_4080u32), || polter_is_player_in_48_box_80ae4080(actor)) != 0 {
        call2(switch_state(), actor as u32, rel(STATE_UP_MOVE));
        return;
    }
    if platform::in_frame(rel(0x80AE_3ED0u32), || polter_is_player_in_area_80ae3ed0(actor)) != 0 {
        if pol.pick_alt() == 0 {
            call2(switch_state(), actor as u32, rel(STATE_UP_MOVE));
        } else {
            call2(switch_state(), actor as u32, rel(STATE_WAIT_TIME));
        }
    }
}

/// Timed wait step. It moves to UpMove when a player is inside the fixed box or when the timer has
/// run out.
///
/// # Original
/// - Ghidra: `FUN_80ae4600` at `0x80AE4600` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4600_FUN_80ae4600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance; `+0x500` is an animation counter.
///
/// # Side effects
/// May change the actor state through virtual slot `+0xD4`.
///
/// # Safety
/// The actor vtable and the player table must be valid.
///
/// # Confidence
/// high - the two branches collapse to `box != 0 || counter == 0`, which is
/// exactly what the export prints.
pub unsafe fn da_en_polter_execute_state_wait_time(actor: usize) {
    let en = DEn::at(actor);
    let hit = platform::in_frame(rel(0x80AE_4080u32), || polter_is_player_in_48_box_80ae4080(actor)) != 0 || en.timer_0() == 0;
    if hit {
        let switch_state =
            platform::read_u32(platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(switch_state, actor as u32, rel(STATE_UP_MOVE));
    }
}

// --- 124d. `daEnPolter_c::StateID_Wait` ------------------------------------

/// Hover and steer step of the UpSwing state. It advances the body animation, bobs height with
/// bob_phase, and, when a target is found, steers steer_x toward the target's x and sweeps x with
/// sweep_phase. Variant zero turns the model by fixed steps; other variants run the full follow
/// toward the target. When a target is found and the timer has run out, it switches to BlockUpWait
/// or UpWait by variant. It also advances the tail animation.
///
/// # Original
/// - Ghidra: `FUN_80ae4a50` at `0x80AE4A50` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4a50_FUN_80ae4a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x0AC/0x0B0/0x0B4` the position, `+0x0D0/0x0D4/0x0D8`
///   the follow offsets, `+0x500` the gate, `+0x60` the vtable (message slot
///   `0xD4`), `+0x62C`/`+0x658` the two sub-nodes (slot `0x14`), `+0x688` the
///   bob result, `+0x69C` the steering x, `+0x6A0` the bob base,
///   `+0x6B0` the mode word, `+0x6BA` the bob phase and `+0x6BC` the sweep
///   phase.
///
/// # Side effects
/// Writes `+0xB0`, `+0xAC`, `+0x688`, `+0x69C`, `+0x6BA`, `+0x6BC`
/// and two angles; calls `0x80064740`, `polter_chase_z_angle_toward_vector_80ae4410`, `polter_oscillate_x_angle_by_ramp_80ae4380` and vtable
/// slots.
///
/// # Safety
/// The two sub-nodes, the `+0x60` vtable and the `0x80429E00` global must be
/// live. The tail message and the second node tick only run when a target was
/// found.
///
/// # Confidence
/// high - every constant and call is literal. Two specification details were
/// corrected from the stream: the bob step is `8.0` (the same word as the dead
/// zone) and the `+0x500` message plus the `+0x658` tick sit *inside* the
/// target-found branch.
pub unsafe fn da_en_polter_execute_state_up_swing(this: usize) {
    let pol = DaEnPolter::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let _ = w141_vcall0(pol.block_anm_addr(), 0x14);

    // 1. vertical bob.
    let bob = ((pol.bob_phase() as u16) as i16).wrapping_add(0x240);
    pol.set_bob_phase((bob as u16) as i16);
    let theta = w142_qr3_u16(this + 0x6BA) * Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_c0();
    let ramp = pol.bob_base()
        + Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_ac() * w141_sin16(theta);
    pol.set_height(ramp);
    let base_y = read_f32(platform::read_u32(DAT_80429E00) as usize + 0x3C);
    body.pos().set_y(base_y - ramp);

    // 2. acquire the target; with none, the body ends here.
    // observed: r4 = r1+0x10, an output slot 0x80064790 fills.
    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
    let target = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, probe.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }
    let tx = PolterTarget::at(target).pos_x();
    let ty = PolterTarget::at(target).pos_y();
    let tz = PolterTarget::at(target).pos_z();

    let mode = pol.variant();
    let step = if mode == 0 {
        Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_d4()
    } else {
        Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_44()
    };
    let steer = pol.steer_x();
    if (steer - tx).abs() > Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_ac() {
        if steer <= tx {
            pol.set_steer_x(steer + step);
        } else {
            pol.set_steer_x(steer - step);
        }
    }

    // 3. lateral sweep.
    let sweep = ((pol.sweep_phase() as u16) as i16).wrapping_add(0x300);
    pol.set_sweep_phase((sweep as u16) as i16);
    let theta2 = w142_qr3_u16(this + 0x6BC) * Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_c0();
    let amp = if mode == 0 {
        Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_d0()
    } else {
        Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_40()
    };
    let x = pol.steer_x() + amp * w141_cos16(theta2);
    body.pos().set_x(x);

    // 4. pitch pair or full follow.
    if mode == 0 {
        body.angle().set_y((body.angle().y().wrapping_add(0x400) as u16) as i16);
        body.angle().set_z((body.angle().z().wrapping_add(0x80) as u16) as i16);
    } else {
        let p = [
            tx + body.center_offset().x(),
            ty + body.center_offset().y(),
            tz + body.center_offset().z(),
        ];
        let mut d = GuestLocal::new([
            p[0] - x,
            p[1] - body.pos().y(),
            Tbl80B30DC8::at(rel(W142_TABLE_80B30DC8)).unk_bc(),
        ]);
        let _ = platform::in_frame(rel(0x80AE_4410u32), || polter_chase_z_angle_toward_vector_80ae4410(this, d.as_mut_ptr() as usize, 0x200));
        platform::in_frame(rel(0x80AE_4380u32), || polter_oscillate_x_angle_by_ramp_80ae4380(this));
    }

    if en.timer_0() == 0 {
        let msg = if mode == 0 {
            rel(STATE_BLOCK_UP_WAIT)
        } else {
            rel(STATE_UP_WAIT)
        };
        crate::game::enemies::switch_state(this, msg as usize);
    }
    let _ = w141_vcall0(pol.light_st_anm_addr(), 0x14);
}


/// Hurt and retire reaction. While hurt_mode is zero it waits for the actor's collision flags to
/// clear, then latches hurt_mode to one. In that mode it waits for the model's clip to finish,
/// spawns a break effect at the actor's position (a different spawn for variant one), plays the hit
/// effect, and retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80ae41c0` at `0x80AE41C0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae41c0_FUN_80ae41c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c`-block actor; `+0x1EC` is its animation object.
///
/// # Side effects
/// Writes `+0x6AC`, may spawn a map object (`0x80092830`/`0x800925F0`), emits
/// sound/effect `0x2EF`, writes a particle request, and retires the actor.
///
/// # Safety
/// `actor` must be a live actor with the animation object at `+0x1EC`.
///
/// # Confidence
/// high - both latch steps, the bit mask and every call are explicit; the
/// StateID that owns the reaction is not named by the export.
pub unsafe fn polter_step_hurt_retire_80ae41c0(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mode = pol.hurt_mode() as i32;
    if mode == 0 {
        if act.bc().unk_88() & 0x001F_E000 == 0 {
            pol.set_hurt_mode(1);
        }
        return;
    }
    if mode != 1 {
        return;
    }

    let flags = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    // observed: the export tests bit 15 separately, then any other bit.
    let finished = if flags & 0x8000 == 0 {
        flags != 0
    } else {
        true
    };
    if !finished {
        return;
    }

    let mut position = GuestLocal::new([0u32; 3]);
    position[0] = body.pos().x().to_bits();
    position[1] = body.pos().y().to_bits();
    position[2] = body.pos().z().to_bits();

    if pol.variant() == 1 {
        call4(
            D_EFF_ACTOR_MNG_CREATE_BIG_BLOCK_FRAG_EFF,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            6,
            0xFFFF_FFFF,
        );
    } else {
        call4(
            D_EFF_ACTOR_MNG_CREATE_BLOCK_FRAG_EFF,
            platform::read_u32(0x8042_9EE8),
            position.as_mut_ptr() as u32,
            0x302,
            0,
        );
    }

    let mut effect = GuestLocal::new([0u8; 8]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, effect.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(0x8042_9D60),
        0x2EF,
        effect.as_mut_ptr() as u32,
        0,
    );
    call5(
        D_ACTOR_MNG_CREATE_UP_COIN,
        platform::read_u32(0x8042_9D40),
        position.as_mut_ptr() as u32,
        0,
        1,
        0,
    );
    call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
}

/// Ramps yaw_ramp toward a limit when the yaw is on the given side, or releases it toward zero when
/// the yaw has turned past that side. The step is passed in and the value is clamped.
///
/// # Original
/// - Ghidra: `FUN_80ae4300` at `0x80AE4300` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4300_FUN_80ae4300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose ramp word lives at `+0x6C2`.
/// * `direction` - 0 for positive facing, non-zero for negative.
/// * `limit` - upper clamp for the ramp value.
/// * `step` - signed increment/decrement per call.
///
/// # Side effects
/// Writes the `i16` at `+0x6C2`.
///
/// # Safety
/// `actor` must be a valid actor instance.
///
/// # Confidence
/// high - both clamps and the direction test are explicit.
pub unsafe fn polter_step_x_angle_ramp_80ae4300(actor: usize, direction: i32, limit: i32, step: i16) {
    let pol = DaEnPolter::at(actor);
    let body = DBaseActor::at(actor);
    let yaw = body.angle().x();
    let release = if direction == 0 {
        yaw >= 0
    } else {
        yaw < -0xFF
    };

    let current = pol.yaw_ramp();
    if release {
        let next = (current as i32 - step as i32) as i16;
        pol.set_yaw_ramp(next as i16);
        if next > 0 {
            return;
        }
        pol.set_yaw_ramp(0);
        return;
    }

    let next = (current as i32 + step as i32) as i16;
    pol.set_yaw_ramp(next as i16);
    if (next as i32) < limit {
        return;
    }
    pol.set_yaw_ramp(limit as i16);
}

/// Oscillates the yaw by the yaw_ramp value, adding or subtracting it according to yaw_ramp_dir,
/// and flips yaw_ramp_dir when the ramp reaches zero. It calls polter_step_x_angle_ramp_80ae4300 first to update the
/// ramp.
///
/// # Original
/// - Ghidra: `FUN_80ae4380` at `0x80AE4380` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4380_FUN_80ae4380.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose yaw ramp lives at `+0x6C2`.
///
/// # Side effects
/// Calls [`polter_step_x_angle_ramp_80ae4300`], then writes `+0x100` and possibly `+0x6C4`.
///
/// # Safety
/// `actor` must be a valid actor instance.
///
/// # Confidence
/// high - the add/subtract pair and the direction flip are explicit.
pub unsafe fn polter_oscillate_x_angle_by_ramp_80ae4380(actor: usize) {
    let pol = DaEnPolter::at(actor);
    let body = DBaseActor::at(actor);
    let direction = pol.yaw_ramp_dir() as i32;
    polter_step_x_angle_ramp_80ae4300(actor, direction, 0x100, 0x10);

    let ramp = pol.yaw_ramp();
    if pol.yaw_ramp_dir() == 0 {
        let yaw = body.angle().x();
        body.angle().set_x((yaw.wrapping_add(ramp)) as i16);
        if ramp == 0 {
            pol.set_yaw_ramp_dir(1);
        }
    } else {
        let yaw = body.angle().x();
        body.angle().set_x((yaw.wrapping_sub(ramp)) as i16);
        if ramp == 0 {
            pol.set_yaw_ramp_dir(0);
        }
    }
}

/// Turns the actor's yaw toward a world direction given as two floats. The angle comes from the x
/// and z of that direction, with z mirrored when the facing flag is set, and is blended into the
/// stored yaw with the weight passed in. It returns the signed angle offset.
///
/// # Original
/// - Ghidra: `FUN_80ae4410` at `0x80AE4410` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4410_FUN_80ae4410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose yaw is updated.
/// * `vector` - pointer to two `f32` values (x, z).
/// * `param_3` - blend/mask word forwarded to `0x8015F4F0`.
///
/// # Returns
/// The signed angle offset (`0x801611C0` result minus `0x8000`).
///
/// # Side effects
/// Writes the yaw word at `+0x104`.
///
/// # Safety
/// `vector` must point to at least eight readable bytes.
///
/// # Confidence
/// high - all three values and both calls are explicit; the exact meaning of
/// `0x801611C0` is not established, so it stays an address call.
pub unsafe fn polter_chase_z_angle_toward_vector_80ae4410(actor: usize, vector: usize, param_3: u32) -> i32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let x = read_f32(vector);
    let z = read_f32(vector + 4);

    let angle = if act.facing() == 0 {
        call2_f64_f64(C_M_ATAN2S, -(x as f64), z as f64) as i16
    } else {
        call2_f64_f64(C_M_ATAN2S, -(x as f64), -(z as f64)) as i16
    };

    let mut yaw = GuestLocal::new([(body.angle().z() as u16)]);
    // observed: `(short)(angle + -0x8000)` is a sign-bit flip on an i16.
    let offset = angle ^ i16::MIN;
    call3(
        S_LIB_CHASE_ANGLE,
        yaw.as_mut_ptr() as u32,
        offset as u32,
        param_3,
    );
    body.angle().set_z(yaw[0] as i16);
    offset as i32
}

/// Advances the light model's animation by one frame through its first animation slot, then
/// advances the light texture animation by one frame.
///
/// # Original
/// - Ghidra: `FUN_80ae44c0` at `0x80AE44C0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae44c0_FUN_80ae44c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with animation holders at `+0x588` and `+0x600`.
///
/// # Side effects
/// Runs two animation methods; all writes happen inside the callees.
///
/// # Safety
/// Both holder vtables and objects must be valid.
///
/// # Confidence
/// medium - the call flow is explicit; the receiver argument is inferred from
/// the live register because Ghidra prints an empty argument list.
pub unsafe fn polter_advance_light_anims_80ae44c0(actor: usize) {
    let pol = DaEnPolter::at(actor);
    // inferred: both virtual calls receive the holder address that is still
    // live in r3 even though Ghidra prints an empty argument list.
    let first = actor + 0x588;
    call1(
        vmethod(first, 0, 0x1C),
        first as u32,
    );

    let second = pol.light_tex_addr() as usize;
    call1(
        vmethod(second, 0, 0x14),
        second as u32,
    );
}

/// Destructor. It releases the tail and body animation objects, the light and block models, and the
/// heap allocator, runs the base destructor, and frees the memory when asked.
///
/// # Original
/// - Ghidra: `FUN_80ae5110` at `0x80AE5110` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5110_FUN_80ae5110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor to destroy; zero is accepted.
/// * `free` - greater than zero releases the allocation.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Destroys sub-objects and may free heap memory.
///
/// # Safety
/// `actor` must be a constructed Pata-family object or zero.
///
/// # Confidence
/// high - the teardown order and all seven holders are explicit.
pub unsafe fn da_en_polter_destruct(actor: usize, free: i32) -> usize {
    let pol = DaEnPolter::at(actor);
    if actor != 0 {
        call2(ANM_MAT_CLR_DT, pol.light_st_anm_addr(), 0xFFFF_FFFF);
        call2(ANM_MAT_CLR_DT, pol.block_anm_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, pol.light_tex_addr(), 0xFFFF_FFFF);
        // observed: the original re-tests `actor + 0x5C8`, which is never 0.
        if pol.light_anm().addr as usize != 0 {
            call2(FANM_DT, pol.light_anm().addr, 0);
        }
        call2(MDL_DT, (actor + 0x588) as u32, 0xFFFF_FFFF);
        call2(MDL_DT, (actor + 0x548) as u32, 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, pol.heap_alloc_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);

        if free > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// Deleting destructor. It tears down the embedded holders and frees the memory when the free flag
/// is set. A null actor does nothing.
///
/// # Original
/// - Ghidra: `FUN_80ae5800` at `0x80AE5800` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5800_FUN_80ae5800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `this` pointer; may be null.
/// - `free`: non-zero to release the memory after the sub-objects.
///
/// # Returns
/// The `actor` pointer, as the C++ ABI expects from a deleting destructor.
///
/// # Side effects
/// Releases sub-objects and may return the block to the allocator.
///
/// # Safety
/// `actor` must be null or the live object built by [`construct_puku`].
///
/// # Confidence
/// high - both calls, the null guard and the return are literal.
pub unsafe fn s_f_state_virtual_id_da_en_polter_destruct(actor: usize, free: i32) -> usize {
    if actor != 0 {
        call2(S_STATE_ID_DT, actor as u32, 0);
        if free > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// Forwards the call through the base object's interface, passing the actor and the flag on
/// unchanged.
///
/// # Original
/// - Ghidra: `FUN_80ae5920` at `0x80AE5920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5920_FUN_80ae5920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `this` pointer.
/// - `free`: the ABI flag word, duplicated in both argument slots by the
///   original compiler output.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn s_f_state_id_da_en_polter_execute_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second forwarder, the same as s_f_state_id_da_en_polter_execute_state but through the base object's other interface slot.
///
/// # Original
/// - Ghidra: `FUN_80ae5950` at `0x80AE5950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae5950_FUN_80ae5950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `this` pointer.
/// - `free`: the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE5920`.
pub unsafe fn s_f_state_id_da_en_polter_finalize_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}

/// Factory. It allocates the actor block, runs the base constructor, sets the class vtable, creates
/// the heap, the block and light models, the light animations and the tail animations, and clears
/// the last word. It returns the new object, or nothing when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80ae3540` at `0x80AE3540` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3540_FUN_80ae3540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory and writes the whole construction skeleton.
///
/// # Safety
/// Must run with the REL image mapped at the synthetic base.
///
/// # Confidence
/// high - every store and call is literal; only the implicit receiver of the
/// base constructor had to be restored (Ghidra prints no argument).
pub unsafe fn da_en_polter_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6C8) as usize;
    let pol = DaEnPolter::at(actor);
    if actor == 0 {
        return 0;
    }

    // inferred: the export prints no argument, but the fresh block is live in r3.
    call1(D_EN_CT, actor as u32);
    platform::write_u32(actor + DActor::OFFSET_VPTR, rel(0x80B6_0468)); // class vtable
    call1(D_HEAP_ALLOCATOR_CT, pol.heap_alloc_addr()); // model holder
    platform::write_u32(pol.res_file_addr() as usize, 0);
    call1(MDL_CT, (actor + 0x548) as u32); // matrix
    call1(MDL_CT, (actor + 0x588) as u32); // second matrix
    call1(FANM_CT, pol.light_anm().addr); // animation holder
    platform::write_u32(actor + 0x5C8, rel(0x80B3_30E0));
    platform::write_u32(pol.light_tex_addr() as usize, 0x8032_95D8);
    pol.set_unk_604(0);
    pol.set_unk_608(0);
    call1(M_ALLOCATOR_CT, (actor + 0x60C) as u32);
    platform::write_u32(pol.light_tex_addr() as usize, 0x8032_9578);
    pol.set_unk_628(0);
    platform::write_u32(pol.block_anm_addr() as usize, 0x8032_95D8);
    pol.set_unk_630(0);
    pol.set_unk_634(0);
    call1(M_ALLOCATOR_CT, (actor + 0x638) as u32);
    platform::write_u32(pol.block_anm_addr() as usize, 0x8032_9518);
    pol.set_unk_654(0);
    platform::write_u32(pol.light_st_anm_addr() as usize, 0x8032_95D8);
    pol.set_unk_65c(0);
    pol.set_unk_660(0);
    call1(M_ALLOCATOR_CT, (actor + 0x664) as u32);
    platform::write_u32(pol.light_st_anm_addr() as usize, 0x8032_9518);
    pol.set_unk_680(0);
    actor
}

/// Advances the block model and the light model by one update each, then returns one.
///
/// # Original
/// - Ghidra: `FUN_80ae3860` at `0x80AE3860` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3860_FUN_80ae3860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x548` and `+0x588` matrices are live.
///
/// # Returns
/// `1` unconditionally (the export's constant result).
///
/// # Side effects
/// Two virtual calls; the callees are not named by the export.
///
/// # Safety
/// Both holder vtables and their slot `+0x14` must be callable.
///
/// # Confidence
/// high - both double dereferences and the constant `1` are literal.
pub unsafe fn da_en_polter_draw_80ae3860(actor: usize) -> u32 {
    let pol = DaEnPolter::at(actor);
    let first = pol.block_mdl() as usize;
    call1(platform::read_u32(first + 0x14) as usize, (actor + 0x548) as u32);
    let second = pol.light_mdl() as usize;
    call1(platform::read_u32(second + 0x14) as usize, (actor + 0x588) as u32);
    1
}

/// Builds the two model transforms. The block model uses the actor's position, its rotation and its
/// scale. The light model uses the same position lowered by a fixed amount, with no rotation, and
/// the same scale.
///
/// # Original
/// - Ghidra: `FUN_80ae38d0` at `0x80AE38D0` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae38d0_FUN_80ae38d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with an initialised `+0x548`/`+0x588` pair.
///
/// # Side effects
/// Builds two 3x4 matrices and commits them to the two holders.
///
/// # Safety
/// The matrix scratch at `+0x7C` and both holders must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the rotation-setter roles come
/// from the identical sequence in [`place_model`], and the `+0xDC` vector is
/// taken as the scale by its position in that sequence.
pub unsafe fn polter_build_block_and_light_mtx_80ae38d0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut rotation = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    // observed: world position + rotation -> matrix, as in place_model.
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    let mut angle = GuestLocal::new([rotation[0], 0u16]);
    call2(M_MTX_XROT_M, body.matrix_addr(), angle.as_mut_ptr() as u32);
    angle[0] = rotation[1];
    call2(M_MTX_YROT_M, body.matrix_addr(), angle.as_mut_ptr() as u32);
    angle[0] = rotation[2];
    call2(M_MTX_ZROT_M, body.matrix_addr(), angle.as_mut_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + 0x548) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (actor + 0x548) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (actor + 0x548) as u32, 0);

    // Second holder: the same matrix 32.0 units below, with no rotation.
    let mut position2 = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z() - ro_f32(F_32), // 32.0
    ]);
    let mut rotation2 = GuestLocal::new([0u16; 3]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position2.as_mut_ptr() as u32,
        rotation2.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position2[0] as f64,
        position2[1] as f64,
        position2[2] as f64,
        body.matrix_addr(),
    );
    call2(M_MTX_XROT_M, body.matrix_addr(), rotation2.as_mut_ptr() as u32);
    call2(M_MTX_YROT_M, body.matrix_addr(), rotation2.as_mut_ptr() as u32);
    call2(M_MTX_ZROT_M, body.matrix_addr(), rotation2.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, (actor + 0x588) as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, (actor + 0x588) as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, (actor + 0x588) as u32, 0);
}

// ---------------------------------------------------------------------------
// 85b. `daEnPata_c` poltergeist binder and the contact/anchor tests
// ---------------------------------------------------------------------------

/// Loads the poltergeist resources for the current variant. It creates the heap, the block model
/// with its damage colour animation, the light model with its chr and texture animations, and the
/// light colour animation, then sets their play modes and frames and finalises the heap.
///
/// # Original
/// - Ghidra: `FUN_80ae3c60` at `0x80AE3C60` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3c60_FUN_80ae3c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance; `+0x6B0` selects the variant.
///
/// # Side effects
/// Loads a BRRES file, allocates animation objects and writes the seven
/// holder/sub-object fields.
///
/// # Safety
/// The stage pointer at `0x8042A038`, the resource tables and the holders must
/// all be valid; the export recovers `actor` from the `0x802DCD74` save
/// fragment, so it is passed explicitly here.
///
/// # Confidence
/// medium - every call, index and constant is literal; the holder roles come
/// from the shared binder idiom used by [`da_en_polter_c_class_init`]'s neighbours.
pub unsafe fn polter_create_models_and_anims_80ae3c60(actor: usize) {
    let pol = DaEnPolter::at(actor);
    // observed: 0x802DCD74 is the section prologue; the actor is live in r3.
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        pol.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        rel(STR_POLTERGEIST), // "poltergeist"
        rel(STR_G3D_POLTERGEIST_BRRES), // "g3d/poltergeist.brres"
    );
    platform::write_u32(pol.res_file_addr() as usize, model);

    let variant = pol.variant() as usize;
    let block = GuestLocal::new(call2(
        RES_FILE_GET_RES_MDL,
        pol.res_file_addr(),
        Tbl80B603E0::at(rel(0x80B6_03E0)).arr_0(variant),
    ));
    call6(
        MDL_CREATE,
        (actor + 0x548) as u32,
        (block.as_ptr() as *const u32) as u32,
        pol.heap_alloc_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + 0x548) as u32);

    let block_damage = call2(
        RES_FILE_GET_RES_ANM_CLR,
        pol.res_file_addr(),
        Tbl80B603E8::at(rel(0x80B6_03E8)).arr_0(variant),
    );
    let block_pair = GuestLocal::new([*block, block_damage]);
    call6(
        ANM_MAT_CLR_CREATE,
        pol.block_anm_addr(),
        (block_pair.as_ptr().add(0) as *const u32) as u32,
        (block_pair.as_ptr().add(1) as *const u32) as u32,
        pol.heap_alloc_addr(),
        0,
        1,
    );

    let light = GuestLocal::new(call2(RES_FILE_GET_RES_MDL, pol.res_file_addr(), rel(STR_POL_LIGHT))); // "pol_light"
    call6(
        MDL_CREATE,
        (actor + 0x588) as u32,
        (light.as_ptr() as *const u32) as u32,
        pol.heap_alloc_addr(),
        0x32C,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (actor + 0x588) as u32);

    let light_anim = call2(
        RES_FILE_GET_RES_ANM_CHR,
        pol.res_file_addr(),
        Tbl80B60418::at(rel(0x80B6_0418)).arr_0(variant),
    );
    // observed 0x80AE3D48 `mr r27,r3` (the 0x80239E30 "pol_light" result) and
    // 0x80AE3D98 `stw r27,0x1c(r1)`: the pair starts from the light model.
    let light_pair = GuestLocal::new([*light, light_anim]);
    call5(
        ANM_CHR_CREATE,
        pol.light_anm().addr,
        (light_pair.as_ptr().add(0) as *const u32) as u32,
        (light_pair.as_ptr().add(1) as *const u32) as u32,
        pol.heap_alloc_addr(),
        0,
    );
    let light_attach = GuestLocal::new([light_anim, 0u32]);
    call4(
        ANM_CHR_SET_ANM,
        pol.light_anm().addr,
        (actor + 0x588) as u32,
        light_attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64, // 1.0
        (actor + 0x588) as u32,
        pol.light_anm().addr,
    );

    let light2 = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        pol.res_file_addr(),
        Tbl80B60420::at(rel(0x80B6_0420)).arr_0(variant),
    );
    // observed 0x80AE3E00 `stw r27,0x14(r1)`.
    let light2_pair = GuestLocal::new([*light, light2]);
    call6(
        ANM_TEX_SRT_CREATE,
        pol.light_tex_addr(),
        (light2_pair.as_ptr().add(0) as *const u32) as u32,
        (light2_pair.as_ptr().add(1) as *const u32) as u32,
        pol.heap_alloc_addr(),
        0,
        1,
    );
    let light2_attach = GuestLocal::new([light2, 0u32]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        pol.light_tex_addr(),
        (actor + 0x588) as u32,
        light2_attach.as_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64, // 1.0
        (actor + 0x588) as u32,
        pol.light_tex_addr(),
    );

    let light_st = call2(RES_FILE_GET_RES_ANM_CLR, pol.res_file_addr(), rel(STR_POL_LIGHT_ST)); // "pol_light_st"
    // observed 0x80AE3E60 `stw r27,0xc(r1)`.
    let st_pair = GuestLocal::new([*light, light_st]);
    call6(
        ANM_MAT_CLR_CREATE,
        pol.light_st_anm_addr(),
        (st_pair.as_ptr().add(0) as *const u32) as u32,
        (st_pair.as_ptr().add(1) as *const u32) as u32,
        pol.heap_alloc_addr(),
        0,
        1,
    );

    let light_vtable = pol.light_mdl() as usize;
    call2(
        platform::read_u32(light_vtable + 0x18) as usize,
        (actor + 0x588) as u32,
        pol.light_st_anm_addr(),
    );
    call3(ANM_MAT_CLR_SET_PLAY_MODE, pol.light_st_anm_addr(), 1, 0);
    call3_f64(
        ANM_MAT_CLR_SET_FRAME,
        ro_f32(F_0) as f64, // 0.0
        pol.light_st_anm_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pol.heap_alloc_addr());
}

/// Tests whether a player on the same layer is inside the actor's area. When object_id is set, the
/// area is the rectangle the lookup returns, falling back to the normal area if the lookup fails.
/// Otherwise the area is the 128-unit box around the actor's position. Returns one on the first
/// match and zero otherwise.
///
/// # Original
/// - Ghidra: `FUN_80ae3ed0` at `0x80AE3ED0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3ed0_FUN_80ae3ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance.
///
/// # Returns
/// `1` when a matching live player lies inside the box, else `0`.
///
/// # Side effects
/// None; every call is a read-only query. The `unaff_GQR0` merge block of the
/// export only loads two quantised floats that the body never reads, so it is
/// omitted.
///
/// # Safety
/// The player table `0x80429CA8`/`0x80429E98` and the stage at `0x8042A1C8`
/// must be initialised.
///
/// # Confidence
/// medium - the rectangle elements and the fallback box are literal; the
/// `+0x6B4` object id and the rect order are inferred from `0x8008E890`'s
/// documented four-float output.
pub unsafe fn polter_is_player_in_area_80ae3ed0(actor: usize) -> u32 {
    let pol = DaEnPolter::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut object_id = pol.object_id() & 0xFF;
    let mut rect = GuestLocal::new([0f32; 4]);
    if object_id != 0 {
        let slot = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
        let mut owner = platform::read_u32(0x8042_9E98) as usize + slot * 0x3B0;
        if PolterPlayerSlot::at(owner).unk_2c() == 0 {
            owner = 0;
        }
        let found = call3(
            0x8008_E890,
            owner as u32,
            object_id,
            rect.as_mut_ptr() as u32,
        );
        if found == 0 {
            object_id = 0;
        }
    }

    let extent = ro_f32(F_128); // 128.0
    let mut slot = 0usize;
    let mut bit = 1u32;
    loop {
        if (bit & platform::read_u8(0x8042_9CA8) as u32) != 0 {
            let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
            if player != 0
                && PolterPlayer::at(player).layer() == act.layer()
            {
                let x = PolterPlayer::at(player).pos_x();
                let y = PolterPlayer::at(player).pos_y();
                let inside = if object_id == 0 {
                    y <= body.pos().y()
                        && body.pos().y() - extent <= y
                        && (x - body.pos().x()).abs() <= extent
                } else {
                    rect[0] <= x
                        && x <= rect[0] + rect[2]
                        && y <= rect[1]
                        && rect[1] - rect[3] <= y
                };
                if inside {
                    return 1;
                }
            }
        }
        slot += 1;
        bit <<= 1;
        if slot > 3 {
            return 0;
        }
    }
}

/// Fixed 48-unit box test. Returns one when a live player on the same layer, offset by its centre,
/// lies inside the 48-unit box around the actor.
///
/// # Original
/// - Ghidra: `FUN_80ae4080` at `0x80AE4080` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae4080_FUN_80ae4080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnPata_c` instance.
///
/// # Returns
/// `1` when a player's offset position lies inside the box, else `0`.
///
/// # Side effects
/// None. The export has no null check between the player-mask bit and the
/// dereference, so the live-bit invariant is preserved here.
///
/// # Safety
/// Every bit set in `0x80429CA8` must correspond to a live player object.
///
/// # Confidence
/// medium - the four comparisons and both constants are literal; the
/// `+0xD0`/`+0xD4` pair is inferred to be the player's contact half-extent.
pub unsafe fn polter_is_player_in_48_box_80ae4080(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let half_x = ro_f32(F_48); // 48.0
    let half_y = ro_f32(F_48_2); // 48.0
    let mut slot = 0usize;
    let mut bit = 1u32;
    loop {
        if (bit & platform::read_u8(0x8042_9CA8) as u32) != 0 {
            let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
            if PolterPlayer::at(player).layer() == act.layer() {
                let x = PolterPlayer::at(player).pos_x() + PolterPlayer::at(player).center_x();
                let y = PolterPlayer::at(player).pos_y() + PolterPlayer::at(player).center_y();
                if body.pos().x() - half_x <= x
                    && x <= body.pos().x() + half_x
                    && y <= body.pos().y() + half_y
                    && body.pos().y() - half_y <= y
                {
                    return 1;
                }
            }
        }
        slot += 1;
        bit <<= 1;
        if slot > 3 {
            return 0;
        }
    }
}
