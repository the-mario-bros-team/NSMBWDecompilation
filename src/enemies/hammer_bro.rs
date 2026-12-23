//! daEnHammerBros_c: the Hammer Bro enemy (unit hammer_bro). Its file holds 19 functions.
//! Its two state descriptors are 0x80358004 (entered on contact, see da_en_hammer_bros_hit_callback_ice) and 0x80352CB4 (the exit state, entered from state 2 of the sway machine).
//! Animations played: jump_st (da_en_hammer_bros_initialize_state_jump_st) and throw (hammer_bro_play_throw_anim_with_variant_rate_80a6f770).
//! The actor carries a model, an animation holder, an allocator, a mtx pair for aiming, an effect and a sway pair of angles.
//! Start at da_en_hammer_bros_execute_state_air_attack for the per-frame sway and the two-state action machine, da_en_hammer_bros_c_class_init_80a6ee90 for construction, da_en_hammer_bros_hit_callback_ice for the contact callback.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B2DA38, Tbl80B2DACC};
use crate::game::layouts::{ChainNode};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnHammerBros};
use crate::game::layouts::{DActorMultiState, DBase, DBaseActor, DEn};

/// `daEnBrosBase_c::setAnm( char*, m3d::playMode_e, float )`.
const DA_EN_BROS_BASE_SET_ANM: usize = 0x8002_4E80;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_4: usize = DAT_80B2DAB0;
const F_0: usize = DAT_80B2DA80;
const F_28: usize = 0x80B2_DAD0;
const F_1_3: usize = DAT_80B2DAB4;
const F_1_5: usize = DAT_80B2DAB8;
const F_56: usize = W137_DAT_80B2DA60;
const F_120: usize = W137_DAT_80B2DA64;


/// Starts the jump_st animation at blend 4.0 and sets the actor's three speed components to zero.
///
/// # Original
/// - Ghidra: `FUN_80a6f8f0` at `0x80A6F8F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f8f0_FUN_80a6f8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that starts a jump.
///
/// # Side effects
/// Starts the `jump_st` clip and writes `+0xE8`, `+0xEC`, `+0xF0` with
/// `0x80B2DA80`.
///
/// # Safety
/// The actor's model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name and the three identical stores are explicit.
pub unsafe fn da_en_hammer_bros_initialize_state_jump_st(actor: usize) {
    let body = DBaseActor::at(actor);
    call4_f64(DA_EN_BROS_BASE_SET_ANM, ro_f32(F_4) as f64, actor as u32, rel(STR_JUMP_ST) as u32, 1);
    let neutral = ro_u32(F_0);
    body.speed().set_x(f32::from_bits(neutral));
    body.speed().set_y(f32::from_bits(neutral));
    body.speed().set_z(f32::from_bits(neutral));
}

// --- 130b.2 `0x80A6FBC0` animation-gated sway ramp --------------------------

/// Runs the per-frame sway: it updates the model and animation holders, then ramps sway_a or sway_b
/// toward its clamp depending on the clip frame, and clears the speed components when the collision
/// check allows. It then runs a two-state machine on the action state: state 1 waits for the clip
/// to reach its limit and moves to state 2, and state 2 waits for the clip to finish and then
/// switches to the exit state once the animation has stopped and the clear flag is set.
///
/// # Original
/// - Ghidra: `FUN_80a6fbc0` at `0x80A6FBC0` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6fbc0_FUN_80a6fbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x60` class vtable, `+0x544`/`+0x584` holders,
///   `+0x360` state word, `+0x704`/`+0x706` sway angles, `+0x85C` variant index.
///
/// # Side effects
/// Writes the two sway angles, the tilt triple and the state word; may enter
/// `0x80352CB4` through `+0xD4`.
///
/// # Safety
/// Both holders and the class vtable must be live.
///
/// # Confidence
/// high - every slot number, offset, constant and the `-0x1D00` clamp are
/// literal; the `stfd f31`/`psq_st f31,...,qr0,0` pair is the f31 spill.
pub unsafe fn da_en_hammer_bros_execute_state_air_attack(this: usize) {
    let bro = DaEnHammerBros::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    call1(
        vmethod(bro.model_addr() as usize, 0, 0x1C),
        bro.model_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let branch = call1_ret_f32(
        platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_RETURN_THIRTY) as usize,
        this as u32,
    );
    let current = call1_ret_f32(BANM_GET_FRAME, bro.anim_addr());
    if !(current < branch) {
        let frame = call1_ret_f32(BANM_GET_FRAME, bro.anim_addr());
        if frame >= ro_f32(F_28) {
            let mut angle = bro.sway_b().wrapping_sub(0x109);
            if angle < -0x1D00 {
                angle = -0x1D00;
            }
            bro.set_sway_b(angle as i16);
        }
    } else {
        let index = bro.sway_index() as usize;
        // observed: both entries of the two-entry table are `494`.
        let step = Tbl80B2DACC::at(rel(0x80B2_DACC)).arr_0(index);
        let mut angle = bro.sway_a().wrapping_sub(step);
        if angle < -0x1D00 {
            angle = -0x1D00;
        }
        bro.set_sway_a(angle as i16);
    }

    let mut clear = false;
    if call1(
        platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_TICK_COUNTER_84C) as usize,
        this as u32,
    ) == 0
    {
        let zero = platform::read_u32(rel(0x80B2_DA80));
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            body.speed().set_x(f32::from_bits(zero));
            body.speed().set_y(f32::from_bits(zero));
            body.speed().set_z(f32::from_bits(zero));
            clear = true;
        }
        if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
            body.speed().set_x(f32::from_bits(zero));
        }
    }

    let state = act.action_state();
    if state == 1 {
        let limit = call1_ret_f32(
            platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_RETURN_ONE) as usize,
            this as u32,
        );
        if call1_ret_f32(BANM_GET_FRAME, bro.anim_addr()) >= limit {
            call1(
                platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_ATTACH_HAMMER) as usize,
                this as u32,
            );
            act.set_action_state(2);
        }
    } else if state == 2 {
        let limit = call1_ret_f32(
            platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_RETURN_THIRTY) as usize,
            this as u32,
        );
        // observed: the `+0x2CC` result is still in f1 for 0x801690E0.
        if crate::platform::guest_fn!(FANM_CHECK_FRAME, fn(u32, f32) -> u32)(bro.anim_addr(), limit) != 0 {
            call1(
                platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_RELEASE_HELD_HAMMER) as usize,
                this as u32,
            );
        } else {
            let current = call1_ret_f32(BANM_GET_FRAME, bro.anim_addr());
            if !(current < limit) {
                if call1(FANM_IS_STOP, bro.anim_addr()) != 0 && clear {
                    switch_state(this, 0x8035_2CB4);
                }
            } else {
                call1(DA_EN_BROS_BASE_CALC_MDL, this as u32);
                call1(
                    platform::read_u32(vtable + vslot::DA_EN_HAMMER_BROS_PLACE_HELD_HAMMER) as usize,
                    this as u32,
                );
            }
        }
    }
}


/// Allocates and constructs one hammer bro actor: its heap, model, animation, allocator, aim
/// matrices, sway fields, effect and class vtable. Returns the new actor, or 0 if the allocation
/// fails.
///
/// # Original
/// - Ghidra: `FUN_80a6ee90` at `0x80A6EE90` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ee90_FUN_80a6ee90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size and every vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x868` bytes and writes the class vtable plus the embedded
/// holders.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL image
/// mapped at the synthetic base.
///
/// # Confidence
/// high - size, vtable stores and every field initialiser are explicit; the
/// class label is `// inferred:` from the shared chain layout.
pub unsafe fn da_en_hammer_bros_c_class_init_80a6ee90() -> usize {
    let base = call1(F_BASE_NW, 0x868) as usize;
    let bro = DaEnHammerBros::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        // observed: the original writes a pre-install vtable word first and
        // replaces it with the class vtable at the end of the body.
        platform::write_u32(base + DActor::OFFSET_VPTR, DAT_80302414);
        call1(D_HEAP_ALLOCATOR_CT, bro.heap_addr());
        bro.set_unk_540(0);
        call1(MDL_CT, bro.model_addr());
        call1(FANM_CT, bro.anim_addr());
        platform::write_u32(bro.anim_addr() as usize, rel(VTABLE_GURU_ROTATE));

        bro.set_unk_5bc(0);
        bro.set_unk_5c0(ANM_BASE_VTABLE as u32);
        bro.set_unk_5c4(0);
        bro.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, bro.allocator_addr());
        bro.set_unk_5c0(DAT_80329548);
        bro.set_unk_5e8(0);

        bro.set_sway_a(0);
        bro.set_sway_b(0);
        bro.set_linked_actor_id(0);
        bro.set_unk_71c(DAT_80302738);
        bro.set_self_ref(base as u32);
        call1(EFFECT_CT, bro.effect_addr());
        platform::write_u32(bro.effect_addr() as usize, DAT_80329958);

        bro.set_unk_838(0);
        bro.set_unk_83c(0);
        bro.set_unk_840(0);
        bro.set_unk_841(0);
        bro.set_unk_844(0);
        bro.set_unk_848(0);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(VTABLE_SEGMENTED_868));
        bro.set_unk_84c(0);
    }
    base
}

/// Returns the heading in 16-bit angle units from the aim_mtx point toward the target_mtx point,
/// offset by half a turn.
///
/// # Original
/// - Ghidra: `FUN_80a6f2a0` at `0x80A6F2A0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f2a0_FUN_80a6f2a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning both transform holders.
///
/// # Returns
/// Heading in 16-bit angle units, biased by `-0x8000` (half a turn).
///
/// # Side effects
/// Writes two 12-byte scratch buffers on the stack.
///
/// # Safety
/// Both holders must be valid transform objects.
///
/// # Confidence
/// medium - the two reads and the angle call are explicit; the meaning of the
/// `-0x8000` bias is `// inferred:` from the callers' facing logic.
pub unsafe fn hammer_bro_heading_aim_to_target_80a6f2a0(actor: usize) -> i32 {
    let bro = DaEnHammerBros::at(actor);
    let mut first = GuestLocal::new([0f32; 3]);
    let mut second = GuestLocal::new([0f32; 3]);
    call2(M_MTX_MULT_VEC_ZERO, bro.aim_mtx_addr(), first.as_mut_ptr() as u32);
    call2(M_MTX_MULT_VEC_ZERO, bro.target_mtx_addr(), second.as_mut_ptr() as u32);

    // observed: the arguments are (dy, dx) in that order.
    let angle = call2_f64_f64(
        C_M_ATAN2S,
        (first[1] - second[1]) as f64,
        (first[0] - second[0]) as f64,
    ) as u16 as i16;

    (angle as i32).wrapping_sub(0x8000) as i16 as i32
}

/// Returns the actor found from linked_actor_id, or 0 when the id is zero, when no actor matches
/// it, or when the found actor has a nonzero field set.
///
/// # Original
/// - Ghidra: `FUN_80a6f3b0` at `0x80A6F3B0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f3b0_FUN_80a6f3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x718` word is an object id.
///
/// # Returns
/// The resolved actor, or `0`.
///
/// # Safety
/// A non-zero result is a live actor whose `+0x420` word was read.
///
/// # Confidence
/// medium - the three guards are explicit; Ghidra drops the argument of
/// `0x80162D00`, so the receiver is `// inferred:` from the identical wave-13
/// call site.
pub unsafe fn hammer_bro_find_linked_actor_unflagged_80a6f3b0(actor: usize) -> usize {
    let bro = DaEnHammerBros::at(actor);
    let id = bro.linked_actor_id();
    if id == 0 {
        return 0;
    }
    // inferred: the id travels in r3; Ghidra prints the call with no arguments.
    let other = call1(F_MANAGER_SEARCH_BASE_BY_ID, id) as usize;
    if other == 0 {
        return 0;
    }
    if platform::read_u32(other + 0x420) != 0 {
        return 0;
    }
    other
}

/// Contact callback: while contact_guard is zero, it sets slow_flag from the other actor's first
/// speed component, clears contact_timer, copies the other actor's class-name byte into
/// contact_kind and switches the actor to the contact state. It always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a6f450` at `0x80A6F450` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f450_FUN_80a6f450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - reacting actor.
/// * `_unused` - second argument; the original never reads it.
/// * `collision` - collision record whose word at `+4` is the other actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0x480`, `+0x84C`, `+0x4B4` and switches state.
///
/// # Safety
/// The collision record must hold a live actor with a valid class vtable.
///
/// # Confidence
/// high - every read, store and virtual call is explicit.
pub unsafe fn da_en_hammer_bros_hit_callback_ice(actor: usize, _unused: u32, collision: usize) -> u32 {
    let bro = DaEnHammerBros::at(actor);
    let en = DEn::at(actor);
    let fbase = DBase::at(actor);
    if en.unk_490() == 0 {
        let other = platform::read_u32(collision + 4) as usize;
        let slow = !(DBaseActor::at(other).speed().x() >= ro_f32(F_0));
        en.set_unk_480(slow as u8);
        bro.set_unk_84c(0);

        // observed: the actor's class-name byte is fetched through the
        // virtual `+0x6C` slot of the contacted actor and sign-extended,
        // because the export types it as `char`.
        let name = call1(vmethod(other, 0x60, 0x6C), other as u32) as usize;
        en.set_unk_4b4((platform::read_u8(name) as i8 as i32) as u32);

        let own_vtable = fbase.unk_60() as usize;
        call2(
            platform::read_u32(own_vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            STATE_80358004 as u32,
        );
    }
    1
}

/// Spawns effect 115 at the aim_mtx position, with the actor's variant byte in its flag bits.
///
/// # Original
/// - Ghidra: `FUN_80a6f720` at `0x80A6F720` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f720_FUN_80a6f720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning the transform at `+0x5EC`.
///
/// # Side effects
/// Fills a 12-byte position buffer and calls `0x80064610` with the variant
/// byte at `+0x348` OR-ed with `0xF0000`.
///
/// # Safety
/// The transform holder must be valid.
///
/// # Confidence
/// high - the buffer, the id and the five call arguments are explicit.
pub unsafe fn hammer_bro_construct_actor_73_at_aim_mtx_80a6f720(actor: usize) {
    let bro = DaEnHammerBros::at(actor);
    let act = DActor::at(actor);
    // observed: a global keeps this local's address; it is the original's `r1 + 8`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        M_MTX_MULT_VEC_ZERO,
        bro.aim_mtx_addr(),
        position.as_mut_ptr() as u32,
    );
    call5(
        D_ACTOR_CONSTRUCT,
        0x73,
        (act.facing() as u32) | 0xF0000,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Starts the throw animation at blend 4.0 and sets its blend rate to 1.3 or 1.5 depending on
/// whether the variant table entry is 1.
///
/// # Original
/// - Ghidra: `FUN_80a6f770` at `0x80A6F770` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f770_FUN_80a6f770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x854` word selects the variant.
///
/// # Side effects
/// Starts the `throw` clip through `0x80024E80` and blends `+0x584`.
///
/// # Safety
/// The actor's model and animation holders must be valid.
///
/// # Confidence
/// high - clip name, table lookup and both blend rates are explicit.
pub unsafe fn hammer_bro_play_throw_anim_with_variant_rate_80a6f770(actor: usize) {
    let bro = DaEnHammerBros::at(actor);
    call4_f64(DA_EN_BROS_BASE_SET_ANM, ro_f32(F_4) as f64, actor as u32, rel(STR_THROW) as u32, 1);

    let index = bro.variant() as usize;
    if Tbl80B2DA38::at(rel(DAT_80B2DA38)).arr_0(index) == 1 {
        call2_f64(BANM_SET_RATE, ro_f32(F_1_3) as f64, bro.anim_addr());
    } else {
        call2_f64(BANM_SET_RATE, ro_f32(F_1_5) as f64, bro.anim_addr());
    }
}

/// Sets timer to 15 frames when the controller's child reports the exit descriptor; otherwise it
/// sets 30 or 45 frames by the variant table.
///
/// # Original
/// - Ghidra: `FUN_80a6f7f0` at `0x80A6F7F0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f7f0_FUN_80a6f7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x6DC` counter is written.
///
/// # Side effects
/// Writes the frame count at `+0x6DC`.
///
/// # Safety
/// The `+0x394` controller and the returned child must have valid vtables.
///
/// # Confidence
/// high - the three-way table selection and the virtual calls are explicit.
pub unsafe fn hammer_bro_set_timer_by_state_check_and_variant_80a6f7f0(actor: usize) {
    let bro = DaEnHammerBros::at(actor);
    let multi = DActorMultiState::at(actor);
    let controller = (multi.state_mgr_addr() as usize) as usize;
    let child = call1(
        vmethod(controller, 0, 0x2C),
        controller as u32,
    ) as usize;

    let matched = call2(
        vmethod(child, 0, 0x14),
        child as u32,
        DAT_80352CB4 as u32,
    );

    let timer = if matched == 0 {
        let index = bro.variant() as usize;
        if Tbl80B2DA38::at(rel(DAT_80B2DA38)).arr_0(index) == 1 {
            0x1E
        } else {
            0x2D
        }
    } else {
        0x0F
    };
    bro.set_timer(timer);
}

/// Releases a state object: it calls the release routine when the object is non-null, and calls the
/// second release too when mode is positive. Returns the object unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a70140` at `0x80A70140` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70140_FUN_80a70140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; `0` is passed through untouched.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`, and `0x802B9280` when `mode > 0`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - byte-for-byte identical to [`guru_state_dtor_80a6ed10`].
pub unsafe fn s_f_state_id_da_en_hammer_bros_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Releases a state object in the same way as the other state release callbacks. Returns the object
/// unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a701a0` at `0x80A701A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a701a0_FUN_80a701a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; `0` is passed through untouched.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`, and `0x802B9280` when `mode > 0`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - byte-for-byte identical to [`guru_state_dtor_80a6ed10`].
pub unsafe fn s_f_state_virtual_id_da_en_hammer_bros_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns a fixed constant word used by the state tables.
///
/// # Original
/// - Ghidra: `FUN_80a70200` at `0x80A70200` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70200_FUN_80a70200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80352CF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - single constant return; the meaning of the constant is
/// `// unknown:` (probably a descriptor/vtable word).
pub unsafe fn get_dat_80a70200() -> u32 {
    DAT_80352CF4
}

/// Returns a second fixed constant word used by the state tables.
///
/// # Original
/// - Ghidra: `FUN_80a70210` at `0x80A70210` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70210_FUN_80a70210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80352C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - single constant return; the meaning of the constant is
/// `// unknown:`.
pub unsafe fn get_dat_80a70210() -> u32 {
    DAT_80352C34
}

/// Walks up to five child links from the node and returns the first node whose child probe reports
/// a nonzero result; if none does, it continues the walk from the fifth link recursively.
///
/// # Original
/// - Ghidra: `FUN_80a70300` at `0x80A70300` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70300_FUN_80a70300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node whose `+0x30` child is probed.
///
/// # Returns
/// The node whose probe reported an occupied entry, or the recursion result.
///
/// # Side effects
/// Calls one virtual predicate per level.
///
/// # Safety
/// Every visited `+0x30` link must point at a live object.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are explicit.
pub unsafe fn hammer_bro_find_chain_node_passing_probe_80a70300(node: usize) -> usize {
    let mut current = node;
    let mut taken = chain_probe_80a70300(current);
    if taken == 0 {
        current = ChainNode::at(current).child() as usize;
        taken = chain_probe_80a70300(current);
        if taken == 0 {
            current = ChainNode::at(current).child() as usize;
            taken = chain_probe_80a70300(current);
            if taken == 0 {
                current = ChainNode::at(current).child() as usize;
                taken = chain_probe_80a70300(current);
                if taken == 0 {
                    current = ChainNode::at(current).child() as usize;
                    taken = chain_probe_80a70300(current);
                    if taken == 0 {
                        current = platform::in_frame(rel(0x80A7_0300u32), || hammer_bro_find_chain_node_passing_probe_80a70300(ChainNode::at(current).child() as usize));
                    }
                }
            }
        }
    }
    current
}

/// Returns true when the short class name of the object (the part after the last colon) equals the
/// given name.
///
/// # Original
/// - Ghidra: `FUN_80a703e0` at `0x80A703E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a703e0_FUN_80a703e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose first word is the class vtable.
/// * `name` - C string to compare against.
///
/// # Returns
/// `true` when both short names are equal.
///
/// # Side effects
/// Calls the virtual `+0x20` name getter and scans two C strings.
///
/// # Safety
/// `name` must be a NUL-terminated string and `this` must have a valid vtable.
///
/// # Confidence
/// high - both helpers are identified by their bodies (`strrchr`, `strcmp`).
pub unsafe fn s_f_state_id_da_en_hammer_bros_is_same_name(this: usize, name: usize) -> bool {
    let mut right = name;
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    if colon != 0 {
        right = colon + 1;
    }

    let own = call1(vmethod(this, 0, 0x20), this as u32) as usize;
    let own_colon = call2(STRRCHR, own as u32, 0x3A) as usize;

    call2(STRCMP, (own_colon + 1) as u32, right as u32) == 0
}

/// Forwards its second argument as the receiver of the state object's destructor dispatch.
///
/// # Original
/// - Ghidra: `FUN_80a704a0` at `0x80A704A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a704a0_FUN_80a704a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_hammer_bros_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards its second argument as the receiver of the state object's second dispatch hook.
///
/// # Original
/// - Ghidra: `FUN_80a704d0` at `0x80A704D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a704d0_FUN_80a704d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_hammer_bros_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Classifies the altitude band from the difference between the actor's Y position and
/// altitude_base, writes altitude_band (0, 1 or 2), and returns 1 below the first band, the
/// callee's result in the middle band, and 0 above.
///
/// # Original
/// - Ghidra: `FUN_80a6efb0` at `0x80A6EFB0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6efb0_FUN_80a6efb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; the altitude delta is `+0xB0 - +0x850`.
///
/// # Returns
/// `1` below `56.0`, the tail call's value in the middle band, `0` above.
///
/// # Side effects
/// Writes `0`, `1` or `2` to the `+0x860` state word; the middle band also
/// tail-calls `0x800B2EE0(2)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the bands, the compares and the `+0x860` stores are literal, but the
/// middle band ends in a `void` tail call, so its return value is the callee's
/// leftover `r3`; the port takes the specification's `return 2;` reading.
pub unsafe fn hammer_bro_classify_altitude_band_80a6efb0(this: usize) -> i32 {
    let bro = DaEnHammerBros::at(this);
    let body = DBaseActor::at(this);
    let delta = body.pos().y() - bro.altitude_base();
    if delta < ro_f32(F_56) {
        bro.set_altitude_band(0);
        return 1;
    }
    if delta >= ro_f32(F_56) && delta < ro_f32(F_120) {
        bro.set_altitude_band(1);
        // observed 0x80A6F000: `b 0x800B2EE0` is a tail call, so the body
        // returns the callee's value, not the literal 2.
        return call1(D_GAME_COM_RND_INT, 2) as i32;
    }
    bro.set_altitude_band(2);
    0
}

/// Returns the constant 30.0, produced by a double subtraction rounded to single precision.
///
/// # Original
/// - Ghidra: `FUN_80a6f8c0` at `0x80A6F8C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f8c0_FUN_80a6f8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the body is a constant producer with two implicit operands built in
/// registers from the literals `0x4330`, `0x8000` and `30`.
///
/// # Returns
/// `fsubs((f64)(2^52 + 2^31 + 30), *(f64*)0x80B2DAC0)`: the double
/// difference rounded once to single, `30.0` (the lockstep checker's value).
///
/// # Side effects
/// None.
///
/// # Safety
/// The `0x80B2DAC0` double must be mapped.
///
/// # Confidence
/// high - the twelve words are decoded from the ELF. The `2^52 + 2^31 + 30`
/// stack double is why Ghidra prints `4503601774854174.0 - DAT_80b2dac0`, and
/// `fsubs` (primary opcode 59) rounds only the result.
pub unsafe fn hammer_bro_return_const_30_0_80a6f8c0() -> f32 {
    // observed: `lis r0,0x4330` stores the high word, `xoris r3,r3,0x8000` with
    // `li r3,0x1E` the low word, i.e. 2^52 + 2^31 + 30.
    let biased = f64::from_bits(0x4330_0000_8000_001E);
    // observed: 0x80B2DAC0 = 0x4330000080000000 = 2^52 + 2^31.
    let bias = read_f64(rel(W138_DAT_80B2DAC0));
    // `fsubs f1,f0,f1` subtracts the doubles and rounds once: 30.0.
    platform::fsubs(biased, bias)
}
