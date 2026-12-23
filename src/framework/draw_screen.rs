//! `dDrawScreen_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::DDrawScreen;
use crate::game::stage::*;


/// Creates a stage block from a location and a parameter value.
///
/// # Original
/// - Ghidra: `FUN_8008b030` at `0x8008B030` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008b030_FUN_8008b030.c`
/// - observed: `FUN_802dcd74` (`__savegprlr_27`) keeps `r3`/`r4`; on success
///   writes `+8 = param_3`, `+0xC = f1`, `+0x14 = param_6`, calls
///   `FUN_8016a2a0(param_1,param_4,param_5)` and conditionally
///   `FUN_8016a0f0(...,6,1)` / `(...,7,1)`.
///
/// # Arguments
/// - `this`: block object.
/// - `resource`: buffer/resource handle.
/// - `a3`: word stored at `+8`.
/// - `value`: float arriving in `f1` and stored at `+0xC`.
/// - `a4`, `a5`: signed selectors for `0x8016A2A0`.
/// - `a6`: byte stored at `+0x14`.
///
/// # Returns
/// `1` on success, `0` otherwise.
///
/// # Safety
/// `this..this+0x18` must be writable.
///
/// # Confidence
/// medium - the `f1` argument is not in the Ghidra parameter list; it is
/// recovered from `extraout_f1` and the stored `(float)dVar4`.
pub unsafe fn stage_block_spawn(
    this: usize,
    resource: u32,
    a3: u32,
    value: f32,
    a4: i32,
    a5: i32,
    a6: u8,) -> u32 {
    let screen = DDrawScreen::at(this);
    let created = platform::call3(TILEMAP_CREATE_BUFFER, this as u32, resource, 0);
    if created == 0 {
        return 0;
    }
    screen.set_unk_8(a3);
    screen.set_unk_c(value);
    screen.set_unk_14(a6);
    platform::call3(0x8016_A2A0, this as u32, a4 as u32, a5 as u32);
    if a4 < 0 {
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    }
    if a5 < 0 {
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    1
}
