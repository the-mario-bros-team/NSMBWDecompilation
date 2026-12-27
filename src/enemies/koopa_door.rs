//! `daEnKoopaDoor_c`: the koopa door enemy object, 8 functions.
//!
//! Derived from `dEn_c` (constructor 0x80094E80); own fields start at 0x524.
//! It owns a heap allocator, a model, an animation holder (0x584) and two owner
//! sub-objects (0x5E0, 0x60C) that the execute function ticks.
//! Start at `da_en_koopa_door_c_class_init` for construction and `da_en_koopa_door_execute` for the per-frame body.
//! The small `fn_80ab0xxx` helpers set the animation blend and play the two door sound effects.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnKoopaDoor};

/// `daEnDoor_c::calcMdl( void )`.
const DA_EN_DOOR_CALC_MDL: usize = 0x8002_B180;
/// `m3d::anmMatClr_c::__dt( void )`.
const ANM_MAT_CLR_DT: usize = 0x8016_5E70;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_1: usize = DAT_80B2FA4C;
const F_0: usize = DAT_80B2FA44;


/// Starts the door's animation blend at full weight and sets its mode to 3.
///
/// # Original
/// - Ghidra: `FUN_80ab0180` at `0x80AB0180` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0180_FUN_80ab0180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose animation holder is at `+0x584`.
///
/// # Side effects
/// Blends `1.0` on the holder through `0x801680E0`, then writes mode byte `3`
/// at `+0x5B8`.
///
/// # Safety
/// `actor` must be live and its holder at `+0x584` initialised.
///
/// # Confidence
/// high - both the blend call and the mode write are literal; `1.0` was
/// verified in the REL image at `0x80B2FA4C`.
pub unsafe fn koopa_door_set_anm_rate_1_and_mode_3_80ab0180(actor: usize) {
    let door = DaEnKoopaDoor::at(actor);
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1) as f64,
        door.anim_holder_addr(),
    );
    door.set_mode(3);
}

/// Clears the door's animation blend rate and frame to zero.
///
/// # Original
/// - Ghidra: `FUN_80ab01c0` at `0x80AB01C0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab01c0_FUN_80ab01c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose animation holder is at `+0x584`.
///
/// # Side effects
/// Calls `0x801680E0` and `0x80168FE0` with `0.0` on the same holder.
///
/// # Safety
/// `actor` and its holder must be valid.
///
/// # Confidence
/// high - the two calls and the shared `0.0` constant are explicit
/// (`0x80B2FA44` is `0f32`).
pub unsafe fn koopa_door_clear_anm_rate_and_frame_80ab01c0(actor: usize) {
    let door = DaEnKoopaDoor::at(actor);
    let zero = ro_f32(F_0) as f64;
    call2_f64(BANM_SET_RATE, zero, door.anim_holder_addr());
    call2_f64(FANM_SET_FRAME, zero, door.anim_holder_addr());
}

/// Plays effect sound 0x294 at the door's position.
///
/// # Original
/// - Ghidra: `FUN_80ab0270` at `0x80AB0270` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0270_FUN_80ab0270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position vector starts at `+0xAC`.
///
/// # Side effects
/// Copies the position to a stack vector and calls the effect manager at
/// `0x80429D60` with id `0x294`.
///
/// # Safety
/// `actor` must be live and the effect manager valid.
///
/// # Confidence
/// high - the id and the four-argument effect call are literal.
pub unsafe fn koopa_door_play_sound_294_80ab0270(actor: usize) {
    let mut position = GuestLocal::new([0u8; 20]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(MAP_SOUND),
        0x294,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Plays effect sound 0x292 at the door's position.
///
/// # Original
/// - Ghidra: `FUN_80ab02c0` at `0x80AB02C0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab02c0_FUN_80ab02c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position vector starts at `+0xAC`.
///
/// # Side effects
/// Copies the position to a stack vector and calls the effect manager at
/// `0x80429D60` with id `0x292`.
///
/// # Safety
/// `actor` must be live and the effect manager valid.
///
/// # Confidence
/// high - the id and the four-argument effect call are literal.
pub unsafe fn koopa_door_play_sound_292_80ab02c0(actor: usize) {
    let mut position = GuestLocal::new([0u8; 20]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(MAP_SOUND),
        0x292,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Returns 1 when the door's owner reports a non-zero state through its getter and state test,
/// otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80ab0310` at `0x80AB0310` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0310_FUN_80ab0310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose owner/controller object lives at `+0x394`.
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
pub unsafe fn koopa_door_is_current_state_80353090_80ab0310(actor: usize) -> u32 {
    let owner = actor + 0x394;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x28) as usize;
    let target = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize;
    let result = call2(test, target as u32, 0x8035_3090);
    // observed: the export computes (-result | result) >> 31, i.e. result != 0.
    (result != 0) as u32
}

/// Tears down the door's animation, model, heap and base parts, and frees the object when asked to.
///
/// # Original
/// - Ghidra: `FUN_80ab0360` at `0x80AB0360` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab0360_FUN_80ab0360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object to tear down (may be null).
/// * `free_flag` - positive values free the allocation through `0x80162920`.
///
/// # Returns
/// `actor`, or 0 when the input was null.
///
/// # Side effects
/// Releases the animation holders at `+0x60C` and `+0x5E0`, the model holder
/// at `+0x584`, and the two object holders at `+0x544`/`+0x524`.
///
/// # Safety
/// `actor` must be a valid instance or null; the holders must have been
/// constructed.
///
/// # Confidence
/// high - every release call and offset is literal. The export prints the
/// non-null test twice; the second test is redundant and is not repeated.
pub unsafe fn da_en_koopa_door_destruct(actor: usize, free_flag: i32) -> usize {
    let door = DaEnKoopaDoor::at(actor);
    if actor != 0 {
        call2(ANM_MAT_CLR_DT, door.owner_b_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, door.owner_a_addr(), 0xFFFF_FFFF);
        if (actor as u32).wrapping_add(0x584) != 0 {
            call2(FANM_DT, door.anim_holder_addr(), 0);
        }
        call2(MDL_DT, door.model_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, door.heap_alloc_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);
        if free_flag > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// Allocates the koopa door object, builds its base part, model, animation holders and both owner
/// sub-objects, and returns it or 0.
///
/// # Original
/// - Ghidra: `FUN_80aafd10` at `0x80AAFD10` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aafd10_FUN_80aafd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x638` bytes and initialises every sub-object above.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL loaded.
///
/// # Confidence
/// high - the allocation size, both vtables and every offset are literal.
pub unsafe fn da_en_koopa_door_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x638) as usize;
    let door = DaEnKoopaDoor::at(object);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, W125_WORD_80303658);
        call1(D_HEAP_ALLOCATOR_CT, door.heap_alloc_addr());
        door.set_unk_540(0);
        call1(MDL_CT, door.model_addr());
        call1(FANM_CT, door.anim_holder_addr());
        platform::write_u32(door.anim_holder_addr() as usize, rel(W125_VT_80B330E0));
        door.set_unk_5d0(0);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(W125_WORD_80B548C4));
        door.set_unk_5dc(0);
        platform::write_u32(door.owner_a_addr() as usize, ANM_BASE_VTABLE as u32);
        door.set_unk_5e4(0);
        door.set_unk_5e8(0);
        call1(M_ALLOCATOR_CT, (object + 0x5EC) as u32);
        platform::write_u32(door.owner_a_addr() as usize, W125_WORD_80329578);
        door.set_unk_608(0);
        platform::write_u32(door.owner_b_addr() as usize, ANM_BASE_VTABLE as u32);
        door.set_unk_610(0);
        door.set_unk_614(0);
        call1(M_ALLOCATOR_CT, (object + 0x618) as u32);
        platform::write_u32(door.owner_b_addr() as usize, W125_WORD_80329518);
        door.set_unk_634(0);
    }
    object
}

/// Ticks the door's owner objects and animation holders, runs the model calculation and the
/// screen-out check, and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80aafe00` at `0x80AAFE00` (124 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80aafe00_FUN_80aafe00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - the `0x638`-byte descriptor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs three virtual slots, releases the body and clears the collision flag.
///
/// # Safety
/// All three holders and their vtables must be live.
///
/// # Confidence
/// high - the three slots, both calls and the constant return are literal.
pub unsafe fn da_en_koopa_door_execute(object: usize) -> u32 {
    let door = DaEnKoopaDoor::at(object);
    call1(
        vmethod(object + 0x394, 0, 0x10),
        (object + 0x394) as u32,
    );
    call1(
        vmethod(door.owner_b_addr() as usize, 0, 0x14),
        door.owner_b_addr(),
    );
    call1(
        vmethod(door.owner_a_addr() as usize, 0, 0x14),
        door.owner_a_addr(),
    );
    call1(DA_EN_DOOR_CALC_MDL, object as u32);
    call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, object as u32, 0);
    1
}
