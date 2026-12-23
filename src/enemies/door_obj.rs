//! `daEnDoorObj_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnDoor, DaEnDoorObj};

/// Intermediate vtable of the daEnDoor_c base, stored at +0x60 before the final vtable.
const BASE_VTABLE: usize = 0x8030_3658;
/// Final vtable of daEnDoorObj_c, stored at +0x60 last.
const CLASS_VTABLE: usize = 0x80B4_51E8;
/// Vtable written into the +0x584 animation holder by the constructor.
const BLEND_HOLDER_VTABLE: usize = 0x80B3_30E0;
/// Clip name 's_obj_doorA', looked up on the model bank and attached to the animation holder.
const CLIP_NAME: usize = 0x80B4_51DC;
/// The float 0.0 used as the blend and rate reset (door_obj_bind_door_a_clip_80a52ae0, door_obj_zero_rate_and_frame_80a52c00).
const ZERO: usize = 0x80B2_CCA4;
/// The float 1.0 used as the door clip rate (door_obj_set_rate_one_phase3_80a52bc0).
const ONE: usize = 0x80B2_CCA8;


/// Allocates and constructs the `0x5E0`-byte `s_obj_doorA` actor.
///
/// `0x801628C0(0x5E0)`, the base constructor `0x80094E80`, the intermediate
/// vtable `0x80303658`, the model block at `+0x524` (`0x80069020`), the cleared
/// word at `+0x540`, the owner object at `+0x544` (`0x80169CD0`), the
/// animation holder at `+0x584` with `0x80B330E0`, the cleared `+0x5D0` word
/// and finally the class vtable `0x80B451E8` at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80a52980` at `0x80A52980` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52980_FUN_80a52980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5E0` bytes, initialises three holders and installs two vtables.
///
/// # Safety
/// The allocator and every holder constructor must be callable.
///
/// # Confidence
/// medium - the size, stores and call order are literal; the base
/// constructor's receiver is implicit in `r3`.
pub unsafe fn da_en_door_obj_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x5E0) as usize;
    let sup = DaEnDoor::at(actor as usize);
    let door = DaEnDoorObj::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, BASE_VTABLE as u32);
        call1(D_HEAP_ALLOCATOR_CT, door.model_holder_addr());
        door.set_model(0);
        call1(MDL_CT, door.owner_holder_addr());
        call1(FANM_CT, door.blend_holder_addr());
        platform::write_u32(door.blend_holder_addr() as usize, crate::platform::rel(BLEND_HOLDER_VTABLE as u32));
        sup.set_unk_5d0(0);
        platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
    }
    actor
}

/// Binds the `s_obj_doorA` clip to the `0x5E0`-byte door actor.
///
/// Looks the clip up on the model bank at `+0x540` with `0x8023A0B0`, attaches
/// it to the animation holder at `+0x584` through `0x801651F0` with weight 1,
/// then resets the blend and the rate through `0x80169F80` and `0x801680E0`.
/// Both trailing calls receive the `0.0f` word `0x80B2CCA4`.
///
/// # Original
/// - Ghidra: `FUN_80a52ae0` at `0x80A52AE0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52ae0_FUN_80a52ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the constructed door actor.
///
/// # Side effects
/// Starts one animation and writes the holder's blend state.
///
/// # Safety
/// The model bank, owner object and animation holder must be constructed.
///
/// # Confidence
/// high - the clip name, the weight and all four calls are literal.
pub unsafe fn door_obj_bind_door_a_clip_80a52ae0(actor: usize) {
    let door = DaEnDoorObj::at(actor);
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnDoorObj::OFFSET_MODEL) as u32, crate::platform::rel(CLIP_NAME) as u32);
    call4(
        ANM_CHR_SET_ANM,
        door.blend_holder_addr(),
        door.owner_holder_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ZERO)) as f64,
        door.owner_holder_addr(),
        door.blend_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ZERO)) as f64,
        door.blend_holder_addr(),
    );
}

/// Sets the door actor's animation rate to `1.0f` and marks phase 3.
///
/// The rate comes from `0x80B2CCA8` (observed `1.0f`); the `+0x5B8` byte is
/// written with the literal `3`.
///
/// # Original
/// - Ghidra: `FUN_80a52bc0` at `0x80A52BC0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52bc0_FUN_80a52bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the constructed door actor.
///
/// # Side effects
/// Changes the animation rate and writes `+0x5B8`.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - the literal rate word and the phase store are explicit.
pub unsafe fn door_obj_set_rate_one_phase3_80a52bc0(actor: usize) {
    let door = DaEnDoorObj::at(actor);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ONE)) as f64,
        door.blend_holder_addr(),
    );
    door.set_phase(3);
}

/// Stops the door actor's animation: rate and blend both reset to `0.0f`.
///
/// Both helpers receive the `0.0f` word `0x80B2CCA4`.
///
/// # Original
/// - Ghidra: `FUN_80a52c00` at `0x80A52C00` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52c00_FUN_80a52c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the constructed door actor.
///
/// # Side effects
/// Resets the animation holder's rate and blend.
///
/// # Safety
/// The animation holder at `+0x584` must be constructed.
///
/// # Confidence
/// high - both calls and the shared zero word are explicit.
pub unsafe fn door_obj_zero_rate_and_frame_80a52c00(actor: usize) {
    let door = DaEnDoorObj::at(actor);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ZERO)) as f64,
        door.blend_holder_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(ZERO)) as f64,
        door.blend_holder_addr(),
    );
}

/// Plays the door actor's `0x28D` sound at its `+0xAC` position.
///
/// `0x8006A4B0` copies the three-float position into a local vector, which is
/// then passed to the sound helper `0x80198C30` together with the effect
/// manager at `0x80429D60`, the id `0x28D` and a zero flag.
///
/// # Original
/// - Ghidra: `FUN_80a52cc0` at `0x80A52CC0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52cc0_FUN_80a52cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the door actor whose position is read.
///
/// # Side effects
/// Emits one sound event through the effect manager.
///
/// # Safety
/// The actor and the effect manager must be valid.
///
/// # Confidence
/// medium - the id and the vector copy are literal; the sound helper is
/// identified only by its call shape and the shared manager pointer.
pub unsafe fn door_obj_play_sound_28d_80a52cc0(actor: usize) {
    let body = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(DAT_80429D60),
        0x28D,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Tests whether the actor's controller-side object reports `0x80353090`.
///
/// Same body as [`koopa_door_is_current_state_80353090_80ab0310`]: `+0x394` is dereferenced, the `+0x28` method
/// returns an inner object, and its `+0x14` method is called with the
/// descriptor `0x80353090`. The export converts the result with
/// `(-result | result) >> 31`, i.e. a plain `!= 0` test.
///
/// # Original
/// - Ghidra: `FUN_80a52d10` at `0x80A52D10` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52d10_FUN_80a52d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose owner/controller object lives at `+0x394`.
///
/// # Returns
/// `1` when the inner method returns non-zero, `0` otherwise.
///
/// # Side effects
/// Two virtual calls; no stores.
///
/// # Safety
/// The chain `+0x394 -> vtable +0x28 -> object vtable +0x14` must be valid.
///
/// # Confidence
/// medium - the condition is literal, but the two object layers are only
/// identified from their method offsets.
pub unsafe fn door_obj_query_state_mgr_80353090_80a52d10(actor: usize) -> u32 {
    // `lwzu r12,0x394(r3)`: the state holder is embedded at `+0x394`.
    let owner = actor + STATE_MGR;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let target = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize;
    let result = call2(test, target as u32, 0x8035_3090);
    // observed: the export computes (-result | result) >> 31, i.e. result != 0.
    (result != 0) as u32
}

/// Full destructor of the `0x5E0`-byte door actor.
///
/// Releases the animation holder (`0x80168D80`), the owner object
/// (`0x80169D20(-1)`), the model block (`0x80069060(-1)`) and the base actor
/// (`0x80095130(actor, 0)`); a positive mode then frees the storage with
/// `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_80a52d60` at `0x80A52D60` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a52d60_FUN_80a52d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the door actor being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Safety
/// `actor` must be null or a fully constructed door actor.
///
/// # Confidence
/// high - every call, the sentinel arguments and the mode test are literal.
pub unsafe fn da_en_door_obj_destruct(actor: usize, mode: i32) -> usize {
    let door = DaEnDoorObj::at(actor);
    if actor != 0 {
        // observed: the export still tests actor + 0x584, which cannot be null
        // once actor is non-null; kept for fidelity.
        if door.blend_holder_addr() as usize != 0 {
            call2(FANM_DT, door.blend_holder_addr(), 0);
        }
        call2(MDL_DT, door.owner_holder_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, door.model_holder_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}
