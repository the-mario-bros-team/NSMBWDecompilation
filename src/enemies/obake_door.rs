//! daEnObakeDoor_c: the obake door actor, unit src/enemies/obake_door.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine, and its own fields start at 0x524.
//! It owns a heap, a model, and one animation holder bound to the door clip named obj_obake_door.
//! The class has no state table here: the functions are the allocating constructor, the clip bind and rate helpers, a one-off sound, and the destructor.
//! Start with da_en_obake_door_c_class_init, then obake_door_bind_door_clip_80ad2b80 for the clip binding.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnObakeDoor};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STR_OBJ_OBAKE_DOOR: u32 = EN65_STR_80B5B7C8;
const F_0: usize = EN65_DAT_80B308C4;
const F_1: usize = EN65_DAT_80B308C8;


/// Allocates and builds the obake door actor: it runs the base actor constructor, sets up the heap,
/// the model, and the animation holder, and gives the actor its own class identity. Returns the new
/// actor, or zero if the allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80ad2a20` at `0x80AD2A20` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2a20_FUN_80ad2a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x5E0` bytes, runs the base constructor, installs the
/// intermediate vtable `0x80303658`, initialises the `+0x524` model block, the
/// `+0x544` animation holder, the `+0x584` pool, and finally stores the class
/// vtable `0x80B5B7D8` at `+0x60`.
///
/// # Safety
/// The allocator and the base constructors must be available.
///
/// # Confidence
/// high - size, offsets and vtable stores are literal.
pub unsafe fn da_en_obake_door_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x5E0) as usize;
    let door = DaEnObakeDoor::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, EN65_VT_80303658);
        call1(D_HEAP_ALLOCATOR_CT, door.heap_addr());
        platform::write_u32(door.res_file_addr() as usize, 0);
        call1(MDL_CT, door.model_addr());
        call1(FANM_CT, door.anim_addr());
        platform::write_u32(door.anim_addr() as usize, rel(EN65_VT_80B330E0));
        door.set_unk_5d0(0);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(EN65_VT_80B5B7D8));
    }
    base
}

/// Looks up the door clip by name in the resource file and binds it to the animation holder with
/// the model, then sets the playback rate of the model and the animation to zero.
///
/// # Original
/// - Ghidra: `FUN_80ad2b80` at `0x80AD2B80` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2b80_FUN_80ad2b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; animation object at `+0x544`, holder at `+0x584`.
///
/// # Side effects
/// Writes the looked-up clip into the local, binds it, then sets timing on the
/// `+0x544` and `+0x584` objects.
///
/// # Safety
/// Both holders must be initialised and the model block at `+0x540` valid.
///
/// # Confidence
/// high - the string, the offsets and the two `double` calls are literal;
/// the binder's argument roles are inferred from the call shape.
pub unsafe fn obake_door_bind_door_clip_80ad2b80(this: usize) {
    let door = DaEnObakeDoor::at(this);
    let mut clip = GuestLocal::new([0u32; 4]);
    clip[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        door.res_file_addr(),
        rel(STR_OBJ_OBAKE_DOOR),
    );
    call4(
        ANM_CHR_SET_ANM,
        door.anim_addr(),
        door.model_addr(),
        clip.as_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        door.model_addr(),
        door.anim_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_0) as f64,
        door.anim_addr(),
    );
}

/// Sets the animation rate to one and records mode 3 on the actor.
///
/// # Original
/// - Ghidra: `FUN_80ad2c80` at `0x80AD2C80` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2c80_FUN_80ad2c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; holder at `+0x584`, mode byte at `+0x5B8`.
///
/// # Side effects
/// One `0x801680E0` call and one byte store.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - the constant `0x80B308C8` is `1.0` and both writes are literal.
pub unsafe fn obake_door_set_rate_one_mode_3_80ad2c80(this: usize) {
    let door = DaEnObakeDoor::at(this);
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        door.anim_addr(),
    );
    door.set_unk_5b8(3);
}

/// Sets the animation rate and the animation frame of the holder to zero.
///
/// # Original
/// - Ghidra: `FUN_80ad2cc0` at `0x80AD2CC0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2cc0_FUN_80ad2cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; holder at `+0x584`.
///
/// # Side effects
/// Calls `0x801680E0` and `0x80168FE0`.
///
/// # Safety
/// The holder must be initialised.
///
/// # Confidence
/// high - two literal `double` calls with the `0.0` word.
pub unsafe fn obake_door_reset_rate_and_frame_80ad2cc0(this: usize) {
    let door = DaEnObakeDoor::at(this);
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_0) as f64,
        door.anim_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        ro_f32(F_0) as f64,
        door.anim_addr(),
    );
}

/// Plays the door sound at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ad2d60` at `0x80AD2D60` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2d60_FUN_80ad2d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor; source position at `+0xAC`.
///
/// # Side effects
/// Emits one sound request.
///
/// # Safety
/// The manager word `0x80429D60` and the position must be valid.
///
/// # Confidence
/// high - the buffer size, the id and the four arguments are literal.
pub unsafe fn obake_door_play_sound_at_pos_80ad2d60(this: usize) {
    let mut position = GuestLocal::new([0u32; 5]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(MAP_SOUND),
        0x28D,
        position.as_ptr() as u32,
        0,
    );
}

/// Tears down the actor: it destroys the animation holder, the model and the heap, runs the base
/// teardown, and frees the memory when the flags ask for it. Returns the actor.
///
/// # Original
/// - Ghidra: `FUN_80ad2e10` at `0x80AD2E10` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2e10_FUN_80ad2e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor to tear down.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the `+0x584` pool (`0x80168D80`), the `+0x544` animation holder
/// (`0x80169D20`) and the `+0x524` model block, runs the base teardown
/// `0x80095130` and may release the allocation.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - the guard, the four teardown calls and the release are literal.
pub unsafe fn da_en_obake_door_destruct(this: usize, flags: i32) -> usize {
    let door = DaEnObakeDoor::at(this);
    if this != 0 {
        if door.anim_addr() as usize != 0 {
            call2(FANM_DT, door.anim_addr(), 0);
        }
        call2(MDL_DT, door.model_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, door.heap_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if flags > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}
