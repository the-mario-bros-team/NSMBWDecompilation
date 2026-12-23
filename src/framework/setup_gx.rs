//! `dSetupGX_c`: 1 function.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::DSetupGX;
use crate::game::stage::*;


/// Creates a stage-block render buffer and binds two independent slots.
///
/// The two "negative selector" paths call `0x8016A0F0` instead of storing the
/// value, exactly like the original.
///
/// # Original
/// - Ghidra: `FUN_8008a5e0` at `0x8008A5E0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008a5e0_FUN_8008a5e0.c`
/// - observed: `FUN_802dcd74` (`__savegprlr_27`) keeps `r3`/`r4`; the body
///   then uses `param_1`/`param_2` as the buffer pair, stores `param_5` at
///   `+8` or calls `FUN_8016a0f0(param_1,6,1)`, and stores `param_6` at
///   `+0xC` or calls `FUN_8016a0f0(param_1,7,1)`.
///
/// # Arguments
/// - `this`: block object.
/// - `resource`: buffer/resource handle.
/// - `a3`, `a4`: signed selectors; negative selects the fallback call.
/// - `a5`, `a6`: words stored at `+8` and `+0xC`.
///
/// # Returns
/// `1` on success, `0` when the buffer could not be created.
///
/// # Safety
/// `this..this+0x10` must be writable.
///
/// # Confidence
/// medium - the register pair is recovered from the save-helper convention;
/// the selector meaning is inferred from the branches.
pub unsafe fn stage_block_bind_pair(
    this: usize,
    resource: u32,
    a3: i32,
    a4: i32,
    a5: u32,
    a6: u32,) -> u32 {
    let created = platform::call3(TILEMAP_CREATE_BUFFER, this as u32, resource, 0);
    if created == 0 {
        return 0;
    }
    platform::call3(0x8016_A2A0, this as u32, a3 as u32, a4 as u32);
    if a3 < 0 {
        platform::call3(0x8016_A0F0, this as u32, 6, 1);
    } else {
        DSetupGX::at(this).set_unk_8(a5);
    }
    if a4 < 0 {
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    } else {
        DSetupGX::at(this).set_unk_c(a6);
    }
    1
}
