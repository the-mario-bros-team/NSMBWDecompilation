//! `daEnCastleDoor_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnCastleDoor, DaEnDoor};

/// Vtable of the inlined daEnDoor_c base, stored at +0x60 before the final vtable.
const BASE_VTABLE: usize = 0x8030_3658;
/// Final vtable of daEnCastleDoor_c, stored at +0x60 last.
const CLASS_VTABLE: usize = 0x80B3_CE88;
/// Vtable written into the +0x584 animation blend holder by the constructor.
const BLEND_HOLDER_VTABLE: usize = 0x80B3_30E0;
/// Clip name 'obj_door_shiroboss', looked up on the model and attached to the animation holder.
const CLIP_NAME: usize = 0x80B3_CE74;
/// Type token compared against the object resolved from the state manager (castle_door_inner_type_matches_token_80a31e00).
const TYPE_TOKEN: usize = 0x8035_3090;
/// Module data at `0x80B2_BEE4`.
const FLOAT_80B2BEE4: usize = 0x80B2_BEE4;
/// Module data at `0x80B2_BEEC`.
const FLOAT_80B2BEEC: usize = 0x80B2_BEEC;


/// Allocating constructor of the `0x5E0`-byte `obj_door_shiroboss` actor.
///
/// # Original
/// - Ghidra: `FUN_80a31980` at `0x80A31980` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31980_FUN_80a31980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size `0x5E0` is fixed.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Runs the base actor constructor, the three holder initialisers and installs
/// the `+0x584` and final class vtables.
///
/// # Safety
/// The allocator `0x801628C0` and the engine's construction path must be
/// usable.
///
/// # Confidence
/// high - the size, both vtable words and every initialiser are literal.
pub unsafe fn da_en_castle_door_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x5E0) as usize;
    let base_sup = DaEnDoor::at(base as usize);
    let base_door = DaEnCastleDoor::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, BASE_VTABLE as u32);
        call1(D_HEAP_ALLOCATOR_CT, base_door.model_holder_addr());
        base_door.set_model(0);
        call1(MDL_CT, base_door.anim_holder_addr());
        call1(FANM_CT, base_door.blend_holder_addr());
        platform::write_u32(base_door.blend_holder_addr() as usize, crate::platform::rel(BLEND_HOLDER_VTABLE) as u32);
        base_sup.set_unk_5d0(0);
        platform::write_u32(base + VPTR, crate::platform::rel(CLASS_VTABLE) as u32);
    }
    base
}

/// Binds the `obj_door_shiroboss` clip to the door's animation holder.
///
/// # Original
/// - Ghidra: `FUN_80a31ae0` at `0x80A31AE0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31ae0_FUN_80a31ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model `+0x540`, animation holder `+0x544`, blend
///   holder `+0x584`.
///
/// # Side effects
/// Looks up `obj_door_shiroboss`, attaches it, then applies two `0.0` blends.
///
/// # Safety
/// `this` and its model must be valid.
///
/// # Confidence
/// high - the string, the lookup, the attach and both blend rates are literal.
pub unsafe fn castle_door_bind_clip_and_set_rate_80a31ae0(this: usize) {
    let door = DaEnCastleDoor::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnCastleDoor::OFFSET_MODEL) as u32, crate::platform::rel(CLIP_NAME) as u32);
    call4(
        ANM_CHR_SET_ANM,
        door.blend_holder_addr(),
        door.anim_holder_addr(),
        record.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(FLOAT_80B2BEE4)) as f64,
        door.anim_holder_addr(),
        door.blend_holder_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2BEE4)) as f64,
        door.blend_holder_addr(),
    );
}

/// Switches the door clip to rate `1.0` and arms the `+0x5B8` phase byte.
///
/// # Original
/// - Ghidra: `FUN_80a31c40` at `0x80A31C40` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31c40_FUN_80a31c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; blend holder `+0x584`, phase byte `+0x5B8`.
///
/// # Side effects
/// One clip-rate call and one byte store.
///
/// # Safety
/// The `+0x584` holder must be initialised.
///
/// # Confidence
/// high - the rate word and the store are literal.
pub unsafe fn castle_door_set_rate_and_phase_3_80a31c40(this: usize) {
    let door = DaEnCastleDoor::at(this);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2BEEC)) as f64,
        door.blend_holder_addr(),
    );
    door.set_phase(3);
}

/// Stops both layers of the door clip at rate `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a31c80` at `0x80A31C80` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31c80_FUN_80a31c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; blend holder `+0x584`.
///
/// # Side effects
/// Two blend calls with the `0.0` rate.
///
/// # Safety
/// The `+0x584` holder must be initialised.
///
/// # Confidence
/// high - both calls and the rate word are literal.
pub unsafe fn castle_door_zero_clip_rate_and_frame_80a31c80(this: usize) {
    let door = DaEnCastleDoor::at(this);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2BEE4)) as f64,
        door.blend_holder_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(FLOAT_80B2BEE4)) as f64,
        door.blend_holder_addr(),
    );
}

/// Requests sound `0x291` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a31d60` at `0x80A31D60` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31d60_FUN_80a31d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the position block is `+0xAC`.
///
/// # Side effects
/// Copies the position to the stack and calls the sound manager
/// `0x80198C30` with id `0x291`.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the id, the position copy and the call are literal.
pub unsafe fn castle_door_play_sound_0x291_at_position_80a31d60(this: usize) {
    let body = DBaseActor::at(this);
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(SND_OBJCT_CMN_MAP_START_SOUND, sound, 0x291, point.as_ptr() as u32, 0);
}

/// Requests sound `0x28F` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a31db0` at `0x80A31DB0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31db0_FUN_80a31db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the position block is `+0xAC`.
///
/// # Side effects
/// Copies the position to the stack and calls the sound manager
/// `0x80198C30` with id `0x28F`.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the only difference from [`castle_door_play_sound_0x291_at_position_80a31d60`] is the sound id.
pub unsafe fn castle_door_play_sound_0x28f_at_position_80a31db0(this: usize) {
    let body = DBaseActor::at(this);
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(SND_OBJCT_CMN_MAP_START_SOUND, sound, 0x28F, point.as_ptr() as u32, 0);
}

/// Reports whether the object at `+0x394` resolves to a specific actor type.
///
/// # Original
/// - Ghidra: `FUN_80a31e00` at `0x80A31E00` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31e00_FUN_80a31e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the object chain starts at `+0x394`.
///
/// # Returns
/// `1` when the type comparison `0x80353090` reports a match, else `0`.
///
/// # Side effects
/// Two virtual calls; no stores.
///
/// # Safety
/// `+0x394` must hold an object with callable slots `+0x28` and (on its result)
/// `+0x14`.
///
/// # Confidence
/// medium - the two slots, the type token and the `!= 0` reduction are literal;
/// the export prints the first call without arguments, so the `+0x394` object
/// is passed as its receiver.
pub unsafe fn castle_door_inner_type_matches_token_80a31e00(this: usize) -> u32 {
    let object = this + STATE_MGR;
    let vtable = platform::read_u32(object) as usize;
    let resolve = platform::read_u32(vtable + 0x28) as usize;
    let inner = call1(resolve, object as u32) as usize;
    let inner_vtable = platform::read_u32(inner) as usize;
    let compare = platform::read_u32(inner_vtable + 0x14) as usize;
    let equal = call2(compare, inner as u32, TYPE_TOKEN as u32);
    (equal != 0) as u32
}

/// Full destructor of the `0x5E0`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_80a31e50` at `0x80A31E50` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31e50_FUN_80a31e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; may be zero.
/// - `free_flag`: positive values release the allocation as well.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the `+0x584`, `+0x544` and `+0x524` holders and the base object;
/// frees the allocation when `free_flag > 0`.
///
/// # Safety
/// Every holder must be initialised when `this` is non-zero.
///
/// # Confidence
/// medium - all five calls and the `0xFFFFFFFF` arguments are literal; the
/// holder roles are inferred from the constructor that initialises them.
pub unsafe fn da_en_castle_door_destruct(this: usize, free_flag: i32) -> u32 {
    let door = DaEnCastleDoor::at(this);
    if this != 0 {
        if door.blend_holder_addr() as usize != 0 {
            call2(FANM_DT, door.blend_holder_addr(), 0);
        }
        call2(MDL_DT, door.anim_holder_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, door.model_holder_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if free_flag > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this as u32
}
