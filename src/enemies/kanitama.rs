//! `daEnKanitama_c`: the kanitama (kanibo) rock enemy, 7 functions.
//!
//! Derived from `dEn_c` (constructor 0x80094E80); own fields start at 0x524 with a heap allocator,
//! the archive resource word at 0x540 and a model holder at 0x544. Object size 0x5B0.
//! Construction is `alloc_kanibo_actor`; the rock's transform is rebuilt in `kanitama_rebuild_transform_80a9ddb0`,
//! its model is loaded in `kanitama_load_rock_model_80a9de90`, and it breaks in `kanitama_break_and_request_delete_80a9df40` (called from the state callback `forward_to_80a9df40_80a9e2f0`).
//! `kanitama_call_80065970_then_add_8_to_y_80a9e090` is the per-frame base step, `kanitama_write_175_and_178_then_set_kind_3_80a9e0d0` sets the mode bytes.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaEnKanitama};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const STR_KANIBO: usize = W118_STR_80B52530;
const STR_G3D_KANIBO_BRRES: usize = W118_STR_80B5251C;
const STR_KANIBO_ROCK: usize = W118_STR_80B52538;
const STR_WM_OB_CMNBOXSMOKE: usize = W118_STR_80B52544;
const STR_WM_OB_CMNBOXGRAIN: usize = W118_STR_80B52558;
const STR_WM_OB_CMNROCKPIECE: usize = W118_STR_80B5256C;
const F_8: usize = W118_DAT_80B2F220;

/// `dActor_c::setKind( unsigned char )`.
const D_ACTOR_SET_KIND: usize = 0x8006_46E0;


/// Allocates a 0x5B0-byte rock actor, runs the base constructor, installs the rock vtable, and
/// builds its heap allocator and model holder. Returns the actor or 0.
///
/// # Original
/// - Ghidra: `FUN_80a9d990` at `0x80A9D990` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d990_FUN_80a9d990.c`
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
/// the adjacent `daEnKanibo_c` state table.
pub unsafe fn alloc_kanibo_actor() -> usize {
    let base = call1(F_BASE_NW, 0x5B0) as usize;
    let rock = DaEnKanitama::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B5_2580));
        call1(D_HEAP_ALLOCATOR_CT, rock.heap_alloc_addr());
        rock.set_resource(0);
        call1(MDL_CT, rock.model_addr());
    }
    base
}

/// Rebuilds the rock's transform from its position and its three angles, then applies that
/// transform and its scale to the model.
///
/// # Original
/// - Ghidra: `FUN_80a9ddb0` at `0x80A9DDB0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ddb0_FUN_80a9ddb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor; position `+0xAC`, angles `+0x100`.
///
/// # Side effects
/// Rewrites `+0x7C` and the `+0x544` holder.
///
/// # Safety
/// `actor` and the `+0x544` holder must be live.
///
/// # Confidence
/// high - the rotation, the matrix build, the three angle stores and the three
/// holder calls are literal.
pub unsafe fn kanitama_rebuild_transform_80a9ddb0(actor: usize) {
    let rock = DaEnKanitama::at(actor);
    let mut position = GuestLocal::new([
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DBaseActor::at(actor).angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        DBaseActor::at(actor).matrix_addr(),
    );

    let mut value = GuestLocal::new([angles[1]]);
    call2(
        M_MTX_YROT_M,
        DBaseActor::at(actor).matrix_addr(),
        value.as_mut_ptr() as u32,
    );
    let mut value = GuestLocal::new([angles[0]]);
    call2(
        M_MTX_XROT_M,
        DBaseActor::at(actor).matrix_addr(),
        value.as_mut_ptr() as u32,
    );
    let mut value = GuestLocal::new([angles[2]]);
    call2(
        M_MTX_ZROT_M,
        DBaseActor::at(actor).matrix_addr(),
        value.as_mut_ptr() as u32,
    );

    call2(
        SCN_LEAF_SET_LOCAL_MTX,
        rock.model_addr(),
        DBaseActor::at(actor).matrix_addr(),
    );
    call2(
        SCN_LEAF_SET_SCALE,
        rock.model_addr(),
        DBaseActor::at(actor).scale().addr,
    );
    call2(SCN_LEAF_CALC, rock.model_addr(), 0);
}

/// Creates the rock's heap, loads the kanibo archive and binds the kanibo_rock model to the model
/// holder, then closes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a9de90` at `0x80A9DE90` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9de90_FUN_80a9de90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor.
///
/// # Side effects
/// Allocates/loads the model resource and initialises `+0x524`/`+0x540`/
/// `+0x544`.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the asset strings, the id and every store are literal.
pub unsafe fn kanitama_load_rock_model_80a9de90(actor: usize) {
    let rock = DaEnKanitama::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        rock.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_KANIBO) as u32,
        rel(STR_G3D_KANIBO_BRRES) as u32,
    );
    rock.set_resource(resource);

    let mut model = GuestLocal::new([call2(
        RES_FILE_GET_RES_MDL,
        (actor + 0x540) as u32,
        rel(STR_KANIBO_ROCK) as u32,
    )]);
    call6(
        MDL_CREATE,
        rock.model_addr(),
        model.as_mut_ptr() as u32,
        rock.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, rock.model_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, rock.heap_alloc_addr());
}

/// Plays the break sound at the rock's position, spawns the three rock-break effects, and asks for
/// the actor to be retired.
///
/// # Original
/// - Ghidra: `FUN_80a9df40` at `0x80A9DF40` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9df40_FUN_80a9df40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor.
///
/// # Side effects
/// Plays one sound, spawns three effects and retires the actor.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the sound id, the three names and the two argument shapes are
/// literal.
pub unsafe fn kanitama_break_and_request_delete_80a9df40(actor: usize) {
    let manager = platform::read_u32(MAP_SOUND);
    let mut sound_position = GuestLocal::new([0u32; 3]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        sound_position.as_mut_ptr() as u32,
        DBaseActor::at(actor).pos().addr,
    );
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        manager,
        0x2C7,
        sound_position.as_mut_ptr() as u32,
        0,
    );

    let point = GuestLocal::new([
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        DBaseActor::at(actor).pos().z().to_bits(),
    ]);
    let scale = GuestLocal::new([platform::read_u32(rel(W118_DAT_80B2F210)); 3]);
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_OB_CMNBOXSMOKE) as u32,
        0,
        point.as_ptr() as u32,
        0,
        scale.as_ptr() as u32,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_OB_CMNBOXGRAIN) as u32,
        0,
        point.as_ptr() as u32,
        0,
        scale.as_ptr() as u32,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_OB_CMNROCKPIECE) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
    call1(F_BASE_DELETE_REQUEST, actor as u32);
}

/// Runs the base frame step for the rock and raises its height by a fixed amount.
///
/// # Original
/// - Ghidra: `FUN_80a9e090` at `0x80A9E090` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e090_FUN_80a9e090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor; height `+0xB0`.
/// - `other`: queried actor forwarded to `0x80065970` in `r4`; the base step
///   reads the other actor's `+0x14D8` owner transform.
///
/// # Side effects
/// Runs `0x80065970` and writes `+0xB0`.
///
/// # Safety
/// `actor` must be live and writable; `other` must be live.
///
/// # Confidence
/// medium - the add and the store are literal; the export prints the first call
/// without arguments, but the body passes `r3 = actor` and the untouched `r4`
/// (`work/wave234/laneB` disassembly of `0x80A9E090`).
pub unsafe fn kanitama_call_80065970_then_add_8_to_y_80a9e090(actor: usize, other: usize) {
    // observed: `0x80065970(actor, other)`; `r3` and `r4` reach the base step
    // unchanged.
    call2(W118_FN_80065970, actor as u32, other as u32);
    let height = DBaseActor::at(actor).pos().y() + ro_f32(F_8);
    DBaseActor::at(actor).pos().set_y(height);
}

/// State callback: runs the break routine and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a9e2f0` at `0x80A9E2F0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e2f0_FUN_80a9e2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `kanibo_rock` actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs [`kanitama_break_and_request_delete_80a9df40`], which breaks and retires the actor.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the export prints the callee without arguments; the actor is passed
/// in `r3` (`// inferred:`).
pub unsafe fn forward_to_80a9df40_80a9e2f0(actor: usize) -> u32 {
    platform::in_frame(rel(0x80A9_DF40u32), || kanitama_break_and_request_delete_80a9df40(actor));
    1
}

/// Sets the rock's mode byte to 9 and its id word to 0x8F, then forwards to the class setter with
/// argument 3.
///
/// # Original
/// - Ghidra: `FUN_80a9e0d0` at `0x80A9E0D0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9e0d0_FUN_80a9e0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x175` is a `u8` mode and `+0x178` a `u32` id.
///
/// # Side effects
/// Writes `+0x175 = 9`, `+0x178 = 0x8F`, then calls `0x800646E0(this, 3)`.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// medium - the two stores and the tail call are literal; the role of
/// `0x800646E0` is not established.
pub unsafe fn kanitama_write_175_and_178_then_set_kind_3_80a9e0d0(this: usize) -> u32 {
    platform::write_u8(this + 0x175, 9);
    platform::write_u32(this + 0x178, 0x8F);
    // observed: `li r4,3` immediately precedes the tail `b 0x800646E0`.
    call2(D_ACTOR_SET_KIND, this as u32, 3) as u32
}
