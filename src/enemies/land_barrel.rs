//! daEnLandBarrel_c: the land barrel enemy (class from the StateID strings in the scan and src/enemies/land_barrel.rs; the Rust doc comments say daEnKuribo_c, which is a copy error).
//! States: Move (walking), Air and Air_1st (airborne), Break (da_en_land_barrel_initialize_state_break, which ends with a call to the removal helper).
//! Model: g3d/lift_taru.brres, loaded by land_barrel_load_lift_taru_smdl_80ab5350 into a frame heap; the smdl is built in place in alloc_kuribo_actor.
//! Per-frame handlers: da_en_land_barrel_execute_state_air_1st (Air_1st), da_en_land_barrel_execute_state_air (Air), da_en_land_barrel_execute_state_move (Move); the shared tilt steps are land_barrel_wobble_angle_z_if_tilt_timer_80ab5bd0 and land_barrel_step_angle_y_to_4000_80ab5c70.
//! Contact: da_en_land_barrel_hit_callback_shell is the collision predicate; land_barrel_exchange_bounce_with_other_80ab5710 is the two-actor bounce exchange.
//! Start at da_en_land_barrel_execute_state_air_1st and da_en_land_barrel_execute_state_move for the state logic, and at land_barrel_load_lift_taru_smdl_80ab5350 for the model.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B2FC98};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaEnLandBarrel};
use crate::game::layouts::{DActorMultiState, DEn, FBase, LandBarrelTarget};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = 0x80B2_FCE4;
const F_1: usize = 0x80B2_FC98;
const F_2: usize = 0x80B2_FCD8;
const F_NEG_0_75: usize = 0x80B2_FD50;
const STATE_AIR: u32 = 0x80B7_5390;
const F_1_2: usize = 0x80B2_FD2C;
const STATE_MOVE: u32 = 0x80B7_53D0;
const F_0_25: usize = 0x80B2_FD54;
const F_14: usize = 0x80B2_FCE8;
const F_0_025: usize = DAT_80B2FD28;
const STATE_AIR_1ST: u32 = 0x80B7_5350;
const F_0_2: usize = 0x80B2_FD30;
const F_0_3: usize = 0x80B2_FD34;
const F_0_4: usize = 0x80B2_FD38;
const F_0_5: usize = 0x80B2_FD3C;
const STR_LIFT_TARU: u32 = 0x80B5_5698;
const STR_G3D_LIFT_TARU_BRRES: u32 = 0x80B5_5684;
const F_14_2: usize = DAT_80B2FCE8;
const F_2048: usize = DAT_80B2FD04;
const F_0_003906: usize = DAT_80B2FD08;
const F_2_2: usize = DAT_80B2FCD8;
const F_0_6: usize = DAT_80B2FCE4;
const F_1_3: usize = DAT_80B2FD2C;
const STATE_AIR_2: u32 = W129_TOKEN_80B75390;
const STATE_AIR_1ST_2: u32 = W129_TOKEN_80B75350;
const F_0_75: usize = W129_DAT_80B2FCF4;
const F_NEG_1_25: usize = W129_DAT_80B2FCF8;
const F_1_4: usize = W129_DAT_80B2FC98;
const F_0_5_2: usize = W129_DAT_80B2FCFC;
const F_0_35: usize = W129_DAT_80B2FD00;

/// `dBc_c::getSakaType( void )`.
const D_BC_GET_SAKA_TYPE: usize = 0x8007_0760;
/// `dBc_c::getSakaUpDown( unsigned char )`.
const D_BC_GET_SAKA_UP_DOWN: usize = 0x8007_0820;
/// `dEffActorMng_c::createBlockFragEff( mVec3_c&, unsigned long, signed char )`.
const D_EFF_ACTOR_MNG_CREATE_BLOCK_FRAG_EFF: usize = 0x8009_25F0;
/// `m3d::smdl_c::__ct( void )`.
const SMDL_CT: usize = 0x8016_A2F0;
/// `m3d::smdl_c::create( nw4r::g3d::ResMdl, mAllocator_c*, unsigned long, int, unsigned long* )`.
const SMDL_CREATE: usize = 0x8016_A3A0;
/// `SndObjctCmnMap::holdSound( unsigned long, int, const nw4r::math::VEC2&, unsigned long )`.
const SND_OBJCT_CMN_MAP_HOLD_SOUND: usize = 0x8019_9390;


/// Per-frame update for the Air_1st state. It runs the base updates and the tilt step, then, while
/// the animation query is true, sets the forward speed from the facing table when the turn speed is
/// exactly zero, scales the vertical speed by -0.75, plays a sound at its position, halves
/// tilt_timer (not below 16), and switches to the Air state.
///
/// # Original
/// - Ghidra: `FUN_80ab5f20` at `0x80AB5F20` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5f20_FUN_80ab5f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance; `+0x60` is the class vtable,
///   `+0x1EC` the animation object, `+0x348` the direction byte.
///
/// # Side effects
/// Writes speed and timer fields, emits one effect/sound request, and may
/// change the actor state through the vtable.
///
/// # Safety
/// `actor` and its vtable/animation sub-objects must be valid.
///
/// # Confidence
/// medium - the flow is explicit but the state role and table constants are
/// inferred from the cluster; no StateID string is attached to this address.
pub unsafe fn da_en_land_barrel_execute_state_air_1st(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // inferred: Ghidra prints no argument, but the actor is still live in r3.
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(0x80AB_5BD0), actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        if ro_f32(F_0) == body.speed().x() {
            let index = act.facing() as usize;
            body.speed_target().set_x(Tbl80B2FC98::at(rel(F_1)).arr_0(index) * ro_f32(F_2));
        }
        body.speed().set_y(ro_f32(F_NEG_0_75) * body.speed().y());

        let mut vector = GuestLocal::new([0u8; 16]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(0x8042_9D60),
            0x2D0,
            vector.as_mut_ptr() as u32,
            0,
        );

        let timer = (barrel.tilt_timer()) >> 1;
        barrel.set_tilt_timer(timer as i16);
        if timer < 0x10 {
            barrel.set_tilt_timer(0x10);
        }

        let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
        let switch_state = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        call2(switch_state, actor as u32, rel(STATE_AIR));
    }
}

/// Per-frame update for the Air state. It runs the base updates and the turn step; while the first
/// animation query is true it either sets up the hit block and returns, or reverses the facing and
/// scales both speeds by -0.75. It then runs the tilt steps and, while the animation query is true,
/// scales the vertical speed by -0.75, sets tilt_timer to 3072 and clears tilt_angle when the timer
/// is zero (otherwise halves it, not below 16), plays a sound, and once the vertical speed is near
/// zero stores anim_mode and anim_index from the queries and switches to the Move state.
///
/// # Original
/// - Ghidra: `FUN_80ab60a0` at `0x80AB60A0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab60a0_FUN_80ab60a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance.
///
/// # Side effects
/// Writes speed, direction, timer and animation-direction fields; emits one
/// effect/sound request; may switch state.
///
/// # Safety
/// `actor` and its vtable/animation sub-objects must be valid.
///
/// # Confidence
/// medium - explicit flow, but the handler's StateID is not recoverable.
pub unsafe fn da_en_land_barrel_execute_state_air(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // inferred: Ghidra prints no argument, but the actor is still live in r3.
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(0x80AB_5B40), actor as u32);

    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        if ro_f32(F_0) <= body.speed().x().abs() {
            land_barrel_set_death_params_80ab5e50(actor);
            return;
        }
        let speed_x = ro_f32(F_NEG_0_75) * body.speed().x();
        let speed_y = ro_f32(F_NEG_0_75) * body.speed_target().x();
        let direction = act.facing() ^ 1;
        act.set_facing(direction);
        body.speed().set_x(speed_x);
        body.speed_target().set_x(speed_y);
    }

    call1(rel(0x80AB_5BD0), actor as u32);
    call1(rel(0x80AB_5C70), actor as u32);
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_NEG_0_75) * body.speed().y());
        if (barrel.tilt_timer() as u16) == 0 {
            barrel.set_tilt_timer(0x0C00);
            barrel.set_tilt_angle(0);
        } else {
            let timer = (barrel.tilt_timer()) >> 1;
            barrel.set_tilt_timer(timer as i16);
            if timer < 0x10 {
                barrel.set_tilt_timer(0x10);
            }
        }

        let mut vector = GuestLocal::new([0u8; 12]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(0x8042_9D60),
            0x2D0,
            vector.as_mut_ptr() as u32,
            0,
        );

        if body.speed().y().abs() < ro_f32(F_1_2) {
            body.speed().set_y(ro_f32(F_0));
            let direction = act.facing();
            // observed: both helpers return the byte directly, not a pointer.
            let first =
                call2(D_BC_GET_SAKA_UP_DOWN, act.bc().addr, direction as u32) as u8;
            barrel.set_anim_mode(first);
            let second = call1(D_BC_GET_SAKA_TYPE, act.bc().addr) as u8;
            barrel.set_anim_index(second);

            let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
            let switch_state = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
            call2(switch_state, actor as u32, rel(STATE_MOVE));
        }
    }
}

/// Per-frame update for the Move state. It runs the animation speed step, the base updates and the
/// turn step; while the first animation query is true it either sets up the hit block and returns,
/// or reverses the facing, scales both speeds by -0.75 and zeroes both when the forward speed is
/// below 0.25. If the second animation query is false it switches to the Air state; otherwise it
/// plays a sound when not grounded, zeroes the vertical speed, and stores anim_index, with
/// anim_mode set to 2 when that index is zero and from the facing query otherwise.
///
/// # Original
/// - Ghidra: `FUN_80ab6280` at `0x80AB6280` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6280_FUN_80ab6280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance.
///
/// # Side effects
/// Writes speed, animation-direction and state fields; emits effect/sound
/// requests; may switch state.
///
/// # Safety
/// `actor` and its vtable/animation sub-objects must be valid.
///
/// # Confidence
/// medium - explicit flow, but the handler's StateID is not recoverable.
pub unsafe fn da_en_land_barrel_execute_state_move(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    // inferred: both callees print no argument, but the actor is live in r3.
    call1(rel(0x80AB_5D30), actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(rel(0x80AB_5B40), actor as u32);

    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        if ro_f32(F_0) <= body.speed().x().abs() {
            land_barrel_set_death_params_80ab5e50(actor);
            return;
        }
        let speed_x = ro_f32(F_NEG_0_75) * body.speed().x();
        let speed_y = ro_f32(F_NEG_0_75) * body.speed_target().x();
        let direction = act.facing() ^ 1;
        act.set_facing(direction);
        body.speed().set_x(speed_x);
        body.speed_target().set_x(speed_y);

        let mut vector = GuestLocal::new([0u8; 20]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(0x8042_9D60),
            0x2D0,
            vector.as_mut_ptr() as u32,
            0,
        );

        if body.speed_target().x().abs() < ro_f32(F_0_25) {
            let zero = ro_f32(F_0);
            body.speed_target().set_x(zero);
            body.speed().set_x(zero);
        }
    }

    let grounded = call1(D_BC_IS_FOOT, act.bc().addr);
    let animation_done = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if animation_done == 0 {
        let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
        let switch_state = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        call2(switch_state, actor as u32, rel(STATE_AIR));
    } else {
        if grounded == 0 {
            let mut vector = GuestLocal::new([0u8; 8]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
            call4(
                SND_OBJCT_CMN_MAP_START_SOUND,
                platform::read_u32(0x8042_9D60),
                0x2D0,
                vector.as_mut_ptr() as u32,
                0,
            );
        }
        body.speed().set_y(ro_f32(F_0));
        // observed: both helpers return the byte directly, not a pointer.
        let second = call1(D_BC_GET_SAKA_TYPE, act.bc().addr) as u8;
        barrel.set_anim_index(second);
        if second == 0 {
            barrel.set_anim_mode(2);
        } else {
            let direction = act.facing();
            let first = call2(D_BC_GET_SAKA_UP_DOWN, act.bc().addr, direction as u32) as u8;
            barrel.set_anim_mode(first);
        }
        // observed: no state switch in this branch.
    }
}

/// Break handler. It spawns an effect at a point raised above its position, plays a sound at its
/// position, and then calls the actor removal helper.
///
/// # Original
/// - Ghidra: `FUN_80ab6430` at `0x80AB6430` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6430_FUN_80ab6430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance; position is read from `+0xAC..+0xB4`.
///
/// # Side effects
/// Spawns particles, requests a sound, and calls the actor removal helper.
///
/// # Safety
/// `actor` must be a valid actor; the two engine callbacks must be callable.
///
/// # Confidence
/// medium - the effect/sound/removal sequence is explicit; the exact StateID
/// that owns it is inferred from the cluster.
pub unsafe fn da_en_land_barrel_initialize_state_break(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([0u8; 12]);
    platform::write_u32(position.as_mut_ptr() as usize, body.pos().x().to_bits());
    platform::write_u32(
        position.as_mut_ptr() as usize + 4,
        (ro_f32(F_14) + body.pos().y()).to_bits(),
    );
    platform::write_u32(position.as_mut_ptr() as usize + 8, body.pos().z().to_bits());

    // unknown: the first word is a `main.dol` global; its declared type is not
    // visible in this export, so it is passed as the observed raw word.
    call4(
        D_EFF_ACTOR_MNG_CREATE_BLOCK_FRAG_EFF,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        2,
        3,
    );
    let mut vector = GuestLocal::new([0u8; 8]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(0x8042_9D60),
        0x2CF,
        vector.as_mut_ptr() as u32,
        0,
    );
    call2(D_ACTOR_DELETE_ACTOR, actor as u32, 0);
}

/// Initializer for the Air state. It sets the blend rate to a fixed constant, and when the
/// controller's state test reports the Air_1st state it clears tilt_timer and tilt_angle.
///
/// # Original
/// - Ghidra: `FUN_80ab6020` at `0x80AB6020` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6020_FUN_80ab6020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with controller object at `+0x394` and timers at
///   `+0x550`/`+0x552`.
///
/// # Side effects
/// Writes the neutral blend rate at `+0x11C` and, when the controller test is
/// non-zero, clears both `u16` timers.
///
/// # Safety
/// The `+0x394` chain and its two vtables must be valid.
///
/// # Confidence
/// medium - the stores are literal; the two virtual-method roles are inferred
/// from their slots (`+0x2C`, `+0x18`).
pub unsafe fn da_en_land_barrel_initialize_state_air(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    body.set_accel(ro_f32(F_0_025));
    let owner = multi.state_mgr_addr() as usize;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x2C) as usize;
    let target = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(LandBarrelTarget::at(target).vtable() as usize + 0x18) as usize;
    if call2(test, target as u32, rel(STATE_AIR_1ST)) != 0 {
        barrel.set_tilt_timer(0);
        barrel.set_tilt_angle(0);
    }
}


/// Allocates and constructs one actor of this class and returns null if the allocation fails. It
/// runs the base constructor, installs the class vtable, constructs the frame heap and the smdl in
/// place, and zeroes res_file and two words that no function in this file names.
///
/// # Original
/// - Ghidra: `FUN_80ab5140` at `0x80AB5140` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5140_FUN_80ab5140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and vtable are explicit; class identity comes from
/// the adjacent `daEnKuribo_c` state table.
pub unsafe fn alloc_kuribo_actor() -> usize {
    let base = call1(F_BASE_NW, 0x578) as usize;
    let barrel = DaEnLandBarrel::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B5_56A8));
        call1(D_HEAP_ALLOCATOR_CT, barrel.heap_alloc_addr());
        platform::write_u32(barrel.res_file_addr() as usize, 0);
        call1(SMDL_CT, barrel.smdl_addr());
        barrel.set_unk_55c(0);
        barrel.set_unk_560(0);
    }
    base
}

/// Sets the hit block active, then copies a fixed block of hit parameters from constant data onto
/// the actor (seven words and two bytes). It makes no calls.
///
/// # Original
/// - Ghidra: `FUN_80ab5e50` at `0x80AB5E50` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5e50_FUN_80ab5e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance with a writable `+0x414..+0x432` block.
///
/// # Side effects
/// Nine word writes and three byte writes. No calls.
///
/// # Safety
/// `actor` must be a valid, writable actor instance.
///
/// # Confidence
/// high - every source and destination offset is explicit; the semantic name
/// of the block is unknown.
pub unsafe fn land_barrel_set_death_params_80ab5e50(actor: usize) {
    let en = DEn::at(actor);
    en.set_death_pending(1);
    en.set_death_speed_x(ro_f32(F_0_2));
    en.set_death_speed_y(ro_f32(F_0_3));
    en.set_death_fall_limit(ro_f32(F_0_4));
    en.set_death_accel(ro_f32(F_0_5));
    en.set_death_state(platform::read_u32(rel(0x80B2_FD40)));
    en.set_death_unk_428(platform::read_u32(rel(0x80B2_FD44)));
    en.set_death_unk_42c(platform::read_u32(rel(0x80B2_FD48)));
    let word = platform::read_u32(rel(0x80B2_FD4C));
    en.set_death_variant((word >> 24) as u8);
    en.set_death_killer_slot((word >> 16) as u8);
}

/// Builds the model. It creates the frame heap, gets the lift_taru resource and its model (the
/// model is stored in res_file), creates the smdl from that model with the heap as its allocator,
/// sets soft lighting, and adjusts the heap.
///
/// # Original
/// - Ghidra: `FUN_80ab5350` at `0x80AB5350` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5350_FUN_80ab5350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with a model holder at `+0x524` and animation holder at
///   `+0x544`.
///
/// # Side effects
/// Resets the holder, loads `g3d/lift_taru.brres` (resource names at
/// `0x80B55698`/`0x80B55684`), stores the model at `+0x540`, builds the
/// animation record in a stack word, and binds it to the holder.
///
/// # Safety
/// `actor` and the two holders must be valid; the resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - every call, offset and the two surviving resource-name addresses
/// are literal in the export.
pub unsafe fn land_barrel_load_lift_taru_smdl_80ab5350(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        barrel.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(RES_MANAGER) + 4) as u32,
        rel(STR_LIFT_TARU),
        rel(STR_G3D_LIFT_TARU_BRRES),
    );
    platform::write_u32(barrel.res_file_addr() as usize, model);
    let mut record = GuestLocal::new([0u32; 4]);
    record[0] = call2(RES_FILE_GET_RES_MDL, barrel.res_file_addr(), rel(STR_LIFT_TARU));
    call6(
        SMDL_CREATE,
        barrel.smdl_addr(),
        record.as_mut_ptr() as u32,
        barrel.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, barrel.smdl_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, barrel.heap_alloc_addr());
}

/// Rebuilds the actor's transform from its position (raised by a fixed height) and its three
/// rotations, applied in Y, X and Z order. It then sets the smdl's local matrix and scale and runs
/// its calc.
///
/// # Original
/// - Ghidra: `FUN_80ab54b0` at `0x80AB54B0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab54b0_FUN_80ab54b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with position at `+0xAC..+0xB4`, rotations at
///   `+0x100..+0x104`, matrix at `+0x7C` and model holder at `+0x544`.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, its rotation fields, and attaches both the
/// matrix and the scale vector at `+0xDC` to the holder.
///
/// # Safety
/// `actor` and the holder must be valid.
///
/// # Confidence
/// high - the whole sequence is literal; the axis roles are inferred from the
/// three setter call order (`0x8016EDD0`, `0x8016ECB0`, `0x8016EEF0`).
pub unsafe fn land_barrel_update_matrix_and_smdl_80ab54b0(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        ro_f32(F_14_2) + body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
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
    call4_f64_f64_f64(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    let mut store = GuestLocal::new([angles[1]]);
    call2(M_MTX_YROT_M, body.matrix_addr(), store.as_mut_ptr() as u32);
    store[0] = angles[0];
    call2(M_MTX_XROT_M, body.matrix_addr(), store.as_mut_ptr() as u32);
    store[0] = angles[2];
    call2(M_MTX_ZROT_M, body.matrix_addr(), store.as_mut_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, barrel.smdl_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, barrel.smdl_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, barrel.smdl_addr(), 0);
}

/// Collision callback. It returns whether the contacted object's id differs from 0x156 and, when it
/// does, sets up the hit block on the actor.
///
/// # Original
/// - Ghidra: `FUN_80ab56d0` at `0x80AB56D0` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab56d0_FUN_80ab56d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the colliding actor (the export loses the argument at the call
///   site, but it is live in `r3`).
/// * `other` - unused second argument.
/// * `contact` - record whose word at `+0x04` points at the contacted object.
///
/// # Returns
/// `true` when the contacted object's `u16` at `+0x08` differs from `0x156`.
///
/// # Side effects
/// On a `true` result, calls [`land_barrel_set_death_params_80ab5e50`] to write the hit block.
///
/// # Safety
/// `contact + 4` must point at a readable object with a word at `+0x08`.
///
/// # Confidence
/// medium - the comparison and the conditional call are literal, but the
/// `0x156` id's meaning and the recovered `actor` argument are inferred.
pub unsafe fn da_en_land_barrel_hit_callback_shell(actor: usize, _other: usize, contact: usize) -> bool {
    let target = platform::read_u32(contact + 4) as usize;
    let different = platform::read_u16(target + 8) != 0x156;
    if different {
        // observed: the export prints FUN_80ab5e50() with no arguments; the
        // actor is still in r3 at that call.
        land_barrel_set_death_params_80ab5e50(actor);
    }
    different
}

/// Turn step. It adds a yaw increment proportional to the turn speed to the yaw, then holds a sound
/// at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ab5b40` at `0x80AB5B40` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5b40_FUN_80ab5b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with speed at `+0xE8`, yaw at `+0x100` and position at
///   `+0xAC`.
///
/// # Side effects
/// Adds `2048.0 * speed` to the `i16` yaw and calls `0x80199390` with the
/// actor word at `+0x00` and id `0x2CE`.
///
/// # Safety
/// `actor` must be live; the sound manager at `0x80429D60` and the position
/// must be valid.
///
/// # Confidence
/// medium - the flow is explicit, but the export renders the float load at
/// `+0xE8` as an integer cast (`(float)param_1[0x3a]`); it is reconstructed
/// as an `f32` read, consistent with every other speed field in the cluster.
pub unsafe fn land_barrel_add_speed_to_angle_x_and_hold_sound_80ab5b40(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let tag = fbase.id();
    let step = (ro_f32(F_2048) * body.speed().x()) as i32 as i16;
    let yaw = (body.angle().x() as u16).wrapping_add(step as u16);
    body.angle().set_x(yaw as i16);

    let mut position = GuestLocal::new([0u8; 12]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call5(
        SND_OBJCT_CMN_MAP_HOLD_SOUND,
        platform::read_u32(MAP_SOUND),
        0x2CE,
        tag,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// While tilt_timer is positive, it sets the Z rotation to tilt_timer times the sine of the current
/// tilt_angle (scaled by 1/256), then advances tilt_angle by 3072.
///
/// # Original
/// - Ghidra: `FUN_80ab5bd0` at `0x80AB5BD0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5bd0_FUN_80ab5bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with timer at `+0x550`, tilt at `+0x552` and output at
///   `+0x104`.
///
/// # Side effects
/// Adds `0x0C00` to the tilt and writes `timer * sin-like(tilt/256)` as an
/// `i16` at `+0x104` while the timer is positive.
///
/// # Safety
/// `actor` must be writable; the angular helper `0x80237BD0` must be callable.
///
/// # Confidence
/// medium - the GQR paired-single conversion artifacts were folded back to
/// the standard signed-int-to-double trick the export encodes; the angle math
/// itself is inferred.
pub unsafe fn land_barrel_wobble_angle_z_if_tilt_timer_80ab5bd0(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let body = DBaseActor::at(actor);
    let timer = barrel.tilt_timer();
    if timer > 0 {
        let tilt = barrel.tilt_angle();
        // observed: (double)(float)(1/256 * tilt) is passed to 0x80237BD0.
        let curved =
            // `sth` then `psq_l ..,1,3`: the halfword is widened unsigned.
            call1_f64_ret_f32(MATH_SIN_F_IDX, (ro_f32(F_0_003906) * tilt as u16 as f32) as f64);
        barrel.set_tilt_angle((tilt.wrapping_add(0x0C00)) as i16);
        // observed: `fmuls` (rounded to single) before `fctiwz`.
        let offset = (timer as f32 * curved) as i32 as i16;
        body.angle().set_z(offset as i16);
    }
}

/// Steps the Y rotation toward 16384 by 128 per call and clamps it there.
///
/// # Original
/// - Ghidra: `FUN_80ab5c70` at `0x80AB5C70` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5c70_FUN_80ab5c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `i16` angle lives at `+0x102`.
///
/// # Side effects
/// Writes at most two `u16` values at `+0x102`; no calls.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the two-branch clamp is literal, including the `0x80` step.
pub unsafe fn land_barrel_step_angle_y_to_4000_80ab5c70(actor: usize) {
    let body = DBaseActor::at(actor);
    let angle = body.angle().y();
    if angle > 0x4000 {
        let next = angle.wrapping_sub(0x80);
        body.angle().set_y(next as i16);
        if next > 0x3FFF {
            return;
        }
        body.angle().set_y(0x4000);
    } else {
        if angle > 0x3FFF {
            return;
        }
        let next = angle.wrapping_add(0x80);
        body.angle().set_y(next as i16);
        if next < 0x4001 {
            return;
        }
        body.angle().set_y(0x4000);
    }
}

/// Sets the facing from the low two bits of the spawn word: 1 sets the facing to 1, 2 sets it to 0,
/// and other values take the facing from the player's left/right query at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ab5cc0` at `0x80AB5CC0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5cc0_FUN_80ab5cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the spawn/mode word at `+0x04` and facing byte at
///   `+0x348`.
///
/// # Side effects
/// Writes the facing byte; the fallback branch calls `0x80096240(actor,
/// actor + 0xAC)`.
///
/// # Safety
/// `actor` and the collision helper must be valid.
///
/// # Confidence
/// high - the bit mask, both constants and the fallback call are literal.
pub unsafe fn land_barrel_set_facing_from_spawn_bits_80ab5cc0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    match fbase.params() & 3 {
        1 => act.set_facing(1),
        2 => act.set_facing(0),
        _ => {
            let facing = call2(
                D_EN_GET_PL_L_RFLAG,
                actor as u32,
                body.pos().addr,
            ) as u8;
            act.set_facing(facing);
        }
    }
}

/// Per-frame animation speed step. It sets the blend rate from a table indexed by anim_index and
/// the forward speed from the facing table, using the flipped facing when anim_mode is 1 and
/// cached_speed as the speed when anim_mode is 2. It sets the facing to 1 when the turn speed is
/// negative, and unless anim_mode is 2 it stores half the magnitude of the turn speed, capped at
/// 1.0, in cached_speed.
///
/// # Original
/// - Ghidra: `FUN_80ab5d30` at `0x80AB5D30` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5d30_FUN_80ab5d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with animation bytes at `+0x554`/`+0x555`, facing at
///   `+0x348`, speed at `+0xE8` and cached speed at `+0x558`.
///
/// # Side effects
/// Writes the blend rate at `+0x11C`, the forward speed at `+0xF4`, the
/// facing byte, and the cached forward speed at `+0x558`; calls
/// `0x8006CD90`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the flow is explicit, but the export reuses one float temporary
/// across four branches; the branch-local values are reconstructed by hand.
pub unsafe fn land_barrel_update_speed_x_and_facing_80ab5d30(actor: usize) {
    let barrel = DaEnLandBarrel::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mode = barrel.anim_mode() as i8;
    let table_index = barrel.anim_index() as i8 as isize;
    let mut forward = read_f32((rel(DAT_80B2FD18) as isize + table_index * 4) as usize);
    body.set_accel(ro_f32(F_0_025) * forward);

    let direction;
    if mode == 1 {
        direction = (act.facing() ^ 1) as i8 as isize;
    } else if mode == 0 {
        direction = act.facing() as i8 as isize;
    } else {
        forward = barrel.cached_speed();
        direction = act.facing() as i8 as isize;
    }

    body.speed_target().set_x(forward
            * read_f32((rel(DAT_80B2FC98) as isize + direction * 4) as usize)
            * ro_f32(F_2_2));

    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    if body.speed().x() >= ro_f32(F_0_6) {
        act.set_facing(0);
    } else {
        act.set_facing(1);
    }

    if mode != 2 {
        let damping = body.speed().x().abs() / ro_f32(F_2_2);
        barrel.set_cached_speed(damping);
        let limit = ro_f32(F_1_3);
        if limit < damping {
            barrel.set_cached_speed(limit);
        }
    }
}

/// Normalises a state object. When it is not null it destroys the object, and it also frees it when
/// the mode is positive; the state is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_80ab6a50` at `0x80AB6A50` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6a50_FUN_80ab6a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object, or null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`, then `0x802B9280(state)` when `mode > 0`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - byte-identical to [`goomba_state_dtor_80ab4fc0`].
pub unsafe fn s_f_state_virtual_id_da_en_land_barrel_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Forwards a deleting-destructor call on the state record to the first embedded sub-object of the
/// given object.
///
/// # Original
/// - Ghidra: `FUN_80ab6b70` at `0x80AB6B70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6b70_FUN_80ab6b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - enclosing object.
/// * `state` - state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kuribo_execute_state`].
///
/// # Confidence
/// medium - visible call exact, and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_land_barrel_execute_state(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as call_interface_slot_24_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x18);
}

/// Forwards a deleting-destructor call on the state record to the second embedded sub-object of the
/// given object.
///
/// # Original
/// - Ghidra: `FUN_80ab6ba0` at `0x80AB6BA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6ba0_FUN_80ab6ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - enclosing object.
/// * `state` - state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kuribo_execute_state`].
///
/// # Confidence
/// medium - byte-for-byte identical to [`s_f_state_id_da_en_land_barrel_execute_state`].
pub unsafe fn s_f_state_id_da_en_land_barrel_finalize_state(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as call_interface_slot_24_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x24);
}

/// Bounce exchange between two colliding actors. For each actor whose controller is in the Air or
/// Air_1st state, its vertical impulse is scaled (0.75 for the higher actor, -1.25 for the lower
/// one). The two turn speeds are averaged and given opposite signs with the first actor's facing
/// flipped, and a turn speed below 0.35 is zeroed for each such actor. It then starts a sound at
/// the first actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ab5710` at `0x80AB5710` (1064 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5710_FUN_80ab5710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`, `other`: the two colliding actors.
///
/// # Side effects
/// Rewrites `+0xEC` on both actors (the bounce impulse), flips the `+0x348`
/// side byte of `this`, splits the averaged `+0xE8` speed between them with
/// opposite signs, zeroes both when the result is below `0.35`, and raises the
/// `0x2D0` effect on the manager at `0x80429D60`.
///
/// # Safety
/// Both actors must be live and their `+0x394` owner objects must expose the
/// two vtable slots used below.
///
/// # Confidence
/// high - every branch and both tokens are literal; only the names of the two
/// `main.dol` type tokens are unknown, and they are used as operands only.
pub unsafe fn land_barrel_exchange_bounce_with_other_80ab5710(this: usize, other: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let this_impulse = body.speed().y().abs();
    let other_impulse = DBaseActor::at(other).speed().y().abs();

    if body.pos().y() > DBaseActor::at(other).pos().y() {
        // 0x80AB5774: the higher actor keeps 0.75 of its impulse.
        let a = w129_kind_test(this, rel(STATE_AIR_2));
        let b = w129_kind_test(this, rel(STATE_AIR_1ST_2));
        if a != 0 || b != 0 {
            body.speed().set_y(ro_f32(F_0_75) * this_impulse);
        }
        let c = w129_kind_test(other, rel(STATE_AIR_2));
        let d = w129_kind_test(other, rel(STATE_AIR_1ST_2));
        if c != 0 || d != 0 {
            DBaseActor::at(other).speed().set_y(ro_f32(F_NEG_1_25) * other_impulse);
        }
    } else {
        // 0x80AB587C: mirrored assignment for the lower actor.
        let a = w129_kind_test(this, rel(STATE_AIR_2));
        let b = w129_kind_test(this, rel(STATE_AIR_1ST_2));
        if a != 0 || b != 0 {
            body.speed().set_y(ro_f32(F_NEG_1_25) * this_impulse);
        }
        let c = w129_kind_test(other, rel(STATE_AIR_2));
        let d = w129_kind_test(other, rel(STATE_AIR_1ST_2));
        if c != 0 || d != 0 {
            DBaseActor::at(other).speed().set_y(ro_f32(F_0_75) * other_impulse);
        }
    }

    // 0x80AB5980: flip the side and exchange the averaged speed.
    let old = act.facing();
    let side = old ^ 1;
    act.set_facing(side);
    let sign = read_f32(rel(F_1_4) + side as usize * 4);
    let speed = ro_f32(F_0_5_2)
        * (body.speed().x().abs() + DBaseActor::at(other).speed().x().abs())
        * sign;
    body.speed().set_x(speed);
    DBaseActor::at(other).speed().set_x(-speed);

    if speed.abs() < ro_f32(F_0_35) {
        let a = w129_kind_test(this, rel(STATE_AIR_2));
        let b = w129_kind_test(this, rel(STATE_AIR_1ST_2));
        if a != 0 || b != 0 {
            body.speed().set_x(ro_f32(F_0_6));
        }
        let c = w129_kind_test(other, rel(STATE_AIR_2));
        let d = w129_kind_test(other, rel(STATE_AIR_1ST_2));
        if c != 0 || d != 0 {
            DBaseActor::at(other).speed().set_x(ro_f32(F_0_6));
        }
    }

    // 0x80AB5AE0: report the contact position to the effect manager.
    let manager = platform::read_u32(W129_PTR_80429D60);
    let mut local = GuestLocal::new([0u32; 2]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, local.as_mut_ptr() as u32, body.pos().addr);
    call4(SND_OBJCT_CMN_MAP_START_SOUND, manager, 0x2D0, local.as_ptr() as u32, 0);
}
