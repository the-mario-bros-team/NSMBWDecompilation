//! `texMaskCave_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{TexMaskCave};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CB8A0
// ---------------------------------------------------------------------------

/// Programs the first mask-scene GX state block.
///
/// The whole call sequence is literal: two raster slots, the `0x802C22C0`
/// display-list flush on `+8`, the seven-word blend block, the two colour
/// blocks, the grey level from `r2-0x6738` and the final
/// `0x8016A190`/`0x801C9940` projection pair.
///
/// # Original
/// - Ghidra: `FUN_800cb8a0` at `0x800CB8A0` (576 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb8a0_FUN_800cb8a0.c`
/// - observed: the sequence from `FUN_801c4070();` through
///   `FUN_801c9a60(0);`, including `FUN_801c8e70(1,7,0)`,
///   `FUN_801c8dc0(1,0,5,0xf)` and `FUN_801c86c0(7,0,0,7,0)`.
///
/// # Arguments
/// - `this`: mask scene object; `+8` is the display-list handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Programs GX render state and writes the `0x38`-byte projection block built
/// by `0x8016A190`.
///
/// # Safety
/// `this + 8` must hold a live display list and the GX pipeline must be
/// initialised.
///
/// # Confidence
/// high - every call and every literal argument is visible; only the GX state
/// names are unknown.
pub unsafe fn tex_mask_cave_load_material(this: usize) {
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call2(0x801C_37C0, 0xd, 1);
    platform::call5(0x801C_40B0, 0, 0xd, 1, 4, 0);
    platform::call2(0x802C_22C0, TexMaskCave::at(this).unk_8(), 0);
    platform::call1(0x801C_6AC0, 1);
    platform::call1(0x801C_4A20, 1);
    platform::call1(0x801C_8110, 0);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8130, 0);
    platform::call7(0x801C_6AF0, 4, 0, 0, 0, 1, 2, 2);
    platform::call5(0x801C_8640, 0, 0, 1, 2, 3);
    platform::call4(0x801C_8790, 0, 0, 0, 4);
    platform::call6(0x801C_47D0, 0, 1, 4, 0x3c, 0, 0x7d);
    platform::call5(0x801C_82F0, 0, 0x0f, 0x0f, 0x0f, 0x0f);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 7, 7, 4);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 1);
    platform::call3(0x801C_8E70, 1, 7, 0);
    platform::call4(0x801C_8DC0, 1, 0, 5, 0x0f);
    platform::call5(0x801C_86C0, 7, 0, 0, 7, 0);
    let mut viewport = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::call2(0x801C_8430, 1, (viewport.as_mut_ptr() as *mut u32) as u32);
    let grey = read_f32(W85_F_6738);
    let mut colour = crate::platform::GuestLocal::new( [0u32; 1]);
    call4_f32_2(
        0x801C_8920,
        grey,
        grey,
        grey,
        grey,
        0,
        colour.as_mut_ptr() as u32,
    );
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::call1(0x801C_9D60, 0);
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 0x38]);
    platform::call2(0x8016_A190, this as u32, matrix.as_mut_ptr() as u32);
    platform::call2(0x801C_9940, matrix.as_ptr() as u32, 0);
    platform::call1(0x801C_9A60, 0);
}
