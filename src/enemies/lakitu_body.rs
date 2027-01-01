//! Unit lakitu_body: class daEnJugemBody_c (src/enemies/lakitu_body.rs), derived from dEn_c (layouts/actor/dEn_c.json); 0x830 bytes, constructed by da_en_jugem_body_c_class_init.
//! It is the body of a jugem platform: it follows its owner daEnJugem_c (layouts/actor/daEnJugem_c.json) every frame, tilts with the owner's speed and carries one player object at a time.
//! Class states: Move (update da_en_jugem_body_execute_state_move, wait step lakitu_body_tick_retry_or_throw_if_parent_in_move_80a94bf0) and ThrowActor (initialize da_en_jugem_body_initialize_state_throw_actor, update da_en_jugem_body_execute_state_throw_actor, throw machine lakitu_body_throw_state_machine_80a94eb0).
//! Other class methods: da_en_jugem_body_do_delete (delete), da_en_jugem_body_hit_callback_yoshi_hip_attk (yoshi hip attack hit callback), da_en_jugem_body_hit_callback_shell (shell hit callback), lakitu_body_set_target_lean_if_contact_80a94d10 (lean applied to the carried player).
//! The word "jugem" comes from the model and clip strings; the cloud reading is inferred from the owner's name, not from the code.
//! Start with da_en_jugem_body_c_class_init (construction), then da_en_jugem_body_execute_state_move and da_en_jugem_body_execute_state_throw_actor (per frame), then lakitu_body_throw_state_machine_80a94eb0 (throw machine).

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B2EC38, Tbl80B50DF8};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DaEnJugem};
use crate::game::layouts::{DActor, DaEnJugemBody};
use crate::game::layouts::{CarriedByJugem, CarriedObj, Contact, ContactPair, ContactPartner, ContactPoint, DActorMultiState, DBaseActor, DEn, FBase};

/// `dBaseActor_c::GetProfNameActorNum( unsigned short )`.
const D_BASE_ACTOR_GET_PROF_NAME_ACTOR_NUM: usize = 0x8006_CF10;
/// `dEn_c::hitCallback_YoshiHipAttk( dCc_c*, dCc_c* )`.
const D_EN_HIT_CALLBACK_YOSHI_HIP_ATTK: usize = 0x800A_02D0;
/// `dMultiMng_c::incEnemyDown( int )`.
const D_MULTI_MNG_INC_ENEMY_DOWN: usize = 0x800C_EA20;
/// `m3d::banm_c::getFrame( void ) const`.
const BANM_GET_FRAME: usize = 0x8016_8080;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STATE_ENTRY_BLOCK: usize = STATE_80B73F38;
const F_0: usize = DAT_80B2EBAC;
const F_1: usize = DAT_80B2EC34;
const F_1_24: usize = DAT_80B2EC74;
const STATE_MOVE: usize = STATE_80B73FB8;
const STATE_THROW_ACTOR: usize = STATE_80B740F8;
const F_16: usize = DAT_80B2EC6C;
const F_14: usize = DAT_80B2EC70;
const STATE_MOVE_2: usize = STATE_80B740B8;
const F_0_2: usize = DAT_80B2EB70;
const F_8: usize = DAT_80B2EB74;
const F_8_2: usize = DAT_80B2EB78;
const F_8_3: usize = DAT_80B2EB7C;
const F_0_3: usize = 0x80B2_EBAC;
const F_0_5: usize = 0x80B2_EBB4;
const F_32: usize = 0x80B2_EC58;
const F_2: usize = 0x80B2_EC60;
const F_NEG_2: usize = 0x80B2_EC5C;
const F_0_003906: usize = 0x80B2_EC64;
const F_3: usize = 0x80B2_EC68;


/// Move state update. It snaps the body onto its owner and recomputes the tilt; in the alternate
/// form it arms `armed` once when the owner is in its entry state and raises `fade` towards zero.
/// It arms `armed` once when the body is moving at least 1.24 units per frame, then runs the wait
/// step and advances the model animation when that step reports no state change.
///
/// # Original
/// - Ghidra: `FUN_80a95150` at `0x80A95150` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95150_FUN_80a95150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes `+0x810`, `+0x82C`; arms `+0x148`; advances the animation.
///
/// # Safety
/// The owner and its state vtable must be valid; `0x80162590` may return `0`.
///
/// # Confidence
/// medium - the flow is explicit, but the owner state check and the fade
/// timer roles are inferred from their guards.
pub unsafe fn da_en_jugem_body_execute_state_move(actor: usize) {
    let jugem = DaEnJugemBody::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(rel(0x80A9_47F0), actor as u32);
    call1(rel(0x80A9_50C0), actor as u32);

    if jugem.alt_form() == 1 {
        #[cfg(feature = "guest-memory")]
        let (owner, r4) = {
            let ret =
                crate::platform::call_registers(F_BASE_GET_CONNECT_PARENT, &[actor as u32], &[])
                    .expect("parent lookup failed");
            (ret.r3 as usize, ret.r4)
        };
        #[cfg(not(feature = "guest-memory"))]
        let (owner, r4) = (call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize, 0);
        let state = call2(
            vmethod(
                DActorMultiState::at(owner).state_mgr_addr() as usize,
                0,
                0x28,
            ),
            DActorMultiState::at(owner).state_mgr_addr(),
            r4,
        ) as usize;
        let matched = call2(
            vmethod(state, 0, 0x14),
            state as u32,
            rel(STATE_ENTRY_BLOCK) as u32,
        );

        // observed: `-1 < (int)(-x | x)` is the compiler's `x == 0` test.
        if (0u32.wrapping_sub(matched) | matched) as i32 >= 0 && jugem.armed() == 0 {
            jugem.set_armed(1);
            call1(D_CC_ENTRY, act.cc().addr);
        }

        let cap = ro_f32(F_0);
        if jugem.fade() < cap {
            let fade = jugem.fade() + ro_f32(F_1);
            jugem.set_fade(fade);
            if cap <= fade {
                jugem.set_fade(cap);
            }
        }
    }

    if ro_f32(F_1_24) <= body.scale().x() && jugem.armed() == 0 {
        jugem.set_armed(1);
        call1(D_CC_ENTRY, act.cc().addr);
    }

    #[cfg(feature = "guest-memory")]
    let (update, r4) = {
        let ret = crate::platform::call_registers(rel(0x80A9_4BF0usize), &[actor as u32], &[])
            .expect("model update query failed");
        (ret.r3, ret.r4)
    };
    #[cfg(not(feature = "guest-memory"))]
    let (update, r4) = (call1(rel(0x80A9_4BF0), actor as u32), 0);
    if update != 0 {
        call2(
            vmethod(jugem.model_addr() as usize, 0, 0x1C),
            jugem.model_addr(),
            r4,
        );
    }
}

/// Starts the throw: enters the first throw clip and clears `attached`.
///
/// # Original
/// - Ghidra: `FUN_80a95280` at `0x80A95280` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95280_FUN_80a95280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object starting a throw.
///
/// # Side effects
/// Selects clip `1` and writes `+0x824`.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the clip index and the clear are explicit.
pub unsafe fn da_en_jugem_body_initialize_state_throw_actor(actor: usize) {
    let jugem = DaEnJugemBody::at(actor);
    platform::in_frame(rel(0x80A9_4AD0u32), || lakitu_body_set_throw_clip_80a94ad0(actor, 1));
    jugem.set_attached(0);
}

/// Per-frame throw state update: follows the owner, runs the throw state machine and advances the
/// model animation.
///
/// # Original
/// - Ghidra: `FUN_80a952d0` at `0x80A952D0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a952d0_FUN_80a952d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object in the `throw_st` state.
///
/// # Side effects
/// Runs [`lakitu_body_snap_to_owner_or_delete_80a947f0`] and [`lakitu_body_throw_state_machine_80a94eb0`], then the `+0x74C` animation.
///
/// # Safety
/// The owner and both holders must be valid.
///
/// # Confidence
/// high - the three calls are explicit.
pub unsafe fn da_en_jugem_body_execute_state_throw_actor(actor: usize) {
    let jugem = DaEnJugemBody::at(actor);
    platform::in_frame(rel(0x80A9_47F0u32), || lakitu_body_snap_to_owner_or_delete_80a947f0(actor));
    platform::in_frame(rel(0x80A9_4EB0u32), || lakitu_body_throw_state_machine_80a94eb0(actor));
    call1(
        vmethod(jugem.model_addr() as usize, 0, 0x1C),
        jugem.model_addr(),
    );
}


/// Creates the body. It allocates and constructs the object, sets up its model, animation and
/// effect sub-objects, and returns the new object, or zero when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a93b10` at `0x80A93B10` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93b10_FUN_80a93b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocation fails. The export declares
/// `void`; the allocated pointer is left in `r3` for the caller
/// (`// inferred:`).
///
/// # Side effects
/// Allocates `0x830` bytes and initialises every sub-object listed above.
///
/// # Safety
/// The allocator `0x801628C0` and the five sub-object constructors must be
/// valid on the target.
///
/// # Confidence
/// high - every size, offset, vtable and call is explicit. The
/// `0x802DCD74`/`0x802DCDC0` save fragments in the export are compiler
/// prologue/epilogue, not calls, and are omitted.
pub unsafe fn da_en_jugem_body_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x830) as usize;
    let jugem = DaEnJugemBody::at(actor);
    if actor == 0 {
        return 0;
    }

    // inferred: the base constructor takes the new object in `r3`, which the
    // export does not print.
    call1(D_EN_CT, actor as u32);
    platform::write_u32(actor + DActor::OFFSET_VPTR, rel(VT_80B50938) as u32);
    call1(D_HEAP_ALLOCATOR_CT, (actor + 0x528) as u32);
    jugem.set_unk_544(0);
    call1(MDL_CT, (actor + 0x548) as u32);
    call1(FANM_CT, (actor + 0x588) as u32);
    jugem.set_unk_588(rel(DAT_80B330E0) as u32);
    call1(EFFECT_CT, (actor + 0x5C0) as u32);
    jugem.set_unk_5c0(VT_80329958 as u32);

    jugem.set_unk_6d4(0);
    jugem.set_unk_6d8(0);
    jugem.set_unk_6dc(0);
    jugem.set_unk_6dd(0);
    jugem.set_unk_6e0(0);
    jugem.set_unk_6e4(0);

    platform::write_u32(actor + DActor::OFFSET_VPTR, rel(VT_80B50E10) as u32);
    call1(D_HEAP_ALLOCATOR_CT, jugem.model_heap_addr());
    platform::write_u32(jugem.model_file_addr() as usize, 0);
    call1(MDL_CT, jugem.model_addr());
    call1(FANM_CT, jugem.anm_addr());
    platform::write_u32(jugem.anm_addr() as usize, rel(DAT_80B330E0) as u32);

    actor
}

/// Delete hook. It releases the carried player through the release step and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a93e20` at `0x80A93E20` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93e20_FUN_80a93e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object; the export declares no parameter, but the
///   call to `0x80A94B70` needs the live object in `r3` (`// inferred:`).
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs [`lakitu_body_delete_carried_object_80a94b70`].
///
/// # Safety
/// `actor` must be the live `jugem` object.
///
/// # Confidence
/// medium - the constant return is explicit; the receiver is recovered from
/// the callee signature.
pub unsafe fn da_en_jugem_body_do_delete(actor: usize) -> u32 {
    platform::in_frame(rel(0x80A9_4B70u32), || lakitu_body_delete_carried_object_80a94b70(actor));
    1
}

/// Leaves the platform state. When the carrier's slot byte is not the empty value, it posts a score
/// for the body and releases that slot in the score counter manager; then it switches to the
/// release state.
///
/// # Original
/// - Ghidra: `FUN_80a93fb0` at `0x80A93FB0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a93fb0_FUN_80a93fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object leaving the platform state.
///
/// # Side effects
/// Spawns/stops one effect and switches class state.
///
/// # Safety
/// The effect manager at `0x80429FB0`, the SDA floats and the class vtable at
/// `+0x60` must be valid.
///
/// # Confidence
/// high - both calls, their argument order and the state switch are explicit.
pub unsafe fn lakitu_body_add_owner_score_and_enemy_down_then_switch_80a93fb0(actor: usize) {
    let act = DActor::at(actor);
    if (act.owner_player() as u8) != 0xFF {
        // observed: r6 (`+0x38D`, `extsb`) is left set; the callee reads it.
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(DAT_8042CC88) as f64,
            read_f32(DAT_8042CC8C) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            4,
            act.owner_player() as i32 as u32,
        );
        call2(
            D_MULTI_MNG_INC_ENEMY_DOWN,
            platform::read_u32(DAT_80429FB0),
            act.owner_player() as i32 as u32,
        );
    }
    switch_state(actor, rel(STATE_80B74134));
}

/// Hit callback for the yoshi hip attack. It plays the dead clip, releases the carried player link
/// and forwards the hit to the base hit callback.
///
/// # Original
/// - Ghidra: `FUN_80a940a0` at `0x80A940A0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a940a0_FUN_80a940a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object being destroyed.
/// * `first`, `second` - two words forwarded unchanged to `0x800A02D0`.
///
/// # Side effects
/// Selects clip index `4` (`dead`), unlinks `+0x148` and calls
/// `0x800A02D0`.
///
/// # Safety
/// The model holders, the linked object and `0x800A02D0` must be valid.
///
/// # Confidence
/// high - the clip index, the unlink and the forwarded arguments are
/// explicit.
pub unsafe fn da_en_jugem_body_hit_callback_yoshi_hip_attk(actor: usize, first: u32, second: u32) {
    let act = DActor::at(actor);
    platform::in_frame(rel(0x80A9_4AD0u32), || lakitu_body_set_throw_clip_80a94ad0(actor, 4));
    call1(D_CC_RELEASE, act.cc().addr);
    call3(D_EN_HIT_CALLBACK_YOSHI_HIP_ATTK, actor as u32, first, second);
}

/// Snaps the body onto its owner: copies the owner's position, angles and speeds onto the body. It
/// retires the body when the owner is gone.
///
/// # Original
/// - Ghidra: `FUN_80a947f0` at `0x80A947F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a947f0_FUN_80a947f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object following its owner.
///
/// # Side effects
/// Nine word copies; may retire the actor.
///
/// # Safety
/// The owner returned by `0x80162590` must be live when non-zero.
///
/// # Confidence
/// high - the owner query and all nine copies are explicit.
pub unsafe fn lakitu_body_snap_to_owner_or_delete_80a947f0(actor: usize) {
    let body = DBaseActor::at(actor);
    let owner = call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    if owner == 0 {
        call1(F_BASE_DELETE_REQUEST, actor as u32);
        return;
    }

    body.pos().set_x(DaEnJugem::at(owner).node0_pos().x());
    body.pos().set_y(DaEnJugem::at(owner).node0_pos().y());
    body.pos().set_z(DaEnJugem::at(owner).node0_pos().z());
    body.angle().set_x(((DBaseActor::at(owner).angle().x() as u16)) as i16);
    body.angle().set_y(((DBaseActor::at(owner).angle().y() as u16)) as i16);
    body.angle().set_z(((DBaseActor::at(owner).angle().z() as u16)) as i16);
    body.scale().set_x(DBaseActor::at(owner).scale().x());
    body.scale().set_y(DBaseActor::at(owner).scale().y());
    body.scale().set_z(DBaseActor::at(owner).scale().z());
}

/// Builds the model. It creates the model heap, loads the jugem model and the wait clip into the
/// model and animation holders, and finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a949b0` at `0x80A949B0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a949b0_FUN_80a949b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object whose model is being created.
///
/// # Side effects
/// Allocates/loads model assets and initialises `+0x72C`, `+0x748`, `+0x74C`
/// and `+0x78C`.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, ids, stores and helper calls are explicit.
pub unsafe fn lakitu_body_load_model_and_wait_anm_80a949b0(actor: usize) {
    let jugem = DaEnJugemBody::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        jugem.model_heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_80B50DB8) as u32,
        rel(STR_80B50DA8) as u32,
    );
    platform::write_u32(jugem.model_file_addr() as usize, resource);

    let model = call2(RES_FILE_GET_RES_MDL, jugem.model_file_addr(), rel(STR_80B50DB8) as u32);
    let mut model_slot = GuestLocal::new([model, 0, 0, 0]);
    call6(
        MDL_CREATE,
        jugem.model_addr(),
        model_slot.as_mut_ptr() as u32,
        jugem.model_heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, jugem.model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, jugem.model_file_addr(), rel(STR_80B50DC0) as u32);
    let pair = GuestLocal::new([model, clip]);
    let clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_CHR_CREATE,
        jugem.anm_addr(),
        pair.as_ptr() as u32,
        clip_slot.as_ptr() as u32,
        jugem.model_heap_addr(),
        0,
    );

    let clip_ids = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        jugem.anm_addr(),
        jugem.model_addr(),
        clip_ids.as_ptr() as u32,
        0,
    );

    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        jugem.model_addr(),
        jugem.anm_addr(),
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, jugem.model_heap_addr());
}

/// Selects one of the throw clips by index, rebinds the animation with the blend, and records the
/// index in `throw_state`.
///
/// # Original
/// - Ghidra: `FUN_80a94ad0` at `0x80A94AD0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94ad0_FUN_80a94ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
/// * `index` - clip index, `1..4` in every observed call.
///
/// # Side effects
/// Rebinds `+0x78C`, applies the blend and writes `+0x818`.
///
/// # Safety
/// The model table, both holders and `0x801680E0` must be valid.
///
/// # Confidence
/// high - the table lookup, the loop-flag lookup and the three calls are
/// explicit; the clip strings are read from the REL image.
pub unsafe fn lakitu_body_set_throw_clip_80a94ad0(actor: usize, index: u32) {
    let jugem = DaEnJugemBody::at(actor);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        jugem.model_file_addr(),
        Tbl80B50DF8::at(rel(PTR_80B50DF8)).arr_0(index as usize),
    );

    let clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        jugem.anm_addr(),
        jugem.model_addr(),
        clip_slot.as_ptr() as u32,
        Tbl80B2EC38::at(rel(DAT_80B2EC38)).arr_0(index as usize),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        jugem.model_addr(),
        jugem.anm_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        jugem.anm_addr(),
    );
    jugem.set_throw_state(index as i32);
}

/// Releases the carried player: it looks up `carried_id`, retires that object if it still exists,
/// and clears `carried_id`.
///
/// # Original
/// - Ghidra: `FUN_80a94b70` at `0x80A94B70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94b70_FUN_80a94b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object holding the handle.
///
/// # Side effects
/// Retires the registered object and clears `+0x7F4`.
///
/// # Safety
/// The handle must be a live registry id when non-zero.
///
/// # Confidence
/// high - the guard, both identical arms and the clear are explicit.
pub unsafe fn lakitu_body_delete_carried_object_80a94b70(actor: usize) {
    let jugem = DaEnJugemBody::at(actor);
    let handle = jugem.carried_id();
    if handle == 0 {
        return;
    }

    if jugem.alt_form() == 1 {
        let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle);
        if object != 0 {
            call1(F_BASE_DELETE_REQUEST, object);
        }
    } else {
        let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, handle);
        if object != 0 {
            call1(F_BASE_DELETE_REQUEST, object);
        }
    }
    jugem.set_carried_id(0);
}

/// Wait step. It checks whether the owner is in its move state; if so it starts or counts down
/// `retry_timer`, and it switches the body to ThrowActor when the timer expires or the alternate
/// form is set. It returns zero when it switched state.
///
/// # Original
/// - Ghidra: `FUN_80a94bf0` at `0x80A94BF0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94bf0_FUN_80a94bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object in its wait state.
///
/// # Returns
/// `0` when [`STATE_THROW_ACTOR`] was entered, `1` otherwise.
///
/// # Side effects
/// Writes `+0x820`; may switch class state.
///
/// # Safety
/// The owner and its state vtable must be valid; the owner may be `0` (the
/// export tests it).
///
/// # Confidence
/// medium - the state test and the timer arithmetic are explicit; the
/// `0x8006CF10` result range is only known from the `4` comparison.
pub unsafe fn lakitu_body_tick_retry_or_throw_if_parent_in_move_80a94bf0(actor: usize) -> u32 {
    let jugem = DaEnJugemBody::at(actor);
    let fbase = FBase::at(actor);
    let owner = call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    if owner != 0 {
        let state = call1(
            vmethod(DActorMultiState::at(owner).state_mgr_addr() as usize, 0, 0x28),
            DActorMultiState::at(owner).state_mgr_addr(),
        ) as usize;
        let matched = call2(
            vmethod(state, 0, 0x14),
            state as u32,
            rel(STATE_MOVE) as u32,
        );

        // observed: `(int)(-x | x) < 0` is the compiler's `x != 0` test.
        if ((0u32.wrapping_sub(matched) | matched) as i32) < 0 {
            if jugem.retry_timer() == 0 {
                let mut switch_now = false;
                if jugem.alt_form() == 0 {
                    if (call2(D_BASE_ACTOR_GET_PROF_NAME_ACTOR_NUM, actor as u32, 0x39) as i32) < 4 {
                        switch_now = true;
                    }
                } else {
                    jugem.set_retry_timer(0x2D as i32);
                    switch_now = true;
                }

                if switch_now {
                    switch_state(actor, rel(STATE_THROW_ACTOR));
                    return 0;
                }

                if jugem.alt_form() == 0 {
                    if (fbase.params() >> 24) & 1 == 0 {
                        jugem.set_retry_timer(0x8C as i32);
                    } else {
                        jugem.set_retry_timer(0x118 as i32);
                    }
                }
            } else {
                let timer = jugem.retry_timer() - 1;
                jugem.set_retry_timer(timer);
            }
        }
    }
    1
}

/// Throw state machine over `throw_state`. State 1 spawns and attaches the carried player when the
/// clip reaches its frame, then waits for the clip to finish. State 2 counts `wait_timer` down and
/// then starts the throw clip. State 3 releases the carried player with a lean at the frame mark
/// and returns the body to Move when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80a94eb0` at `0x80A94EB0` (528 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94eb0_FUN_80a94eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object; `+0x818` is the state index (`0x206` in the
///   export's word-index form).
///
/// # Returns
/// `0` after a state switch, `1` when the state is unchanged.
///
/// # Side effects
/// Spawns/retires the carried player object, rebinds clips and writes
/// `+0x7F4`, `+0x824` and `+0x828`.
///
/// # Safety
/// The two spawn helpers (`0x80A443A0`, `0x80B14D80`), the release helper
/// `0x80A94D10` and the clip holder must be valid.
///
/// # Confidence
/// medium - the state flow is explicit and every call is kept by address, but
/// the two spawn helpers have damaged exports and `0x80A94D10` is not
/// modelled.
pub unsafe fn lakitu_body_throw_state_machine_80a94eb0(actor: usize) -> u32 {
    let jugem = DaEnJugemBody::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let state = jugem.throw_state();

    if state == 1 {
        let frame = call1_ret_f32(BANM_GET_FRAME, jugem.anm_addr()) as f64;
        if ro_f32(F_16) as f64 <= frame && (jugem.attached() as i32) == 0 {
            if jugem.alt_form() == 1 {
                let player = call1(rel(FN_80A443A0), body.pos().addr) as usize;
                if player != 0 {
                    CarriedByJugem::at(player).set_unk_9f8(fbase.id());
                    CarriedByJugem::at(player).set_unk_9fc(1);
                    jugem.set_carried_id(CarriedByJugem::at(player).id());
                }
            } else {
                let mode = ((fbase.params() & 3) << 4) | 1;
                let player = call2(rel(FN_80B14D80), body.pos().addr, mode) as usize;
                if player != 0 {
                    CarriedByJugem::at(player).set_unk_9d4(fbase.id());
                    CarriedByJugem::at(player).set_unk_9d8(1);
                    jugem.set_carried_id(CarriedByJugem::at(player).id());
                }
            }
            jugem.set_attached(1);
        }

        if call1(FANM_IS_STOP, jugem.anm_addr()) != 0 {
            jugem.set_wait_timer(0xF as i32);
            platform::in_frame(rel(0x80A9_4AD0u32), || lakitu_body_set_throw_clip_80a94ad0(actor, 2));
            return 0;
        }
    } else if state == 2 {
        if jugem.wait_timer() != 0 {
            let timer = jugem.wait_timer() - 1;
            jugem.set_wait_timer(timer);
        }
        if jugem.wait_timer() == 0 {
            jugem.set_attached(0);
            platform::in_frame(rel(0x80A9_4AD0u32), || lakitu_body_set_throw_clip_80a94ad0(actor, 3));
        }
    } else if state == 3 {
        let frame = call1_ret_f32(BANM_GET_FRAME, jugem.anm_addr()) as f64;
        if ro_f32(F_14) as f64 <= frame && (jugem.attached() as i32) == 0 {
            jugem.set_attached(1);
            if jugem.carried_id() != 0 {
                if jugem.alt_form() == 1 {
                    // inferred: the export drops the argument; the handle at
                    // +0x7F4 is the only id in scope.
                    let player =
                        call1(F_MANAGER_SEARCH_BASE_BY_ID, jugem.carried_id()) as usize;
                    if player != 0 {
                        CarriedByJugem::at(player).set_unk_9fc(0);
                        call2(rel(FN_80A94D10), actor as u32, player as u32);
                    }
                } else {
                    let player =
                        call1(F_MANAGER_SEARCH_BASE_BY_ID, jugem.carried_id()) as usize;
                    if player != 0 {
                        CarriedByJugem::at(player).set_unk_9d8(0);
                        call2(rel(FN_80A94D10), actor as u32, player as u32);
                    }
                }
                jugem.set_carried_id(0);
            }
        }

        if call1(FANM_IS_STOP, jugem.anm_addr()) != 0 {
            switch_state(actor, rel(STATE_MOVE_2));
            return 0;
        }
    }
    1
}

/// Derives the four tilt values of the body from its two speed values.
///
/// # Original
/// - Ghidra: `FUN_80a950c0` at `0x80A950C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a950c0_FUN_80a950c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes the four tilt words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four products are explicit.
pub unsafe fn lakitu_body_set_four_cc_floats_from_scale_80a950c0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let x = body.scale().x();
    let y = body.scale().y();

    // The four products are stored at r1+8 before the collision fields.
    let values = [
        ro_f32(F_0_2) * x,
        ro_f32(F_8) * y,
        ro_f32(F_8_2) * x,
        ro_f32(F_8_3) * y,
    ];
    let scratch = platform::GuestLocal::at_frame(8, values);
    let _ = scratch.as_ptr();
    act.cc().set_unk_1c(values[0]);
    act.cc().set_unk_20(values[1]);
    act.cc().set_unk_24(values[2]);
    act.cc().set_unk_28(values[3]);
}

/// Turns the body's pitch by a fixed step.
///
/// # Original
/// - Ghidra: `FUN_80a95120` at `0x80A95120` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95120_FUN_80a95120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `jugem` object.
///
/// # Side effects
/// Writes `+0x100`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the single read-modify-write is explicit.
pub unsafe fn rotate_angle_x_by_minus_44c_80a95120(actor: usize) {
    let body = DBaseActor::at(actor);
    let pitch = body.angle().x();
    body.angle().set_x((pitch.wrapping_sub(0x44C)) as i16);
}

/// Node callback: clears the node's first flag and arms it when the count is positive. It returns
/// the node.
///
/// # Original
/// - Ghidra: `FUN_80a959a0` at `0x80A959A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a959a0_FUN_80a959a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - both calls and the `count > 0` test are explicit.
pub unsafe fn s_f_state_id_da_en_jugem_body_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Same node callback as the one before it, kept as a separate copy for the second vtable.
///
/// # Original
/// - Ghidra: `FUN_80a95a00` at `0x80A95A00` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95a00_FUN_80a95a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jugem_body_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_jugem_body_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Returns a fixed constant address of a shared object outside this file.
///
/// # Original
/// - Ghidra: `FUN_80a95a60` at `0x80A95A60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95a60_FUN_80a95a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`.
/// // unknown: the object behind it is outside this REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn return_data_80357bf4_80a95a60() -> u32 {
    0x8035_7BF4
}

/// Returns a second fixed constant address of a shared object outside this file.
///
/// # Original
/// - Ghidra: `FUN_80a95a70` at `0x80A95A70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95a70_FUN_80a95a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BB4`.
/// // unknown: the object behind it is outside this REL.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn return_data_80357bb4_80a95a70() -> u32 {
    0x8035_7BB4
}

/// Walks up to five owner links from a node and returns the first node whose owner answers the
/// query; when none does, it continues from the fifth owner.
///
/// # Original
/// - Ghidra: `FUN_80a95b60` at `0x80A95B60` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95b60_FUN_80a95b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node with an owner pointer at `+0x30`.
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
pub unsafe fn lakitu_body_find_node_before_matching_link_80a95b60(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let owner = ChainNode::at(current).child() as usize;
        if call1(vmethod(owner, 0, 0xC), owner as u32) != 0 {
            return current;
        }
        current = ChainNode::at(current).child() as usize;
    }
    platform::in_frame(rel(0x80A9_5B60u32), || lakitu_body_find_node_before_matching_link_80a95b60(current))
}

/// Compares the part of an object's name after the colon with a given name. It returns true when
/// the two parts are equal.
///
/// # Original
/// - Ghidra: `FUN_80a95c40` at `0x80A95C40` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95c40_FUN_80a95c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose vtable `+0x20` returns a `char*` name.
/// * `name` - comparison string.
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
/// compare result; the export does not name either libc function.
pub unsafe fn s_f_state_id_da_en_jugem_body_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let own_name = call1(vmethod(object, 0, 0x20), object as u32) as usize;
    let own_colon = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix as u32) == 0
}

/// State trampoline: forwards the call to the second object through the interface adjustor at the
/// first object's first slot.
///
/// # Original
/// - Ghidra: `FUN_80a95d00` at `0x80A95D00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95d00_FUN_80a95d00.c`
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
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jugem_body_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// State trampoline: forwards the call to the second object through the interface adjustor at the
/// first object's second slot.
///
/// # Original
/// - Ghidra: `FUN_80a95d30` at `0x80A95D30` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95d30_FUN_80a95d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jugem_body_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 130c.5 `0x80A94D10` contact-driven lean and effect ---------------------

/// Leans the target player away from a contact and emits the lean effect at the target's position.
/// The lean value is built from the contact's scale and the body's angle, clamped to a fixed range,
/// and the target's `lean` and `lean_negative` are written.
///
/// # Original
/// - Ghidra: `FUN_80a94d10` at `0x80A94D10` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94d10_FUN_80a94d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x102` angle is mirrored.
/// - `target`: the actor that receives the lean and the effect position.
///
/// # Side effects
/// Emits effect `0x1B9` and writes four `target` fields.
///
/// # Safety
/// Both actors, the contact query and the effect manager must be live.
///
/// # Confidence
/// medium - every constant and store is literal and the single `qr3` site is
/// the negated angle; the meaning of `lakitu_search_near_player_write_two_words_80a92320`'s first output is
/// `// inferred:` from the two comparison thresholds.
pub unsafe fn lakitu_body_set_target_lean_if_contact_80a94d10(this: usize, target: usize) {
    let body = DBaseActor::at(this);
    let zero = ro_f32(F_0_3);
    let mut first = GuestLocal::new([0u32; 2]);
    let mut second = GuestLocal::new([0u32; 1]);
    write_f32(first.as_mut_ptr() as usize, zero);
    write_f32(second.as_mut_ptr() as usize, zero);

    let contact = platform::in_frame(rel(0x80A9_2320u32), || lakitu_search_near_player_write_two_words_80a92320(
        this,
        first.as_mut_ptr() as usize,
        second.as_mut_ptr() as usize,
    ));
    if contact == 0 {
        return;
    }

    let measured = read_f32(first.as_ptr() as usize);
    let base = ro_f32(F_0_5) * Contact::at(contact).unk_e8();
    let table = if measured.abs() >= ro_f32(F_32) {
        rel(0x80B2_EC54usize)
    } else {
        rel(0x80B2_EC50)
    };
    let extra = read_f32(table);

    let mut value;
    if measured < zero {
        value = base - extra;
        if value < ro_f32(F_NEG_2) {
            value = ro_f32(F_NEG_2);
        }
    } else {
        value = base + extra;
        if value > ro_f32(F_2) {
            value = ro_f32(F_2);
        }
    }

    let flipped = body.angle().y().wrapping_neg();
    let phase = (flipped as u16) as f32 * ro_f32(F_0_003906);
    let sine = w147_sin16(phase);
    let value = value * sine;
    let negative = value < zero;

    let sound = platform::read_u32(ENEMY_SOUND);
    let mut position = GuestLocal::new([0u32; 3]);
    let base_ptr = position.as_mut_ptr() as usize;
    platform::write_u32(base_ptr, CarriedObj::at(target).position().x().to_bits());
    platform::write_u32(base_ptr + 4, CarriedObj::at(target).position().y().to_bits());
    platform::write_u32(base_ptr + 8, CarriedObj::at(target).position().z().to_bits());
    let mut packed = GuestLocal::new([0u32; 2]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        packed.as_mut_ptr() as usize as u32,
        base_ptr as u32,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        sound,
        0x1B9,
        packed.as_ptr() as usize as u32,
        0,
    );

    CarriedObj::at(target).set_lean_negative(negative as u8);
    CarriedObj::at(target).set_lean(value);
    CarriedObj::at(target).set_unk_ec(ro_f32(F_3));
    CarriedObj::at(target).set_unk_f0(zero);
}

// --- 131b.6 `0x80A94100` pair-contact record builder, counter variant -------

/// Hit callback for the shell contact. It advances the partner's `slot_counter` (up to 8) when the
/// partner's class is below 4, resolves the slot, and fills the body's contact record from the
/// point and the side value.
///
/// # Original
/// - Ghidra: `FUN_80a94100` at `0x80A94100` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a94100_FUN_80a94100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the record owner; `+0x510` its slot block, `+0x414..+0x432` the
///   record.
/// - `point_src`: source of the `+0x90`/`+0x94` position pair.
/// - `pair`: record whose `+4` is the partner actor.
///
/// # Side effects
/// Advances the partner's `+0x134` counter, applies its side animation code and
/// writes the nine record words.
///
/// # Safety
/// The partner actor, its vtable and `point_src` must be live.
///
/// # Confidence
/// high - the `bVar1 < 4` gate, the counter clamp, both template blocks and the
/// `0x80B2EBD8` `z` sentinel are literal.
pub unsafe fn da_en_jugem_body_hit_callback_shell(this: usize, point_src: usize, pair: usize) {
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let partner = ContactPair::at(pair).partner() as usize;
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (ContactPartner::at(partner).pos_x() + ContactPartner::at(partner).unk_d0()) as f64,
    ) as u8;

    let class_pointer = call1(
        vmethod(partner, 0x60, 0x6C),
        partner as u32,
    ) as usize;
    let class = platform::read_u8(class_pointer);

    let mut position = GuestLocal::new([0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, ContactPoint::at(point_src).point_x().to_bits());
    platform::write_u32(base + 4, ContactPoint::at(point_src).point_y().to_bits());
    platform::write_u32(base + 8, platform::read_u32(rel(0x80B2_EBD8)));
    call2(D_EN_HITDAMAGE_EFFECT, this as u32, base as u32);

    let mut slot = 0xFFFF_FFFFu32;
    if class < 4 {
        call3(
            D_ACTOR_SLIDE_COMBO_SE,
            partner as u32,
            (ContactPartner::at(partner).slot_counter() as u32),
            0,
        );
        let mut next = ContactPartner::at(partner).slot_counter() + 1;
        ContactPartner::at(partner).set_slot_counter(next);
        // observed: the raw test is `7 < n`, i.e. a clamp at 8.
        if next > 7 {
            next = 8;
            ContactPartner::at(partner).set_slot_counter(next);
        }
        slot = call2(
            D_EN_COMBO_GET_COMBO_SCORE,
            (this + 0x510) as u32,
            (ContactPartner::at(partner).slot_counter() as u32),
        );
    }

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(platform::read_u32(0x8042_C1B0 + side as usize * 4)));
    en.set_death_speed_y(f32::from_bits(platform::read_u32(0x8042_C2D4)));
    en.set_death_fall_limit(f32::from_bits(platform::read_u32(0x8042_C2D8)));
    en.set_death_accel(f32::from_bits(platform::read_u32(0x8042_C2D0)));
    en.set_death_state(platform::read_u32(rel(0x80B2_EBC8)));
    en.set_death_unk_428(slot);
    en.set_death_unk_42c(platform::read_u32(rel(0x80B2_EBD0)));
    en.set_death_variant(side);
    en.set_death_killer_slot(class);
}
