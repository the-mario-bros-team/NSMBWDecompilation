//! `daEnRotarionGhost_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Places the actor on the marked point and replies the tail clip.
///
/// # Original
/// - Ghidra: `FUN_80af7330` at `0x80AF7330` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7330_FUN_80af7330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; marked-point index `+0x7E4`, tail holder `+0x664`.
///
/// # Side effects
/// Copies the marked world position into `+0xAC`/`+0xB0`, binds
/// `Wm_en_teresatail` through the `+0x664` slot `+0xA0`, runs
/// [`fn_80af7240`] and steps the `+0x544` holder.
///
/// # Safety
/// The manager returned by `0x80162590` and the `+0x664` holder must be
/// valid when present.
///
/// # Confidence
/// medium - the index, the clip name and the slot offsets are literal; the
/// `0x80162590` manager identity is not established.
pub unsafe fn fn_80af7330(this: usize) {
    let manager = call0_ret_u32(FN_80162590);
    if manager != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call3(
            crate::platform::rel(EN88_FN_80732AD0),
            manager,
            platform::read_u32(this + 0x7E4),
            position.as_mut_ptr() as u32,
        );
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(position[0]));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(position[1]));
    }
    let holder_vtable = platform::read_u32(this + 0x664) as usize;
    let bind_tail = platform::read_u32(holder_vtable + 0xA0) as usize;
    call6(
        bind_tail,
        (this + 0x664) as u32,
        crate::platform::rel(EN88_STR_80B64058) as u32,
        0,
        (this + 0x7CC) as u32,
        0,
        0,
    );
    platform::in_frame(crate::platform::rel(0x80AF_7240u32), || fn_80af7240(this));
    release_via_slot(this + 0x544, 0x1C);
}


/// Registers the single `daEnRotarionGhost_c` state, `Rot...` (a truncated
/// rotation state), with vtable `0x80B64358` and callback `0x80AF7630`.
///
/// # Original
/// - Ghidra: `FUN_80af7520` at `0x80AF7520` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7520_FUN_80af7520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and link node.
///
/// # Safety
/// Writable BSS/data and readable parameter block/name string.
///
/// # Confidence
/// high - one `daEnRotarionGhost_c::StateID_*` string; the suffix is truncated.
pub unsafe fn register_rotarion_ghost_states() {
    register_state(
        crate::platform::rel(0x80B7_7BE0),
        crate::platform::rel(0x80B7_7BF0),
        crate::platform::rel(0x80B6_432C), // StateID_Rot (truncated)
        crate::platform::rel(0x80B6_4358),
        crate::platform::rel(0x80B6_4308),
        crate::platform::rel(0x80AF_7630),
        None,
    );
}

// ---------------------------------------------------------------------------
// 13c. Per-state callbacks installed by already-translated state tables.
// ---------------------------------------------------------------------------

/// `daEnRotarionGhost_c` state callback.
///
/// Installed by [`register_rotarion_ghost_states`] at `0x80AF7520`.
///
/// # Original
/// - Ghidra: `FUN_80af7630` at `0x80AF7630` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7630_FUN_80af7630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn fn_80af7630(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Deleting-destructor forwarder of the `daEnRotarionGhost_c` block.
///
/// # Original
/// - Ghidra: `FUN_80af7750` at `0x80AF7750` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7750_FUN_80af7750.c`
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
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80af7750(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `daEnRotarionGhost_c` deleting-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80af7780` at `0x80AF7780` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7780_FUN_80af7780.c`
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
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80af7780(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x24);
}
