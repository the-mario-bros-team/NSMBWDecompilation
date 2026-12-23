//! `daEnBigMet_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnBigMet};


/// Per-frame tail of the unnamed `g3d/met` actor: runs the base frame hooks,
/// then the actor's own animation step.
///
/// When the actor's flags word (returned by `0x80096E60`) has bit 2 set, the
/// class vtable slot `+0xD4` is entered with descriptor `0x80B6F218` (a
/// wall/edge reaction). The `+0x544` animation holder's `+0x1C` slot is always
/// stepped last.
///
/// # Original
/// - Ghidra: `FUN_80a14090` at `0x80A14090` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14090_FUN_80a14090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being stepped.
///
/// # Side effects
/// Runs two base hooks (`0x8006CDE0`, `0x8006CD40`), reads the flags word,
/// possibly switches state and steps the animation holder.
///
/// # Safety
/// `this` and its class vtable must be valid; the animation holder at `+0x544`
/// must have a readable vtable.
///
/// # Confidence
/// medium - the flag test, the descriptor pointer and both virtual slots are
/// literal; the semantic name of `0x80096E60`'s bit 2 is inferred.
pub unsafe fn da_en_big_met_execute_state_move(this: usize) {
    let big_met = DaEnBigMet::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    let flags = call1(D_EN_EN_BG_CHECK, this as u32);
    if flags & 4 != 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(DESC_80B6F218) as u32,
        );
    }

    let holder = big_met.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, holder as u32);
}

/// Per-frame wall test of the unnamed `g3d/met` actor.
///
/// Converts the absolute `+0x790` rate into a signed angle pair
/// `{v, -v}` and asks `0x80097B30` whether the actor overlaps the object
/// referenced by `0x8042C1A4`. On a hit it switches to descriptor
/// `0x80B6F1D8`, reflects the rate at `+0x790` and mirrors the vertical speed
/// at `+0xE8`.
///
/// # Original
/// - Ghidra: `FUN_80a14140` at `0x80A14140` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14140_FUN_80a14140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being tested.
///
/// # Side effects
/// Runs three base hooks, may switch state through vtable `+0xD4` and writes
/// `+0x790` and `+0xE8`; always steps the `+0x544` animation holder.
///
/// # Safety
/// `this`, its vtable and the animation holder must be valid; `0x80097B30`
/// reads the object at `0x8042C1A4`.
///
/// # Confidence
/// medium - the angle pair, the hit test and the reflection are literal; the
/// meaning of `0x8042C1A4` is inferred from its use as a hit query.
pub unsafe fn da_en_big_met_execute_state_turn(this: usize) {
    let big_met = DaEnBigMet::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    let _ = call1(D_EN_EN_BG_CHECK, this as u32);

    let magnitude = (read_f32(crate::platform::rel(DAT_80B2B064)) * crate::game::layouts::DaEnBigMet::at(this as usize).unk_790().abs()) as i32;
    // observed: the export also stores the same value in an unused `longlong`.
    let angle = magnitude as i16;
    let mut pair = crate::platform::GuestLocal::new( [angle, angle.wrapping_neg()]);
    let hit = call3(
        FN_80097B30,
        this as u32,
        DAT_8042C1A4 as u32,
        pair.as_mut_ptr() as u32,
    );
    if hit != 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(DESC_80B6F1D8) as u32,
        );
        let rate = crate::game::layouts::DaEnBigMet::at(this as usize).unk_790();
        crate::game::layouts::DaEnBigMet::at(this as usize).set_unk_790(-rate);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-rate);
    }

    let holder = big_met.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, holder as u32);
}


/// Allocates and constructs one currently unnamed `0x798`-byte actor (model
/// `g3d/met.brres`, see [`buzzy_beetle_big_bind_model_and_clip_80a13e60`]).
///
/// Installs class vtable `0x80B35C80`, initialises the model holder at
/// `+0x524`, the animation/matrix holder at `+0x544` (plus its sub-object at
/// `+0x584`, whose first word is overwritten with `0x80B330E0`), and four
/// helper objects at `+0x5BC`, `+0x618`, `+0x674` and `+0x72C`.
///
/// # Original
/// - Ghidra: `FUN_80a13950` at `0x80A13950` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13950_FUN_80a13950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x798` bytes and runs six sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - the allocation size, the vtable store and every sub-object offset are
/// literal.
pub unsafe fn da_en_big_met_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x798) as usize;
    let big_met = DaEnBigMet::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VT_80B35C80) as u32);
        call1(D_HEAP_ALLOCATOR_CT, big_met.unk_524_addr());
        big_met.set_unk_540(0);
        call1(MDL_CT, big_met.unk_544_addr());
        call1(FANM_CT, (base + DaEnBigMet::OFFSET_UNK_584) as u32);
        // observed: the holder constructor's vtable word is immediately
        // replaced, exactly like the `iron_ball` constructor pattern.
        big_met.set_unk_584(crate::platform::rel(DAT_80B330E0) as u32);
        call1(D_RIDE2_POINT_CT, big_met.unk_5bc_addr());
        call1(D_RIDE2_POINT_CT, big_met.unk_618_addr());
        call1(D_RIDE2_POINT_CT, big_met.unk_674_addr());
        // observed: a fourth holder at `+0x6D0` (`addi r3,r31,0x6D0`) before
        // the `+0x72C` one.
        call1(D_RIDE2_POINT_CT, big_met.unk_6d0_addr());
        call1(D_RIDE2_POINT_CT, big_met.unk_72c_addr());
    }
    base
}

/// Rebuilds the actor's `+0x7C` matrix from its position (`+0xAC..+0xB4`) and
/// its three 16-bit angles (`+0x100`, `+0x102`, `+0x104`), applies the result
/// to the animation holder at `+0x544`, and copies the `+0x464..+0x46C`
/// translation into that holder.
///
/// `0x80064AF0` is the rotation-vector builder; the three single-angle calls
/// `0x8016EDD0/0x8016ECB0/0x8016EEF0` set the pitch, yaw and roll slots and
/// `0x801C0BD0` writes the position into the matrix.
///
/// # Original
/// - Ghidra: `FUN_80a13cf0` at `0x80A13CF0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13cf0_FUN_80a13cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose matrix at `+0x7C` is refreshed.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Writes the `+0x7C` matrix and the animation holder at `+0x544`, then calls
/// the holder's `+0x14` virtual method.
///
/// # Safety
/// `this` must be a live actor and the holder at `+0x544` a live animation
/// object with a readable vtable. `0x80064AF0` writes through both scratch
/// pointers.
///
/// # Confidence
/// medium - every call, angle offset and store is literal; the exact matrix
/// convention of `0x80064AF0` is inferred from the three-angle call sequence.
pub unsafe fn da_en_big_met_draw(this: usize) -> u32 {
    let big_met = DaEnBigMet::at(this);
    let body = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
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

    let mut pitch = crate::platform::GuestLocal::new( [angles[1]]);
    call2(M_MTX_YROT_M, body.matrix_addr(), pitch.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [angles[0]]);
    call2(M_MTX_XROT_M, body.matrix_addr(), yaw.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [angles[2]]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_mut_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, big_met.unk_544_addr(), body.matrix_addr());

    let mut translation = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        big_met.unk_544_addr(),
        translation.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, big_met.unk_544_addr(), 0);

    let holder = big_met.unk_544_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
    1
}

/// Binds the `g3d/met.brres` model to the actor's holders.
///
/// Opens a `0x20`-byte archive slot at `+0x524`, loads `g3d/met.brres`, binds
/// the node named by `0x80B35C74` into the `+0x544` animation object, then
/// builds the two-model holder at `+0x584` from the model and its clip
/// `0x80B35C78`. The final two calls scale playback by the absolute value of
/// the actor's `+0x790` rate and by the `0x80B2B060` factor.
///
/// # Original
/// - Ghidra: `FUN_80a13e60` at `0x80A13E60` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a13e60_FUN_80a13e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor being bound; its model/animation holders must be empty.
///
/// # Side effects
/// Opens the archive at `0x8042A038`, allocates the model, writes `+0x540` and
/// runs five holder constructors; closes the `+0x524` archive slot again.
///
/// # Safety
/// `this` must be a live actor, the archive at `0x8042A038` must be open and
/// every holder must be writable. The name pointers must point at the intact
/// strings in the REL data section.
///
/// # Confidence
/// medium - every call, offset and string address is literal; the role of the
/// `+0x584` two-model holder is inferred from the `0x801650D0`/`0x801651F0`
/// pair, which is the same binder shape used by the other actors in this file.
pub unsafe fn buzzy_beetle_big_bind_model_and_clip_80a13e60(this: usize) {
    let big_met = DaEnBigMet::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        big_met.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B35C74) as u32,
        crate::platform::rel(STR_80B35C64) as u32,
    );
    crate::game::layouts::DaEnBigMet::at(this as usize).set_unk_540(model);

    let body = call2(RES_FILE_GET_RES_MDL, (this + DaEnBigMet::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B35C74) as u32);
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        MDL_CREATE,
        big_met.unk_544_addr(),
        body_slot.as_mut_ptr() as u32,
        big_met.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, big_met.unk_544_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnBigMet::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B35C78) as u32);
    // observed: `0x80A13F10 stw r30,0xC(r1)` passes the `0x80239E30` node, not the
    // `0x800DF180` archive word stored at `+0x540`.
    let mut model_slot = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_CHR_CREATE,
        (this + DaEnBigMet::OFFSET_UNK_584) as u32,
        model_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        big_met.unk_524_addr(),
        0,
    );
    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnBigMet::OFFSET_UNK_584) as u32,
        big_met.unk_544_addr(),
        clip_slot.as_mut_ptr() as u32,
        0,
    );

    call2_f64(
        BANM_SET_RATE,
        crate::game::layouts::DaEnBigMet::at(this as usize).unk_790().abs() as f64,
        (this + DaEnBigMet::OFFSET_UNK_584) as u32,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2B060)) as f64,
        big_met.unk_544_addr(),
        (this + DaEnBigMet::OFFSET_UNK_584) as u32,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, big_met.unk_524_addr());
}

/// Normalises a state/name descriptor: builds its name object and, for a
/// positive mode, hands it to the engine's second callback.
///
/// Third copy of [`s_f_state_id_da_en_big_icicle_destruct`] in this bucket; the body is instruction-for
/// instruction the same.
///
/// # Original
/// - Ghidra: `FUN_80a14580` at `0x80A14580` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14580_FUN_80a14580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn buzzy_beetle_big_release_state_descriptor_80a14580(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Deleting-destructor forwarder of the `Wm_en_iron` block.
///
/// # Original
/// - Ghidra: `FUN_80a146a0` at `0x80A146A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a146a0_FUN_80a146a0.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_big_met_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second deleting-destructor forwarder of the `Wm_en_iron` block.
///
/// # Original
/// - Ghidra: `FUN_80a146d0` at `0x80A146D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a146d0_FUN_80a146d0.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_big_met_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
