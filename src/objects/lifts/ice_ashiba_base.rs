//! `daIceAshibaBase_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;
use crate::game::layouts::{DActor, DBaseActor, DaIceAshibaBase};


// ---------------------------------------------------------------------------
// 0x80042480 - collision callback: a player touched the ice lift
// ---------------------------------------------------------------------------

/// Collision callback of the ice lift: passes its x movement to a player that
/// touches it, and asks for a background press by the direction it moves.
///
/// # Original
/// - Ghidra: `FUN_80042480` at `0x80042480` (128 bytes)
/// - Symbol: `daIceAshibaBase_c::callBackF( dActor_c*, dActor_c* )`
/// - Evidence: `work/ghidra/main-gb/export/80042480_FUN_80042480.c`
///
/// # Arguments
/// - `sub`: the lift, whose `pos_change` is read.
/// - `actor`: the actor touching it; only `kind` 1 (a player) is handled.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `daPlBase_c::setStatus5D` ([`da_pl_base_set_status5_d`]) with `pos_change.x`, then one
/// `setBgPressReq` ([`da_pl_base_set_bg_press_req`]) with press `9` if `pos_change.y <= 0`,
/// else `1`.
///
/// # Safety
/// `sub` and `actor` must be live actors.
///
/// # Confidence
/// medium - the guard, the compare and both calls are literal; the threshold
/// word is inferred.
pub unsafe fn call_back_f_80042480(sub: usize, actor: usize) {
    // `lbz r0,0x38C(r4)`: the state byte is the actor's, not the sub-object's.
    if DActor::at(actor).kind() != 1 {
        return;
    }
    crate::platform::in_frame(0x8005_6980, || da_pl_base_set_status5_d(actor, DBaseActor::at(sub).pos_change().x()));
    // `fcmpo; ble`: anything not greater (NaN included) raises event 9.
    if !(DBaseActor::at(sub).pos_change().y() > read_f32(W92_REACHED_BOUND_8042B780)) {
        da_pl_base_set_bg_press_req(actor, sub, 9);
    } else {
        da_pl_base_set_bg_press_req(actor, sub, 1);
    }
}

// ---------------------------------------------------------------------------
// 0x80042650 - create the ice lift's model
// ---------------------------------------------------------------------------

/// Creates the ice lift's model: opens `lift_ice_ashiba.brres` on a frame
/// heap and creates the model from the ResMdl the caller names.
///
/// # Original
/// - Ghidra: `FUN_80042650` at `0x80042650` (164 bytes)
/// - Symbol: `daIceAshibaBase_c::createMdl( const char* )`
/// - Evidence: `work/ghidra/main-gb/export/80042650_FUN_80042650.c`
///
/// # Arguments
/// - `this`: the ice lift.
/// - `anim`: the ResMdl name (a model name, not an animation).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the resource file, creates the model on the heap allocator
/// (`createFrmHeap` before, `adjustFrmHeap` after).
///
/// # Safety
/// `this` must be a constructed ice lift and the game heap at `0x80377C48`
/// initialised.
///
/// # Confidence
/// medium - every call and both strings are literal; the two globals are known
/// only by address, so "heap" and "resource table" stay inferred.
pub unsafe fn create_mdl_80042650(this: usize, anim: usize) {
    let ice = DaIceAshibaBase::at(this);
    platform::call5(
        W92_SCRATCH_INIT_800690C0,
        ice.heap_allocator_addr(),
        0xFFFF_FFFF,
        // `lwz r5,0x7C48(r5)`: the heap pointer stored there, not its address.
        platform::read_u32(W92_GAME_HEAP_80377C48),
        0,
        0x20,
    );
    let model = platform::call3(
        W92_MODEL_LOOKUP_800DF180,
        (platform::read_u32(W92_FILE_HEAP_8042A038) + 4) as u32,
        W92_LIFT_NAME_80306F68 as u32,
        W92_LIFT_BRRES_80306F4C as u32,
    );
    ice.set_res_file(model);

    let mut node = crate::platform::GuestLocal::new( [0u32; 1]);
    node[0] = platform::call2(
        W92_ANIM_RESOLVE_80239E30,
        (this + DaIceAshibaBase::OFFSET_RES_FILE) as u32,
        anim as u32,
    );
    platform::call6(
        W92_MODEL_BUILD_8016A3A0,
        ice.model_addr(),
        node.as_mut_ptr() as u32,
        ice.heap_allocator_addr(),
        0x20,
        1,
        0,
    );
    // observed: the export calls `thunk_FUN_8016A8E0`; the `bl` goes to the
    // thunk itself at `0x800690E0`.
    platform::call1(0x8006_90E0, ice.heap_allocator_addr());
}
