//! `daEnTorideDoor_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DaEnDoor, DaEnTorideDoor};

/// daEnDoor_c base vtable stored first; replaced by the class vtable.
const BASE_VTABLE: usize = 0x8030_3658;
/// Vtable stored into the +0x584 animation object after its initialiser runs.
const ANIM_OBJECT_VTABLE: usize = 0x80B3_30E0;
/// Float playback rate seeded on the animation object (toride_door_bind_torideboss_clip_80b15490, reused by toride_door_reset_anim_80b15630).
const PLAY_RATE: usize = 0x80B3_21DC;
/// Float playback rate written by toride_door_stop_anim_80b155f0, which stops the animation.
const STOP_RATE: usize = 0x80B3_21E4;
/// Module data at `0x80B6_98B0`.
const VTABLE_DOOR_TORIDE: usize = 0x80B6_98B0;
/// Module data at `0x80B6_989C`.
const STR_TORIDE_DOOR: usize = 0x80B6_989C;
/// Module data at `0x8042_9D60`.
const DATA_80429D60: usize = 0x8042_9D60;
/// Module data at `0x8035_3090`.
const DATA_80353090: usize = 0x8035_3090;


// ---------------------------------------------------------------------------
// 46a. Wave 66: the `obj_door_torideboss` block (`0x80B14680..0x80B15A50`) and
// the second `0x80B1C000` actor family (`0x80B1C340..0x80B1CA50`).
//
// The `EN66_` prefix keeps this pass's addresses distinct from the earlier
// `FN_`/`DAT_` constants, exactly as wave 65 used `EN65_`.
// ---------------------------------------------------------------------------

/// Allocates `0x5E0` bytes and builds the `obj_door_torideboss` actor
/// (the ride-on door of the boss arena).
///
/// The class name comes from [`toride_door_bind_torideboss_clip_80b15490`], which looks up the clip string
/// `s_obj_door_torideboss`.
///
/// # Original
/// - Ghidra: `FUN_80b15330` at `0x80B15330` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15330_FUN_80b15330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x5E0` bytes, runs the base constructor, builds the model holder
/// at `+0x524`, the motion holder at `+0x544` and the animation object at
/// `+0x584`, then installs class vtable `0x80B698B0` at `+0x60`.
///
/// # Safety
/// The allocator and the three sub-object constructors must be callable.
///
/// # Confidence
/// high - allocation size, both vtables and every sub-object offset are literal.
pub unsafe fn da_en_toride_door_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x5E0) as usize;
    let base_sup = DaEnDoor::at(base as usize);
    let base_toride = DaEnTorideDoor::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, BASE_VTABLE as u32);
        call1(D_HEAP_ALLOCATOR_CT, base_sup.unk_524_addr());
        base_toride.set_unk_540(0);
        call1(MDL_CT, base_sup.unk_544_addr());
        call1(FANM_CT, base_toride.unk_584_addr());
        platform::write_u32(base_toride.unk_584_addr() as usize, crate::platform::rel(ANIM_OBJECT_VTABLE) as u32);
        base_toride.set_unk_5d0(0);
        // observed: the class vtable replaces the 0x80303658 placeholder last.
        platform::write_u32(base + VPTR, crate::platform::rel(VTABLE_DOOR_TORIDE) as u32);
    }
    base
}

/// Binds the `s_obj_door_torideboss` clip to the door actor's model.
///
/// # Original
/// - Ghidra: `FUN_80b15490` at `0x80B15490` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15490_FUN_80b15490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x5E0`-byte door actor.
///
/// # Side effects
/// Builds one clip-name record from the string `s_obj_door_torideboss`
/// (`0x80B6989C`), installs it on the `+0x584` animation object through
/// `0x801651F0`, then seeds the frame range and the playback rate.
///
/// # Safety
/// `this` must be a live door actor; `+0x540`, `+0x544` and `+0x584` must be
/// constructed.
///
/// # Confidence
/// medium - the clip string is literal, but the `0x80B321DC` reads are printed
/// as `(double)` casts, so the constant width is inferred.
pub unsafe fn toride_door_bind_torideboss_clip_80b15490(this: usize) {
    let sup = DaEnDoor::at(this);
    let toride = DaEnTorideDoor::at(this);
    let mut name = crate::platform::GuestLocal::new( [0u32; 4]);
    name[0] = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (this + DaEnTorideDoor::OFFSET_UNK_540) as u32,
        crate::platform::rel(STR_TORIDE_DOOR) as u32,
    );
    call4(
        ANM_CHR_SET_ANM,
        toride.unk_584_addr(),
        sup.unk_544_addr(),
        name.as_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(PLAY_RATE)) as f64,
        sup.unk_544_addr(),
        toride.unk_584_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(PLAY_RATE)) as f64,
        toride.unk_584_addr(),
    );
}

/// Stops the door actor's animation and arms the `+0x5B8` state byte.
///
/// # Original
/// - Ghidra: `FUN_80b155f0` at `0x80B155F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b155f0_FUN_80b155f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Sets the playback rate on `+0x584` and writes `3` to `+0x5B8`.
///
/// # Safety
/// `this` must be a live door actor.
///
/// # Confidence
/// medium - both writes are literal; the meaning of `+0x5B8` is inferred from
/// its use in the neighbouring handlers.
pub unsafe fn toride_door_stop_anim_80b155f0(this: usize) {
    let toride = DaEnTorideDoor::at(this);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(STOP_RATE)) as f64,
        toride.unk_584_addr(),
    );
    toride.set_unk_5b8(3);
}

/// Resets the door actor's animation to its loop start.
///
/// # Original
/// - Ghidra: `FUN_80b15630` at `0x80B15630` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15630_FUN_80b15630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Calls the rate setter `0x801680E0` and the frame reset `0x80168FE0` on the
/// `+0x584` animation object.
///
/// # Safety
/// `this` must be a live door actor.
///
/// # Confidence
/// medium - both calls and the shared constant are literal; the callee roles
/// are inferred from the sibling helpers.
pub unsafe fn toride_door_reset_anim_80b15630(this: usize) {
    let toride = DaEnTorideDoor::at(this);
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(PLAY_RATE)) as f64,
        toride.unk_584_addr(),
    );
    call2_f64(
        FANM_SET_FRAME,
        read_f32(crate::platform::rel(PLAY_RATE)) as f64,
        toride.unk_584_addr(),
    );
}

/// Requests sound `0x291` at the door actor's position.
///
/// # Original
/// - Ghidra: `FUN_80b156e0` at `0x80B156E0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b156e0_FUN_80b156e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Copies the actor position at `+0xAC` into a 20-byte stack vector and calls
/// the sound manager `0x80198C30` with id `0x291`.
///
/// # Safety
/// `this` must be a live actor with a readable position vector.
///
/// # Confidence
/// high - the sound id, the vector copy and the manager call are literal.
pub unsafe fn toride_door_play_sound_291_80b156e0(this: usize) {
    let toride = DaEnTorideDoor::at(this);
    let mut vector = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        vector.as_mut_ptr() as u32,
        toride.unk_ac_addr(),
    );
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(DATA_80429D60),
        0x291,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Requests sound `0x28F` at the door actor's position.
///
/// # Original
/// - Ghidra: `FUN_80b15730` at `0x80B15730` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15730_FUN_80b15730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the door actor.
///
/// # Side effects
/// Same shape as [`toride_door_play_sound_291_80b156e0`]; only the sound id differs.
///
/// # Safety
/// `this` must be a live actor with a readable position vector.
///
/// # Confidence
/// high - every operand is literal.
pub unsafe fn toride_door_play_sound_28f_80b15730(this: usize) {
    let toride = DaEnTorideDoor::at(this);
    let mut vector = crate::platform::GuestLocal::new( [0u8; 20]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        vector.as_mut_ptr() as u32,
        toride.unk_ac_addr(),
    );
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(DATA_80429D60),
        0x28F,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// Tests the `+0x394` owner's name object against the descriptor
/// `0x80353090`.
///
/// # Original
/// - Ghidra: `FUN_80b15780` at `0x80B15780` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15780_FUN_80b15780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object carrying the owner pointer at `+0x394`.
///
/// # Returns
/// `1` when the comparison returns non-zero, `0` otherwise.
///
/// # Side effects
/// One indirect call through `+0x28` of the owner's vtable and one comparison
/// through `+0x14` of the name object's vtable.
///
/// # Safety
/// `+0x394` must address an object whose slot `+0x28` returns a name object
/// with a readable vtable.
///
/// # Confidence
/// medium - the call sequence is literal; the two vtable slot roles are
/// inferred from the sibling predicate.
pub unsafe fn toride_door_compare_owner_state_name_80b15780(this: usize) -> u32 {
    let owner = this + STATE_MGR;
    let owner_vtable = platform::read_u32(owner) as usize;
    let get_name = platform::read_u32(owner_vtable + 0x28) as usize;
    let name_object = call1(get_name, owner as u32) as usize;
    let name_vtable = platform::read_u32(name_object) as usize;
    let compare = call2(
        platform::read_u32(name_vtable + 0x14) as usize,
        name_object as u32,
        DATA_80353090 as u32,
    );
    (compare != 0) as u32
}

/// Full destructor of the door actor.
///
/// # Original
/// - Ghidra: `FUN_80b157d0` at `0x80B157D0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b157d0_FUN_80b157d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to tear down.
/// - `flags`: if positive, the allocation is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the `+0x584` animation object, the `+0x544` motion holder and the
/// `+0x524` model holder, runs the base teardown `0x80095130` and may release
/// the memory.
///
/// # Safety
/// `this` must be null or a live door actor.
///
/// # Confidence
/// high - every teardown call and the release flag are literal.
pub unsafe fn toride_door_destruct_80b157d0(this: usize, flags: i32) -> usize {
    let sup = DaEnDoor::at(this);
    let toride = DaEnTorideDoor::at(this);
    if this != 0 {
        // observed: the export tests `this + 0x584`, which is never null.
        if toride.unk_584_addr() as usize != 0 {
            call2(FANM_DT, toride.unk_584_addr(), 0);
        }
        call2(MDL_DT, sup.unk_544_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, sup.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if flags > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}
