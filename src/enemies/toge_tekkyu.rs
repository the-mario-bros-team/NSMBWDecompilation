//! daEnTogeTekkyu_c: the iron-ball enemy (model g3d/iron_ball.brres, sounds Wm_en_iron, Wm_en_landsmoke_s).
//! Spawn: da_en_toge_tekkyu_create_80b13040 (create entry), gated by the spawn check toge_tekkyu_check_near_player_on_allowed_side_80b13220 and the facing setup toge_tekkyu_set_facing_from_flags_80b13300.
//! States: Wait, Move, Waki and InIceLump, registered by register_toge_tekkyu_states; each has its own execute step.
//! Execute steps: da_en_toge_tekkyu_execute_state_wait (Wait), da_en_toge_tekkyu_execute_state_waki (Waki), da_en_toge_tekkyu_execute_state_in_ice_lump (InIceLump); da_en_toge_tekkyu_execute_state_move (Move) is the main step.
//! Helpers: landing smoke toge_tekkyu_spawn_landing_smoke_80b13950, hit response toge_tekkyu_random_hit_response_80b13620, bounce toge_tekkyu_bounce_step_80b137a0, animation toge_tekkyu_set_accel_by_slope_and_target_speed_80b13840, iron sound toge_tekkyu_play_iron_effect_80b138e0.
//! Start at da_en_toge_tekkyu_execute_state_move (Move step) and da_en_toge_tekkyu_create_80b13040 (spawn).

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor, DBaseActor, DEn, DaEnTogeTekkyu, FBase};

/// `dBc_c::getFootAttr( void )`.
const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `dBc_c::getSakaType( void )`.
const D_BC_GET_SAKA_TYPE: usize = 0x8007_0760;
/// `dBc_c::getSakaDir( void )`.
const D_BC_GET_SAKA_DIR: usize = 0x8007_07E0;
/// `m3d::smdl_c::__ct( void )`.
const SMDL_CT: usize = 0x8016_A2F0;
/// `m3d::smdl_c::create( nw4r::g3d::ResMdl, mAllocator_c*, unsigned long, int, unsigned long* )`.
const SMDL_CREATE: usize = 0x8016_A3A0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = DAT_80B32120;
const F_2: usize = DAT_80B3218C;
const F_NEG_0_5: usize = DAT_80B32188;
const F_0_1875: usize = DAT_80B32194;
const F_1: usize = DAT_80B32118;
const F_0_5: usize = DAT_80B32180;
const STATE_WAIT: u32 = 0x80B7_8D78;
const STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_WAIT: u32 = 0x80B6_93F8;
const STATE_MOVE: u32 = 0x80B7_8DB8;
const STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_MOVE: u32 = 0x80B6_9418;
const STATE_WAKI: u32 = 0x80B7_8DF8;
const STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_WAKI: u32 = 0x80B6_9438;
const STATE_IN_ICE_LUMP: u32 = 0x80B7_8E38;
const STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_IN_ICE_LUMP: u32 = 0x80B6_9458;
const F_16: usize = DAT_80B32124;
const F_32: usize = DAT_80B32128;
const F_256: usize = DAT_80B3211C;
const F_432: usize = DAT_80B3212C;
const F_12: usize = DAT_80B32150;
const F_5500: usize = DAT_80B32154;
const F_0_5_2: usize = DAT_80B32158;
const F_0_003906: usize = DAT_80B32160;
const F_2_2: usize = DAT_80B32110;
const F_0_2: usize = DAT_80B320F8;
const F_14: usize = DAT_80B32174;
const F_1_5: usize = DAT_80B32178;
const F_10: usize = DAT_80B3217C;
const F_3072: usize = DAT_80B32184;


/// Wait state step: when release_flag is set it switches to Move at once. Otherwise it moves the
/// body by its vertical speed and, if the ground check reports contact, zeroes the vertical speed.
///
/// # Original
/// - Ghidra: `FUN_80b13c30` at `0x80B13C30` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13c30_FUN_80b13c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Writes `+0xB0` and `+0xEC`, and may switch state.
///
/// # Safety
/// The `+0x1EC` probe and the class vtable must be valid.
///
/// # Confidence
/// medium - every store and branch is literal; the `+0x556` flag's role is
/// inferred from the sibling steps.
pub unsafe fn da_en_toge_tekkyu_execute_state_wait(actor: usize) {
    let toge = DaEnTogeTekkyu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if toge.release_flag() == 0 {
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        body.pos().set_y(body.pos().y() + body.speed().y());
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            body.speed().set_y(ro_f32(F_0));
        }
    } else {
        switch_state(actor, rel(DESC_80B78DB8));
    }
}

/// Waki state step: moves the body by its vertical speed; when the ground check reports contact it
/// scales the vertical speed by -0.5, caps it at 2.0 and switches to Move.
///
/// # Original
/// - Ghidra: `FUN_80b13ce0` at `0x80B13CE0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13ce0_FUN_80b13ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Writes `+0xB0`, `+0xEC` and may switch state.
///
/// # Safety
/// The `+0x1EC` probe and the class vtable must be valid.
///
/// # Confidence
/// medium - the multiply, the clamp and the switch are literal; the call to
/// `0x8006CDE0` prints no argument in the export.
pub unsafe fn da_en_toge_tekkyu_execute_state_waki(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    body.pos().set_y(body.pos().y() + body.speed().y());

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        let limit = ro_f32(F_2);
        let mut speed = body.speed().y() * ro_f32(F_NEG_0_5);
        if limit < speed {
            speed = limit;
        }
        body.speed().set_y(speed);
        switch_state(actor, rel(DESC_80B78DB8));
    }
}

/// InIceLump state step: when release_flag is set it advances the collision helper and switches to
/// Move.
///
/// # Original
/// - Ghidra: `FUN_80b13db0` at `0x80B13DB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13db0_FUN_80b13db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Advances the animation object and may switch state.
///
/// # Safety
/// The `+0x148` object and the class vtable must be valid.
///
/// # Confidence
/// medium - the guard, the call and the switch are literal; the flag's role
/// is inferred from the sibling steps.
pub unsafe fn da_en_toge_tekkyu_execute_state_in_ice_lump(actor: usize) {
    let toge = DaEnTogeTekkyu::at(actor);
    let act = DActor::at(actor);
    if toge.release_flag() != 0 {
        call1(D_CC_ENTRY, act.cc().addr);
        switch_state(actor, rel(DESC_80B78DB8));
    }
}

/// Move state step, the main per-frame update: it moves the body, plays the landing smoke and sound
/// on touchdown (guarded by foot_prev and landing_latch), and updates the facing side from
/// horizontal motion. A contact that matches the current side makes it bounce (toge_tekkyu_bounce_step_80b137a0); it
/// ends with the yaw step and the animation selection.
///
/// # Original
/// - Ghidra: `FUN_80b13e60` at `0x80B13E60` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13e60_FUN_80b13e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Many writes to the motion, side and animation fields, two effects and one
/// sound, plus the `+0x208` probe pointer swap.
///
/// # Safety
/// The `+0x1EC` probe, the class vtable and the effect manager
/// `0x80429D60` must be valid.
///
/// # Confidence
/// medium - every call, mask and table is literal; the state roles and the
/// `+0x208` pointer swap are inferred.
pub unsafe fn da_en_toge_tekkyu_execute_state_move(actor: usize) {
    let toge = DaEnTogeTekkyu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_X, actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    let previous = call1(D_BC_IS_FOOT, act.bc().addr);
    toge.set_foot_prev(previous);
    call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);

    if toge.landing_latch() != 0 {
        // observed: the comma expression runs 0x800957B0 unconditionally,
        // then tests +0xEC.
        call4_f64x3(
            D_EN_BOUND,
            ro_f32(F_0_1875) as f64,
            ro_f32(F_1) as f64,
            ro_f32(F_0_5) as f64,
            actor as u32,
        );
        if body.speed().y() != ro_f32(F_0) {
            toge.set_landing_latch(0);
        }
    }

    let zero = ro_f32(F_0);
    if !(body.pos().x() - body.prev_pos().x() >= zero) {
        act.set_facing(1);
    } else {
        act.set_facing(0);
    }

    if call1(D_BC_IS_FOOT, act.bc().addr) == 0 {
        body.set_accel(zero);
    } else {
        if toge.foot_prev() == 0 {
            platform::in_frame(rel(0x80B1_3950u32), || toge_tekkyu_spawn_landing_smoke_80b13950(actor));
            let amount = toge_tekkyu_scaled_max_speed_component_80b13a10(actor) as i16 as i32 as u32;
            let mut position = GuestLocal::at_frame_unwritten(0x10, [0u8; 8]);
            let sound_object = platform::read_u32(MAP_SOUND);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
            call5(
                FN_80198FC0,
                sound_object,
                0x2D4,
                position.as_mut_ptr() as u32,
                amount,
                0,
            );
            toge.set_landing_latch(1);
        }

        if body.speed().x() != zero {
            platform::in_frame(rel(0x80B1_38E0u32), || toge_tekkyu_play_iron_effect_80b138e0(actor));
        }

        body.speed().set_y(zero);
        platform::in_frame(rel(0x80B1_3840u32), || toge_tekkyu_set_accel_by_slope_and_target_speed_80b13840(actor));
    }

    if (act.unk_34a() & 4) == 0 {
        if call2(
            D_BC_CHECK_HEAD,
            act.bc().addr,
            act.bc().unk_88(),
        ) != 0
        {
            body.speed().set_y(zero);
        }
    } else {
        let mut probe = GuestLocal::at_frame(0x18, [zero, ro_f32(F_1), zero]);
        act.bc().set_unk_1c(probe.as_mut_ptr() as u32);
        if call2(
            D_BC_CHECK_HEAD,
            act.bc().addr,
            act.bc().unk_88(),
        ) != 0
        {
            body.speed().set_y(zero);
        }
        act.bc().set_unk_1c(body.speed().addr);
    }

    call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    let side = act.facing();
    // observed: the byte is always 0 or 1; the mask below mirrors the PPC
    // `slw` five-bit shift count.
    if (act.bc().unk_88() & (0x15u32 << (side & 0x1F))) != 0 {
        if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
            toge.set_landing_latch(1);
        }
        act.set_facing(side ^ 1);
        noop_80b13a00();
        platform::in_frame(rel(0x80B1_37A0u32), || toge_tekkyu_bounce_step_80b137a0(actor));
    }

    toge_tekkyu_advance_roll_by_speed_x_80b13a60(actor);

    if body.speed().x() != zero {
        let amount = toge_tekkyu_scaled_max_speed_component_80b13a10(actor) as i16 as i32 as u32;
        let first_word = fbase.id();
        let mut position = GuestLocal::at_frame_unwritten(8, [0u8; 8]);
        let sound_object = platform::read_u32(MAP_SOUND);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
        call6(
            FN_801995A0,
            sound_object,
            0x2D3,
            first_word,
            position.as_mut_ptr() as u32,
            amount,
            0,
        );
    }
}


/// Registers the four states Wait, Move, Waki and InIceLump, each with its state table and the
/// shared destroy callback.
///
/// # Original
/// - Ghidra: `FUN_80b14220` at `0x80B14220` (824 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14220_FUN_80b14220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four distinct `daEnTogeTekkyu_c::StateID_*` strings.
pub unsafe fn register_toge_tekkyu_states() {
    register_state(
        rel(0x80B7_8D68),
        rel(STATE_WAIT as usize),
        rel(STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_WAIT as usize), // StateID_Wait
        rel(0x80B6_947C),
        rel(0x80B6_9368),
        rel(0x80B1_4560),
        None,
    );
    register_state(
        rel(0x80B7_8DA8),
        rel(STATE_MOVE as usize),
        rel(STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_MOVE as usize), // StateID_Move
        rel(0x80B6_947C),
        rel(0x80B6_938C),
        rel(0x80B1_4560),
        None,
    );
    register_state(
        rel(0x80B7_8DE8),
        rel(STATE_WAKI as usize),
        rel(STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_WAKI as usize), // StateID_Waki
        rel(0x80B6_947C),
        rel(0x80B6_93B0),
        rel(0x80B1_4560),
        None,
    );
    register_state(
        rel(0x80B7_8E28),
        rel(STATE_IN_ICE_LUMP as usize),
        rel(STR_DA_EN_TOGE_TEKKYU_C_STATE_ID_IN_ICE_LUMP as usize), // StateID_InIceL (truncated)
        rel(0x80B6_947C),
        rel(0x80B6_93D4),
        rel(0x80B1_4560),
        None,
    );
}

/// State destroy callback: for a non-null state it runs the state's destructor and, when the mode
/// is positive, frees the object. It returns the state unchanged.
///
/// # Original
/// - Ghidra: `FUN_80b14560` at `0x80B14560` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14560_FUN_80b14560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn s_f_state_virtual_id_da_en_toge_tekkyu_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Creates the class: allocates the object, runs its base constructor, installs the class vtable
/// and sets up model_heap, body_smdl, res_file, release_flag and effect. Returns the new object, or
/// 0 when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80b12f80` at `0x80B12F80` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b12f80_FUN_80b12f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x698` bytes and runs three sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, vtable and every sub-object offset are explicit.
pub unsafe fn da_en_toge_tekkyu_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x698) as usize;
    let toge_tekkyu = DaEnTogeTekkyu::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, rel(VT_IRON_BALL) as u32);
        call1(D_HEAP_ALLOCATOR_CT, toge_tekkyu.model_heap_addr());
        platform::write_u32(toge_tekkyu.res_file_addr() as usize, 0);
        call1(SMDL_CT, toge_tekkyu.body_smdl_addr());
        toge_tekkyu.set_release_flag(1);
        call1(EFFECT_CT, toge_tekkyu.effect_addr());
        toge_tekkyu.set_unk_670(0);
        toge_tekkyu.set_unk_674(0);
        toge_tekkyu.set_unk_678(0);
        toge_tekkyu.set_unk_679(0);
        toge_tekkyu.set_unk_67c(0);
        toge_tekkyu.set_unk_680(0);
        platform::write_u32(toge_tekkyu.effect_addr() as usize, VT_8032989C as u32);
        call1(
            vmethod(toge_tekkyu.effect_addr() as usize, 0, 0x98),
            toge_tekkyu.effect_addr(),
        );
    }
    base
}

/// Spawn entry: runs the spawn check and, when it fails, requests deletion and returns 0. On
/// success it loads the model, sets the scale and motion values, initialises the collision helper
/// and the foot test, records foot_prev, landing_latch and spawn_variant, and switches to Wait,
/// Move, Waki or InIceLump according to the spawn flags.
///
/// # Original
/// - Ghidra: `FUN_80b13040` at `0x80B13040` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13040_FUN_80b13040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   two `_restgpr_27` epilogue calls (`0x802DCDC0`). The image reads the actor
///   from the incoming `r3` (`mr r27,r3`) and ends each path with `li r3,0` or
///   `li r3,1`, so that word is the return value.
///
/// # Arguments
/// * `actor` - the iron-ball actor; the incoming `r3`.
///
/// # Returns
/// `1` on a successful spawn, `0` when [`toge_tekkyu_check_near_player_on_allowed_side_80b13220`] rejects it.
///
/// # Side effects
/// Allocates the model, writes most motion/scale fields and calls one state
/// entry through the class vtable.
///
/// # Safety
/// `actor` must be live and the model archive at `0x8042A038` must be open.
///
/// # Confidence
/// medium - every call, mask and table index is literal; the meaning of the
/// `+0x338` word and of the model handle at `+0x550` is inferred.
pub unsafe fn da_en_toge_tekkyu_create_80b13040(actor: usize) -> u32 {
    let toge = DaEnTogeTekkyu::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    // observed: the export prints `FUN_80b13300()` with no argument because
    // r3 still holds the actor; the Rust call below passes it explicitly.
    platform::in_frame(rel(0x80B1_3300u32), || toge_tekkyu_set_facing_from_flags_80b13300(actor));

    if platform::in_frame(rel(0x80B1_3220u32), || toge_tekkyu_check_near_player_on_allowed_side_80b13220(actor)) == 0 {
        call1(F_BASE_DELETE_REQUEST, actor as u32);
        return 0;
    }

    platform::in_frame(rel(0x80B1_3370u32), || toge_tekkyu_load_iron_ball_model_80b13370(actor));

    let one = ro_f32(F_1);
    let zero = ro_f32(F_0);
    let sixteen = ro_f32(F_16);
    let thirty_two = ro_f32(F_32);
    let height = ro_f32(F_256) + read_f32(DAT_8042BB08);
    let extra = read_f32(DAT_8042BB0C);

    body.angle().set_y(0);
    body.scale().set_x(one);
    body.scale().set_y(one);
    body.scale().set_z(one);
    act.visible_offset().set_x(zero);
    act.visible_offset().set_y(sixteen);
    act.visible_size().set_x(thirty_two);
    act.visible_size().set_y(thirty_two);
    act.set_unk_338(extra);
    act.set_unk_33c(extra);
    act.set_unk_340(height);
    act.set_unk_344(height);

    call3(
        D_CC_SET,
        act.cc().addr,
        actor as u32,
        rel(DAT_80B320D0) as u32,
    );
    act.cc().set_unk_9e(1);
    call1(D_CC_ENTRY, act.cc().addr);
    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        rel(DAT_80B320B0) as u32,
        rel(DAT_80B320A0) as u32,
        rel(DAT_80B320C0) as u32,
    );
    call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);

    let model = call1(D_BC_IS_FOOT, act.bc().addr);
    toge.set_foot_prev(model);
    let second = call1(D_BC_IS_FOOT, act.bc().addr);
    toge.set_landing_latch((second == 0) as u8);

    let flags = fbase.params();
    if (flags >> 0x1C) & 1 == 0 {
        if (flags >> 0x1D) & 1 == 0 {
            let variant = ((flags >> 0x10) & 0xF) as u8;
            body.pos().set_z(ro_f32(F_432));
            toge.set_spawn_variant(variant);
            if variant == 0 {
                switch_state(actor, rel(DESC_80B78DB8));
            } else {
                switch_state(actor, rel(DESC_80B78D78));
            }
        } else {
            switch_state(actor, rel(DESC_80B78E38));
        }
    } else {
        body.pos().set_z(ro_f32(F_432));
        switch_state(actor, rel(DESC_80B78DF8));
    }

    1
}

/// Spawn check: rejects the spawn while the global mask words are active, when no player is found
/// nearby, and, for flagged spawns, when the found position's side does not match the actor's
/// facing side.
///
/// # Original
/// - Ghidra: `FUN_80b13220` at `0x80B13220` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13220_FUN_80b13220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - candidate spawn object carrying flags at `+0x04` and a side
///   byte at `+0x348`.
///
/// # Returns
/// `1` when the spawn may proceed, `0` when it must be discarded.
///
/// # Side effects
/// Reads the global input words and runs the spatial query `0x80064740`.
///
/// # Safety
/// The actor must be readable and the query helper callable.
///
/// # Confidence
/// medium - the two global checks and the `clz` side comparison are literal;
/// the side-byte role is inferred from the neighbouring handlers.
pub unsafe fn toge_tekkyu_check_near_player_on_allowed_side_80b13220(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let fbase = FBase::at(actor);
    if platform::read_u8(DAT_80429D19) != 0 {
        let second = platform::read_u32(platform::read_u32(DAT_8042A078) as usize + 4) & platform::read_u32(DAT_80429D24);
        let first = platform::read_u32(platform::read_u32(DAT_8042A078) as usize) & platform::read_u32(DAT_80429D20);
        if second != 0 || first != 0 {
            return 0;
        }
    }

    let mut probe = GuestLocal::new([0f32; 5]);
    if call2(
        D_ACTOR_SEARCH_NEAR_PLAYER,
        actor as u32,
        probe.as_mut_ptr() as u32,
    ) == 0
    {
        return 0;
    }

    if (fbase.params() >> 8) & 1 != 0 {
        // observed: clz( (0.0 <= x) ) >> 5 is 1 exactly when x < 0.0.
        let below = (probe[0] < ro_f32(F_0)) as u8;
        if below != act.facing() {
            return 0;
        }
    }

    1
}

/// Sets the facing side from the spawn flags: two variants fix it to one side each, and the
/// remaining variant takes it from the player-side query.
///
/// # Original
/// - Ghidra: `FUN_80b13300` at `0x80B13300` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13300_FUN_80b13300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - spawn object; flags at `+0x04`, position at `+0xAC`.
///
/// # Side effects
/// Writes `+0x348`.
///
/// # Safety
/// The actor must be readable and the query helper callable.
///
/// # Confidence
/// medium - the mask and the three arms are literal; the returned value's
/// exact side encoding is inferred from its use as a byte.
pub unsafe fn toge_tekkyu_set_facing_from_flags_80b13300(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let variant = (fbase.params() >> 4) & 3;
    if variant == 0 {
        act.set_facing(1);
    } else if variant == 1 {
        act.set_facing(0);
    } else {
        let result = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr);
        act.set_facing(result as u8);
    }
}

/// Loads the iron_ball archive into res_file, creates body_smdl from its model node in model_heap,
/// sets soft lighting and finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80b13370` at `0x80B13370` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13370_FUN_80b13370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; model holder at `+0x524`.
///
/// # Side effects
/// Allocates resources and writes `+0x540` plus the `+0x544` holder.
///
/// # Safety
/// The archive manager at `0x8042A038` and both holders must be valid.
///
/// # Confidence
/// high - the asset strings, offsets and every call are explicit.
pub unsafe fn toge_tekkyu_load_iron_ball_model_80b13370(actor: usize) {
    let toge = DaEnTogeTekkyu::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        toge.model_heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_IRON_BALL_80B690A8) as u32,
        rel(STR_G3D_IRON_BALL_80B69094) as u32,
    );
    platform::write_u32(toge.res_file_addr() as usize, model);

    let node = call2(
        RES_FILE_GET_RES_MDL,
        toge.res_file_addr(),
        rel(STR_IRON_BALL_80B690A8) as u32,
    );
    let mut node_slot = GuestLocal::new([node, 0, 0, 0]);
    call6(
        SMDL_CREATE,
        toge.body_smdl_addr(),
        node_slot.as_mut_ptr() as u32,
        toge.model_heap_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, toge.body_smdl_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, toge.model_heap_addr());
}

/// Returns whether the body is touching a surface: the contact byte must have its bit set, the
/// contact mask must show a touch, and the airborne bit must be clear.
///
/// # Original
/// - Ghidra: `FUN_80b135e0` at `0x80B135E0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b135e0_FUN_80b135e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Returns
/// `1` when a contact is present, `0` otherwise.
///
/// # Side effects
/// None; two fields are read.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// medium - the masks are literal; the named roles of both words are inferred
/// from the surrounding handlers.
pub unsafe fn toge_tekkyu_is_touching_surface_80b135e0(actor: usize) -> u32 {
    let act = DActor::at(actor);
    if (act.unk_34a() & 4) != 0 {
        let mask = act.bc().unk_88();
        if (mask & 0x3C00_0000) != 0 && (mask & 0x4000_0000) == 0 {
            return 1;
        }
    }
    0
}

/// Hit response: picks one of two hit kinds at random, plays the hit-damage effect and the hit
/// sound at the body position, runs the class's virtual slot, and fills the hit record from the hit
/// tables.
///
/// # Original
/// - Ghidra: `FUN_80b13620` at `0x80B13620` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13620_FUN_80b13620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Moves the actor, emits one sound, may run one virtual method and writes
/// ten fields.
///
/// # Safety
/// The actor's vtable, the sound manager `0x80429D5C` and the constant tables
/// must be valid.
///
/// # Confidence
/// medium - every store, index and call is literal; the hit-record roles are
/// inferred from the shared `+0x414` layout used elsewhere in this file.
pub unsafe fn toge_tekkyu_random_hit_response_80b13620(actor: usize) {
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let variant = call1(D_GAME_COM_RND_INT, 2);

    let mut position = GuestLocal::new([
        body.pos().x(),
        ro_f32(F_12) + body.pos().y(),
        ro_f32(F_5500),
    ]);
    call2(D_EN_HITDAMAGE_EFFECT, actor as u32, position.as_mut_ptr() as u32);

    let mut probe = GuestLocal::new([0u8; 16]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, probe.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x17B,
        probe.as_mut_ptr() as u32,
        0,
    );

    call1(
        vmethod(actor + DActor::OFFSET_VPTR, 0, 0x98),
        actor as u32,
    );

    let kind = platform::read_u32(DAT_8042C1B0 + (variant & 1) as usize * 4);
    let low = platform::read_u32(DAT_8042C2D0);
    let mid = platform::read_u32(DAT_8042C2D4);
    let high = platform::read_u32(DAT_8042C2D8);

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(kind));
    en.set_death_speed_y(f32::from_bits(mid));
    en.set_death_fall_limit(f32::from_bits(high));
    en.set_death_accel(f32::from_bits(low));
    en.set_death_state(platform::read_u32(rel(DAT_80B32140)));
    en.set_death_unk_428(platform::read_u32(rel(DAT_80B32144)));
    en.set_death_unk_42c(platform::read_u32(rel(DAT_80B32148)));
    en.set_death_variant((variant & 1) as u8);
    en.set_death_killer_slot((platform::read_u32(rel(DAT_80B3214C)) >> 16) as u8);
}

/// Bounce step: reverses the spin speed and scales the horizontal speed by a factor chosen from the
/// spawn flags, then plays the bounce effect with an amount derived from the speed.
///
/// # Original
/// - Ghidra: `FUN_80b137a0` at `0x80B137A0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b137a0_FUN_80b137a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Writes `+0xF4`, `+0xE8` and emits one effect through `0x80198FC0`.
///
/// # Safety
/// The effect manager `0x80429D60` must be valid.
///
/// # Confidence
/// medium - the flips and the effect id are literal; the two-element factor
/// table's role is inferred from the bit test.
pub unsafe fn toge_tekkyu_bounce_step_80b137a0(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let flags = fbase.params();
    let factor = read_f32(rel(F_0_5_2) + (((flags >> 12) & 1) * 4) as usize);

    body.speed_target().set_x(-body.speed_target().x());
    body.speed().set_x(-body.speed().x() * factor);

    let amount = toge_tekkyu_scaled_max_speed_component_80b13a10(actor) as i16 as i32 as u32;

    let mut position = GuestLocal::new([0u8; 16]);
    let sound_object = platform::read_u32(MAP_SOUND);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call5(
        FN_80198FC0,
        sound_object,
        0x2D4,
        position.as_mut_ptr() as u32,
        amount,
        0,
    );
}

/// Animation step: sets the animation rate from the current animation, and sets the spin speed from
/// a per-animation table for variant 0 (only when the animation is not 0, using the slope
/// direction) and from a per-side table otherwise.
///
/// # Original
/// - Ghidra: `FUN_80b13840` at `0x80B13840` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13840_FUN_80b13840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; flags at `+0x04`, side byte at `+0x348`.
///
/// # Side effects
/// Writes `+0x11C` and may write `+0xF4`.
///
/// # Safety
/// The `+0x1EC` animation object and the two tables must be readable.
///
/// # Confidence
/// medium - both indices and the two tables are literal; the table layout is
/// inferred from the byte offsets.
pub unsafe fn toge_tekkyu_set_accel_by_slope_and_target_speed_80b13840(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let anim = call1(D_BC_GET_SAKA_TYPE, act.bc().addr) as u8;
    let variant = fbase.params() & 3;

    body.set_accel(f32::from_bits(crate::game::layouts::AgTblF0003906::at(rel(F_0_003906)).item_0(anim as usize)));

    if variant == 0 {
        if anim != 0 {
            let index = call1(D_BC_GET_SAKA_DIR, act.bc().addr) as usize;
            body.speed_target().set_x(f32::from_bits(platform::read_u32(rel(F_2_2) + index * 4)));
        }
    } else {
        let index = act.facing() as usize * 4 + variant as usize * 8;
        body.speed_target().set_x(f32::from_bits(platform::read_u32(rel(F_0_2) + index)));
    }
}

/// Plays the iron sound effect slightly below the body through the effect helper's effect slot.
///
/// # Original
/// - Ghidra: `FUN_80b138e0` at `0x80B138E0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b138e0_FUN_80b138e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Runs one virtual method on the `+0x55C` helper.
///
/// # Safety
/// The helper's vtable must be valid.
///
/// # Confidence
/// medium - the slot, the name and the constants are literal; the slot's
/// exact effect semantics are inferred from the name.
pub unsafe fn toge_tekkyu_play_iron_effect_80b138e0(actor: usize) {
    let toge = DaEnTogeTekkyu::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y() - ro_f32(F_14),
        ro_f32(F_5500),
    ]);
    let holder = toge.effect_addr() as usize;
    call6(
        vmethod(holder, 0, 0xA0),
        holder as u32,
        rel(STR_WM_EN_IRON_80B690B4) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Spawns the landing smoke slightly below the body at scale 1.5: the sand-landing variant when the
/// foot attribute matches, otherwise the plain landing smoke.
///
/// # Original
/// - Ghidra: `FUN_80b13950` at `0x80B13950` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13950_FUN_80b13950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor.
///
/// # Side effects
/// Calls the shared effect spawner `0x8016C890` once.
///
/// # Safety
/// The `+0x1EC` animation object must be readable.
///
/// # Confidence
/// medium - both effect names, the position offsets and the scale are
/// literal; the animation-id comparison is taken verbatim from the export.
pub unsafe fn toge_tekkyu_spawn_landing_smoke_80b13950(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y() - ro_f32(F_14),
        ro_f32(F_5500),
    ]);
    let scale = ro_f32(F_1_5);
    let mut factors = GuestLocal::new([scale; 3]);

    let name = if call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as i16 == 0xC {
        rel(STR_WM_EN_SNDLANDSMK_S_80B690C0)
    } else {
        rel(STR_WM_EN_LANDSMOKE_S_80B690D4)
    };

    call5(
        M_EF_CREATE_EFFECT,
        name as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        factors.as_mut_ptr() as u32,
    );
}

/// Empty hook; it does nothing.
///
/// # Original
/// - Ghidra: `FUN_80b13a00` at `0x80B13A00` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13a00_FUN_80b13a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the body is literally empty.
pub unsafe fn noop_80b13a00() {}

/// Returns the effect amount: ten times the larger of the absolute horizontal and vertical speeds,
/// truncated to an integer.
///
/// # Original
/// - Ghidra: `FUN_80b13a10` at `0x80B13A10` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13a10_FUN_80b13a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; speeds at `+0xE8` and `+0xEC`.
///
/// # Returns
/// `10.0 * max(|+0xE8|, |+0xEC|)`, truncated to an integer.
///
/// # Side effects
/// None.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// high - the two absolute values, the maximum and the multiplier are literal.
pub unsafe fn toge_tekkyu_scaled_max_speed_component_80b13a10(actor: usize) -> i32 {
    let body = DBaseActor::at(actor);
    let mut largest = body.speed().y().abs();
    let vertical = body.speed().x().abs();
    if largest <= vertical {
        largest = vertical;
    }
    (ro_f32(F_10) * largest) as i32
}

/// Advances the yaw by a step proportional to the horizontal speed magnitude, adding the step when
/// the horizontal speed is negative and subtracting it otherwise.
///
/// # Original
/// - Ghidra: `FUN_80b13a60` at `0x80B13A60` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b13a60_FUN_80b13a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `iron_ball` actor; speed at `+0xE8`, yaw at `+0x104`.
///
/// # Side effects
/// Writes `+0x104`.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// high - the truncation order, the two constants and both signs are literal.
pub unsafe fn toge_tekkyu_advance_roll_by_speed_x_80b13a60(actor: usize) {
    let body = DBaseActor::at(actor);
    let magnitude = body.speed().x().abs();
    let step = (ro_f32(F_3072) * magnitude * ro_f32(F_0_5)) as i32 as i16;
    let yaw = body.angle().z();
    let yaw = if body.speed().x() < ro_f32(F_0) {
        yaw.wrapping_add(step)
    } else {
        yaw.wrapping_sub(step)
    };
    body.angle().set_z(yaw as i16);
}

/// Draw entry of the state table: forwards the call to a shared helper with the state object
/// adjusted by a fixed offset.
///
/// # Original
/// - Ghidra: `FUN_80b14680` at `0x80B14680` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14680_FUN_80b14680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - the visible call is exact, but the callee's role is not established.
pub unsafe fn s_f_state_id_da_en_toge_tekkyu_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Pre-draw entry of the state table: forwards the call like the draw entry, with a different
/// receiver adjustment.
///
/// # Original
/// - Ghidra: `FUN_80b146b0` at `0x80B146B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b146b0_FUN_80b146b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - byte-identical to the sibling, same unresolved callee role.
pub unsafe fn s_f_state_id_da_en_toge_tekkyu_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
