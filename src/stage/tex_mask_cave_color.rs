//! `texMaskCaveColor_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{TexMaskCaveColor};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CBAE0
// ---------------------------------------------------------------------------

/// Programs the second mask-scene GX state block.
///
/// Same call sequence as [`tex_mask_cave_load_material`] with three changed selectors:
/// `0x801C8DC0(1,1,1,0xF)`, `0x801C8E70(1,4,0)` and `0x801C86C0(4,0,0,7,0)`.
///
/// # Original
/// - Ghidra: `FUN_800cbae0` at `0x800CBAE0` (576 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cbae0_FUN_800cbae0.c`
/// - observed: the three differential literals above; every other call
///   matches `0x800CB8A0`.
///
/// # Arguments
/// - `this`: mask scene object; `+8` is the display-list handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Programs GX render state and the projection block.
///
/// # Safety
/// `this + 8` must hold a live display list.
///
/// # Confidence
/// high - the differential literals and all remaining arguments are literal.
pub unsafe fn tex_mask_cave_color_load_material(this: usize) {
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call2(0x801C_37C0, 0xd, 1);
    platform::call5(0x801C_40B0, 0, 0xd, 1, 4, 0);
    platform::call2(0x802C_22C0, TexMaskCaveColor::at(this).unk_8(), 0);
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
    platform::call3(0x801C_8E70, 1, 4, 0);
    platform::call4(0x801C_8DC0, 1, 1, 1, 0x0f);
    platform::call5(0x801C_86C0, 4, 0, 0, 7, 0);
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
