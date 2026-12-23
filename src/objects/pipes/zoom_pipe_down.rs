//! `daZoomPipeDown_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor};


/// Switches the actor to motion set `3` and loads the mirrored motion record.
///
/// # Original
/// - Ghidra: `FUN_807a6640` at `0x807a6640` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6640_FUN_807a6640.c`
///
/// # Arguments
/// * `actor` - live actor; motion record `+0x318..+0x324`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x80063F80(actor, 3)` and stores `0.0f` at `+0x320`, `-136.0f` at
/// `+0x324`, `32.0f` at `+0x318` and `272.0f` at `+0x31C`.
///
/// # Safety
/// `actor` must be a live actor with this motion block.
///
/// # Confidence
/// high - the four constants at `0x807D0570..0x807D057C` are `0.0f`,
/// `-136.0f`, `32.0f` and `272.0f` in the REL bytes; only the horizontal
/// component differs from [`switch_zoom_pipe_motion_807a6430`].
pub unsafe fn switch_zoom_pipe_down_motion_807a6640(actor: usize) -> u32 {
    abi_call2!(0x8006_3F80, actor, 3);
    // observed: 0x807D0570 = 0.0f, 0x807D0574 = -136.0f, 0x807D0578 = 32.0f,
    // 0x807D057C = 272.0f.
    DActor::at(actor).visible_offset().set_x(f32::from_bits(0x0000_0000));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(0xC308_0000));
    DActor::at(actor).visible_size().set_x(f32::from_bits(0x4200_0000));
    DActor::at(actor).visible_size().set_y(f32::from_bits(0x4388_0000));
    1
}
