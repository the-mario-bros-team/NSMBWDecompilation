//! `dWmPyCam3_c`: 1 function.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Destroys an object through [`destroy_player_camera_arrays_80c55f30`], then releases it if asked.
///
/// Same shape as [`destroy_object_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55330`, address `0x80C55330`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55330_FUN_80c55330.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c53800`] after relocation.
pub unsafe fn destroy_object_80c55330(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || destroy_player_camera_arrays_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}
