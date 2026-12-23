//! `dCamData_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DCamData};
use crate::game::stage::*;


/// Submits the stage camera's projection and viewport to GX.
///
/// # Original
/// - Ghidra: `FUN_8008a230` at `0x8008A230` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008a230_FUN_8008a230.c`
/// - observed: `0x801C9900(); 0x801C9C40(this+0x1C); 0x801C9CD0(this+0x34,
///   this+0x38, this+0x3C, this+0x40);`
///
/// # Arguments
/// - `this`: stage camera object.
///
/// # Safety
/// The three pointer arguments must address readable camera fields.
///
/// # Confidence
/// high - three unconditional calls with literal offsets.
pub unsafe fn stage_camera_submit(this: usize) {
    platform::call1(0x801C_9900, this as u32); // r3 is still `this`
    platform::call1(0x801C_9C40, (this + DCamData::OFFSET_UNK_1C) as u32);
    platform::call4(
        0x801C_9CD0,
        (this + DCamData::OFFSET_UNK_34) as u32,
        (this + DCamData::OFFSET_UNK_38) as u32,
        (this + DCamData::OFFSET_UNK_3C) as u32,
        (this + DCamData::OFFSET_UNK_40) as u32,
    );
}

/// Applies the camera's six view parameters and four viewport words to GX.
///
/// # Original
/// - Ghidra: `FUN_8008a280` at `0x8008A280` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008a280_FUN_8008a280.c`
/// - observed: `0x801C98B0(); 0x801C9C10(f32 +0x1C, +0x20, +0x24, +0x28,
///   +0x2C, +0x30); 0x801C9C60(u32 +0x34, +0x38, +0x3C, +0x40);`
///
/// # Arguments
/// - `this`: stage camera object.
///
/// # Safety
/// The float and word fields must be readable.
///
/// # Confidence
/// high - the six float loads and four word loads are explicit.
pub unsafe fn stage_camera_apply(this: usize) {
    let cam_data = DCamData::at(this);
    // observed: r3 is still `this`, and 0x801C98B0 reads `[this]`.
    platform::call1(0x801C_98B0, this as u32);
    call6_f32(
        0x801C_9C10,
        cam_data.unk_1c(),
        cam_data.unk_20(),
        cam_data.unk_24(),
        cam_data.unk_28(),
        cam_data.unk_2c(),
        cam_data.unk_30(),
    );
    platform::call4(
        0x801C_9C60,
        cam_data.unk_34(),
        cam_data.unk_38(),
        cam_data.unk_3c(),
        cam_data.unk_40(),
    );
}
