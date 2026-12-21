//! `daIceAshibaBase_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80042480 - raise the "target reached" event on a grounded sub-object
// ---------------------------------------------------------------------------

/// When the sub-object reports state `1`, forwards the event `9` to the parent
/// if `+0xC8` is at or below the threshold, and event `1` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80042480` at `0x80042480` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80042480_FUN_80042480.c`
///
/// # Arguments
/// - `sub`: the sub-object; `+0xC4` is passed to the sound helper and `+0xC8`
///   is compared against the threshold.
/// - `actor`: the owning actor, the receiver of the event.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// [`fn_80056980`] with the `+0xC4` value, then exactly one
/// [`fn_80056370`] with index `9` or `1`.
///
/// # Safety
/// `sub` must be readable through `+0xC8` and `actor` must be a live actor
/// accepted by both event helpers.
///
/// # Confidence
/// medium - the state guard, the compare and both events are literal; the
/// threshold word and the meaning of the two event ids are inferred.
pub unsafe fn fn_80042480(sub: usize, actor: usize) {
    // `lbz r0,0x38C(r4)`: the state byte is the actor's, not the sub-object's.
    if platform::read_u8(actor + 0x38C) != 1 {
        return;
    }
    crate::platform::in_frame(0x8005_6980, || fn_80056980(actor, read_f32(sub + 0xC4)));
    // `fcmpo; ble`: anything not greater (NaN included) raises event 9.
    if !(read_f32(sub + 0xC8) > read_f32(W92_REACHED_BOUND_8042B780)) {
        fn_80056370(actor, sub, 9);
    } else {
        fn_80056370(actor, sub, 1);
    }
}

// ---------------------------------------------------------------------------
// 0x80042650 - build the ice-lift model member
// ---------------------------------------------------------------------------

/// Creates the `lift_ice_ashiba` model on the game heap, resolves its first
/// animation, builds the `+0x3F0` render node and flushes the `+0x3D0`
/// scratch buffer.
///
/// # Original
/// - Ghidra: `FUN_80042650` at `0x80042650` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80042650_FUN_80042650.c`
///
/// # Arguments
/// - `this`: object receiving the model, with the `+0x3D0` scratch block
///   already usable.
/// - `anim`: name of the animation to resolve from the new model.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills `+0x3EC` (model), `+0x3F0` (animation node) and `+0x3D0` (scratch),
/// and calls the five helpers listed below.
///
/// # Safety
/// `this` must own a writable `+0x3D0` block of `0x20` bytes and the heap at
/// `0x80377C48` must be initialised.
///
/// # Confidence
/// medium - every call and both strings are literal; the two globals are known
/// only by address, so "heap" and "resource table" stay inferred.
pub unsafe fn fn_80042650(this: usize, anim: usize) {
    platform::call5(
        W92_SCRATCH_INIT_800690C0,
        (this + 0x3D0) as u32,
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
    crate::game::layouts::DaIceAshibaBase::at(this as usize).set_unk_3ec(model);

    let mut node = crate::platform::GuestLocal::new( [0u32; 1]);
    node[0] = platform::call2(
        W92_ANIM_RESOLVE_80239E30,
        (this + 0x3EC) as u32,
        anim as u32,
    );
    platform::call6(
        W92_MODEL_BUILD_8016A3A0,
        (this + 0x3F0) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x3D0) as u32,
        0x20,
        1,
        0,
    );
    // observed: the export calls `thunk_FUN_8016A8E0`; the `bl` goes to the
    // thunk itself at `0x800690E0`.
    platform::call1(0x8006_90E0, (this + 0x3D0) as u32);
}
