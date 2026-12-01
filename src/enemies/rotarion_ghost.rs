//! `daEnRotarionGhost_c`: 1 function.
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
    fn_80af7240(this);
    release_via_slot(this + 0x544, 0x1C);
}
