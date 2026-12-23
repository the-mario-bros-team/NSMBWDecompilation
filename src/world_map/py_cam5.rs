//! `dWmPyCam5_c`: player-following camera mode 5, 2 functions.
//!
//! Start at [`construct_owner5_player_camera_80c55490`] (its first function). The fields are typed by the
//! [`DWmPyCam5`] view of guest memory (`layouts/worldmap/dWmPyCam5_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;
use crate::game::layouts::{DWmPyCamBase};


/// Constructs the `owner == 5` effect object.
///
/// Runs the shared initializer [`init_player_camera_base_80c55db0`] with owner `5`, then replaces the
/// sub-object vtable at `+0x04` with `0x80C6C540`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55490`, address `0x80C55490`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55490_FUN_80c55490.c`.
///
/// # Arguments
/// * `this` - object to initialize; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the whole initializer block and the vtable at `+0x04`.
///
/// # Safety
/// `this` must cover every field written by [`init_player_camera_base_80c55db0`].
///
/// # Confidence
/// high - the owner constant and the vtable word are literal.
pub unsafe fn construct_owner5_player_camera_80c55490(this: usize) -> usize {
    let cam_base = DWmPyCamBase::at(this);
    platform::in_frame(crate::platform::rel(0x80C5_5DB0u32), || init_player_camera_base_80c55db0(this, 5));
    cam_base.set_unk_4(crate::platform::rel(0x80C6_C540));
    this
}

/// Destroys an object through [`destroy_player_camera_arrays_80c55f30`], then releases it if asked.
///
/// Same shape as [`destroy_object_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c554d0`, address `0x80C554D0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c554d0_FUN_80c554d0.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c53800`] after relocation.
pub unsafe fn destroy_object_80c554d0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || destroy_player_camera_arrays_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}
